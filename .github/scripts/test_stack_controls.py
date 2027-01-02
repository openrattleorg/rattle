"""The shortcuts of stack/controls.py: what stack/rattle.sh rebuilds for one control.

A control plants one bug, and the test run that must catch it rebuilds only the
crates the bug can reach. These tests pin that choice down with a stand-in for
the compiler that only writes down what it was asked to build.
"""
import contextlib
import importlib.util
import os
import re
import shlex
import shutil
import signal
import stat
import subprocess
import sys
import tempfile
import time
import unittest
from pathlib import Path

STACK = Path(__file__).resolve().parents[2] / "stack"
CRATE_ROW = re.compile(r'  "([^:"]+):[^:"]+:[^"]*"$')
FAKE_RATTLE = """#!/bin/sh
# Writes down "STEP crate_name" (with " tests" for a build of the tests), and each output file, empty.
step=$1; shift; name=; tests=; program=; panic=abort
while [ $# -gt 0 ]; do
  case $1 in
    --tests) tests=" tests" ;;
    */early.rt) if [ -n "$BORROW_ERROR" ]; then echo "$BORROW_ERROR" >&2; exit 1; fi ;;
    --crate-name) shift; name=$1 ;;
    --panic) shift; panic=$1 ;;
    --output) shift; : > "$1"; program=$1 ;;
    --codegen-output|--export-output) shift; : > "$1" ;;
  esac
  shift
done
[ "$panic" = unwind ] || { echo "error: $step of $name: a panic aborts, and unwinds in the other crates" >&2; exit 1; }
echo "$step $name$tests" >> "$BUILT"
# (a program of tests that is never started, unless LIST names tests)
[ "$step" != link ] || chmod +x "$program"
# With tests to run: their list, and the program that is asked for one of them by its number.
[ "$step" != test-list ] || printf "%s" "$LIST" > "$program"
[ "$step" != link ] || printf "%s" "$PROGRAM" > "$program"
"""


def rattle_sh_runs_here():
    """rattle.sh needs bash 4 and the realpath of GNU."""
    bash = shutil.which("bash")
    said = subprocess.run([bash, "--version"], capture_output=True, text=True).stdout if bash else ""
    version = re.search(r"version (\d+)\.", said)
    return (bool(version) and int(version[1]) >= 4
            and subprocess.run(["realpath", "-m", "/x/y"], capture_output=True).returncode == 0)


def load_controls():
    spec = importlib.util.spec_from_file_location("stack_controls", STACK / "controls.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def crate_graph(text=None):
    """{folder: (crate name, [dependency crate names])}, as test.sh lists them."""
    text = text or (STACK / "test.sh").read_text()
    return {folder: (name, [d for d in deps.split(",") if d])
            for folder, name, deps in re.findall(r'^  "([^:"]+):([^:"]+):([^"]*)"$', text, re.M)}


def reach(graph, folder):
    """The folders whose code a crate is built from: itself and its dependencies."""
    by_name = {name: f for f, (name, _) in graph.items()}
    seen, todo = set(), [folder]
    while todo:
        f = todo.pop()
        if f not in seen:
            seen.add(f)
            todo += [by_name[d] for d in graph[f][1]]
    return seen


CONTROLS_PER_PART = 300


class BesideTheCrates(unittest.TestCase):
    ROW = '("sum", "sum/src/lib.rt", "one", "two", ("adds", "?adds_twice")),\n'

    def with_list(self, text):
        """A copy of controls.py beside one crate that has this list, and that folder."""
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        stack = Path(folder.name)
        shutil.copy2(STACK / "controls.py", stack)
        (stack / "sum").mkdir()
        (stack / "sum" / "controls.txt").write_text(text, encoding="utf-8")
        return stack

    def test_a_crate_may_keep_its_planted_bugs_beside_its_code(self):
        def controls(text):
            spec = importlib.util.spec_from_file_location("stack_controls", self.with_list(text) / "controls.py")
            module = importlib.util.module_from_spec(spec)
            spec.loader.exec_module(module)
            return module.CONTROLS

        # (not the checkout's own rows, which have those of its crates too)
        alone = controls("")
        self.assertEqual(controls("# A comment.\n" + self.ROW),
                         alone + [("sum", "sum/src/lib.rt", "one", "two", ("adds", "?adds_twice"))])

    def test_a_list_beside_a_crate_holds_rows_of_that_crate_as_plain_text(self):
        beside = load_controls().beside_the_crates
        self.assertEqual(len(beside(self.with_list(self.ROW))), 1)
        self.assertEqual(beside(self.with_list("")), [])
        for text in (self.ROW.replace('"sum"', '"tls"', 1), self.ROW.replace('"one", ', ""), self.ROW.replace('"two"', "2"),
                     self.ROW.replace('"adds"', "1"), self.ROW.replace('("adds", "?adds_twice")', "3"), '"sum",', '(print("sum"),),'):
            with self.assertRaises(ValueError, msg=text):
                beside(self.with_list(text))


class EveryControlIsReachable(unittest.TestCase):
    def test_each_control_changes_a_crate_that_its_test_is_built_from(self):
        graph = crate_graph()
        for crate, path, *_ in load_controls().CONTROLS:
            self.assertIn(crate, graph, f"{path}: {crate} is not a crate of test.sh")
            self.assertIn(path.split("/")[0], reach(graph, crate),
                          f"{path} changes code that the tests of {crate} are not built from")


@unittest.skipUnless(rattle_sh_runs_here(), "rattle.sh needs bash 4 and the realpath of GNU")
class WhatRattleShBuilds(unittest.TestCase):
    """What rattle.sh builds with a clean build to take from."""

    @classmethod
    def setUpClass(cls):
        tmp = tempfile.TemporaryDirectory()
        cls.addClassCleanup(tmp.cleanup)
        root = Path(tmp.name)
        (root / "package" / "std-unwind").mkdir(parents=True)
        (root / "package" / "std-unwind" / "std.rti").write_text("")
        rattle = root / "package" / "rattle"
        rattle.write_text(FAKE_RATTLE)
        rattle.chmod(rattle.stat().st_mode | stat.S_IEXEC)
        # Only the scripts and the harness: the stand-in does not look at the sources.
        (root / "stack").mkdir()
        for name in ("test.sh", "reach.sh", "rattle.sh"):
            (root / "stack" / name).write_bytes((STACK / name).read_bytes())
        # Only the crates that the tests below name, what these use, and one more that uses json. With all of them one
        # build takes 20 seconds.
        graph = crate_graph()
        kept = set().union(*(reach(graph, folder) for folder in ("http", "ws", "session", "ui-pwa", "docs", "gpu", "log")))
        table = "".join(line for line in (STACK / "test.sh").read_text().splitlines(True)
                        if not CRATE_ROW.match(line) or CRATE_ROW.match(line)[1] in kept)
        (root / "stack" / "test.sh").write_text(table)
        cls.graph = crate_graph(table)
        harness = root / "rattle" / "bazel" / "harness"
        harness.mkdir(parents=True)
        for name in ("plain.rt", "protocol.rt"):
            (harness / name).write_text("")
        cls.root = root
        # One clean build for every test: no test changes it.
        cls.clean = root / "clean"
        cls.clean_run = cls.run_rattle_sh(out=cls.clean, STACK_BUILD_ONLY="1")

    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.out = Path(tmp.name) / "out"

    @classmethod
    def run_rattle_sh(cls, *args, out, **env):
        """The run, what the stand-in was asked for as [(step, crate)], and the crates whose library it built."""
        log = cls.root / "built"
        log.write_text("")
        result = subprocess.run(
            ["bash", str(cls.root / "stack" / "rattle.sh"), str(cls.root / "package"), *args],
            capture_output=True, text=True, env=dict(os.environ, BUILT=str(log), STACK_OUT=str(out), **env))
        asked = [tuple(line.split(" ", 1)) for line in log.read_text().splitlines()]
        return result, asked, [name for step, name in asked if step == "object" and " " not in name
                               and not name.endswith(("_tests", "_main"))]

    def test_a_test_that_came_to_no_verdict_catches_no_bug(self):
        module = load_controls()
        program = "#!/bin/sh\ncase $1 in 1) exit 132 ;; 2) exec sleep 20 ;; 3) exit 133 ;; 4) exit 101 ;; esac\n"
        for ids, why, caught in (("1", "panicked", [("", "t1")]), ("4", "panicked", [("", "t4")]),
                                 ("12", "timed out", []), ("13", "ran out of room", [])):
            listed = "".join(f"{i} http::tests::t{i} passes\n" for i in ids)
            result, _, _ = self.run_rattle_sh("http", out=self.out, LIST=listed, PROGRAM=program, STACK_TEST_TIMEOUT="1")
            self.assertIn(f"ERROR: http::tests::t{ids[-1]} fails and is not listed: {why} (see ", result.stdout)
            self.assertEqual(module.failures(result.stdout), caught, ids)

    def test_a_test_that_should_panic_may_unwind_or_end_the_program(self):
        program = "#!/bin/sh\necho 'no such row'; case $1 in 1) exit 101 ;; 2) exit 132 ;; 3) exit 50 ;; 4) exit 101 ;; esac\n"
        texts = ["no such row"] * 3 + ["another text"]
        listed = "".join(f"{i} http::tests::t{i} panics {text.encode().hex()}\n" for i, text in enumerate(texts, 1))
        self.run_rattle_sh("http", out=self.out, LIST=listed, PROGRAM=program)
        self.assertEqual((self.out / "log" / "http.results").read_text(),
                         "ok http::tests::t1\nok http::tests::t2\n"
                         "FAILED http::tests::t3: did not panic\nFAILED http::tests::t4: panicked\n")

    def test_a_test_runs_in_the_process_group_of_its_run(self):
        # controls.py counts the memory of that group and stops it as one.
        program = '#!/bin/sh\nps -o pgid= -p $$ > "$BUILT.group"; exit 50\n'
        self.run_rattle_sh("http", out=self.out, LIST="1 http::tests::t1 passes\n", PROGRAM=program)
        self.assertEqual(int((self.root / "built.group").read_text()), os.getpgrp())

    def from_the_clean_build(self, *args, clean=None, **env):
        return self.run_rattle_sh(*args, out=self.out, STACK_REUSE=str(clean or self.clean), **env)

    def test_without_a_clean_build_every_library_is_built_and_the_named_crate_is_tested(self):
        result, asked, libraries = self.run_rattle_sh("http", out=self.out)
        self.assertEqual(set(libraries), {name for name, _ in self.graph.values()})
        self.assertIn(("object", "http tests"), asked)
        self.assertIn(("link", "http_tests"), asked)
        self.assertNotIn(("object", "server tests"), asked)

    def test_gpu_borrow_requires_the_expected_diagnostic_with_or_without_its_code(self):
        source = self.root / "stack" / "gpu" / "src"
        source.mkdir(parents=True)
        self.addCleanup(shutil.rmtree, source.parent)
        (source / "stream.rt").write_text("    /// ```compile_fail\n    /// out.read();\n    /// ```\n")
        message = "this is borrowed while it is mutably borrowed"
        for diagnostic, accepted in ((f"error: {message}", True),
                                     (f"error[borrow-conflict]: {message}", True),
                                     (f"error[other]: {message}", False),
                                     ("error[borrow-conflict]: another error", False),
                                     ("", False)):
            with self.subTest(diagnostic=diagnostic):
                self.from_the_clean_build("gpu", STACK_DIRTY="gpu", CC="true", BORROW_ERROR=diagnostic)
                verdict = "ok" if accepted else "FAILED"
                self.assertIn(f"{verdict} gpu::scope_borrow", (self.out / "log/gpu.results").read_text())

    def test_the_one_crate_that_changed_is_built_once_with_its_tests_and_without_its_program(self):
        source = self.root / "stack" / "docs" / "src"
        source.mkdir(parents=True)
        self.addCleanup(shutil.rmtree, source.parent)
        (source / "main.rs").write_text("")
        _, asked, libraries = self.from_the_clean_build("docs", STACK_DIRTY="docs")
        self.assertEqual(libraries, [])
        self.assertIn(("object", "docs tests"), asked)
        self.assertEqual([crate for step, crate in asked if step == "link"], ["docs_tests"])
        # The program is still built where it is not one planted change that is judged.
        _, asked, libraries = self.run_rattle_sh("docs", out=self.out)
        self.assertIn("docs", libraries)
        self.assertIn(("link", "docs_main"), asked)

    def test_the_tests_of_a_crate_run_side_by_side_and_are_told_in_order(self):
        # Each waits until the other has started: one after the other, neither would ever end well.
        program = ('#!/bin/sh\n: > "$BUILT.$1"; other=$((3 - $1)); n=0\n'
                   'while [ ! -e "$BUILT.$other" ]; do n=$((n + 1)); [ $n -lt 100 ] || exit 51; sleep 0.1; done\n'
                   '[ $1 = 2 ] || sleep 0.5\nexit 50\n')
        listed = "1 http::tests::t1 passes\n2 http::tests::t2 passes\n3 http::tests::t3 ignored\n"
        self.run_rattle_sh("http", out=self.out, LIST=listed, PROGRAM=program)
        self.assertEqual((self.out / "log" / "http.results").read_text(),
                         "ignored http::tests::t3\nok http::tests::t1\nok http::tests::t2\n")

    def test_a_clean_build_is_what_the_stand_in_compiler_lets_it_be(self):
        # The stand-in builds everything, also what rattle.sh lists as not building: the verdict names each
        # such line, and that is all it has to say against this clean build.
        result, asked, libraries = self.clean_run
        self.assertEqual(set(libraries), {name for name, _ in self.graph.values()})
        self.assertEqual({step for step, _ in asked}, {"interface", "bodies", "object"},
                         "a clean build builds no tests and links no program")
        said = result.stdout
        self.assertIn("== results", said)
        self.assertNotIn("== tests\n== programs\n  ", said)
        for line in re.findall(r"^ERROR: .*$", said, re.M):
            self.assertIn("listed in KNOWN_LIBRARY", line)

    def test_only_the_changed_crate_and_what_the_named_crate_uses_of_it_are_rebuilt(self):
        # session uses crypto and server, and server uses http: a change in http reaches session through
        # server, crypto is taken from the clean build, and what else uses http is not built at all.
        result, asked, libraries = self.from_the_clean_build("session", STACK_DIRTY="http")
        self.assertNotEqual(result.returncode, 2, result.stderr)
        self.assertEqual(libraries, ["http", "server", "session"])
        self.assertIn(("link", "session_tests"), asked)
        lib = self.out / "lib"
        self.assertTrue((lib / "crypto.rti").is_symlink())
        self.assertEqual((lib / "crypto.rts").resolve(), (self.clean / "lib" / "crypto.rto").resolve())
        self.assertFalse((lib / "http.rti").is_symlink())
        self.assertEqual((self.out / "log" / "crypto.lib").read_text(), "ok\n")

    def test_a_second_change_in_the_same_folder_leaves_the_clean_build_as_it_was(self):
        # The first run links json to the clean build, and the second rebuilds it: not through that link.
        clean = self.out.parent / "clean"
        shutil.copytree(self.clean, clean, symlinks=True)
        built = [path for path in (clean / "lib").iterdir() if not path.is_symlink()]
        for path in built:
            path.write_text("clean")
        self.from_the_clean_build("http", clean=clean, STACK_DIRTY="http")
        self.assertTrue((self.out / "lib" / "json.rti").is_symlink())
        _, _, libraries = self.from_the_clean_build("ui-pwa", clean=clean, STACK_DIRTY="json")
        self.assertEqual(libraries, ["json", "ui_pwa"])
        self.assertFalse((self.out / "lib" / "json.rti").is_symlink())
        self.assertEqual([path.name for path in built if path.read_text() != "clean"], [])

    def test_a_named_crate_that_the_change_cannot_reach_is_an_error_not_a_pass(self):
        result, asked, _ = self.from_the_clean_build("server", STACK_DIRTY="json")
        self.assertEqual(result.returncode, 2)
        self.assertIn("does not reach server", result.stderr)
        self.assertNotIn(("object", "server tests"), asked)

    def test_a_reuse_without_a_changed_folder_is_an_error_for_the_named_crate(self):
        result, asked, _ = self.from_the_clean_build("http")
        self.assertEqual(result.returncode, 2)
        self.assertNotIn(("object", "http tests"), asked)

    def test_a_folder_that_holds_no_clean_build_is_an_error(self):
        (self.out.parent / "empty" / "lib").mkdir(parents=True)
        for folder in ("empty", "missing"):
            result, asked, _ = self.from_the_clean_build("http", clean=self.out.parent / folder, STACK_DIRTY="http")
            self.assertEqual(result.returncode, 2, folder)
            self.assertIn("holds no clean build", result.stderr)
            self.assertNotIn(("link", "http_tests"), asked)

    def test_the_links_to_a_clean_build_hold_when_its_path_is_not_absolute(self):
        # (from stack/, where the script goes before it looks at a path, as it does for the package)
        _, _, libraries = self.from_the_clean_build("ws", clean="../clean", STACK_DIRTY="http")
        self.assertEqual(libraries, ["http", "ws"])
        self.assertEqual((self.out / "lib" / "json.rts").resolve(), (self.clean / "lib" / "json.rto").resolve())

    def test_a_library_that_the_clean_build_could_not_build_is_as_it_was_there(self):
        clean = self.out.parent / "clean"
        shutil.copytree(self.clean, clean, symlinks=True)
        # as if json had not built: what uses it was blocked there, and is blocked here
        (clean / "log" / "json.lib").write_text("failed\n")
        (clean / "log" / "json.lib.log").write_text("error: no\n")
        for found in (clean / "lib").glob("json.*"):
            found.unlink()
        result, _, libraries = self.from_the_clean_build("ws", clean=clean, STACK_DIRTY="http")
        self.assertEqual(libraries, ["http", "ws"])
        self.assertIn("ERROR: json: the library does not build and is not listed: error: no", result.stdout)
        self.assertEqual(result.returncode, 1)

    def test_a_clean_build_and_a_build_from_one_are_not_asked_for_at_once(self):
        result, asked, _ = self.from_the_clean_build(STACK_BUILD_ONLY="1")
        self.assertEqual(result.returncode, 2)
        self.assertEqual(asked, [])


class Parts(unittest.TestCase):
    def test_the_parts_of_a_run_are_all_of_it_and_no_control_is_in_two(self):
        module = load_controls()
        controls = module.CONTROLS
        for parts in range(1, 8):
            seen = [c for part in range(1, parts + 1) for c in module.shard(controls, part, parts)]
            self.assertEqual(sorted(map(id, seen)), sorted(map(id, controls)), f"{parts} parts")

    def test_a_part_that_cannot_be_run_is_an_error_not_an_empty_run(self):
        for value in ("0/2", "3/2", "1/0", "x", "2", "1/2/3", ""):
            result = subprocess.run([sys.executable, "-B", str(STACK / "controls.py"), "--shard", value],
                                    capture_output=True, text=True)
            self.assertEqual(result.returncode, 2, f"--shard {value!r}: {result.stdout}{result.stderr}")
        result = subprocess.run([sys.executable, "-B", str(STACK / "controls.py"), "--shard"],
                                capture_output=True, text=True)
        self.assertEqual(result.returncode, 2)

    def test_the_workflow_runs_every_part_through_one_key_of_a_matrix(self):
        workflow = (STACK.parent / ".github" / "workflows" / "antt.yml").read_text()
        job = re.search(r"^  stack:\n(.*?)^  \w", workflow, re.M | re.S).group(1)
        # job-total counts every job of the matrix, so a second key would make parts of it.
        keys = re.search(r"^      matrix:\n((?:        .*\n)+)", job, re.M).group(1)
        self.assertEqual(re.findall(r"^        (\w+):", keys, re.M), ["part"], keys)
        self.assertIn('--shard "$(( ${{ strategy.job-index }} + 1 ))/${{ strategy.job-total }}"', job)
        self.assertIn("fail-fast: false", job)

    def test_the_matrix_has_a_part_for_every_300_controls(self):
        # 580 controls on one runner ran out of the job's 15 minutes on three PRs
        # (#748). After that PR's rebuild shortcut a part of 300 takes about 3
        # minutes; past it, add a part to the matrix before the job times out.
        # The matrix comes from stack_scope.py, which makes one part for every
        # PER_PART controls in scope, so it grows with the list by itself.
        workflow = (STACK.parent / ".github" / "workflows" / "antt.yml").read_text()
        job = re.search(r"^  stack:\n(.*?)^  \w", workflow, re.M | re.S).group(1)
        self.assertIn("part: ${{ fromJSON(needs.changes.outputs.stack_parts) }}", job)
        sys.path.insert(0, str(Path(__file__).resolve().parent))
        import stack_scope
        self.assertLessEqual(stack_scope.PER_PART, CONTROLS_PER_PART)
        count = len(load_controls().CONTROLS)
        for n in (1, count, 2 * count + 7):
            self.assertGreaterEqual(len(stack_scope.parts(n)), -(-n // CONTROLS_PER_PART), n)


class RunPassesTheChangedFolder(unittest.TestCase):
    def test_a_control_rebuilds_from_its_changed_folder_and_the_clean_build(self):
        module = load_controls()
        seen = {}

        def fake_output(command, env):
            seen.update(command=command, env=env)
            return ""

        with tempfile.TemporaryDirectory() as work:
            (Path(work) / "ui" / "src").mkdir(parents=True)
            (Path(work) / "ui" / "src" / "diff.rt").write_text("let a = 1;")
            module.output_of = fake_output
            module.run(("ui-server", "ui/src/diff.rt", "a = 1", "a = 2", "a_test"), work, "/clean", "/package")
            self.assertEqual(Path(work, "ui", "src", "diff.rt").read_text(), "let a = 1;")
        self.assertEqual(seen["command"], [os.path.join(work, "rattle.sh"), "/package", "ui-server"])
        self.assertEqual(seen["env"]["STACK_DIRTY"], "ui")
        self.assertEqual(seen["env"]["STACK_REUSE"], "/clean")

    def test_a_control_whose_text_is_missing_or_duplicated_errors(self):
        module = load_controls()
        with tempfile.TemporaryDirectory() as work:
            source = Path(work) / "ui" / "src" / "diff.rt"
            source.parent.mkdir(parents=True)
            for text in ("let a = 0;", "let a = 1; let a = 1;"):
                source.write_text(text)
                said = module.run(("ui-server", "ui/src/diff.rt", "a = 1", "a = 2", "a_test"), work, "/clean", "/package")
                self.assertEqual(said, "errored: the text to change is not in ui/src/diff.rt exactly once")

    @unittest.skipUnless((STACK / "server" / "src" / "tests.rs").is_file(), "ci_controls.py runs a copy without the servers")
    def test_a_test_may_outlast_the_longest_wait_of_the_servers_tests(self):
        module, seen = load_controls(), {}
        module.output_of = lambda command, env: seen.update(env) or ""
        with tempfile.TemporaryDirectory() as work:
            (Path(work) / "ws").mkdir()
            (Path(work) / "ws" / "a.rs").write_text("let a = 1;")
            module.run(("ws", "ws/a.rs", "a = 1", "a = 2", "a_test"), work, "/clean", "/package")
        waits = [int(n) for path in (STACK / "server" / "src").rglob("*.r[st]") if "tests" in str(path)
                 for n in re.findall(r"const LONG: Duration = Duration::from_secs\((\d+)\)", path.read_text())]
        self.assertGreaterEqual(int(seen["STACK_TEST_TIMEOUT"]), 4 * max(waits))


@unittest.skipIf(sys.platform == "win32", "the scripts run in a Unix shell")
class WhatRattleShSaysJudges(unittest.TestCase):
    CONTROL = ("ws", "ws/src/a.rs", "a = 1", "a = 2", "a_test")

    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.work = self.root / "0" / "stack"
        (self.work / "ws" / "src").mkdir(parents=True)
        (self.work / "ws" / "src" / "a.rs").write_text("let a = 1;")
        self.package = self.root / "package"
        (self.package / "std-unwind").mkdir(parents=True)
        (self.package / "std-unwind" / "std.rti").write_text("")
        (self.package / "rattle").write_text("#!/bin/sh\n")
        (self.package / "rattle").chmod(0o755)

    def judged(self, said):
        """The verdict where rattle.sh is a stand-in that says SAID. self.asked is what it was asked, with the text of
        the source it saw."""
        (self.work / "said").write_text(said)
        (self.work / "rattle.sh").write_text('#!/bin/sh\ncd "$(dirname "$0")"\n'
                                             f'echo "$* $(cat ws/src/a.rs)" >> "{self.root}/asked"\ncat said\n')
        (self.work / "rattle.sh").chmod(0o755)
        (self.root / "asked").write_text("")
        verdict = load_controls().run(self.CONTROL, str(self.work), "/clean", str(self.package))
        self.asked = (self.root / "asked").read_text().splitlines()
        self.assertEqual((self.work / "ws" / "src" / "a.rs").read_text(), "let a = 1;")
        return verdict

    def test_a_bug_is_caught_when_its_test_fails_and_built_once(self):
        self.assertIsNone(self.judged("ERROR: ws::tests::a_test fails and is not listed: panicked (see x)\n"))
        self.assertEqual(self.asked, [f"{self.package} ws let a = 2;"])

    def test_a_bug_that_no_test_notices_is_not_caught(self):
        self.assertEqual(self.judged("rattle.sh: everything is as listed (outputs: x)\n"), "undetected: every test passed")

    def test_whatever_else_rattle_sh_says_catches_nothing(self):
        for said, why in (("ERROR: ws: the library does not build and is not listed: x\n", "errored: did not build"),
                          ("ERROR: ws::tests::b_test fails and is not listed: panicked (see x)\n", "errored: wanted only a_test"),
                          ("ERROR: ws::tests::a_test fails and is not listed: timed out (see x)\n", "errored: ")):
            self.assertIn(why, self.judged(said) or "caught", said)

    def test_the_runner_reads_the_words_that_rattle_sh_says(self):
        script = (STACK / "rattle.sh").read_text()
        self.assertIn('problem "$test fails and is not listed: ${line#*: } (see ', script)
        self.assertIn('problem() { echo "ERROR: $*"', script)
        self.assertIn('echo "rattle.sh: everything is as listed (', script)
        self.assertIn("../" + load_controls().HARNESS.replace(os.sep, "/"), script)

    def test_every_part_of_ci_has_the_compiler_and_names_it(self):
        workflow = (STACK.parent / ".github" / "workflows" / "antt.yml").read_text()
        job = re.search(r"^  stack:\n(.*?)^  \S", workflow, re.M | re.S)[1]
        fetch, run = job.index('rattle_compiler.py fetch "$RUNNER_TEMP/rattle"\n'), job.index("stack/controls.py --shard \"")
        self.assertLess(fetch, run)
        self.assertIn("          STACK_RATTLE: ${{ runner.temp }}/rattle/package\n", job[fetch:run])
        self.assertIn("actions: read ", job)

    def test_a_package_that_is_not_there_is_an_error(self):
        module = load_controls()
        self.assertEqual(module.package_of(str(self.package)), str(self.package))
        (self.package / "std-unwind" / "std.rti").unlink()
        self.assertIsNone(module.package_of(str(self.package)))
        result = subprocess.run([sys.executable, "-B", str(STACK / "controls.py"), "ws"], capture_output=True, text=True,
                                env=dict(os.environ, STACK_RATTLE=str(self.package)))
        self.assertEqual(result.returncode, 2, result.stdout)
        self.assertIn("STACK_RATTLE is not a package", result.stderr)


class SaysWhatTheRowHasToName(unittest.TestCase):
    """The verdict stays "errored"; only the advice beside it differs."""

    def advice(self, names, failed, row_names=None):
        control = ("ws", "ws/a.rs", "a = 1", "a = 2", names)
        module = load_controls()
        self.assertFalse(module.as_named(control, failed))
        said = module.wrong_tests(control, failed, names if row_names is None else row_names)
        self.assertTrue(said.startswith("errored: wanted only "), said)
        return said

    def test_a_further_test_is_added_to_a_row_with_one_name(self):
        said = self.advice("a_test", ["a_test", "b_test"])
        self.assertIn("the row does not name: b_test\n", said)
        self.assertIn("for the right reason", said)
        self.assertIn("names field: ('a_test', 'b_test')", said)

    def test_the_order_and_the_optional_names_of_a_row_stay(self):
        said = self.advice(("z_test", "?a_test"), ["z_test", "b_test"])
        self.assertIn("names field: ('z_test', '?a_test', 'b_test')", said)

    def test_a_named_test_that_passed_gets_no_row(self):
        for failed in (["a_test"], ["a_test", "c_test"]):
            said = self.advice(("a_test", "b_test"), failed)
            self.assertIn("did not fail: b_test\n", said)
            self.assertNotIn("names field", said)

    def test_names_that_this_run_left_out_are_kept(self):
        self.assertIn("names field: ('a_test', 'later', 'b_test')",
                      self.advice(("a_test",), ["a_test", "b_test"], row_names=("a_test", "later")))
        said = self.advice(("a_test",), ["a_test", "later"], row_names=("a_test", "later"))
        self.assertIn("this run left out: later\n", said)
        self.assertNotIn("names field", said)


class StopsTestsThatRunAway(unittest.TestCase):
    """The program that runs away is a child of the command, as a test program is one of test.sh."""

    def child(self, code):
        return ["sh", "-c", '"$0" -c "$1"; echo after', sys.executable, code]

    def stopped_by(self, code, **limits):
        module = load_controls()
        try:
            module.output_of(self.child(code), dict(os.environ), **limits)
        except (module.TooMuchMemory, subprocess.TimeoutExpired) as stopped:
            return type(stopped).__name__

    def test_what_both_streams_say_comes_back(self):
        code = "import sys; print('said'); print('warned', file=sys.stderr)"
        log = load_controls().output_of(self.child(code), dict(os.environ))
        self.assertEqual(log, "said\nafter\nwarned\n")

    def test_a_program_that_fills_the_memory_is_stopped(self):
        code = "import time; held = b'x' * (200 << 20); time.sleep(60)"
        self.assertEqual(self.stopped_by(code, most_memory=100 << 20, most_seconds=30), "TooMuchMemory")

    def test_programs_that_fill_the_memory_together_are_stopped(self):
        code = ("import subprocess, sys, time; held = b'x' * (70 << 20); "
                "again = sys.argv[1:] or subprocess.Popen([sys.executable, '-c', sys.orig_argv[2], 'last']); time.sleep(60)")
        self.assertEqual(self.stopped_by(code, most_memory=130 << 20, most_seconds=30), "TooMuchMemory")

    def test_a_second_try_sees_nothing_of_the_first(self):
        module, seen = load_controls(), []

        def tries(command, env):
            seen.append(os.path.exists(env["STACK_OUT"]))
            os.makedirs(env["STACK_OUT"], exist_ok=True)
            raise subprocess.TimeoutExpired(command, 1)

        module.output_of = tries
        with tempfile.TemporaryDirectory() as work:
            Path(work, "a.rs").write_text("let a = 1;")
            module.run(("ui", "a.rs", "a = 1", "a = 2", "a_test"), work, "/clean", "/package")
        self.assertEqual(seen, [False, False])

    def test_a_program_that_takes_too_long_is_stopped_with_what_it_started(self):
        with tempfile.TemporaryDirectory() as work:
            ended = Path(work, "ended")
            code = "import time; time.sleep(20); open(%r, 'w')" % str(ended)
            self.assertEqual(self.stopped_by(code, most_seconds=2), "TimeoutExpired")
            # A child that lives on holds the pipes open, so output_of comes back only after it.
            self.assertFalse(ended.exists())

    def told_to_stop(self, broken, number, early=False, beside=False):
        """How a run of one control ends that gets a signal as its test runs, or as the clean code is built with BROKEN,
        whether the test program lives on, and what is left of its folder. EARLY: the signal comes before the run has
        noted the program that it started. BESIDE: it comes to a thread that is not the one that waits."""
        with tempfile.TemporaryDirectory() as top:
            top = Path(top).resolve()
            started, temporary, script = top / "started", top / "tmp", top / "stack/rattle.sh"
            for folder in (temporary, script.parent / "ui", top / "rattle/bazel/harness"):
                folder.mkdir(parents=True)
            (script.parent / "ui/a.rs").write_text("let a = 1;")
            test = "sleep 60 & echo $! > %s.new; mv %s.new %s; wait\n" % ((shlex.quote(str(started)),) * 3)
            build = "" if broken else '[ -z "$STACK_BUILD_ONLY" ] || exit 0\n'
            script.write_text("#!/bin/sh\n" + build + test)
            script.chmod(0o755)
            (top / "package/std-unwind").mkdir(parents=True)
            shutil.copy("/bin/sh", top / "package/rattle")
            (top / "package/std-unwind/std.rti").touch()
            # (what a shell starts in the background ignores an interrupt, and so would this run)
            code = ("import importlib.util as util, signal, sys\n"
                    "for number in (signal.SIGTERM, signal.SIGINT, signal.SIGHUP): signal.signal(number, signal.SIG_DFL)\n"
                    "spec = util.spec_from_file_location('controls', sys.argv.pop(1)); it = util.module_from_spec(spec)\n"
                    "spec.loader.exec_module(it); it.STACK = %r\n"
                    "it.CONTROLS = [('ui', 'ui/a.rs', 'a = 1', 'a = %%d' %% n, 'a_test') for n in range(9)]\n"
                    "it.Waiting = lambda: type('None', (), {'without': lambda self, it: it})()\n"
                    % str(script.parent))
            if early:
                code += ("import os, time; start = it.subprocess.Popen\n"
                         "def begin(*args, **more):\n"
                         "    made = start(*args, **more)\n"
                         "    while not os.path.exists(%r): time.sleep(0.02)\n"
                         "    os.kill(os.getpid(), %d); time.sleep(0.2)\n"
                         "    return made\n"
                         "it.subprocess.Popen = begin\n" % (str(started), number))
            if beside:
                code += ("import os, threading, time\n"
                         "def tell():\n"
                         "    while not os.path.exists(%r): time.sleep(0.02)\n"
                         "    time.sleep(0.2); signal.pthread_kill(threading.get_ident(), %d)\n"
                         "threading.Thread(target=tell).start()\n" % (str(started), number))
            code += "sys.exit(it.main())"
            # One job: a second one may be just starting its program when the signal comes, and whether the first end
            # misses that is chance. The tests with missing_once hold that case, every time.
            run = subprocess.Popen([sys.executable, "-c", code, str(STACK / "controls.py")], env=dict(
                os.environ, TMPDIR=str(temporary), STACK_RATTLE=str(top / "package"), STACK_JOBS="1"))
            try:
                until = time.monotonic() + 240  # (a busy machine takes long to start three programs)
                while not started.exists() and run.poll() is None and time.monotonic() < until:
                    time.sleep(0.02)
                self.assertTrue(started.exists(), "the test program never started; the run ended with %s" % run.poll())
                program = int(started.read_text())
                if not beside:
                    run.send_signal(number)
                code = run.wait(30)
            except subprocess.TimeoutExpired:
                code = "it goes on"
            finally:
                run.kill()
                run.wait()
            for _ in range(100):  # (a process that was killed is there until its new parent has seen it)
                state = subprocess.run(["ps", "-o", "stat=", "-p", str(program)], capture_output=True, text=True).stdout
                lives = bool(state.strip()) and not state.startswith("Z")
                if not lives:
                    break
                time.sleep(0.02)
            else:
                os.kill(program, signal.SIGKILL)
            return code, lives, list(temporary.iterdir())

    def test_a_run_that_is_told_to_stop_ends_its_test_programs_and_leaves_no_folder(self):
        for number in (signal.SIGTERM, signal.SIGINT, signal.SIGHUP):
            with self.subTest(number=number):
                self.assertEqual(self.told_to_stop(False, number), (128 + number, False, []))

    def test_a_run_that_is_told_to_stop_ends_the_build_of_the_clean_code(self):
        self.assertEqual(self.told_to_stop(True, signal.SIGTERM), (128 + signal.SIGTERM, False, []))

    def test_a_signal_right_after_a_program_has_started_ends_it_too(self):
        self.assertEqual(self.told_to_stop(True, signal.SIGTERM, early=True), (128 + signal.SIGTERM, False, []))

    def test_a_signal_that_another_thread_gets_ends_the_run_too(self):
        for broken in (True, False):
            with self.subTest(broken=broken):
                self.assertEqual(self.told_to_stop(broken, signal.SIGTERM, beside=True), (128 + signal.SIGTERM, False, []))

    def missing_once(self, module):
        """Makes the first end of a group miss what its shell has started, as happens to one that is just starting."""
        end, seen = module.end_group, []

        def misses(group):
            seen.append(group)
            os.kill(group, signal.SIGKILL) if len(seen) == 1 else end(group)

        module.end_group = misses

    def test_a_program_that_the_first_end_missed_is_ended_too(self):
        module, before = load_controls(), time.monotonic()
        self.missing_once(module)
        with contextlib.suppress(module.Stopped):
            with module.group_of(["sh", "-c", "sleep 20 & echo; wait"], os.environ, subprocess.STDOUT) as process:
                process.stdout.readline()
                raise module.Stopped()
        self.assertIsNotNone(process.returncode, "the block was left while a program of the group ran on")
        self.assertLess(time.monotonic() - before, 10)

    def test_a_stop_ends_the_wait_for_a_program_that_it_missed(self):
        module, before = load_controls(), time.monotonic()
        self.missing_once(module)
        with contextlib.suppress(module.Stopped):
            with module.group_of(["sh", "-c", "sleep 20 & echo; wait"], os.environ, subprocess.STDOUT) as process:
                process.stdout.readline()
                module.STOPPED.append(signal.SIGTERM)
                module.end_group(process.pid)
                module.said_by(process)
        self.assertLess(time.monotonic() - before, 10)

    def test_a_signal_only_notes_that_the_run_has_to_stop(self):
        """An exception there can come when the main thread has just taken a lock of the pool, which then stays taken."""
        module, number = load_controls(), signal.SIGUSR1
        before = signal.getsignal(number)
        try:
            module.end_with(number, None)
        except SystemExit:
            self.fail("the handler of a signal raises")
        finally:
            signal.signal(number, before)
        self.assertEqual(module.STOPPED, [number])

    def test_the_control_that_ran_away_is_named_and_its_change_undone(self):
        module = load_controls()

        def fills(command, env):
            raise module.TooMuchMemory()

        module.output_of = fills
        with tempfile.TemporaryDirectory() as work:
            source = Path(work, "a.rs")
            source.write_text("let a = 1;")
            said = module.run(("ui", "a.rs", "a = 1", "a = 2", "a_test"), work, "/clean", "/package")
            self.assertEqual(source.read_text(), "let a = 1;")
        self.assertEqual(said, "errored: the tests took more than 3 GB of memory")


class Sources(unittest.TestCase):
    """What only a build of stack/ would show otherwise, 20 minutes later."""

    def missing_modules(self, root):
        """Each `mod name;` at the start of a line under root whose file is not there."""
        missing = []
        for path in sorted(root.glob("**/src/**/*.r[st]")):
            folder = path.parent if path.stem in ("lib", "main", "mod") else path.with_suffix("")
            for name in re.findall(r"^mod (\w+);", re.sub(r'r(#+)".*?"\1', "", path.read_text(), flags=re.S), re.M):
                # (beside the file as well: a file that is named by a #[path] looks there)
                places = [near / (name + end) for near in (folder, path.parent) for end in (".rs", ".rt", "/mod.rs")]
                if not any(place.is_file() for place in places):
                    missing.append(f"{path.relative_to(root)}: mod {name}")
        return missing

    def test_every_module_that_is_named_has_its_file(self):
        self.assertEqual(self.missing_modules(STACK), [])
        with tempfile.TemporaryDirectory() as work:
            Path(work, "src").mkdir()
            Path(work, "src/tests.rs").write_text("use a;\n\nmod shop;\n")
            self.assertEqual(self.missing_modules(Path(work)), ["src/tests.rs: mod shop"])

    def skipping(self, stack):
        """The tests that pass without a word to the run where a program doesn't start, as no program does with Rattle yet."""
        waiting, found = load_controls().Waiting(str(STACK)), []
        for path in sorted(stack.glob("*/src/**/*.r[st]")):
            folder = path.relative_to(stack).parts[0]
            for name, body in re.findall(r"^ *#\[test\]\n(?: *#\[[^\n]*\n)*( *fn \w+)([^\n]*\{\n.*?^ *\}\n)", path.read_text(), re.M | re.S):
                indent, name = name.split("fn ")
                body = body.split("\n" + indent + "}\n")[0]
                if "Command::new(" in body and '"skipped' in body and not waiting.waits(folder, name):
                    found.append(f"{folder}: {name}")
        return found

    def test_no_test_skips_itself_because_rattle_starts_no_program(self):
        self.assertEqual(self.skipping(STACK), [])
        with tempfile.TemporaryDirectory() as work:
            Path(work, "notes/src").mkdir(parents=True)
            Path(work, "notes/src/tests.rt").write_text(
                '#[test]\nfn a_page() {\n    if Command::new("curl").output().is_err() {\n'
                '        eprintln!("skipped: no curl");\n        return;\n    }\n}\n')
            self.assertEqual(self.skipping(Path(work)), ["notes: a_page"])

    def test_notes_listens_below_the_ports_that_the_kernel_gives_out(self):
        first, many = re.search(r"port=\$\(\((\d+) \+ RANDOM % (\d+)\)\)", (STACK / "rattle.sh").read_text()).groups()
        self.assertLessEqual(int(first) + int(many), 32768)


if __name__ == "__main__":
    unittest.main()
