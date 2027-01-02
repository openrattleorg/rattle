# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

"""Tests for `cargo rattle update`: which version each package moves to, which it must
not move to, what is written, and that it writes nothing when it refuses.

The index is a folder that each test fills (`FakeIndex`), with the records that the real
index has. No test opens a connection: the network functions fail the test if called.

Run: python3 -m unittest discover -s tests -v
"""

import hashlib
import json
import socket
import tempfile
import threading
import unittest
import urllib.request
from pathlib import Path
from unittest import mock

from test_cargo_rattle import _cwd, cargo_rattle, run_cargo_rattle
from test_metadata import no_network
from test_vendor import make_archive


def sha_of(name, vers):
    return hashlib.sha256(("%s-%s example archive" % (name, vers)).encode()).hexdigest()


def url_of(name, vers):
    return "https://github.com/someone/%s/releases/download/v%s/%s-%s.zip" % (
        name, vers, name, vers)


def entry(name, vers):
    """The entry of `packages` that the index's record of NAME VERS gives."""
    return {"version": vers, "url": url_of(name, vers), "sha256": sha_of(name, vers)}


class FakeIndex:
    """A folder with package files, as the index repository has them."""

    def __init__(self, folder):
        self.folder = Path(folder)
        (self.folder / "packages").mkdir(parents=True, exist_ok=True)

    def add(self, name, versions, yanked=(), archives=None):
        """`versions` is {version: requires}, in the order they were published. `archives`
        is a folder: the records then name the real archives made there."""
        lines = ['{"t":"owners","github":[{"id":1000001,"login":"someone"}]}']
        for vers, requires in versions.items():
            if archives is None:
                digest = sha_of(name, vers)
            else:
                path = Path(archives) / ("%s-%s.zip" % (name, vers))
                if not path.exists():
                    make_archive(archives, name, vers, requires=requires)
                digest = hashlib.sha256(path.read_bytes()).hexdigest()
            lines.append(json.dumps({
                "t": "version", "vers": vers, "url": url_of(name, vers), "sha256": digest,
                "size": 100, "crates": [name], "requires": requires, "license": "Apache-2.0"},
                separators=(",", ":")))
        for vers in yanked:
            lines.append(json.dumps({"t": "yank", "vers": vers, "reason": "broken"},
                                    separators=(",", ":")))
        path = self.folder / "packages" / name[:2] / (name + ".json")
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")


class UpdateTests(unittest.TestCase):
    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self._tmp.cleanup)
        self.dir = Path(self._tmp.name)
        self.prog = self.dir / "prog"
        self.prog.mkdir()
        self.index = FakeIndex(self.dir / "index")
        self.manifest = self.prog / "Rattle.json"
        self.lock_path = self.prog / "Rattle.lock.json"

    def program(self, packages, **extra):
        self.manifest.write_text(json.dumps(dict(extra, packages=packages), indent=2) + "\n",
                                 encoding="utf-8")

    def run_update(self, *argv, code=0, cwd=None):
        with mock.patch.object(urllib.request, "urlopen", no_network), \
                mock.patch.object(urllib.request, "urlretrieve", no_network), \
                mock.patch.object(socket, "create_connection", no_network), \
                _cwd(cwd or self.prog):
            got, out, err = run_cargo_rattle("update", "--index", str(self.index.folder), *argv)
        self.assertEqual(got, code, out + err)
        return out, err

    def packages(self):
        return json.loads(self.manifest.read_text())["packages"]

    def lock(self):
        return json.loads(self.lock_path.read_text())

    def versions(self):
        return {n: e["version"] for n, e in self.packages().items()}

    def assert_untouched(self, before):
        self.assertEqual(self.manifest.read_text(), before)
        self.assertFalse(self.lock_path.exists())

    # --- which version

    def test_a_package_moves_to_the_newest_version_that_is_compatible(self):
        self.index.add("http", {"0.1.0": {}, "0.1.1": {}, "0.1.5": {}})
        self.program({"http": entry("http", "0.1.0")})
        out, _ = self.run_update()
        self.assertEqual(self.packages()["http"], entry("http", "0.1.5"))
        self.assertIn("updating http 0.1.0 -> 0.1.5", out)
        self.assertEqual(self.lock()["packages"], [{
            "name": "http", "version": "0.1.5", "requires": {},
            "source": {"kind": "url", "url": url_of("http", "0.1.5"),
                       "sha256": sha_of("http", "0.1.5")}}])

    def test_below_one_the_second_number_is_the_bound(self):
        self.index.add("http", {"0.1.0": {}, "0.1.9": {}, "0.2.0": {}})
        self.program({"http": entry("http", "0.1.0")})
        out, _ = self.run_update()
        self.assertEqual(self.versions(), {"http": "0.1.9"})
        self.assertIn("http stays at 0.1.9 (latest: 0.2.0, which is not within bounds)", out)

    def test_from_one_on_the_first_number_is_the_bound(self):
        self.index.add("http", {"1.2.0": {}, "1.9.3": {}, "2.0.0": {}})
        self.program({"http": entry("http", "1.2.0")})
        self.run_update()
        self.assertEqual(self.versions(), {"http": "1.9.3"})

    def test_a_yanked_version_is_not_chosen(self):
        self.index.add("http", {"0.1.0": {}, "0.1.1": {}, "0.1.2": {}}, yanked=["0.1.2"])
        self.program({"http": entry("http", "0.1.0")})
        self.run_update()
        self.assertEqual(self.versions(), {"http": "0.1.1"})

    def test_a_locked_version_that_was_yanked_stays_when_nothing_newer_is_there(self):
        self.index.add("http", {"0.1.0": {}}, yanked=["0.1.0"])
        self.program({"http": entry("http", "0.1.0")})
        out, _ = self.run_update()
        self.assertEqual(self.versions(), {"http": "0.1.0"})
        self.assertIn("nothing to update", out)

    def test_an_older_version_is_never_chosen(self):
        self.index.add("http", {"0.1.0": {}, "0.1.1": {}})
        self.program({"http": entry("http", "0.1.1")})
        self.run_update()
        self.assertEqual(self.versions(), {"http": "0.1.1"})

    def test_a_second_run_changes_nothing(self):
        self.index.add("http", {"0.1.0": {}, "0.1.1": {}})
        self.program({"http": entry("http", "0.1.0")})
        self.run_update()
        first = (self.manifest.read_bytes(), self.lock_path.read_bytes())
        out, _ = self.run_update()
        self.assertEqual((self.manifest.read_bytes(), self.lock_path.read_bytes()), first)
        self.assertIn("nothing to update", out)
        self.assertIn("Rattle.lock.json is unchanged", out)

    def test_the_files_are_written_with_unix_line_ends_and_other_keys_stay(self):
        self.index.add("http", {"0.1.0": {}, "0.1.1": {}})
        self.program({"http": entry("http", "0.1.0")}, requires={"http": "0.1.0"}, note="x")
        self.run_update()
        data = json.loads(self.manifest.read_text())
        self.assertEqual(list(data), ["requires", "note", "packages"])
        self.assertEqual(data["requires"], {"http": "0.1.0"})
        self.assertNotIn(b"\r", self.manifest.read_bytes() + self.lock_path.read_bytes())
        self.assertTrue(self.manifest.read_bytes().endswith(b"}\n"))

    # --- what a version requires

    def test_a_package_that_is_needed_moves_only_as_far_as_it_must(self):
        self.index.add("http", {"0.1.0": {"ascii": "0.2.0"}, "0.1.1": {"ascii": "0.2.1"}})
        self.index.add("ascii", {"0.2.0": {}, "0.2.1": {}, "0.2.5": {}})
        self.program({"http": entry("http", "0.1.0"), "ascii": entry("ascii", "0.2.0")})
        self.run_update("http")
        self.assertEqual(self.versions(), {"http": "0.1.1", "ascii": "0.2.1"})

    def test_a_package_that_is_not_named_stays(self):
        self.index.add("http", {"0.1.0": {}, "0.1.1": {}})
        self.index.add("ascii", {"0.1.0": {}, "0.1.1": {}})
        self.program({"http": entry("http", "0.1.0"), "ascii": entry("ascii", "0.1.0")})
        self.run_update("ascii")
        self.assertEqual(self.versions(), {"http": "0.1.0", "ascii": "0.1.1"})

    def test_without_names_every_package_moves_to_its_newest(self):
        self.index.add("http", {"0.1.0": {"ascii": "0.2.0"}, "0.1.1": {"ascii": "0.2.1"}})
        self.index.add("ascii", {"0.2.0": {}, "0.2.1": {}, "0.2.5": {}})
        self.program({"http": entry("http", "0.1.0"), "ascii": entry("ascii", "0.2.0")})
        self.run_update()
        self.assertEqual(self.versions(), {"http": "0.1.1", "ascii": "0.2.5"})

    def test_recursive_moves_what_the_named_package_needs_to_its_newest(self):
        self.index.add("http", {"0.1.0": {"ascii": "0.2.0"}, "0.1.1": {"ascii": "0.2.1"}})
        self.index.add("ascii", {"0.2.0": {}, "0.2.1": {}, "0.2.5": {}})
        self.index.add("other", {"0.1.0": {}, "0.1.1": {}})
        self.program({"http": entry("http", "0.1.0"), "ascii": entry("ascii", "0.2.0"),
                      "other": entry("other", "0.1.0")})
        self.run_update("http", "--recursive")
        self.assertEqual(self.versions(), {"http": "0.1.1", "ascii": "0.2.5", "other": "0.1.0"})

    def test_a_package_that_nobody_lists_is_added_at_the_least_version_that_meets_the_need(self):
        self.index.add("http", {"0.1.0": {}, "0.1.1": {"ascii": "0.2.0"}})
        self.index.add("ascii", {"0.2.0": {}, "0.2.5": {}})
        self.program({"http": entry("http", "0.1.0")})
        out, _ = self.run_update()
        self.assertEqual(self.packages()["ascii"], entry("ascii", "0.2.0"))
        self.assertIn("adding ascii 0.2.0", out)
        self.assertEqual([p["name"] for p in self.lock()["packages"]], ["ascii", "http"])
        self.assertEqual(self.lock()["packages"][1]["requires"], {"ascii": "0.2.0"})

    def test_what_a_new_package_needs_is_added_too(self):
        self.index.add("http", {"0.1.0": {}, "0.1.1": {"ascii": "0.2.0"}})
        self.index.add("ascii", {"0.2.0": {"core": "0.1.0"}})
        self.index.add("core", {"0.1.0": {}, "0.1.3": {}})
        self.program({"http": entry("http", "0.1.0")})
        self.run_update()
        self.assertEqual(self.versions(), {"http": "0.1.1", "ascii": "0.2.0", "core": "0.1.0"})

    def test_a_version_whose_need_cannot_be_met_is_skipped_for_the_next_older(self):
        # 0.1.2 wants ascii 1.0.0, which is not within the bounds of ascii 0.2.0.
        self.index.add("http", {"0.1.0": {"ascii": "0.2.0"}, "0.1.1": {"ascii": "0.2.0"},
                                "0.1.2": {"ascii": "1.0.0"}})
        self.index.add("ascii", {"0.2.0": {}, "0.2.1": {}, "1.0.0": {}})
        self.program({"http": entry("http", "0.1.0"), "ascii": entry("ascii", "0.2.0")})
        self.run_update()
        self.assertEqual(self.versions(), {"http": "0.1.1", "ascii": "0.2.1"})

    def test_a_version_that_needs_a_fixed_package_to_move_is_skipped(self):
        self.index.add("http", {"0.1.0": {"ascii": "0.1.0"}, "0.1.1": {"ascii": "0.2.0"}})
        (self.dir / "ascii").mkdir()
        make_archive(self.dir / "ascii", "ascii", "0.1.0")
        (self.dir / "ascii" / "Rattle.json").write_text(
            json.dumps({"name": "ascii", "version": "0.1.0", "crates": {"ascii": {"path": "."}}}))
        self.program({"http": entry("http", "0.1.0"),
                      "ascii": {"version": "0.1.0", "path": "../ascii"}})
        self.run_update()
        self.assertEqual(self.packages()["http"]["version"], "0.1.0")

    def test_the_programs_own_requirement_that_cannot_be_met_is_refused(self):
        self.index.add("http", {"0.1.0": {}})
        (self.dir / "ascii").mkdir()
        (self.dir / "ascii" / "Rattle.json").write_text(
            json.dumps({"name": "ascii", "version": "0.1.0", "crates": {"ascii": {"path": "."}}}))
        self.program({"http": entry("http", "0.1.0"),
                      "ascii": {"version": "0.1.0", "path": "../ascii"}},
                     requires={"ascii": "0.2.0"})
        before = self.manifest.read_text()
        _, err = self.run_update(code=1)
        self.assertIn("update-conflict", err)
        self.assertIn("the program requires ascii 0.2.0, and ascii stays at 0.1.0", err)
        self.assert_untouched(before)

    def test_a_required_package_that_the_index_lacks_skips_the_version(self):
        self.index.add("http", {"0.1.0": {}, "0.1.1": {"ghost": "0.1.0"}})
        self.program({"http": entry("http", "0.1.0")})
        self.run_update()
        self.assertEqual(self.versions(), {"http": "0.1.0"})

    def run_update_bounded(self, *argv, code=0, seconds=20):
        """run_update, but a command that does not end fails the test instead of hanging."""
        done = []
        worker = threading.Thread(
            target=lambda: done.append(self.run_update(*argv, code=code)), daemon=True)
        worker.start()
        worker.join(seconds)
        self.assertTrue(done or not worker.is_alive(), "the command did not end")
        self.assertTrue(done, "the command did not end")
        return done[0]

    def test_two_needs_of_incompatible_lines_of_a_new_package_are_refused_and_end(self):
        # The program wants zz 1.2.0 and a fixed package wants zz 2.0.0: no one version
        # of zz, which nobody lists yet, meets both.
        self.index.add("zz", {"1.2.0": {}, "2.0.0": {}})
        (self.dir / "mine").mkdir()
        (self.dir / "mine" / "Rattle.json").write_text(json.dumps({
            "name": "mine", "version": "0.1.0", "requires": {"zz": "2.0.0"},
            "crates": {"mine": {"path": "."}}}))
        self.program({"mine": {"version": "0.1.0", "path": "../mine"}},
                     requires={"zz": "1.2.0"})
        before = self.manifest.read_text()
        _, err = self.run_update_bounded(code=1)
        self.assertIn("update-conflict", err)
        self.assertIn("no version of zz meets that", err)
        self.assert_untouched(before)

    def test_two_packages_that_need_incompatible_lines_of_a_new_one_set_one_aside(self):
        self.index.add("aa", {"0.1.0": {}, "0.1.1": {"zz": "1.2.0"}})
        self.index.add("bb", {"0.1.0": {}, "0.1.1": {"zz": "2.0.0"}})
        self.index.add("zz", {"1.2.0": {}, "2.0.0": {}})
        self.program({"aa": entry("aa", "0.1.0"), "bb": entry("bb", "0.1.0")})
        self.run_update_bounded()
        self.assertEqual(self.versions(), {"aa": "0.1.1", "bb": "0.1.0", "zz": "1.2.0"})

    def test_a_package_that_is_no_longer_needed_stays_and_is_named(self):
        self.index.add("http", {"0.1.0": {"ascii": "0.1.0"}, "0.1.1": {}})
        self.index.add("ascii", {"0.1.0": {}})
        self.program({"http": entry("http", "0.1.0"), "ascii": entry("ascii", "0.1.0")},
                     requires={"http": "0.1.0"})
        out, _ = self.run_update()
        self.assertEqual(self.versions(), {"http": "0.1.1", "ascii": "0.1.0"})
        self.assertIn("note: ascii is no longer required", out)

    def test_a_version_that_was_set_aside_is_not_taken_back_to_meet_a_need(self):
        # X 0.1.2 needs a package that the index lacks, so it is set aside; Y 0.1.1 then
        # needs exactly X 0.1.2, so it is set aside too, and Y 0.1.0 is what is left.
        self.index.add("xx", {"0.1.0": {}, "0.1.1": {}, "0.1.2": {"ghost": "0.1.0"}})
        self.index.add("yy", {"0.1.0": {"xx": "0.1.0"}, "0.1.1": {"xx": "0.1.2"}})
        self.program({"xx": entry("xx", "0.1.0"), "yy": entry("yy", "0.1.0")})
        self.run_update()
        self.assertEqual(self.versions(), {"xx": "0.1.1", "yy": "0.1.0"})

    def test_the_requirements_in_the_lock_are_in_name_order(self):
        self.index.add("http", {"0.1.0": {}, "0.1.1": {"core": "0.1.0", "ascii": "0.2.0"}})
        self.index.add("ascii", {"0.2.0": {}})
        self.index.add("core", {"0.1.0": {}})
        self.program({"http": entry("http", "0.1.0")})
        self.run_update()
        locked = {p["name"]: p for p in self.lock()["packages"]}
        self.assertEqual(list(locked["http"]["requires"]), ["ascii", "core"])

    def test_a_choice_that_does_not_meet_the_requirements_is_never_written(self):
        # Defense in depth: the resolver meets every requirement, so this is reached only
        # by a fault in it, which the test plants.
        self.index.add("http", {"0.1.0": {}, "0.1.1": {}})
        self.program({"http": entry("http", "0.1.1")}, requires={"http": "0.1.1"})
        before = self.manifest.read_text()
        with mock.patch.object(cargo_rattle._Resolver, "run", return_value={"http": "0.1.0"}):
            _, err = self.run_update(code=1)
        self.assertIn("the program requires http 0.1.1, and `packages` lists 0.1.0", err)
        self.assert_untouched(before)

    # --- what is left alone

    def test_a_path_package_is_left_alone(self):
        self.index.add("http", {"0.1.0": {}, "0.1.1": {}})
        (self.dir / "mine").mkdir()
        (self.dir / "mine" / "Rattle.json").write_text(
            json.dumps({"name": "mine", "version": "0.1.0", "crates": {"mine": {"path": "."}}}))
        self.program({"http": entry("http", "0.1.0"),
                      "mine": {"version": "0.1.0", "path": "../mine"}})
        self.run_update()
        self.assertEqual(self.packages()["mine"], {"version": "0.1.0", "path": "../mine"})
        self.assertEqual(self.lock()["packages"][1]["source"], {"kind": "path", "path": "../mine"})

    def test_a_path_package_does_not_ask_the_index(self):
        self.index.add("mine", {"0.1.0": {}, "0.1.1": {}})
        (self.dir / "mine").mkdir()
        (self.dir / "mine" / "Rattle.json").write_text(
            json.dumps({"name": "mine", "version": "0.1.0", "crates": {"mine": {"path": "."}}}))
        self.program({"mine": {"version": "0.1.0", "path": "../mine"}})
        asked = []
        real = cargo_rattle.read_package
        with mock.patch.object(cargo_rattle, "read_package",
                               side_effect=lambda index, name: asked.append(name) or real(
                                   index, name)):
            self.run_update()
        self.assertEqual(asked, [])
        self.assertEqual(self.versions(), {"mine": "0.1.0"})

    def test_a_package_that_the_index_lacks_stays_with_its_reason(self):
        self.index.add("http", {"0.1.0": {}, "0.1.1": {}})
        make_archive(self.dir, "mine", "0.1.0")
        other = {"version": "0.1.0", "url": (self.dir / "mine-0.1.0.zip").as_uri(),
                 "sha256": hashlib.sha256((self.dir / "mine-0.1.0.zip").read_bytes()).hexdigest()}
        self.program({"http": entry("http", "0.1.0"), "mine": other})
        out, _ = self.run_update()
        self.assertEqual(self.packages()["mine"], other)
        self.assertIn("mine stays at 0.1.0 (not in the index)", out)

    def test_an_entry_whose_hash_is_not_the_indexs_is_not_moved(self):
        self.index.add("http", {"0.1.0": {}, "0.1.1": {}})
        make_archive(self.dir, "http", "0.1.0")
        other = dict(entry("http", "0.1.0"), sha256="0" * 64)
        self.program({"http": other})
        _, err = self.run_update(code=1)
        self.assertIn("what it requires is not known", err)

    def test_the_old_lock_is_not_believed_for_another_version(self):
        self.index.add("http", {"0.1.0": {}, "0.1.1": {}})
        other = dict(entry("http", "0.1.1"), sha256="0" * 64)
        self.program({"http": other})
        self.lock_path.write_text(json.dumps({
            "format_version": 1, "requires": {}, "packages": [{
                "name": "http", "version": "0.1.0", "requires": {},
                "source": {"kind": "url", "url": other["url"], "sha256": other["sha256"]}}]}))
        _, err = self.run_update(code=1)
        self.assertIn("what it requires is not known", err)

    def test_an_entry_whose_hash_is_not_the_indexs_keeps_what_the_old_lock_says(self):
        self.index.add("http", {"0.1.0": {}, "0.1.1": {}})
        other = dict(entry("http", "0.1.0"), sha256="0" * 64)
        self.program({"http": other})
        self.lock_path.write_text(json.dumps({
            "format_version": 1, "requires": {}, "packages": [{
                "name": "http", "version": "0.1.0", "requires": {},
                "source": {"kind": "url", "url": other["url"], "sha256": other["sha256"]}}]}))
        out, _ = self.run_update()
        self.assertEqual(self.packages()["http"], other)
        self.assertIn("http stays at 0.1.0 (its sha256 is not the index's for this version)", out)

    # --- the options

    def test_precise_sets_one_version_even_an_older_one(self):
        self.index.add("http", {"0.1.0": {}, "0.1.1": {}, "0.1.2": {}})
        self.program({"http": entry("http", "0.1.2")})
        self.run_update("http", "--precise", "0.1.0")
        self.assertEqual(self.versions(), {"http": "0.1.0"})

    def test_precise_takes_a_yanked_version_with_a_warning(self):
        self.index.add("http", {"0.1.0": {}, "0.1.1": {}}, yanked=["0.1.1"])
        self.program({"http": entry("http", "0.1.0")})
        out, _ = self.run_update("http", "--precise", "0.1.1")
        self.assertEqual(self.versions(), {"http": "0.1.1"})
        self.assertIn("warning: http 0.1.1 is yanked", out)

    def test_precise_refuses_a_version_the_index_does_not_have(self):
        self.index.add("http", {"0.1.0": {}})
        self.program({"http": entry("http", "0.1.0")})
        before = self.manifest.read_text()
        _, err = self.run_update("http", "--precise", "0.1.7", code=1)
        self.assertIn("the index has no version 0.1.7 of http", err)
        self.assert_untouched(before)

    def test_precise_refuses_another_first_number(self):
        self.index.add("http", {"0.1.0": {}, "0.2.0": {}})
        self.program({"http": entry("http", "0.1.0")})
        _, err = self.run_update("http", "--precise", "0.2.0", code=1)
        self.assertIn("is not compatible with 0.1.0", err)

    def test_precise_below_what_a_requirement_needs_is_refused(self):
        self.index.add("http", {"0.1.0": {}, "0.1.1": {}})
        self.program({"http": entry("http", "0.1.1")}, requires={"http": "0.1.1"})
        before = self.manifest.read_text()
        _, err = self.run_update("http", "--precise", "0.1.0", code=1)
        self.assertIn("the program requires http 0.1.1, and http stays at 0.1.0", err)
        self.assert_untouched(before)

    def test_precise_needs_exactly_one_name_and_no_recursive(self):
        self.index.add("http", {"0.1.0": {}, "0.1.1": {}})
        self.program({"http": entry("http", "0.1.0")})
        self.run_update("--precise", "0.1.1", code=1)
        self.run_update("http", "http2", "--precise", "0.1.1", code=1)
        _, err = self.run_update("http", "--precise", "0.1.1", "--recursive", code=1)
        self.assertIn("--precise needs exactly one NAME", err)

    def test_recursive_needs_a_name(self):
        self.program({})
        _, err = self.run_update("--recursive", code=1)
        self.assertIn("--recursive needs at least one NAME", err)

    def test_dry_run_says_what_would_change_and_writes_nothing(self):
        self.index.add("http", {"0.1.0": {}, "0.1.1": {}})
        self.program({"http": entry("http", "0.1.0")})
        before = self.manifest.read_text()
        out, _ = self.run_update("--dry-run")
        self.assertIn("updating http 0.1.0 -> 0.1.1", out)
        self.assertIn("not writing Rattle.json or Rattle.lock.json, because of --dry-run", out)
        self.assert_untouched(before)

    def test_a_name_that_is_not_in_packages_is_refused(self):
        self.index.add("http", {"0.1.0": {}})
        self.program({"http": entry("http", "0.1.0")})
        _, err = self.run_update("ghost", code=1)
        self.assertIn("ghost is not in the `packages` of Rattle.json", err)

    def test_a_named_path_package_is_reported_and_not_changed(self):
        (self.dir / "mine").mkdir()
        (self.dir / "mine" / "Rattle.json").write_text(
            json.dumps({"name": "mine", "version": "0.1.0", "crates": {"mine": {"path": "."}}}))
        self.program({"mine": {"version": "0.1.0", "path": "../mine"}})
        out, _ = self.run_update("mine")
        self.assertIn("mine stays at 0.1.0 (a path dependency)", out)

    def test_precise_on_a_path_package_is_refused(self):
        (self.dir / "mine").mkdir()
        (self.dir / "mine" / "Rattle.json").write_text(
            json.dumps({"name": "mine", "version": "0.1.0", "crates": {"mine": {"path": "."}}}))
        self.program({"mine": {"version": "0.1.0", "path": "../mine"}})
        _, err = self.run_update("mine", "--precise", "0.1.0", code=1)
        self.assertIn("mine cannot be set to a version: a path dependency", err)

    def test_manifest_path_names_the_file_and_the_folder_may_be_elsewhere(self):
        self.index.add("http", {"0.1.0": {}, "0.1.1": {}})
        self.program({"http": entry("http", "0.1.0")})
        self.run_update("--manifest-path", str(self.manifest), cwd=self.dir)
        self.assertEqual(self.versions(), {"http": "0.1.1"})
        self.assertTrue(self.lock_path.is_file())

    def test_a_manifest_path_that_is_not_a_rattle_json_is_refused(self):
        self.program({})
        _, err = self.run_update("--manifest-path", str(self.prog / "Other.json"), code=1)
        self.assertIn("--manifest-path has to be a Rattle.json that exists", err)

    def test_a_folder_with_no_rattle_json_is_refused(self):
        _, err = self.run_update(code=1)
        self.assertIn("there is no Rattle.json in this folder", err)

    # --- the index

    def test_a_record_with_a_url_the_index_would_not_take_is_refused(self):
        self.index.add("http", {"0.1.0": {}, "0.1.1": {}})
        path = self.index.folder / "packages" / "ht" / "http.json"
        path.write_text(path.read_text().replace("https://github.com", "http://github.com"))
        self.program({"http": entry("http", "0.1.0")})
        before = self.manifest.read_text()
        _, err = self.run_update(code=1)
        self.assertIn("index-invalid", err)
        self.assert_untouched(before)

    def test_a_package_file_that_is_not_valid_is_refused_and_nothing_is_written(self):
        self.index.add("http", {"0.1.0": {}})
        (self.index.folder / "packages" / "ht" / "http.json").write_text("not json\n")
        self.program({"http": entry("http", "0.1.0")})
        before = self.manifest.read_text()
        _, err = self.run_update(code=1)
        self.assertIn("index-invalid", err)
        self.assert_untouched(before)

    def test_an_address_that_is_not_https_is_refused(self):
        self.program({})
        with _cwd(self.prog):
            code, _, err = run_cargo_rattle("update", "--index", "http://example.org/")
        self.assertEqual(code, 1)
        self.assertIn("dl-scheme", err)

    # --- the lock file is the one that `lock` writes

    def test_the_lock_it_writes_is_the_one_that_lock_checks_against_the_archives(self):
        archives = self.dir / "archives"
        archives.mkdir()
        self.index.add("http", {"0.1.0": {"ascii": "0.2.0"}, "0.1.1": {"ascii": "0.2.1"}},
                       archives=archives)
        self.index.add("ascii", {"0.2.0": {}, "0.2.1": {}}, archives=archives)
        digest = hashlib.sha256((archives / "http-0.1.0.zip").read_bytes()).hexdigest()
        digest_ascii = hashlib.sha256((archives / "ascii-0.2.0.zip").read_bytes()).hexdigest()
        self.program({"http": dict(entry("http", "0.1.0"), sha256=digest),
                      "ascii": dict(entry("ascii", "0.2.0"), sha256=digest_ascii)},
                     requires={"http": "0.1.0"})
        self.run_update()
        self.assertEqual(self.versions(), {"http": "0.1.1", "ascii": "0.2.1"})
        with _cwd(self.prog):
            code, out, err = run_cargo_rattle("lock", "--locked", "--archives", str(archives))
        self.assertEqual(code, 0, out + err)
        self.assertIn("up to date", out)


if __name__ == "__main__":
    unittest.main()
