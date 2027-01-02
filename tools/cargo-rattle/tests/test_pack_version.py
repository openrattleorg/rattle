# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

"""Tests for the name and version that `cargo rattle pack` takes from a manifest. They become the
file name of the archive, so a form that is not a name or a version is refused before anything
is written, with a message and not a traceback.

Run: python3 -m unittest discover -s tests -v
"""

import json
import tempfile
import unittest
from pathlib import Path

from test_cargo_rattle import _cwd, run_cargo_rattle


class PackVersionTests(unittest.TestCase):
    def pack(self, **manifest):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            folder = root / "pkg"
            (folder / "src").mkdir(parents=True)
            (folder / "src" / "lib.rt").write_text("pub fn f() -> u32 { 1 }\n", encoding="utf-8")
            body = {"name": "demo", "version": "0.1.0", "crates": {"demo": {"path": "."}}}
            body.update(manifest)
            (folder / "Rattle.json").write_text(json.dumps(body), encoding="utf-8")
            with _cwd(folder):
                code, out, err = run_cargo_rattle("pack")
            written = sorted(p.relative_to(root).as_posix() for p in root.rglob("*.zip"))
            return code, out, err, written

    def test_a_version_of_three_numbers_is_packed(self):
        code, _, err, written = self.pack(version="10.20.30")
        self.assertEqual(code, 0, err)
        self.assertEqual(written, ["pkg/demo-10.20.30.zip"])

    def test_a_version_that_is_not_three_numbers_is_refused_and_nothing_is_written(self):
        for version in ("../../x", "0.1.0/../../x", "0.1.0\\x", "0.1.0\n", " 0.1.0", "0.1.0 ",
                        "0.1\x00.0", "\u0661.0.0"):
            with self.subTest(version=version):
                code, _, err, written = self.pack(version=version)
                self.assertEqual(code, 1, err)
                self.assertIn("is not a version", err)
                self.assertEqual(written, [])

    def test_a_name_with_a_newline_at_its_end_is_refused(self):
        # `$` in a pattern matches before a final newline; the name would be a file name.
        code, _, err, written = self.pack(name="demo\n")
        self.assertEqual(code, 1, err)
        self.assertIn("not a package name", err)
        self.assertEqual(written, [])

    def test_a_name_or_version_that_is_not_text_is_refused(self):
        for key, value in (("name", 5), ("name", ["demo"]), ("version", 1), ("version", ["0.1.0"])):
            with self.subTest(key=key, value=value):
                code, _, err, written = self.pack(**{key: value})
                self.assertEqual(code, 1, err)
                self.assertIn("both as texts", err)
                self.assertEqual(written, [])


if __name__ == "__main__":
    unittest.main()
