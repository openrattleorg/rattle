# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

"""Tests for `cargo rattle test`: it finds a module's `rattle_test` targets, hands them to
`bazel test` (or `bazel build` for `--no-run`), and reports like `cargo test`.

No test runs the real Bazel or the Rattle compiler. `run_bazel` is replaced by a fake that
records each call and answers like Bazel does (`query` lists labels, `info bazel-testlogs`
names a folder of logs, `test` gives a status), and one test runs a script named by $BAZEL to
check the plumbing of the real `run_bazel`. The logs are written in the format of
rattle/bazel/run_tests.sh.

Run: python3 -m unittest discover -s tests -v
"""

import os
import stat
import sys
import tempfile
import unittest
from pathlib import Path

from test_cargo_rattle import _cwd, cargo_rattle, run_cargo_rattle

TARGETS = ["//lib/json:json_test", "//lib/http:http_test", "//tools:tools_test"]


def log_text(passed, failed, ignored=()):
    lines = ["ok      a_test"] * passed + ["FAILED  b_test: panicked"] * failed
    lines += ["ignored %s" % name for name in ignored]
    return "\n".join(lines + ["%d passed, %d failed" % (passed, failed), ""])


class FakeBazel:
    """Answers `query`, `info`, `build` and `test` as Bazel would, and keeps the calls."""

    def __init__(self, folder, listed=TARGETS, logs=None, test_status=0, build_status=0):
        self.folder = Path(folder)
        self.listed, self.test_status, self.build_status = listed, test_status, build_status
        self.calls = []
        for label, text in (logs or {}).items():
            package, _, name = label[2:].partition(":")
            log = self.folder / "testlogs" / package / name / "test.log"
            log.parent.mkdir(parents=True)
            log.write_text(text, encoding="utf-8")

    def __call__(self, args, cwd, capture=False):
        self.calls.append((list(args), Path(cwd)))
        if args[0] == "query":
            return 0, "\n".join(self.listed) + "\n"
        if args[0] == "info":
            return 0, str(self.folder / "testlogs") + "\n"
        return (self.build_status if args[0] == "build" else self.test_status), ""

    def verbs(self):
        return [call[0][0] for call in self.calls]

    def labels_of(self, verb):
        args = next(call[0] for call in self.calls if call[0][0] == verb)
        return args[args.index("--") + 1:]


class Case(unittest.TestCase):
    def setUp(self):
        self._dir = tempfile.TemporaryDirectory()
        self.addCleanup(self._dir.cleanup)
        self.root = Path(self._dir.name).resolve() / "module"
        (self.root / "lib" / "json").mkdir(parents=True)
        (self.root / "MODULE.bazel").write_text('module(name = "demo")\n')
        self._run_bazel = cargo_rattle.run_bazel
        self.addCleanup(setattr, cargo_rattle, "run_bazel", self._run_bazel)

    def fake(self, **kwargs):
        fake = FakeBazel(Path(self._dir.name), **kwargs)
        cargo_rattle.run_bazel = fake
        return fake

    def run_in(self, folder, *argv):
        with _cwd(folder):
            return run_cargo_rattle("test", *argv)


class Run(Case):
    def test_runs_every_test_target_and_sums_the_counts(self):
        fake = self.fake(logs={TARGETS[0]: log_text(3, 0), TARGETS[1]: log_text(5, 0, ["slow"]),
                               TARGETS[2]: log_text(1, 0)})
        code, out, _ = self.run_in(self.root)
        self.assertEqual(code, 0, out)
        self.assertEqual(fake.labels_of("test"), sorted(TARGETS))
        self.assertIn("test result: ok. 9 passed; 0 failed; 1 ignored; 3 test targets", out)

    def test_it_looks_for_the_module_from_a_folder_below_it(self):
        fake = self.fake(logs={t: log_text(1, 0) for t in TARGETS})
        code, out, _ = self.run_in(self.root / "lib" / "json")
        self.assertEqual(code, 0, out)
        self.assertTrue(all(cwd == self.root for _, cwd in fake.calls), fake.calls)

    def test_the_query_leaves_out_manual_tests(self):
        fake = self.fake(logs={t: log_text(1, 0) for t in TARGETS})
        self.run_in(self.root)
        query = fake.calls[0][0]
        self.assertEqual(query[:2], ["query", "--output=label"])
        self.assertIn('kind("_crate_test", //...)', query[2])
        self.assertIn('attr(tags, "manual", //...)', query[2])

    def test_a_failed_test_exits_101_and_says_so(self):
        self.fake(logs={TARGETS[0]: log_text(2, 1), TARGETS[1]: log_text(4, 0),
                        TARGETS[2]: log_text(1, 0)}, test_status=3)
        code, out, _ = self.run_in(self.root)
        self.assertEqual(code, 101)
        self.assertIn("test result: FAILED. 7 passed; 1 failed; 0 ignored; 3 test targets", out)

    def test_a_build_failure_exits_101_and_names_the_status(self):
        self.fake(test_status=1)
        code, out, err = self.run_in(self.root)
        self.assertEqual(code, 101)
        self.assertIn("test result: FAILED. 0 passed; 0 failed", out)
        self.assertIn("bazel exited with status 1", err)

    def test_a_target_without_a_log_is_named_and_not_counted(self):
        self.fake(logs={TARGETS[0]: log_text(2, 0), TARGETS[1]: "no summary here\n"})
        code, out, _ = self.run_in(self.root)
        self.assertEqual(code, 0)
        self.assertIn("2 passed; 0 failed", out)
        self.assertIn("no test counts from //lib/http:http_test, //tools:tools_test", out)

    def test_arguments_after_two_dashes_go_to_bazel(self):
        fake = self.fake(logs={t: log_text(1, 0) for t in TARGETS})
        self.run_in(self.root, "json", "--", "--test_output=all", "--define", "checked=off")
        args = next(call[0] for call in fake.calls if call[0][0] == "test")
        self.assertEqual(args, ["test", "--test_output=all", "--define", "checked=off", "--",
                                "//lib/json:json_test"])


class Choose(Case):
    def test_the_filter_picks_targets_by_their_label(self):
        fake = self.fake(logs={TARGETS[1]: log_text(5, 0)})
        code, out, _ = self.run_in(self.root, "http")
        self.assertEqual(code, 0, out)
        self.assertEqual(fake.labels_of("test"), ["//lib/http:http_test"])
        self.assertIn("5 passed; 0 failed; 0 ignored; 1 test target\n", out)

    def test_a_filter_that_matches_nothing_is_refused_and_runs_nothing(self):
        fake = self.fake()
        code, _, err = self.run_in(self.root, "nothing-like-this")
        self.assertEqual(code, 1)
        self.assertIn("no test target matches 'nothing-like-this'", err)
        self.assertNotIn("test", fake.verbs())

    def test_a_module_without_tests_is_refused_with_what_to_add(self):
        self.fake(listed=[])
        code, _, err = self.run_in(self.root)
        self.assertEqual(code, 1)
        self.assertIn("calls `rattle_test`", err)

    def test_target_runs_exactly_that_label_without_a_query(self):
        fake = self.fake(logs={"//tools:tools_test": log_text(1, 0)})
        code, out, _ = self.run_in(self.root, "--target", "//tools:tools_test")
        self.assertEqual(code, 0, out)
        self.assertNotIn("query", fake.verbs())
        self.assertEqual(fake.labels_of("test"), ["//tools:tools_test"])

    def test_outside_a_bazel_module_it_refuses(self):
        fake = self.fake()
        with tempfile.TemporaryDirectory() as bare:
            code, _, err = self.run_in(Path(bare).resolve())
        self.assertEqual(code, 1)
        self.assertIn("no MODULE.bazel", err)
        self.assertEqual(fake.calls, [])


class NoRun(Case):
    def test_no_run_builds_and_never_runs_a_test(self):
        fake = self.fake()
        code, out, _ = self.run_in(self.root, "--no-run")
        self.assertEqual(code, 0, out)
        self.assertEqual(fake.verbs(), ["query", "build"])
        self.assertEqual(fake.labels_of("build"), sorted(TARGETS))
        self.assertNotIn("test result", out)
        self.assertIn("built 3 test targets", out)

    def test_no_run_exits_101_when_the_build_fails(self):
        self.fake(build_status=1)
        code, out, _ = self.run_in(self.root, "--no-run")
        self.assertEqual(code, 101)
        self.assertNotIn("built 3", out)


class Logs(unittest.TestCase):
    def test_log_path(self):
        self.assertEqual(cargo_rattle.test_log_path("/t", "//a/b:c"), Path("/t/a/b/c/test.log"))
        self.assertEqual(cargo_rattle.test_log_path("/t", "//:c"), Path("/t/c/test.log"))
        self.assertEqual(cargo_rattle.test_log_path("/t", "@dep//a:c"),
                         Path("/t/external/dep/a/c/test.log"))
        self.assertIsNone(cargo_rattle.test_log_path("/t", "not-a-label"))

    def test_the_last_summary_line_counts(self):
        with tempfile.TemporaryDirectory() as folder:
            log = Path(folder) / "test.log"
            log.write_text("1 passed, 0 failed\nnoise\n4 passed, 2 failed\nignored x\n")
            self.assertEqual(cargo_rattle.read_test_log(log), (4, 2, 1))
            self.assertIsNone(cargo_rattle.read_test_log(Path(folder) / "missing.log"))


@unittest.skipIf(sys.platform == "win32", "the stand-in for Bazel is a shell script")
class RealRunBazel(unittest.TestCase):
    """The real `run_bazel`, with a script for Bazel named by $BAZEL."""

    def test_it_runs_the_program_in_the_folder_and_returns_status_and_output(self):
        with tempfile.TemporaryDirectory() as folder:
            script = Path(folder) / "bazel"
            script.write_text('#!/bin/sh\necho "$PWD|$*"\nexit 3\n')
            script.chmod(script.stat().st_mode | stat.S_IXUSR)
            old = os.environ.get("BAZEL")
            os.environ["BAZEL"] = str(script)
            try:
                status, out = cargo_rattle.run_bazel(["test", "--", "//a:b"], folder, capture=True)
            finally:
                if old is None:
                    del os.environ["BAZEL"]
                else:
                    os.environ["BAZEL"] = old
            self.assertEqual(status, 3)
            self.assertEqual(out.strip(), "%s|test -- //a:b" % os.path.realpath(folder))

    def test_a_missing_bazel_is_a_refusal_that_names_it(self):
        old = os.environ.get("BAZEL")
        os.environ["BAZEL"] = "/nonexistent/bazel-for-test"
        try:
            with self.assertRaises(SystemExit) as caught:
                cargo_rattle.run_bazel(["info"], ".")
        finally:
            if old is None:
                del os.environ["BAZEL"]
            else:
                os.environ["BAZEL"] = old
        self.assertIn("is not installed", str(caught.exception.code))


if __name__ == "__main__":
    unittest.main()
