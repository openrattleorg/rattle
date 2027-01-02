# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

"""run.py [--jobs N] [--summary FILE] [--linked FILE] COMPILER CACHE [PATTERN...]: runs each errors_test, rattle_test and sh_test with no Bazel.

An errors_test compiles a file that has to fail, and compares what the compiler prints. A rattle_test runs each #[test]
function of a crate in a process of its own, through bazel/run_tests.sh as Bazel does. An sh_test is a script. The programs
that its arguments name are built for it, and one without the tag runs_program is left out. The tests are those that the
BUILD.bazel files name in the packages that a PATTERN names, like compiler/syntax/tests or tests/... (all, if none is given).

Some tests can't run here, and Bazel has to run them. With --linked, which names a list of such tests, one that is left out
and is not on the list fails: no lane would run it. A test with the tag manual may be left out.

Nothing is proved: the program_test rule and the proofs have lanes of their own. CACHE keeps what is built. Each failure is
printed with the test's name, and each test that can't run here with the reason. If one fails, or none is found, it exits with 1.
"""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import argparse
import contextlib
import difflib
import os
import re
import signal
import subprocess
import sys
import tempfile
import time

from builder import Builder, Failure, level_words, shown
from graph import Crate, Unsupported, absolute

RATTLE = Path(__file__).resolve().parents[2]
PATTERNS = ["compiler/...", "examples/...", "library/...", "tests/...", "tools/..."]
SECONDS = 60
SCRIPT_SECONDS = 300
# The scripts that run now. Each leads a process group, which no signal to this process reaches.
RUNNING = set()


def check_errors(builder, test):
    """The script of errors_test in tests/defs.bzl."""
    given, package, graph = test.attributes, test.package, builder.graph
    source, const_eval = graph.path(absolute(given["src"], package)), given.get("const_eval", True)
    deps = [builder.crate(absolute(it, package)) for it in given.get("deps", [])]
    words = [*(["object", "--baseline"] if const_eval else ["interface"]), "--crate-name", "app", "--output", "/dev/null"]
    words += [] if deps else ["--library-crates", "app"]
    for dep in deps:
        words += ["--interface", f"{dep.stem}.rti"]
    for dep in deps if const_eval else []:
        words += ["--codegen-interface", f"{dep.stem}.rtc"]
    try:
        run = subprocess.run([str(builder.compiler), *words, source.name], cwd=source.parent, stdin=subprocess.DEVNULL,
                             capture_output=True, timeout=SECONDS)
    except subprocess.TimeoutExpired:
        raise Failure(f"the compiler ran for {SECONDS} seconds") from None
    try:
        expected = graph.path(absolute(given["expected"], package)).read_bytes()
    except FileNotFoundError:
        raise Failure(
            f"expected file {given['expected']} is missing; compiler ended with {run.returncode}:\n{shown(run.stderr)}"
        ) from None
    if run.returncode != 1:
        raise Failure(f"the compiler ended with {run.returncode}, not 1: {shown(run.stderr)}")
    if run.stderr != expected:
        wanted, printed = (it.decode(errors="replace").splitlines() for it in (expected, run.stderr))
        raise Failure("\n".join(difflib.unified_diff(wanted, printed, given["expected"], "printed", lineterm="")))
    return 1


def harnesses(builder, test):
    """The list of a crate's tests and the two programs that have them, as rattle_test in bazel/rules.bzl makes them."""
    given, package = test.attributes, test.package
    tested = builder.crate(absolute(given["crate"], package), is_tested=True)
    below = [builder.crate("//library/core:core"), tested, builder.crate("//library/std:std")]
    listed = builder.source_step(tested, "test-list", ".test-list")
    rest = {key: it for key, it in given.items() if key not in ("name", "crate", "args", "flaky", "size", "timeout")}
    programs = []
    for kind, root in (("harness", "plain.rt"), ("io_harness", "with_io.rt")):
        name = re.sub(r"\W", "_", given["name"]) + "_" + kind
        crate = Crate(f"//{package}:{name}", f"//bazel/harness:{root}", True, rest | {"name": name})
        programs.append(builder.program(builder.make(crate, below, lists_tests=True), level_words(rest)))
    return listed, programs


def check_unit_tests(builder, test):
    listed, programs = harnesses(builder, test)
    script = builder.graph.rattle / "bazel/run_tests.sh"
    run = subprocess.run(["bash", str(script), *map(str, programs), str(listed), *test.attributes.get("args", [])],
                         cwd=listed.parent, stdin=subprocess.DEVNULL, capture_output=True)
    lines = run.stdout.decode(errors="replace").splitlines()
    if run.returncode:
        raise Failure("\n".join([it for it in lines if it.startswith("FAILED")] or lines[-1:]) + "\n" + shown(run.stderr))
    return sum(it.startswith("ok ") for it in lines)


def check_script(builder, test):
    """A script runs as Bazel runs it, from the root of the tree, with each $(rootpath ...) as a program or as a file."""
    given, package, graph = test.attributes, test.package, builder.graph
    if "runs_program" not in given.get("tags", []):
        raise Unsupported("it runs no program that a build made")
    words = []
    for word in given.get("args", []):
        named = re.fullmatch(r"\$\(rootpath (.+)\)", word)
        if not named:
            words.append(word)
            continue
        label = absolute(named[1], package)
        file = graph.path(label)
        if not file.is_file():
            if not graph.is_named(label):
                raise Failure(f"{label} is no file, and no rule makes it")
            file = builder.program(builder.crate(label), level_words(graph.crate(label).attributes))
        words.append(str(file))
    script = graph.path(absolute(given["srcs"][0], package))
    with tempfile.TemporaryDirectory() as scratch:
        run = subprocess.Popen(["bash", str(script), *words], cwd=graph.rattle, env=os.environ | {"TEST_TMPDIR": scratch},
                               stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, start_new_session=True)
        RUNNING.add(run.pid)
        try:
            said, _ = run.communicate(timeout=SCRIPT_SECONDS)
        except subprocess.TimeoutExpired:
            # A program that hangs would outlive the script, and it holds the script's output open.
            os.killpg(run.pid, signal.SIGKILL)
            run.communicate()
            raise Failure(f"the script ran for {SCRIPT_SECONDS} seconds") from None
        finally:
            # One that the script left behind with an output of its own ends too.
            with contextlib.suppress(ProcessLookupError):
                os.killpg(run.pid, signal.SIGKILL)
            RUNNING.discard(run.pid)
    if run.returncode:
        raise Failure(f"the script ended with {run.returncode}: {shown(said)}")
    return 1


def end_scripts_too():
    """From here on, a signal that ends this process ends the scripts first, with all that they started."""
    def end(number, _):
        for group in list(RUNNING):
            with contextlib.suppress(ProcessLookupError):
                os.killpg(group, signal.SIGKILL)
        signal.signal(number, signal.SIG_DFL)
        os.kill(os.getpid(), number)

    for number in (signal.SIGHUP, signal.SIGINT, signal.SIGTERM):
        signal.signal(number, end)


CHECKS = {"errors_test": check_errors, "rattle_test": check_unit_tests, "sh_test": check_script}


def outcome(builder, test, linked=None):
    """What a test came to: ok, skipped or FAILED, with how many tests it ran or with the reason."""
    start = time.monotonic()
    try:
        if "manual" in test.attributes.get("tags", []):
            result, note = "skipped", "Bazel too runs it only when it is named"
        else:
            result, note = "ok", CHECKS[test.kind](builder, test)
    except Unsupported as reason:
        result, note = "skipped", str(reason)
        if linked is not None and test.label not in linked:
            result, note = "FAILED", f"no lane runs it, as it is not in the list of --linked: {reason}"
    except Failure as reason:
        result, note = "FAILED", str(reason)
    text = "" if result == "ok" else f": {note}"
    print(f"{result:8}{test.label} ({time.monotonic() - start:.1f}s){text}", flush=True)
    return test, result, note


def summary(outcomes):
    """The whole run in Markdown, for the summary of a job."""
    said = []
    for kind in CHECKS:
        own = [(result, note) for test, result, note in outcomes if test.kind == kind]
        ran = sum(note for result, note in own if result == "ok")
        said.append(f"{kind}: {sum(it == 'ok' for it, _ in own)} of {len(own)} passed ({ran} tests in them)")
    lines = ["## " + ", ".join(said), "", "````text"]
    lines += [f"{result} {test.label}: {note}" for test, result, note in outcomes if result != "ok"]
    return "\n".join([*lines, "````", ""])


def main(words, rattle=RATTLE):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--jobs", type=int, default=3)
    parser.add_argument("--summary", type=Path, help="add the result to this file, in Markdown")
    parser.add_argument("--linked", type=Path, help="the tests that another job runs through Bazel, one in a line")
    parser.add_argument("compiler", type=Path)
    parser.add_argument("cache", type=Path)
    parser.add_argument("patterns", nargs="*", default=PATTERNS)
    args = parser.parse_args(words)

    builder = Builder(rattle, args.compiler.resolve(), args.cache.resolve())
    graph = builder.graph
    tests = []
    for package in dict.fromkeys(it for pattern in args.patterns for it in graph.packages_of(pattern)):
        graph.read(package)
        tests += [graph.tests[it] for it in graph.packages[package] if graph.tests[it].kind in CHECKS]
    linked = None if args.linked is None else args.linked.read_text().split()
    with ThreadPoolExecutor(args.jobs) as pool:
        outcomes = list(pool.map(lambda it: outcome(builder, it, linked), tests))
    text = summary(outcomes)
    print(text)
    if args.summary:
        with args.summary.open("a") as file:
            file.write(text)
    return 0 if any(it == "ok" for _, it, _ in outcomes) and all(it != "FAILED" for _, it, _ in outcomes) else 1


if __name__ == "__main__":
    end_scripts_too()
    sys.exit(main(sys.argv[1:]))
