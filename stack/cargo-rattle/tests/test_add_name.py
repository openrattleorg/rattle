# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

"""Tests for `cargo rattle add NAME`: the entry comes from the index's record, the newest version
that is not yanked unless one is named, and a refusal writes nothing. No test opens a connection.

Run: python3 -m unittest discover -s tests -v
"""

import json
import socket
import tempfile
import unittest
import urllib.request
from pathlib import Path
from unittest import mock

from test_cargo_rattle import _cwd, run_cargo_rattle
from test_metadata import no_network
from test_update import FakeIndex, entry


class AddByNameTests(unittest.TestCase):
    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self._tmp.cleanup)
        self.dir = Path(self._tmp.name)
        self.prog = self.dir / "prog"
        self.prog.mkdir()
        self.index = FakeIndex(self.dir / "index")
        self.manifest = self.prog / "Rattle.json"

    def run_add(self, *argv, code=0):
        with mock.patch.object(urllib.request, "urlopen", no_network), \
                mock.patch.object(urllib.request, "urlretrieve", no_network), \
                mock.patch.object(socket, "create_connection", no_network), \
                _cwd(self.prog):
            got, out, err = run_cargo_rattle("add", *argv, "--index", str(self.index.folder))
        self.assertEqual(got, code, out + err)
        return out, err

    def packages(self):
        return json.loads(self.manifest.read_text())["packages"]

    def test_a_name_gets_the_newest_version_that_is_not_yanked(self):
        self.index.add("tiny", {"0.1.0": {}, "0.1.1": {}, "0.1.2": {}}, yanked=["0.1.2"])
        self.run_add("tiny")
        self.assertEqual(self.packages(), {"tiny": entry("tiny", "0.1.1")})

    def test_versions_are_compared_as_numbers_not_as_text(self):
        self.index.add("tiny", {"0.2.0": {}, "0.10.0": {}})
        self.run_add("tiny")
        self.assertEqual(self.packages()["tiny"]["version"], "0.10.0")

    def test_a_named_version_is_taken_as_it_is(self):
        self.index.add("tiny", {"0.1.0": {}, "0.1.1": {}})
        self.run_add("tiny@0.1.0")
        self.assertEqual(self.packages(), {"tiny": entry("tiny", "0.1.0")})

    def test_a_yanked_version_that_is_named_is_added_with_a_warning(self):
        self.index.add("tiny", {"0.1.0": {}, "0.1.1": {}}, yanked=["0.1.0"])
        out, _ = self.run_add("tiny@0.1.0")
        self.assertIn("yanked", out)
        self.assertEqual(self.packages()["tiny"]["version"], "0.1.0")

    def test_other_entries_stay_and_the_manifest_keeps_its_other_keys(self):
        self.index.add("tiny", {"0.1.0": {}})
        self.manifest.write_text(json.dumps({"requires": {}, "packages": {
            "other": {"version": "1.0.0", "path": "../other"}}}), encoding="utf-8")
        self.run_add("tiny")
        data = json.loads(self.manifest.read_text())
        self.assertEqual(data["packages"]["other"], {"version": "1.0.0", "path": "../other"})
        self.assertEqual(data["packages"]["tiny"], entry("tiny", "0.1.0"))
        self.assertEqual(data["requires"], {})
        self.assertNotIn(b"\r", self.manifest.read_bytes())

    def test_a_package_that_the_index_lacks_is_refused_and_nothing_is_written(self):
        self.index.add("tiny", {"0.1.0": {}})
        _, err = self.run_add("nosuch", code=1)
        self.assertIn("add-unknown", err)
        self.assertIn("nosuch", err)
        self.assertFalse(self.manifest.exists())

    def test_a_version_that_the_index_lacks_is_refused_and_names_the_versions(self):
        self.index.add("tiny", {"0.1.0": {}, "0.1.1": {}})
        _, err = self.run_add("tiny@9.9.9", code=1)
        self.assertIn("9.9.9", err)
        self.assertIn("0.1.0, 0.1.1", err)
        self.assertFalse(self.manifest.exists())

    def test_a_package_with_every_version_yanked_is_refused(self):
        self.index.add("tiny", {"0.1.0": {}}, yanked=["0.1.0"])
        _, err = self.run_add("tiny", code=1)
        self.assertIn("add-yanked", err)
        self.assertFalse(self.manifest.exists())

    def test_what_is_not_a_url_or_a_name_is_refused_and_nothing_is_written(self):
        self.index.add("tiny", {"0.1.0": {}})
        for text in ("Tiny", "tiny-text", "tiny@1.0", "tiny@", "http://example.org/t.zip",
                     "../tiny", "ftp://x/y.zip", ""):
            with self.subTest(text=text):
                _, err = self.run_add(text, code=1)
                self.assertIn("add takes", err)
                self.assertFalse(self.manifest.exists())

    def test_a_requirement_is_named_in_a_note(self):
        self.index.add("tiny", {"0.1.0": {"core": "0.1.0"}})
        out, _ = self.run_add("tiny")
        self.assertIn("core 0.1.0", out)


if __name__ == "__main__":
    unittest.main()
