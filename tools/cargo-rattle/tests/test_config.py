# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

"""Tests for `.rattle/config.toml`: which files count, what each key does, what is refused,
and that `--submit` never sends the package of another registry to the public index.

Run: python3 -m unittest discover -s tests -v
"""

import json
import os
import tempfile
import unittest
from pathlib import Path
from unittest import mock

from test_cargo_rattle import _cwd, cargo_rattle, run_cargo_rattle
from test_update import FakeIndex


class ConfigTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.top = Path(tmp.name).resolve()
        self.home = self.top / "home"
        self.dir = self.top / "work" / "program"
        self.home.mkdir()
        self.dir.mkdir(parents=True)
        home = mock.patch.object(cargo_rattle, "_home", lambda: self.home)
        home.start()
        self.addCleanup(home.stop)

    def config(self, folder, text):
        (folder / ".rattle").mkdir(exist_ok=True)
        (folder / ".rattle" / "config.toml").write_text(text, encoding="utf-8")

    def index(self, folder, name):
        FakeIndex(folder).add(name, {"0.1.0": {}})

    def run_in(self, *argv, code=0):
        with _cwd(self.dir):
            got, out, err = run_cargo_rattle(*argv)
        self.assertEqual(got, code, out + err)
        return out, err

    def refused(self, *argv, words):
        out, err = self.run_in(*argv, code=1)
        for word in words:
            self.assertIn(word, err)
        return out

    # --- registries

    def test_a_registry_is_read_from_the_folder_beside_its_settings(self):
        self.index(self.dir.parent / "private", "secret")
        self.config(self.dir.parent, '[registries.mine]\nindex = "private"\n')
        out, err = self.run_in("search", "--registry", "mine")
        self.assertEqual(out, 'secret = "0.1.0"\n')
        self.assertEqual(err, "")

    def test_the_default_registry_is_used_and_index_beats_it(self):
        self.index(self.top / "one", "one")
        self.index(self.top / "two", "two")
        self.config(self.dir, '[registry]\ndefault = "one"\n[registries.one]\nindex = "%s"\n'
                    % (self.top / "one").as_posix())
        self.assertIn("one =", self.run_in("search")[0])
        self.assertIn("two =", self.run_in("search", "--index", str(self.top / "two"))[0])

    def test_with_no_settings_each_command_asks_the_public_index(self):
        asked = []

        def source(where):
            asked.append(where)
            raise SystemExit(0)

        with mock.patch.object(cargo_rattle, "IndexSource", source):
            self.run_in("search")
            self.run_in("yank", "http", "0.1.0", "broken", "--owner", "1=me")
        self.assertEqual(asked, [cargo_rattle.SEARCH_INDEX, cargo_rattle.INDEX])

    def test_the_nearest_file_wins_key_by_key_and_home_is_last(self):
        self.config(self.home, '[alias]\na = "home"\nb = "home"\nc = "home"\n')
        self.config(self.dir.parent, '[alias]\na = "above"\nb = "above"\n')
        self.config(self.dir, '[alias]\na = "here"\n')
        got = cargo_rattle.read_config(self.dir, self.home)["alias"]
        self.assertEqual(got, {"a": ["here"], "b": ["above"], "c": ["home"]})

    def test_a_home_above_the_folder_is_read_once(self):
        self.config(self.top, "")
        self.assertEqual(cargo_rattle.config_files(self.dir, self.top),
                         [self.top / ".rattle" / "config.toml"])

    def test_a_registry_that_no_file_names(self):
        self.config(self.dir, '[registries.mine]\nindex = "x"\n')
        self.refused("search", "--registry", "other", words=['no registry "other"', "mine"])

    def test_a_default_that_no_file_names(self):
        self.config(self.dir, '[registry]\ndefault = "gone"\n')
        self.refused("search", words=['no registry "gone"', "none"])

    def test_index_and_registry_together(self):
        self.refused("search", "--index", "x", "--registry", "y",
                     words=["cannot be used together"])

    def test_submit_is_refused_for_another_registry_before_anything_happens(self):
        self.index(self.dir / "private", "secret")
        self.config(self.dir, '[registry]\ndefault = "mine"\n'
                              '[registries.mine]\nindex = "private"\n')

        def never(*_a, **_k):
            raise AssertionError("something was asked or sent")

        with mock.patch.object(cargo_rattle, "run_gh", never), \
                mock.patch.object(cargo_rattle, "fetch", never), \
                mock.patch.object(cargo_rattle, "IndexSource", never):
            for argv in (["publish"], ["yank", "secret", "0.1.0", "broken"],
                         ["unyank", "secret", "0.1.0"]):
                for flag in ([], ["--registry", "mine"]):
                    with self.subTest(argv=argv, flag=flag):
                        self.refused(*argv, *flag, "--submit",
                                     words=["--submit opens a pull request on", '"mine"',
                                            "Nothing was sent"])
        self.assertEqual(sorted(os.listdir(self.dir)), [".rattle", "private"])

    # --- aliases

    def test_an_alias_as_a_text_and_as_a_list_keeps_what_follows_it(self):
        self.index(self.dir / "private", "http")
        self.config(self.dir, '[registries.mine]\nindex = "private"\n[alias]\n'
                              's = "search --registry mine"\nt = ["s", "--limit", "5"]\n')
        self.assertEqual(self.run_in("s", "http")[0], 'http = "0.1.0"\n')
        self.assertEqual(self.run_in("t", "http")[0], 'http = "0.1.0"\n')
        self.assertIn("no package matches", self.run_in("t", "json")[1])

    def test_a_command_is_never_replaced(self):
        self.assertEqual(cargo_rattle.expand_alias(["search", "x"], {"search"},
                                                   {"search": ["yank"]}), ["search", "x"])

    def test_an_alias_that_goes_round(self):
        self.config(self.dir, '[alias]\na = "b"\nb = "a"\n')
        self.refused("a", words=["never ends in a command", "a -> b -> a"])

    def test_an_alias_of_no_command_is_the_usual_error(self):
        self.config(self.dir, '[alias]\na = "nothing"\n')
        self.assertIn("nothing", self.run_in("a", code=2)[1])

    def test_an_alias_of_a_project_stays_in_the_project(self):
        kept = self.top / "kept"
        kept.mkdir()
        (self.dir / "Rattle.json").write_text('{"packages": {}}', encoding="utf-8")
        for words in (["clean", "--target-dir", "../../kept"], ["clean", "--target-dir=../../kept"],
                      ["clean", "--target-d", str(kept)], ["vendor", str(kept)],
                      ["clean", "--target-dir", "a/../../../kept"], ["new", "~/x"],
                      ["new", "C:x"], ["new", "\\\\server\\x"],
                      ["build", "--compiler", "here"], ["build", "--comp=here"],
                      ["publish", "--submit"], ["publish", "--sub"],
                      ["toolchain", "link", "x", "here"], ["install", "x"], ["uninstall", "x"]):
            with self.subTest(words=words):
                self.config(self.dir, "[alias]\nb = %s\n" % json.dumps(words))
                self.refused("b", words=["the alias `b` of", "home folder"])
                self.assertTrue(kept.is_dir())

    def test_an_alias_of_a_project_through_one_of_the_home_folder(self):
        self.config(self.home, '[alias]\nmine = "theirs"\n')
        self.config(self.dir, '[alias]\ntheirs = "clean --target-dir ../../kept"\n')
        self.refused("mine", words=["the alias `theirs` of"])

    def test_an_alias_of_the_home_folder_is_the_users_own(self):
        kept = self.top / "kept"
        kept.mkdir()
        (self.dir / "Rattle.json").write_text('{"packages": {}}', encoding="utf-8")
        self.config(self.home, "[alias]\nb = %s\n" % json.dumps(["clean", "--target-dir", str(kept)]))
        self.run_in("b")
        self.assertFalse(kept.exists())

    def test_an_alias_of_a_project_may_name_a_place_in_it_and_the_user_any(self):
        (self.dir / "Rattle.json").write_text('{"packages": {}}', encoding="utf-8")
        self.config(self.dir, '[alias]\nb = "clean --target-dir out"\nc = "clean"\n')
        for folder, argv in ((self.dir / "out", ["b"]),
                             (self.top / "kept", ["c", "--target-dir", str(self.top / "kept")])):
            folder.mkdir()
            self.run_in(*argv)
            self.assertFalse(folder.exists())

    # --- the file itself

    def test_wrong_files_are_refused_with_their_path(self):
        for text, word in (("[alias", "TOML"), ("alias = 1", "`alias`"),
                           ("[alias]\na = 1", "`alias.a`"), ("[alias]\na = []", "`alias.a`"),
                           ('[alias]\na = ""', "`alias.a`"), ("[alias]\na = [1]", "`alias.a`"),
                           ("[registries]\nm = 1", "`registries.m`"),
                           ("[registries.m]\n", "`registries.m`"),
                           ("[registries.m]\nindex = 1", "`registries.m`"),
                           ("[registry]\ndefault = 1", "`registry.default`")):
            with self.subTest(text=text):
                self.config(self.dir, text)
                self.refused("search", words=[word, str(Path(".rattle") / "config.toml")])

    def test_an_unknown_key_is_a_warning(self):
        self.index(self.dir / "private", "http")
        self.config(self.dir, '[build]\njobs = 1\n[registry]\ntoken = "x"\ndefault = "m"\n'
                              '[registries.m]\nindex = "private"\nextra = 1\n')
        out, err = self.run_in("search")
        self.assertEqual(out, 'http = "0.1.0"\n')
        for key in ("build", "registry.token", "registries.m.extra"):
            self.assertIn('warning: unused key "%s"' % key, err)


if __name__ == "__main__":
    unittest.main()
