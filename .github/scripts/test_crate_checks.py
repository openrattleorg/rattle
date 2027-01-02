"""rattle/tests/checks/run.py finds the tests that the BUILD.bazel files name, and none of their failures is lost."""
import contextlib
import io
import os
import signal
import subprocess
import sys
import tempfile
import threading
import time
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "rattle/tests/checks"))

import run as checks  # noqa: E402
from graph import Graph  # noqa: E402

# Stands in for the compiler. A crate's source is the list of its tests, and a file that is refused is its own message.
COMPILER = """#!/usr/bin/env python3
import sys
from pathlib import Path

words = sys.argv[1:]
at = words.index("--output")
output = Path(words[at + 1])
del words[at:at + 2]
source = Path(words[-1])
if words[0] == "object" and output != Path("/dev/null"):
    output.write_text("")
elif words[0] == "object":
    sys.stderr.write(source.read_text())
    sys.exit(1 if "error" in source.read_text() else 0)
elif words[0] == "build":
    # For x86-64 it links the code that lies beside each interface, and makes none.
    extension = ".rto" if "--baseline" in words else ".rts"
    given = [Path(it.partition("=")[2].partition(",")[0]) for it in words if ".rti" in it]
    missing = [it.stem for it in given if "--target" not in words and "-O3" not in words and not it.with_suffix(extension).exists()]
    if missing:
        sys.exit(f"no {extension} of {missing}")
    # The program says which source the compiler was given, as a panic does.
    output.write_text("".join(f"echo {it.partition('=')[2].partition(',')[0]}\\n" for it in words if ".rt," in it))
else:
    output.write_text(source.read_text())
    if "--codegen-output" in words:
        Path(words[words.index("--codegen-output") + 1]).write_text("")
"""
# Stands in for bazel/run_tests.sh, which needs GNU's tools: the list says how each test ends.
RUN_TESTS = """cat "$3"
! grep -q FAILED "$3"
"""
CRATES = {
    "bazel/run_tests.sh": RUN_TESTS,
    "bazel/harness/plain.rt": "", "bazel/harness/with_io.rt": "",
    "library/core/BUILD.bazel": 'rattle_library(name = "core", uses_core = False)', "library/core/src/lib.rt": "",
    "library/std/BUILD.bazel": 'rattle_library(name = "std")', "library/std/src/lib.rt": "",
}
UNIT = 'load("//bazel:rules.bzl", "rattle_library", "rattle_test")\nrattle_library(name = "one")\nrattle_test(name = "run", crate = ":one")\n'
# The stand-in's program is a file that bash runs. The script says what it was given.
SCRIPT = """rattle_binary(name = "tool")
sh_test(name = "said", srcs = ["recorded.sh"], args = ["$(rootpath :tool)", "$(rootpath words.txt)", "plain"], tags = ["runs_program"])
sh_test(name = "source", srcs = ["recorded.sh"])
"""
ERRORS = '[errors_test(name = name + "_test", src = name + ".rt", expected = name + ".stderr") for name in ["first", "second"]]\n'


def tree(folder, files):
    """Writes a tree with these files and its compiler."""
    rattle, compiler = Path(folder, "rattle"), Path(folder, "compiler")
    for name, text in (CRATES | files).items():
        path = rattle / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text)
    compiler.write_text(COMPILER)
    os.chmod(compiler, 0o755)
    return rattle, compiler


def hanging(started):
    """A script that waits for a program that it started, whose number it writes to this file."""
    return {"a/BUILD.bazel": SCRIPT, "a/src/main.rt": "", "a/words.txt": "words\n",
            "a/recorded.sh": f"sleep 60 &\necho $! > {started}.new\nmv {started}.new {started}\nwait\n"}


def wait_for(path):
    """Waits until this file is there, at most 30 seconds."""
    for _ in range(600):
        if path.exists():
            return
        time.sleep(0.05)


class Checks(unittest.TestCase):
    def run_checks(self, files, *patterns, options=()):
        with tempfile.TemporaryDirectory() as folder:
            rattle, compiler = tree(folder, files)
            said, summary = io.StringIO(), Path(folder, "summary")
            with contextlib.redirect_stdout(said):
                status = checks.main(["--summary", str(summary), *options, str(compiler), str(Path(folder, "cache")), *(patterns or ["..."])], rattle)
            return status, said.getvalue(), summary.read_text()

    def test_what_passes_is_counted(self):
        status, _, summary = self.run_checks({
            "a/BUILD.bazel": UNIT, "a/src/lib.rt": "ok      adds\nok      subtracts\n",
            "b/BUILD.bazel": ERRORS, "b/first.rt": "error 1", "b/first.stderr": "error 1", "b/second.rt": "error 2", "b/second.stderr": "error 2"})
        self.assertEqual(status, 0, summary)
        self.assertIn("errors_test: 2 of 2 passed (2 tests in them), rattle_test: 1 of 1 passed (2 tests in them), sh_test: 0 of 0 passed (0 tests in them)", summary)

    def test_each_crate_has_the_code_that_a_build_links(self):
        for level in ("", ", baseline = True", ", o3 = True"):
            for target in ([], ["--target", "arm64-macos"]):
                with self.subTest(level=level, target=target), mock.patch("builder.TARGET", target):
                    status, _, summary = self.run_checks({
                        "a/BUILD.bazel": UNIT.replace('":one"', '":one"' + level), "a/src/lib.rt": "ok      adds\n"})
                    self.assertEqual(status, 0, summary)

    def test_a_failed_function_is_named_and_fails_the_run(self):
        status, said, summary = self.run_checks({"a/BUILD.bazel": UNIT, "a/src/lib.rt": "ok      adds\nFAILED  subtracts: panicked\n"})
        self.assertEqual(status, 1)
        for text in (said, summary):
            self.assertRegex(text, r"(?m)^FAILED +//a:run.*: FAILED  subtracts: panicked$")

    def test_a_script_gets_its_programs_and_files_and_a_folder_of_its_own(self):
        said = '[ "$(bash "$1")" = a/src/main.rt ] && [ -d "$TEST_TMPDIR" ] && [ "$(cat "$2") $3" = "words plain" ] && [ -d library/core ]\n'
        status, _, summary = self.run_checks({
            "a/BUILD.bazel": SCRIPT, "a/src/main.rt": "", "a/recorded.sh": said, "a/words.txt": "words\n"})
        self.assertEqual(status, 0, summary)
        self.assertIn("sh_test: 1 of 2 passed (1 tests in them)", summary)
        self.assertIn("skipped //a:source: it runs no program that a build made", summary)

    def test_a_script_that_fails_fails_the_run(self):
        status, _, summary = self.run_checks({
            "a/BUILD.bazel": SCRIPT, "a/src/main.rt": "", "a/recorded.sh": "echo two; exit 3\n", "a/words.txt": "words\n"})
        self.assertEqual(status, 1)
        self.assertIn("FAILED //a:said: the script ended with 3: two", summary)

    def test_a_script_that_names_what_no_rule_makes_fails_the_run(self):
        """It is a typing error, and as a test that is skipped it would go unseen."""
        files = {"a/src/main.rt": "", "a/recorded.sh": "true\n", "a/words.txt": "words\n"}
        status, _, summary = self.run_checks(files | {"a/BUILD.bazel": SCRIPT.replace("rootpath words", "rootpath wrods")})
        self.assertEqual(status, 1)
        self.assertIn("FAILED //a:said: //a:wrods.txt is no file, and no rule makes it", summary)
        made = 'genrule(name = "wrods.txt")\n'
        status, _, summary = self.run_checks(files | {
            "a/BUILD.bazel": made + SCRIPT.replace("rootpath words", "rootpath wrods"), "b/BUILD.bazel": UNIT, "b/src/lib.rt": "ok      adds\n"})
        self.assertEqual(status, 0, summary)
        self.assertIn("skipped //a:said: ", summary)

    def assert_ends(self, started):
        # Whoever adopts it may take a moment to collect it.
        for _ in range(100):
            if subprocess.run(["ps", "-o", "stat=", "-p", str(started)], capture_output=True, text=True).stdout.strip()[:1] in ("", "Z"):
                return
            time.sleep(0.05)
        self.fail("what the script started still runs")

    def test_a_script_that_hangs_ends_with_all_that_it_started(self):
        with tempfile.TemporaryDirectory() as folder:
            started = Path(folder, "started")

            class Hangs(subprocess.Popen):
                """Its time begins when the script has started its program, however slow the machine is."""
                def communicate(self, *given, **named):
                    if "recorded.sh" in str(self.args) and named.get("timeout"):
                        wait_for(started)
                    return super().communicate(*given, **named)

            began = time.monotonic()
            with mock.patch("run.SCRIPT_SECONDS", 1), mock.patch("run.subprocess.Popen", Hangs):
                status, _, summary = self.run_checks(hanging(started))
            self.assertLess(time.monotonic() - began, 50)
            program = int(started.read_text())
        self.assertEqual(status, 1)
        self.assertIn("FAILED //a:said: the script ran for 1 seconds", summary)
        self.assert_ends(program)

    def test_what_a_script_leaves_running_ends_with_it(self):
        """It has an output of its own, so nothing waits for it."""
        with tempfile.TemporaryDirectory() as folder:
            started = Path(folder, "started")
            left = hanging(started)
            left["a/recorded.sh"] = f"sleep 60 > /dev/null 2>&1 &\necho $! > {started}\n"
            status, _, summary = self.run_checks(left)
            program = int(started.read_text())
        self.assertEqual(status, 0, summary)
        self.assert_ends(program)

    def test_a_package_that_another_thread_reads_is_waited_for(self):
        with tempfile.TemporaryDirectory() as folder:
            rattle, _ = tree(folder, {"a/BUILD.bazel": SCRIPT})
            graph, begun, came, answers, free = Graph(rattle), threading.Event(), threading.Event(), [], []

            class Slow(type(rattle)):
                """The file of the package, which is read only when the other thread has come for it."""
                def read_text(self, *given, **named):
                    begun.set()
                    came.wait(30)
                    return super().read_text(*given, **named)

            class Watched:
                """The lock of the graph, which tells when the other thread wants it."""
                def __enter__(self, lock=graph.reads):
                    if begun.is_set():
                        if threading.current_thread() is not first and not free:
                            free.append(lock.acquire(blocking=False))
                            if free[0]:
                                lock.release()
                        came.set()
                    return lock.__enter__()

                def __exit__(self, *raised, lock=graph.reads):
                    return lock.__exit__(*raised)

            graph.rattle, graph.reads = Slow(rattle), Watched()
            first = threading.Thread(target=graph.read, args=["a"])
            first.start()
            begun.wait(30)
            answers.append(graph.is_named("//a:tool"))
            came.set()
            first.join()
        self.assertEqual(free, [False], "the package was read without the lock")
        self.assertEqual(answers, [True])

    def test_a_run_that_is_stopped_ends_its_scripts_too(self):
        with tempfile.TemporaryDirectory() as folder:
            started = Path(folder, "started")
            rattle, compiler = tree(folder, hanging(started))
            code = "import sys, pathlib, run; run.end_scripts_too(); run.main(sys.argv[2:], pathlib.Path(sys.argv[1]))"
            with subprocess.Popen([sys.executable, "-B", "-c", code, rattle, compiler, Path(folder, "cache"), "..."],
                                  env=os.environ | {"PYTHONPATH": str(ROOT / "rattle/tests/checks")}) as run:
                wait_for(started)
                program = int(started.read_text())
                run.terminate()
                self.assertEqual(run.wait(30), -signal.SIGTERM)
        self.assert_ends(program)

    def test_a_message_with_a_line_too_many_fails_the_run(self):
        status, _, summary = self.run_checks({
            "b/BUILD.bazel": ERRORS, "b/first.rt": "error 1\nerror 3\n", "b/first.stderr": "error 1\n",
            "b/second.rt": "error 2", "b/second.stderr": "error 2"})
        self.assertEqual(status, 1)
        self.assertRegex(summary, r"(?m)^FAILED //b:first_test: ")
        self.assertIn("\n+error 3\n", summary)
        self.assertNotIn("second_test", summary)

    def test_a_file_that_compiles_fails_its_errors_test(self):
        status, _, summary = self.run_checks({
            "b/BUILD.bazel": ERRORS, "b/first.rt": "fine", "b/first.stderr": "fine", "b/second.rt": "error 2", "b/second.stderr": "error 2"})
        self.assertEqual(status, 1)
        self.assertIn("FAILED //b:first_test: the compiler ended with 0, not 1", summary)

    def test_what_can_not_run_is_named_with_the_reason(self):
        foreign = UNIT.replace('name = "one"', 'name = "one", cc_deps = []')
        status, _, summary = self.run_checks({
            "a/BUILD.bazel": UNIT, "a/src/lib.rt": "ok      adds\n", "c/BUILD.bazel": foreign, "c/src/lib.rt": "ok      adds\n"})
        self.assertEqual(status, 0, summary)
        self.assertIn("skipped //c:run: one calls foreign code, which Bazel links", summary)

    def test_what_no_lane_runs_fails_the_run(self):
        foreign = UNIT.replace('name = "one"', 'name = "one", cc_deps = []')
        files = {"a/BUILD.bazel": UNIT, "a/src/lib.rt": "ok      adds\n", "c/BUILD.bazel": foreign, "c/src/lib.rt": "ok      adds\n"}
        with tempfile.TemporaryDirectory() as folder:
            linked = Path(folder, "linked.txt")
            for label, wanted in (("//c:run", 0), ("//c:other", 1)):
                linked.write_text(label + "\n")
                status, _, summary = self.run_checks(files, options=["--linked", str(linked)])
                self.assertEqual(status, wanted, summary)
        self.assertIn("FAILED //c:run: no lane runs it, as it is not in the list of --linked: one calls foreign code", summary)

    def test_a_computed_source_that_is_not_there_fails_the_run(self):
        """As a test that is skipped, it would go unseen when the step that computes the source stops working."""
        status, _, summary = self.run_checks({"a/BUILD.bazel": UNIT, "c/BUILD.bazel": UNIT, "c/src/lib.rt": "ok      adds\n"})
        self.assertEqual(status, 1)
        self.assertRegex(summary, r"(?m)^FAILED //a:run: its source //a:src/lib.rt is not there")

    def test_no_test_at_all_is_a_failure(self):
        self.assertEqual(self.run_checks({}, "library/...")[0], 1)


if __name__ == "__main__":
    unittest.main()
