# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""What AnTT tools refuse, what they must still see, and the tests kept beside them."""
import importlib.util
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ANTT = Path(__file__).resolve().parents[2] / "antt"


def run(script, *arguments, **named):
    return subprocess.run(
        [sys.executable, "-B", str(ANTT / script), *map(str, arguments)],
        capture_output=True, text=True, timeout=60, **named,
    )


def module(script):
    spec = importlib.util.spec_from_file_location(Path(script).stem, ANTT / script)
    loaded = importlib.util.module_from_spec(spec)
    kept = sys.argv, sys.path[:]
    try:
        spec.loader.exec_module(loaded)
    finally:
        sys.argv, sys.path[:] = kept
    return loaded


class Refusals(unittest.TestCase):
    def test_a_mistyped_check_writes_nothing(self):
        for script in ("tools/carry-text/carry_text.py", "tools/carry-nat/carry_nat.py"):
            with self.subTest(script), tempfile.TemporaryDirectory() as empty:
                # In an empty folder a run that goes on fails for a missing file, so the usage text tells the two apart.
                got = run(script, "--chekc", cwd=empty)
                self.assertNotEqual(got.returncode, 0)
                self.assertNotIn("Traceback", got.stderr)
                self.assertEqual(os.listdir(empty), [])
                got = run(script, "one", "two", cwd=empty)
                self.assertNotEqual(got.returncode, 0)
                self.assertNotIn("Traceback", got.stderr)

    def test_a_copy_never_replaces_what_it_copies(self):
        with tempfile.TemporaryDirectory() as room:
            source = Path(room, "source")
            source.mkdir()
            kept = source / "kept.antt"
            kept.write_text("one : Nat\none = 1\n")
            for target in (source, source / "inside", Path(room)):
                with self.subTest(target=target.name):
                    got = run("tools/call-twins/tree.py", source, target)
                    self.assertIn("DST must stand apart from SRC", got.stderr)
                    self.assertTrue(kept.exists())

    def test_an_output_that_cannot_be_written_stops_the_run_first(self):
        for script in ("real.sh", "run.sh", "run_negpath.sh"):
            text = (ANTT / "bench/cross" / script).read_text()
            with self.subTest(script):
                self.assertLess(text.index(': >>"$OUT" ||'), text.index('for rep in $(seq 1 "$REPS")'))


class WhatIsSeen(unittest.TestCase):
    def test_a_comment_after_where_hides_no_constructor(self):
        declared = module("bench/workload/gen/copies.py").declared
        with_comment = declared("data D : Type 0 where -- two\n  one : D\n  two : D\n")
        self.assertEqual(with_comment, declared("data D : Type 0 where\n  one : D\n  two : D\n"))
        self.assertIn("two", with_comment)

    def test_a_test_only_item_is_blanked_to_its_end(self):
        without_tests = module("tools/front-page/counts.py").without_tests
        for line in (
            "#[cfg(test)]\nuse a::{b, c};\n",
            "#[cfg(any(antt_flip, test))]\nfn only() {}\n",
            "#[cfg(any(test, antt_flip))]\nfn only() {}\n",
        ):
            with self.subTest(line):
                self.assertEqual(without_tests(line)[0].strip(), "")
        kept = "#[cfg(all(testing, unix))]\nfn kept() {}\n"
        self.assertEqual(without_tests(kept)[0], kept)


class TestsBesideTheTools(unittest.TestCase):
    def check_suite(self, folder, module):
        got = subprocess.run([sys.executable, "-B", "-m", "unittest", module], cwd=ANTT / folder,
                             capture_output=True, text=True, timeout=120)
        self.assertEqual(got.returncode, 0, got.stderr)
        self.assertNotIn("Ran 0 tests in ", got.stderr)

    def test_a_worker_knows_the_names_of_the_library(self):
        self.check_suite("mathlib/tools/port", "test_workers")

    def test_lsp_benchmark_protocol(self):
        self.check_suite("bench/workload", "measure_lsp")


if __name__ == "__main__":
    unittest.main()
