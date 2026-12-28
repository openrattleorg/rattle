"""Tests for first_proof.py's matching; the antt runs themselves are in antt.yml and macos-build.yml."""
import json
import tempfile
import unittest
from pathlib import Path

import first_proof as F


class Matching(unittest.TestCase):
    def test_windows_mount_is_valid_json(self):
        with tempfile.TemporaryDirectory() as tmp:
            project = Path(tmp) / "antt-project.json"
            project.write_bytes((F.PROJECT / project.name).read_bytes())
            path = r"C:\Users\dev\my project\antt\lib"
            F.mount_library(project, path)
            config = json.loads(project.read_text(encoding="utf-8"))
            self.assertEqual(config["mounts"]["std"], path)
            self.assertEqual(config["name"], "first")

    def test_timing_matches_any_time(self):
        self.assertEqual(F.missing(["x: done in 0.02 s"], "x: done in 13.5 s\n"), [])

    def test_ellipsis_matches_a_prefix_only(self):
        self.assertEqual(F.missing(["a, b; …"], "a, b; c d\n"), [])
        self.assertEqual(F.missing(["a, b; …"], "a, c; b\n"), ["a, b; …"])

    def test_a_changed_line_is_missing(self):
        self.assertEqual(F.missing(["4 admitted"], "3 admitted\n"), ["4 admitted"])

    def test_the_doc_has_every_section(self):
        text = F.DOC.read_text(encoding="utf-8")
        for heading, *_ in F.CASES:
            self.assertTrue(F.shown_output(text, heading), heading)
        self.assertEqual(F.blocks(text, "## 2.")[0], (F.PROJECT / F.LIB).read_text(encoding="utf-8").splitlines())


if __name__ == "__main__":
    unittest.main()
