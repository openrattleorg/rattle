# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

"""Tests for two refusals that a person meets first: a folder that is not a program (no
Rattle.json), and an `--index` that is not there. Each says what is wrong and what to do, and
neither is worded as if another file were missing.

Run: python3 -m unittest discover -s tests -v
"""

import tempfile
import unittest
from pathlib import Path

from test_cargo_rattle import _cwd, make_package, run_cargo_rattle


class MessageTests(unittest.TestCase):
    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self._tmp.cleanup)
        self.dir = Path(self._tmp.name)
        self.empty = self.dir / "empty"
        self.empty.mkdir()
        self.gone = self.dir / "no-such-index"

    def run_in(self, folder, *argv, code=1):
        with _cwd(folder):
            got, out, err = run_cargo_rattle(*argv)
        self.assertEqual(got, code, out + err)
        return out, err

    # --- no Rattle.json

    def test_update_and_vendor_in_a_folder_without_rattle_json_say_so(self):
        for argv in (("update", "--index", str(self.dir)), ("vendor",)):
            with self.subTest(command=argv[0]):
                _, err = self.run_in(self.empty, *argv)
                self.assertIn("there is no Rattle.json in this folder", err)
                self.assertIn("--manifest-path", err)
        self.assertEqual(list(self.empty.iterdir()), [])

    def test_a_manifest_path_that_does_not_exist_keeps_its_own_message(self):
        _, err = self.run_in(self.empty, "vendor", "--manifest-path", "Other.json")
        self.assertIn("--manifest-path has to be a Rattle.json that exists, not Other.json", err)

    def test_pack_in_a_folder_without_a_manifest_does_not_name_a_command_that_is_not_there(self):
        _, err = self.run_in(self.empty, "pack")
        self.assertIn("no Rattle.json and no rattle.toml", err)
        self.assertNotIn("cargo rattle new", err)

    # --- an index that is not there

    def test_an_index_folder_that_is_not_there_is_refused_by_every_command_that_reads_it(self):
        package = make_package(self.dir / "pkg")
        (self.dir / "prog").mkdir()
        (self.dir / "prog" / "Rattle.json").write_text('{"packages": {}}\n', encoding="utf-8")
        cases = (
            (self.dir / "prog", ("search", "tiny")),
            (self.dir / "prog", ("update", "--dry-run")),
            (package, ("publish", "--url", "https://github.com/a/b/releases/download/v0.1.0/"
                       "demo-0.1.0.zip", "--license", "MIT", "--owner", "1=a")),
            (self.dir / "prog", ("yank", "demo", "0.1.0", "why", "--owner", "1=a")),
        )
        for folder, argv in cases:
            with self.subTest(argv=argv[0]):
                _, err = self.run_in(folder, *argv, "--index", str(self.gone))
                self.assertIn("refused (index-missing)", err)
                self.assertIn("is not a folder", err)
                self.assertNotIn("reserved.txt", err)
        self.assertFalse(self.gone.exists())

    def test_an_index_folder_with_no_packages_yet_is_still_an_index(self):
        index = self.dir / "index"
        index.mkdir()
        out, err = self.run_in(self.empty, "search", "--index", str(index), code=0)
        self.assertIn("no package matches anything", err)


if __name__ == "__main__":
    unittest.main()
