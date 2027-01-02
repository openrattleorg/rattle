#!/usr/bin/env python3
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Run here what CI will run on your pull request, before you open it.

    python3 tools/check.py            # everything your change needs
    python3 tools/check.py --quick    # only the repo checks, a few minutes
    python3 tools/check.py --shell-syntax   # only parse tracked shell scripts, offline
    python3 tools/check.py --before-ci   # only the quick checks, and what CI does not run for your pull request
    python3 tools/check.py --list     # name the steps, run nothing
    python3 tools/check.py --merge-of COMMIT   # HEAD is COMMIT merged with main: name COMMIT in the result

It compares your last commit with main, picks the checks that a required CI
job would run for those files, and stops at nothing: every failure is shown in
one go. Commit first: CI sees commits, not your working tree.

When everything passed it prints one ticked line. Put it in the pull request's
description: without it CI starts no long job and nothing merges (pr_box.py).

--before-ci leaves out each step that a job behind `ci-ok` runs on the pull
request (test_check.py compares the two), and its line says so. The quick checks
of the whole tree stay in, though CI has them too: they take seconds. A failure in
one of those then shows on the pull request and not here.

A step that cannot run on this machine (no Chrome, no bash on Windows) is
printed as NOT RUN. Copy those lines into "What I could not check" in the pull
request; CI runs them. Exit status: 0 passed, 1 failed, 2 could not start.

Standard library only; Python 3.9 or newer on Linux, macOS or Windows.
"""
import argparse
import os
import platform
import re
import shutil
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SCRIPTS = ".github/scripts"
OURS = "https://github.com/openrattleorg/rattle.git"
UPSTREAM = "https://github.com/anthropics/rattle.git"
PY = [sys.executable, "-B"]
sys.path.insert(0, str(ROOT / SCRIPTS))
import pr_box  # noqa: E402  (the lines for the description)
import repo_tests  # noqa: E402  (which unit tests of the repo checks a change runs, and whose planted bugs)
import rattle_compiler  # noqa: E402  (which systems have a Rattle compiler)
from stack_scope import EXTERNAL_INPUTS  # noqa: E402  (inputs outside stack/)
import tree_checks  # noqa: E402  (the list of the quick checks)
# Their tests need more memory or time than a check before each push should
# take, and no required job runs them.
LONG_TESTS = {"antt", "antt-elab"}
# How much of a failed step's output is shown: its end, and before that the lines that name what failed.
END, NAMED = 40, 30
# (stack/controls.py says on the lines after its FAIL what went wrong, and what the tests that failed said)
NAMES_A_FAILURE = re.compile(r"(FAIL|ERROR|FAILED|MISSED)\b|error(\[\w+\])?:|test .* \.\.\. FAILED$"
                             r"|\s+(errored|undetected): |\S+ said:$|thread '.*' .*panicked at ")
SHELL_SHEBANG = re.compile(rb"^#![ \t]*(?:(?:/usr|/usr/local)?/bin/|/usr/bin/env[ \t]+(?:-S[ \t]*)?)(bash|sh)(?=[ \t\r]|$)")


class Step:
    """`job` is the job of antt.yml that runs the same command on every pull request that needs it.

    `missing` says why the step can't run here. `left_out` says that we chose not to run it, on any machine.
    """
    def __init__(self, name, cmd, cwd=".", missing=None, job=None, left_out=False):
        self.name, self.cmd, self.cwd, self.missing, self.job, self.left_out = name, cmd, cwd, missing, job, left_out


def script(name, *args):
    return PY + [f"{SCRIPTS}/{name}", *args]


def check_shell_syntax(root):
    """Parse each tracked regular shell file using the shell named by its first line."""
    listing = subprocess.run(["git", "ls-files", "--stage", "-z"], cwd=root, stdout=subprocess.PIPE)
    if listing.returncode:
        return 1

    checked = 0
    failed = False
    for entry in listing.stdout.split(b"\0"):
        # Only regular files. Git links and symbolic links have no script body in the index.
        if not entry.startswith((b"100644 ", b"100755 ")):
            continue
        path = os.fsdecode(entry.split(b"\t", 1)[1])
        try:
            with (root / path).open("rb", buffering=0) as source:
                first_line = source.read(256).partition(b"\n")[0]
        except FileNotFoundError:
            print(f"ERROR {path}: tracked file is missing, shell syntax needs a full checkout", file=sys.stderr)
            return 1
        except OSError as error:
            print(f"ERROR {path}: {error.strerror}", file=sys.stderr)
            return 1

        shebang = SHELL_SHEBANG.match(first_line)
        if not shebang and not path.endswith(".sh"):
            continue
        shell = shebang[1].decode("ascii") if shebang else "bash"
        try:
            parsed = subprocess.run([shell, "-n", "--", path], cwd=root, stdin=subprocess.DEVNULL,
                                    capture_output=True, text=True, errors="replace")
        except OSError as error:
            print(f"ERROR {path}: could not start {shell}: {error.strerror}", file=sys.stderr)
            return 1
        checked += 1
        if parsed.returncode:
            detail = parsed.stderr.strip() or f"{path}: {shell} exited with {parsed.returncode}"
            print(f"ERROR {detail}", file=sys.stderr)
            failed = True

    if not checked:
        print("ERROR no tracked shell scripts found", file=sys.stderr)
        return 1
    return int(failed)


def repo_scope(files):
    """Which unit tests of the repo checks the change runs, and whose planted bugs, as antt.yml's `changes` job asks it."""
    return dict(line.split("=", 1) for line in repo_tests.scope(files))


def repo_steps(base, upstream, files):
    """The `repo` job of antt.yml for a change of `files`; test_check.py fails when the two differ."""
    scope = repo_scope(files)
    # A stale generated file only warns there, and says nothing about a change.
    tree = [Step(c.name, tree_checks.command(c, base, upstream), missing=tree_checks.missing(c, upstream))
            for c in tree_checks.CHECKS if not c.warns]
    steps = tree + [
        Step("unit tests of the repo checks", script("repo_tests.py", "run", *scope["repo_tests"].split()), job="repo"),
        Step("no key or token in a commit", script("no_secrets.py", base, "HEAD")),
    ]
    if scope["repo_controls"] != repo_tests.NONE:
        steps.append(Step("planted CI bugs are caught", script("ci_controls.py", *scope["repo_controls"].split()), job="repo"))
    return steps


def antt_crates(files):
    """The changed members of AnTT's workspace, as (package name)."""
    out = set()
    for f in files:
        m = re.match(r"antt/((?:crates|kernels)/[^/]+|tools/agda2antt)/", f)
        toml = ROOT / "antt" / m[1] / "Cargo.toml" if m else None
        if toml and toml.is_file():
            name = re.search(r'^name\s*=\s*"([^"]+)"', toml.read_text(encoding="utf-8"), re.M)
            if name:
                out.add(name[1])
    return sorted(out)


def antt_steps(files):
    cargo = None if shutil.which("cargo") else "cargo is not installed (rustup.rs)"
    exe = "target/release/antt" + (".exe" if os.name == "nt" else "")
    steps = [
        Step("format of antt", ["cargo", "fmt", "--all", "--check"], "antt", cargo),
        Step("release build", ["cargo", "build", "--release", "-p", "antt", "-p", "antt-core"], "antt", cargo, job="antt"),
        Step("antt check lib", PY + [f"../{SCRIPTS}/antt_std_check.py", exe], "antt", cargo, job="antt"),
        Step("first-proof tutorial", PY + [f"../{SCRIPTS}/first_proof.py", exe], "antt", cargo, job="antt"),
    ]
    for crate in antt_crates(files):
        # antt-export and the like build in seconds; the two long ones are named, never run unasked.
        long = f"long; run (cd antt && ./devloop.sh {crate}) if you changed how it behaves" if crate in LONG_TESTS else None
        steps.append(Step(f"cargo test -p {crate}", ["cargo", "test", "-p", crate], "antt", long or cargo, left_out=bool(long)))
    return steps


def has_compiler():
    """Whether stack/test.sh gets a Rattle compiler here (stack/compiler.sh)."""
    try:
        return bool(os.environ.get("STACK_RATTLE") or rattle_compiler.compiler_for(
            rattle_compiler.load(), platform.system(), platform.machine()))
    except rattle_compiler.Refused:
        return False


def has_chrome():
    return bool(os.environ.get("CHROME")) or any(shutil.which(n) for n in (
        "google-chrome", "chromium", "chromium-browser", "chrome",
        "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"))


def stack_scope(files, base):
    """What the change can break in stack/, as antt.yml's `changes` job asks it."""
    said = subprocess.run(script("stack_scope.py", "--base", base), cwd=ROOT, input="\n".join(files) + "\n",
                          capture_output=True, text=True, check=True).stdout
    return dict(line.split("=", 1) for line in said.splitlines() if "=" in line)


def stack_steps(files, base):
    scope = stack_scope(files, base)
    crates = scope["stack_crates"].split()
    rattle = None if has_compiler() else "there is no Rattle compiler for this system yet; --before-ci leaves it to the pull request's CI"
    bash = None if shutil.which("bash") else "test.sh needs bash (Git for Windows has one)"
    web = None if has_chrome() else "no Chrome or Chromium found; set CHROME to one"
    steps = [Step("stack crate tests", ["bash", "stack/test.sh", *crates], missing=rattle or bash, job="stack-rattle")]
    if scope["stack_controls"] == "true":
        steps.append(Step("planted stack bugs are caught", PY + ["stack/controls.py", *crates], missing=rattle or bash,
                          job="stack"))
    steps.append(Step("cargo rattle", PY + ["-m", "unittest", "discover", "-s", "stack/cargo-rattle/tests"], job="stack"))
    steps.append(Step("Node.js tests", ["node", "--test", "stack/*/test_*.mjs"],
                      missing=None if shutil.which("node") else "the JavaScript tests need Node.js", job="stack"))
    if browser := scope["stack_browser"].split():
        steps.append(Step("browser tests", script("stack_browser.py", *browser), missing=rattle or web, job="stack"))
    return steps


def steps_for(files, base, upstream, quick=False):
    """What a pull request changing `files` must pass."""
    steps = repo_steps(base, upstream, files)
    if quick:
        return steps
    ci = ".github/workflows/antt.yml" in files
    if ci or any(f.startswith("antt/") for f in files):
        steps += antt_steps(files)
    if (ci or any(f"{SCRIPTS}/{own}" in files for own in ("stack_scope.py", "stack_browser.py", "subjects.py"))
            or any(f.startswith("stack/") or f in EXTERNAL_INPUTS for f in files)):
        steps += stack_steps(files, base)
    return steps


def before_ci(steps):
    """(the steps to run here, those that the pull request's CI runs by itself)."""
    return [s for s in steps if not s.job], [s for s in steps if s.job]


def git(*args, check=True):
    return subprocess.run(["git", *args], cwd=ROOT, check=check, capture_output=True, text=True)


def fetch(url, ref):
    """Fetch main of url as ref, and return ref; None when there is no network."""
    done = git("fetch", "--quiet", "--no-tags", url, f"+refs/heads/main:{ref}", check=False)
    return ref if done.returncode == 0 else None


def merge_of(commit, main_ref):
    """main's commit in HEAD, when HEAD is exactly the clean merge of that and commit; else None.

    The result names commit, so nothing may be in HEAD that is not in commit or in main.
    """
    parents = git("rev-parse", "HEAD^@").stdout.split()
    others = [parent for parent in parents if parent != commit]
    if len(parents) != 2 or len(others) != 1:
        return None
    if others[0] not in git("rev-list", "--first-parent", main_ref).stdout.split():
        return None
    clean = git("merge-tree", "--write-tree", "--no-messages", *parents, check=False)
    same = clean.returncode == 0 and clean.stdout.split()[:1] == git("rev-parse", "HEAD^{tree}").stdout.split()
    return others[0] if same else None


def run(step):
    start = time.time()
    try:
        done = subprocess.run(step.cmd, cwd=ROOT / step.cwd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        code, out = done.returncode, done.stdout.decode("utf-8", "replace")
    except OSError as e:
        code, out = 1, str(e)
    return code, out, time.time() - start


def shown(out):
    """The lines of a failed step to show. Many tests can run after the one that failed, so its end may not name it."""
    lines = out.rstrip().splitlines()
    cut = lines[:-END]
    named = [line for line in cut if NAMES_A_FAILURE.match(line)]
    if len(named) > NAMED:
        named[NAMED:] = [f"({len(named) - NAMED} more lines like these)"]
    if cut:
        named.append(f"(the last {END} of {len(lines)} lines)")
    return named + lines[-END:]


def has_every_tool():
    """Whether who started this says so. check-branch.yml does, since the same file installs the tools; a workflow
    that is older than a step here doesn't, and then the step is not run, as on any machine that lacks its tool."""
    return os.environ.get("CHECK_HAS_EVERY_TOOL") == "true"


def report(steps, runner=None, say=None, equipped=None):
    """Run each step; returns (names that failed, names not run).

    Where every tool is said to be installed, a step that can't start has failed: a green run would say that it
    passed. Only a step that is left out by choice is not run there.
    """
    runner, say = runner or run, say or print
    equipped = has_every_tool() if equipped is None else equipped
    failed, skipped = [], []
    for step in steps:
        if step.missing:
            lacks = equipped and not step.left_out
            say(f"{'FAILED ' if lacks else 'NOT RUN'}  {step.name}: {step.missing}")
            (failed if lacks else skipped).append(step.name)
            continue
        code, out, took = runner(step)
        say(f"{'ok     ' if code == 0 else 'FAILED '}  {step.name} ({took:.0f} s)")
        if code:
            failed.append(step.name)
            say("    " + "\n    ".join(shown(out)))
            say(f"    to run it alone: (cd {step.cwd} && {' '.join(step.cmd)})")
    return failed, skipped


def main(argv):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    how_much = ap.add_mutually_exclusive_group()
    how_much.add_argument("--quick", action="store_true", help="only the repo checks")
    how_much.add_argument("--before-ci", action="store_true", help="leave out what CI runs on the pull request")
    how_much.add_argument("--shell-syntax", action="store_true", help="only parse tracked shell scripts")
    ap.add_argument("--list", action="store_true", help="name the steps, run nothing")
    ap.add_argument("--merge-of", metavar="COMMIT", help="HEAD is this commit (its full id) merged with main; name it in the result")
    args = ap.parse_args(argv)
    if args.shell_syntax:
        if args.list:
            print("shell syntax")
            return 0
        return check_shell_syntax(ROOT)
    if git("status", "--porcelain", "--untracked-files=no").stdout.strip():
        print("check: commit your changes first; CI sees commits, not your working tree", file=sys.stderr)
        return 2
    # The steps can run for hours. The receipt names a commit, and pr_box.py
    # accepts any commit of the pull request, so a commit made meanwhile would
    # get a green line for code the steps never tested: remember what they test.
    started = git("rev-parse", "HEAD").stdout.strip()
    main_ref = fetch(OURS, "refs/check/main")
    if main_ref is None:
        print("check: could not fetch main from GitHub, so what your change is compared with is unknown", file=sys.stderr)
        return 2
    merged = merge_of(args.merge_of, main_ref) if args.merge_of is not None else None
    if args.merge_of is not None and not merged:
        print(f"check: HEAD is not the clean merge of {args.merge_of} with a commit of main", file=sys.stderr)
        return 2
    base = git("merge-base", main_ref, "HEAD", check=False).stdout.strip()
    # CI tests your commit merged into today's main, so judge that merge's files.
    tree = git("merge-tree", "--write-tree", "--no-messages", main_ref, "HEAD", check=False)
    if tree.returncode not in (0, 1):  # 1 is a conflict; anything else and git could not say
        print("check: `git merge-tree --write-tree` failed (it needs Git 2.38 or newer); git says:\n"
              f"{tree.stderr.strip()}", file=sys.stderr)
        return 2
    if not base or tree.returncode:
        print("check: your branch does not merge cleanly into main; merge main into it first", file=sys.stderr)
        return 1
    files = [f for f in git("diff", "--name-only", "--no-renames", main_ref, tree.stdout.split()[0]).stdout.splitlines() if f]
    steps = steps_for(files, base, fetch(UPSTREAM, "refs/check/upstream"), args.quick)
    left = []
    if args.before_ci:
        steps, left = before_ci(steps)
    if args.list:
        for step in steps:
            print(f"{step.name}: {step.missing or ' '.join(step.cmd)}")
        return 0
    print(f"check: {len(files)} file(s) differ from main, {len(steps)} step(s)")
    if left:
        print(f"check: left to the pull request's CI: {', '.join(step.name for step in left)}")
    behind = git("rev-list", "--count", f"HEAD..{main_ref}").stdout.strip()
    failed, skipped = report(steps)
    current = git("rev-parse", "HEAD").stdout.strip()
    changed = git("status", "--porcelain", "--untracked-files=no").stdout.strip()
    head = (args.merge_of or current)[:12]
    merged = merged and merged[:12]
    where = f"{head}, merged with main at {merged}" if merged else head
    if behind != "0":
        print(f"note: main has {behind} commit(s) your branch lacks; CI tests the two merged")
    if current != started or changed:
        what = ([f"HEAD moved from {started[:12]} to {current[:12]}"] if current != started else []) + \
               (["the working tree changed"] if changed else [])
        print(f"check: {' and '.join(what)} while check.py ran, so {head} is not what the steps tested and "
              "there is no receipt for it. Commit nothing while it runs, then run it again", file=sys.stderr)
        return 1
    if failed:
        print(f"check: FAILED at {where}: {', '.join(failed)}\n\n{pr_box.HELP}")
        return 1
    if args.quick:
        print(f"check: the quick checks passed at {where}; run it without --quick before you tick the box")
        return 0
    print(f"check: passed at {where}\n\nPut this line under Checklist in the pull request's description:\n")
    print(pr_box.receipt(head, args.before_ci, merged))
    print(f"\nAn agent that writes or sends the pull request also ticks this one under LLM use, with its own name:\n\n{pr_box.agent_line()}")
    if skipped:
        print(f"\nand this under What I could not check:\n\nNot run here: {', '.join(skipped)}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
