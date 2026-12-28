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

    def test_a_push_runs_the_controls_of_what_it_changes_and_the_new_rows(self):
        rows = [("scripts/a.py", "x", "y", "test_a", "test_one"), ("../tools/check.py", "x", "y", "test_b.Case", "test_two"),
                ("scripts/c.py", "x", "y", "test_c", "test_three"), ("scripts/d.py", "x", "y", "test_d", "test_four")]
        self.assertEqual(C.touched(rows, {".github/scripts/a.py"}, rows), rows[:1])
        self.assertEqual(C.touched(rows, {"tools/check.py"}, rows), rows[1:2])
        self.assertEqual(C.touched(rows, {".github/scripts/test_b.py"}, rows), rows[1:2])
        self.assertEqual(C.touched(rows, {".github/scripts/ci_controls.py"}, rows[:3]), rows[3:])
        self.assertEqual(C.touched(rows, set(), []), rows)

    def test_a_renamed_file_counts_under_its_old_name_too(self):
        with tempfile.TemporaryDirectory() as folder:
            def git(*args):
                subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@example.com", "-c", "core.hooksPath=/dev/null",
                                *args], cwd=folder, check=True, capture_output=True)
            git("init", "-q")
            (pathlib.Path(folder) / "before").write_text("x = 1\n" * 20, encoding="utf-8")
            git("add", "before")
            git("commit", "-qm", "one")
            git("mv", "before", "after")
            git("commit", "-qm", "two")
            self.assertEqual(C.changed("HEAD~1", folder), {"before", "after"})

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

    def test_a_table_with_no_planted_fault_fails(self):
        with self.assertRaises(SystemExit) as ended:
            self.said_by([], lambda control: (set(), set()))
        self.assertIn("ci-controls: found 0 planted faults", str(ended.exception))

    def said_by(self, rows, run):
        said = io.StringIO()
        with mock.patch.object(C, "CONTROLS", rows), mock.patch.object(C, "run", run), contextlib.redirect_stdout(said):
            C.main([])
        return said.getvalue().splitlines()


if __name__ == "__main__":
    unittest.main()
