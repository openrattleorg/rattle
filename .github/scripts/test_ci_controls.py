"""Unit tests for how ci_controls.py reads a finished test run."""

import contextlib
import io
import pathlib
import subprocess
import tempfile
import threading
import unittest
from unittest import mock

import ci_controls as C
import repo_tests


def ended(code, stderr):
    return subprocess.CompletedProcess([], code, "", stderr)


class Verdict(unittest.TestCase):
    def test_tests_ended_from_outside_give_no_verdict(self):
        with self.assertRaises(SystemExit) as stop:
            C.verdict("test_x", ended(-9, "..F..."))
        self.assertIn("test_x was ended from outside by signal 9", str(stop.exception))

    def test_failures_errors_and_a_module_that_cannot_be_read_are_told_apart(self):
        self.assertEqual(C.verdict("test_x", ended(0, "OK")), (set(), set()))
        self.assertEqual(C.verdict("test_x", ended(1, "FAIL: test_a (test_x.T)\nERROR: test_b (test_x.T)\n")),
                         ({"test_a"}, {"test_b"}))
        fails, errors = C.verdict("test_x", ended(1, "SyntaxError: invalid syntax\n"))
        self.assertEqual(fails, set())
        self.assertIn("SyntaxError", errors.pop())

    def test_the_named_modules_get_their_controls_no_name_gets_all_and_the_word_none_gets_none(self):
        rows = [("scripts/a.py", "x", "y", "test_a", "test_one"), ("../tools/check.py", "x", "y", "test_b.Case", "test_two"),
                ("scripts/c.py", "x", "y", "test_c", "test_three"), ("scripts/a.py", "v", "w", "test_a", "test_four")]
        self.assertEqual(C.asked(rows, []), rows)
        self.assertEqual(C.asked(rows, ["test_a"]), [rows[0], rows[3]])
        self.assertEqual(C.asked(rows, ["test_b", "test_c"]), rows[1:3])
        self.assertEqual(C.asked(rows, ["none"]), [])
        # A test module that has no planted bug is a name like any other; a word that names nothing is an error.
        self.assertEqual(C.asked(rows, ["test_ci_controls"]), [])
        for words in (["test_nowhere"], ["none", "test_a"], ["--changed", "HEAD"]):
            with self.assertRaises(SystemExit, msg=words):
                C.asked(rows, words)

    def test_a_run_for_no_module_plants_nothing_and_passes(self):
        ran = []
        rows = [("scripts/a.py", "x", "y", "test_a", "test_one")]
        said = io.StringIO()
        with mock.patch.object(C, "CONTROLS", rows), mock.patch.object(C, "run", ran.append), contextlib.redirect_stdout(said):
            self.assertEqual(C.main(["none"]), 0)
        self.assertEqual(ran, [])
        self.assertIn("none run", said.getvalue())

    def test_the_copy_of_a_control_holds_no_file_that_the_scope_does_not_know(self):
        # repo_tests.py runs the planted bugs of a module only for a change that in_world names. A file that
        # the copy held beside those could change what a control finds, and no run would follow.
        with tempfile.TemporaryDirectory() as folder:
            base = pathlib.Path(folder)
            C.world(base)
            copied = sorted(path.relative_to(base).as_posix() for path in base.rglob("*")
                            if path.is_file() or path.is_symlink())
        self.assertGreater(len(copied), 100)
        self.assertEqual([path for path in copied if not C.in_world(path)], [])
        for path in ("GC.yaml", "tools/check.py", ".github/scripts/ci_controls.py", "stack/controls.py"):
            self.assertIn(path, copied)
        for path in ("stack/json/src/lib.rt", "README.md", "tools/check.py.orig", "rattle/tests/programs.py", "stack/x.pyc"):
            self.assertFalse(C.in_world(path), path)

    def test_every_planted_bug_is_in_a_file_of_the_copy_and_names_a_module_that_is_there(self):
        modules = set(repo_tests.modules())
        for rel, _, _, module, _ in C.CONTROLS:
            self.assertIn(C.module_of((rel, "", "", module, "")), modules, module)
            self.assertTrue(C.in_world(C.posixpath.normpath(f".github/{rel}")), rel)

    def test_controls_run_beside_each_other_and_are_told_in_order(self):
        both = threading.Barrier(2)

        def run(control):
            with contextlib.suppress(threading.BrokenBarrierError):
                both.wait(20)
                return {control[4]}, set()
            return set(), set()

        rows = [("scripts/a.py", "x", "y", "test_a", "test_one"), ("scripts/b.py", "x", "y", "test_b", "test_two")]
        self.assertEqual(self.said_by(rows, run),
                         ["caught  test_a.test_one", "caught  test_b.test_two", "ci-controls: 2 of 2 caught"])

    def test_a_planted_bug_runs_the_classes_of_its_tests(self):
        with tempfile.TemporaryDirectory() as folder:
            pathlib.Path(folder, "test_x").with_suffix(".py").write_text(
                "class A:\n    def test_a(self): pass\n    def test_b(self): pass\n"
                "class B:\n    def test_c(self): pass\nclass C:\n    def test_d(self): pass\n")
            for test, parts in (("test_b", ["test_x.A"]), (("test_c", "test_a"), ["test_x.A", "test_x.B"]),
                                (("test_c", "?test_a"), ["test_x.A", "test_x.B"]), (("test_c", "test_inherited"), ["test_x"])):
                self.assertEqual(C.classes_of("test_x", test, pathlib.Path(folder)), parts)
            self.assertEqual(C.classes_of("test_x.A", "test_a", pathlib.Path(folder)), ["test_x.A"])

    def test_a_test_that_may_fail_too_catches_nothing_alone_and_no_other_may(self):
        row = ("scripts/a.py", "x", "y", "test_a", ("test_one", "?test_two"))
        for fails, caught in (({"test_one"}, True), ({"test_one", "test_two"}, True), ({"test_two"}, False), (set(), False),
                              ({"test_one", "test_three"}, False)):
            with self.subTest(fails=fails):
                self.assertIn(f"ci-controls: {int(caught)} of 1 caught",
                              self.said_by([row], lambda control: (fails, set()), code=int(not caught)))
        only = (*row[:4], "?test_two")
        self.assertIn("ci-controls: 0 of 1 caught", self.said_by([only], lambda control: (set(), set()), code=1))

    def test_apply_requires_the_text_exactly_once(self):
        with tempfile.TemporaryDirectory() as tmp:
            base = pathlib.Path(tmp)
            target = base / ".github" / "scripts" / "a.py"
            target.parent.mkdir(parents=True)
            for text in ("x = 0\n", "x = 1\nx = 1\n"):
                target.write_text(text, encoding="utf-8")
                with self.subTest(text=text), self.assertRaises(SystemExit) as ended:
                    C.apply(base, "scripts/a.py", "x = 1", "x = 2")
                self.assertIn("ci-controls:", str(ended.exception))
            target.write_text("x = 1\n", encoding="utf-8")
            C.apply(base, "scripts/a.py", "x = 1", "x = 2")
            self.assertEqual(target.read_text(encoding="utf-8"), "x = 2\n")

    def test_a_table_with_no_planted_fault_fails(self):
        with self.assertRaises(SystemExit) as ended:
            self.said_by([], lambda control: (set(), set()))
        self.assertIn("ci-controls: found 0 planted faults", str(ended.exception))

    def test_a_module_that_is_red_without_a_bug_catches_none(self):
        rows = [("scripts/a.py", "x", "y", "test_a", "test_one"), ("scripts/b.py", "x", "y", "test_b", "test_two")]
        said = self.said_by(rows, lambda control: ({control[4]}, set()), lambda module: ({"test_two"} if module == "test_b" else set(), set()), 1)
        self.assertEqual(said, ["RED     test_b: ['test_two'] without any planted bug, so its planted bugs say nothing"])

    def said_by(self, rows, run, tested=lambda module: (set(), set()), code=0):
        said = io.StringIO()
        with mock.patch.object(C, "CONTROLS", rows), mock.patch.object(C, "run", run), mock.patch.object(C, "tested", tested), \
                contextlib.redirect_stdout(said):
            self.assertEqual(C.main([]), code)
        return said.getvalue().splitlines()


class OfTheStack(unittest.TestCase):
    def slips(self, row, code="fn add() { one }\n#[test]\nfn adds() {}\n", beside=None):
        with tempfile.TemporaryDirectory() as tmp:
            crate = pathlib.Path(tmp, "stack/sum/src")
            crate.mkdir(parents=True)
            (crate / "lib.rt").write_text(code, "utf-8")
            (crate.parents[1] / "controls.py").write_text(f'ALL = ("adds",)\nCONTROLS = [\n    {row and row + ","}\n]\n', "utf-8")
            if beside is not None:
                (crate.parent / "controls.txt").write_text(beside, "utf-8")
            return C.stack_slips(pathlib.Path(tmp))

    def test_a_planted_bug_of_the_stack_names_a_test_of_its_crate(self):
        self.assertEqual(self.slips('("sum", "sum/src/lib.rt", "one", "two", ("small::adds", "?adds", *ALL) + ALL)'), [])
        self.assertEqual(self.slips('("sum", "sum/src/lib.rt", "one", "two", ("adds", "?small::adds_twice"))'),
                         ["stack/sum has no test small::adds_twice, which a planted bug of sum/src/lib.rt names"])

    def test_a_planted_bug_of_the_stack_names_a_test_as_its_failure_is_told(self):
        self.assertIn("without its module of tests",
                      str(self.slips('("sum", "sum/src/lib.rt", "one", "two", "small_tests::adds")')))

    def test_a_planted_bug_of_the_stack_changes_a_text_that_is_there_once(self):
        row = '("sum", "sum/src/lib.rt", "one", "two", "adds")'
        self.assertIn("2 times", str(self.slips(row, "fn adds() { one + one }")))
        self.assertIn("0 times", str(self.slips(row, "fn adds() {}")))
        self.assertIn("0 times", str(self.slips('("sum", "sum/src/gone.rt", "one", "two", "adds")')))

    def test_a_planted_bug_of_the_stack_names_a_test_that_has_to_fail(self):
        for named in ("()", '"?adds"', '("?adds", "?adds")'):
            self.assertEqual(self.slips(f'("sum", "sum/src/lib.rt", "one", "two", {named})'),
                             ["a planted bug of stack/sum/src/lib.rt names no test that has to fail: 'one'"])

    def test_the_rows_beside_a_crate_are_held_to_the_same(self):
        row = '("sum", "sum/src/lib.rt", "one", "two", "adds")'
        self.assertEqual(self.slips(row, beside=f"# A comment.\n{row},\n"), [])
        self.assertEqual(self.slips(row, beside=""), [])
        self.assertEqual(self.slips(row, beside=row.replace('"adds"', '"gone"')),
                         ["stack/sum has no test gone, which a planted bug of sum/src/lib.rt names"])
        self.assertEqual(self.slips("", beside=row), [])
        # (the same rows that controls.py refuses when it loads)
        for wrong in (row.replace('"sum"', '"tls"', 1), "[" + row[1:-1] + "]", row.replace('"one", ', ""), '"sum"',
                      row.replace('"two"', "2"), row.replace('"adds"', "1"), row.replace('"adds"', '("adds", 1)')):
            slips = self.slips(row, beside=wrong)
            self.assertEqual(len(slips), 1, slips)
            self.assertIn("stack/sum/controls.txt has a row that is not one of this crate", slips[0])
        with self.assertRaises(ValueError):
            self.slips(row, beside='("sum", "sum/src/lib.rt", "one", "two", print("adds"))')

    def test_a_row_that_runs_something_is_not_read(self):
        with self.assertRaises(ValueError):
            self.slips('("sum", "sum/src/lib.rt", "one", "two", print("adds"))')


if __name__ == "__main__":
    unittest.main()
