# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

"""Tests for `cargo rattle tree`: the drawing, the (*) mark, and the leaf for a
dependency whose own manifest is not on this machine. No connection is opened.

Run: python3 -m unittest discover -s tests -v
"""

import json
import tempfile
import unittest
from pathlib import Path

from test_cargo_rattle import cargo_rattle, run_cargo_rattle
from test_metadata import entry, write_archive, write_program


class TreeTests(unittest.TestCase):
    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self._tmp.cleanup)
        self.dir = Path(self._tmp.name)
        self.prog = self.dir / "prog"
        self.prog.mkdir()
        self.cache = self.dir / "cache"
        self.cache.mkdir()

    def archive(self, name, version, requires=None):
        """Put an archive in the cache; return the program's entry for it."""
        _, digest = write_archive(self.cache, name, version, requires)
        return entry(version, digest, name)

    def tree(self, *argv):
        code, out, err = run_cargo_rattle("tree", str(self.prog), "--archives",
                                          str(self.cache), "--charset", "utf8", *argv)
        self.assertEqual(code, 0, err)
        return out.splitlines()[1:]  # the first line holds the folder

    def test_the_tree_is_drawn_like_cargo_tree(self):
        write_program(self.prog, {
            "app": self.archive("app", "1.0.0", {"core": "0.1.0", "web": "0.2.0"}),
            "web": self.archive("web", "0.2.0", {"core": "0.1.0"}),
            "core": self.archive("core", "0.1.0"),
            "tool": self.archive("tool", "0.1.0", {"core": "0.1.0"})},
            requires={"app": "1.0.0", "tool": "0.1.0"})
        self.assertEqual(self.tree(), [
            "├── app v1.0.0",
            "│   ├── core v0.1.0",
            "│   └── web v0.2.0",
            "│       └── core v0.1.0",
            "└── tool v0.1.0",
            "    └── core v0.1.0",
        ])

    def test_a_package_shown_before_is_marked_and_not_opened_again(self):
        write_program(self.prog, {
            "app": self.archive("app", "1.0.0", {"web": "0.2.0", "util": "0.1.0"}),
            "web": self.archive("web", "0.2.0", {"util": "0.1.0"}),
            "util": self.archive("util", "0.1.0", {"core": "0.1.0"}),
            "core": self.archive("core", "0.1.0")}, requires={"app": "1.0.0"})
        self.assertEqual(self.tree(), [
            "└── app v1.0.0",
            "    ├── util v0.1.0",
            "    │   └── core v0.1.0",
            "    └── web v0.2.0",
            "        └── util v0.1.0 (*)",
            "",
            "(*) package tree already displayed",
        ])

    def test_a_package_without_dependencies_is_never_marked(self):
        write_program(self.prog, {
            "a": self.archive("a", "0.1.0", {"c": "0.1.0"}),
            "b": self.archive("b", "0.1.0", {"c": "0.1.0"}),
            "c": self.archive("c", "0.1.0")})
        lines = self.tree()
        self.assertNotIn("(*)", "\n".join(lines))
        self.assertEqual(len(lines), 5)  # a, c, b, c, and c itself

    def test_a_cycle_ends_at_the_mark(self):
        write_program(self.prog, {"a": self.archive("a", "0.1.0", {"b": "0.1.0"}),
                                  "b": self.archive("b", "0.1.0", {"a": "0.1.0"})},
                      requires={"a": "0.1.0"})
        self.assertEqual(self.tree()[:3], [
            "└── a v0.1.0", "    └── b v0.1.0", "        └── a v0.1.0 (*)"])

    def test_a_dependency_without_its_manifest_is_a_leaf_and_says_so(self):
        write_program(self.prog, {
            "app": self.archive("app", "1.0.0", {"http": "0.1.0"}),
            "http": entry("0.1.0", "ab" * 32, "http")}, requires={"app": "1.0.0"})
        self.assertEqual(self.tree(), [
            "└── app v1.0.0",
            "    └── http v0.1.0 (manifest not available: not fetched)"])

    def test_the_reason_is_named_for_a_wrong_hash(self):
        write_archive(self.cache, "http", "0.1.0", {"x": "0.1.0"})
        write_program(self.prog, {"http": entry("0.1.0", "00" * 32, "http")})
        self.assertEqual(self.tree(), [
            "└── http v0.1.0 (manifest not available: the archive's sha256 is not "
            "the one in the entry)"])

    def test_a_requirement_that_no_package_meets_is_shown(self):
        write_program(self.prog, {
            "app": self.archive("app", "1.0.0", {"http": "0.2.0", "gone": "1.0.0"}),
            "http": self.archive("http", "0.1.0")}, requires={"app": "1.0.0"})
        self.assertEqual(self.tree(), [
            "└── app v1.0.0",
            "    ├── gone (not in packages)",
            "    └── http v0.1.0 (needs 0.2.0)"])

    def test_the_root_is_named_and_a_package_root_has_its_version(self):
        (self.prog / "Rattle.json").write_text(json.dumps(
            {"name": "app", "version": "1.2.3", "crates": {"app": {"path": "."}},
             "requires": {}, "packages": {}}), encoding="utf-8")
        code, out, _ = run_cargo_rattle("tree", str(self.prog), "--charset", "utf8")
        self.assertEqual(code, 0)
        self.assertEqual(out, "app v1.2.3 (%s)\n" % self.prog.resolve().as_posix())
        write_program(self.prog, {})
        _, out, _ = run_cargo_rattle("tree", str(self.prog))
        self.assertEqual(out, "program (%s)\n" % self.prog.resolve().as_posix())

    def test_ascii_charset(self):
        write_program(self.prog, {"a": self.archive("a", "0.1.0", {"c": "0.1.0"}),
                                  "b": self.archive("b", "0.1.0"),
                                  "c": self.archive("c", "0.1.0")}, requires={"a": "0.1.0", "b": "0.1.0"})
        code, out, _ = run_cargo_rattle("tree", str(self.prog), "--archives",
                                        str(self.cache), "--charset", "ascii")
        self.assertEqual(code, 0)
        self.assertEqual(out.splitlines()[1:], [
            "|-- a v0.1.0", "|   `-- c v0.1.0", "`-- b v0.1.0"])

    def test_a_path_dependency_shows_its_folder(self):
        sibling = self.dir / "http"
        sibling.mkdir()
        (sibling / "Rattle.json").write_text(json.dumps(
            {"name": "http", "version": "0.1.0", "crates": {"http": {}}}), encoding="utf-8")
        write_program(self.prog, {"http": {"version": "0.1.0", "path": "../http"}})
        self.assertEqual(self.tree(), ["└── http v0.1.0 (%s)" % sibling.resolve().as_posix()])

    def test_the_default_charset_falls_back_when_the_output_cannot_show_boxes(self):
        class Narrow:
            encoding = "ascii"
        old = cargo_rattle.sys.stdout
        cargo_rattle.sys.stdout = Narrow()
        try:
            self.assertEqual(cargo_rattle._tree_charset(None), "ascii")
            Narrow.encoding = "utf-8"
            self.assertEqual(cargo_rattle._tree_charset(None), "utf8")
            self.assertEqual(cargo_rattle._tree_charset("ascii"), "ascii")
        finally:
            cargo_rattle.sys.stdout = old

    def test_tree_refuses_what_metadata_refuses(self):
        code, _, err = run_cargo_rattle("tree", str(self.dir / "nowhere"))
        self.assertEqual(code, 1)
        self.assertIn("is not a folder", err)


if __name__ == "__main__":
    unittest.main()
