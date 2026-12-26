"""Unit tests for how ci_controls.py reads a finished test run."""

import subprocess
import unittest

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


if __name__ == "__main__":
    unittest.main()
