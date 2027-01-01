# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

"""Tests for `cargo rattle clean`.

All tests run cross-platform without needing Bazel or the compiled `rattle` binary.

Run: python3 -m unittest discover -s tests -p "test_clean.py" -v
"""

import os
import stat
import tempfile
import unittest
from pathlib import Path

from test_cargo_rattle import _cwd, run_cargo_rattle


class CleanTests(unittest.TestCase):
    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self._tmp.cleanup)
        self.base = Path(self._tmp.name).resolve()
        self.pkg = self.base / "demo"
        self.pkg.mkdir()
        (self.pkg / "Rattle.json").write_text('{"name":"demo","version":"0.1.0","crates":{}}\n',
                                             encoding="utf-8")
        for sub, content in (("rattle-bench/a.bin", b"12345"), ("rattle-fuzz/b.bin", b"123456"),
                             ("rattle-run/demo.bin", b"1234")):
            f = self.pkg / "target" / sub
            f.parent.mkdir(parents=True, exist_ok=True)
            f.write_bytes(content)

    def files(self):
        return sorted(p for p in (self.pkg / "target").rglob("*") if p.is_file())

    def test_a_dry_run_counts_and_removes_nothing(self):
        before = self.files()
        with _cwd(self.pkg):
            code, out, err = run_cargo_rattle("clean", "--dry-run")
        self.assertEqual(code, 0, out + err)
        self.assertIn("     Summary 3 files, 15B total\n", err)
        self.assertIn("no files deleted due to --dry-run", err)
        self.assertEqual(self.files(), before)

        with _cwd(self.pkg):
            code, _, err = run_cargo_rattle("clean", "--release", "--dry-run")
        self.assertEqual((code, "Summary 0 files" in err), (0, True), err)
        self.assertEqual(self.files(), before)

    def test_a_dry_run_keeps_a_target_that_is_a_link(self):
        kept = self.base / "kept"
        (self.pkg / "target").rename(kept)
        try:
            (self.pkg / "target").symlink_to(kept, target_is_directory=True)
        except OSError:
            self.skipTest("no right to make a symbolic link here")
        with _cwd(self.pkg):
            code, _, err = run_cargo_rattle("clean", "--dry-run")
        self.assertEqual(code, 0, err)
        self.assertTrue((self.pkg / "target").is_symlink())

    def test_a_read_only_file_goes_too(self):
        os.chmod(self.pkg / "target" / "rattle-run" / "demo.bin", stat.S_IREAD)
        with _cwd(self.base):
            code, out, err = run_cargo_rattle(
                "clean", "--manifest-path", str(self.pkg / "Rattle.json"))
        self.assertEqual(code, 0, out + err)
        self.assertIn("Removed 3 files, 15B total", err)
        self.assertFalse((self.pkg / "target").exists())


if __name__ == "__main__":
    unittest.main()
