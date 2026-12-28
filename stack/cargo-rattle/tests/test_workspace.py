# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

"""Tests for workspaces: a root `Rattle.json` with `workspace`, its members, and what `lock`,
`tree`, `metadata`, `vendor`, `update` and `test` do with them. The rules are Cargo's where
Rattle allows: one lock file at the root, `--workspace`, `-p` and `--exclude`, a refusal for a
member that is outside the root or is listed twice. No test opens a connection or starts
Bazel: a download is a function that fails the test, and Bazel is replaced by a fake.

Run: python3 -m unittest discover -s tests -v
"""

import json
import os
import socket
import tempfile
import unittest
import urllib.request
from pathlib import Path
from unittest import mock

from test_cargo_rattle import _cwd, cargo_rattle, run_cargo_rattle
from test_metadata import no_network
from test_test_command import FakeBazel, log_text
from test_update import FakeIndex, entry
from test_vendor import make_archive


class Case(unittest.TestCase):
    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self._tmp.cleanup)
        self.dir = Path(self._tmp.name).resolve()
        self.ws = self.dir / "ws"
        self.ws.mkdir()
        self.cache = self.dir / "cache"
        self.cache.mkdir()

    def write(self, rel, data, root=None):
        path = (root or self.ws) / rel / "Rattle.json"
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(json.dumps(data), encoding="utf-8")
        return path.parent

    def root(self, members, **table):
        return self.write(".", {"workspace": dict(members=members, **table)})

    def file_entry(self, name, version="0.1.0", **kw):
        path, digest = make_archive(self.cache, name, version, **kw)
        return {"version": version, "url": path.as_uri(), "sha256": digest}

    def run_in(self, folder, *argv, code=0):
        with mock.patch.object(urllib.request, "urlopen", no_network), \
                mock.patch.object(urllib.request, "urlretrieve", no_network), \
                mock.patch.object(socket, "create_connection", no_network), \
                _cwd(folder):
            got, out, err = run_cargo_rattle(*argv)
        self.assertEqual(got, code, out + err)
        return out, err

    def lock_at(self, folder):
        return json.loads((Path(folder) / "Rattle.lock.json").read_text())

    def two_programs(self):
        """ws/apps/a lists http (which requires core) and core; ws/apps/b lists core."""
        core = self.file_entry("core")
        http = self.file_entry("http", requires={"core": "0.1.0"})
        self.root(["apps/*"])
        self.write("apps/a", {"packages": {"http": http, "core": core}})
        self.write("apps/b", {"packages": {"core": core}})
        return core, http


class Members(Case):
    def names(self, **table):
        out, _ = self.run_in(self.ws, "metadata")
        return [m["path"] for m in json.loads(out)["workspace"]["members"]]

    def test_a_glob_takes_the_folders_with_a_manifest_and_leaves_the_rest(self):
        self.root(["apps/*"])
        self.write("apps/a", {"packages": {}})
        self.write("apps/b", {"packages": {}})
        (self.ws / "apps" / "no-manifest").mkdir()
        (self.ws / "apps" / "file.txt").write_text("x")
        self.assertEqual(self.names(), ["apps/a", "apps/b"])

    def test_a_double_star_reaches_every_depth(self):
        self.root(["crates/**"])
        self.write("crates/a", {"packages": {}})
        self.write("crates/deep/b", {"packages": {}})
        self.assertEqual(self.names(), ["crates/a", "crates/deep/b"])

    def test_a_glob_does_not_enter_a_hidden_folder(self):
        self.root(["*"])
        self.write("a", {"packages": {}})
        self.write(".hidden", {"packages": {}})
        self.assertEqual(self.names(), ["a"])

    def test_a_path_is_a_member_without_a_glob(self):
        self.root(["libs/core", "apps/a"])
        self.write("apps/a", {"packages": {}})
        self.write("apps/b", {"packages": {}})
        self.write("libs/core", {"name": "core", "version": "0.1.0", "crates": {}})
        self.assertEqual(self.names(), ["apps/a", "libs/core"])

    def test_an_exclude_removes_a_glob_match_and_a_path(self):
        self.root(["apps/*", "libs/core"], exclude=["apps/b", "libs/core"])
        for path in ("apps/a", "apps/b"):
            self.write(path, {"packages": {}})
        self.write("libs/core", {"name": "core", "version": "0.1.0", "crates": {}})
        self.assertEqual(self.names(), ["apps/a"])

    def test_a_member_that_a_glob_and_a_path_both_name_is_one_member(self):
        self.root(["apps/*", "apps/a"])
        self.write("apps/a", {"packages": {}})
        self.assertEqual(self.names(), ["apps/a"])

    def test_the_same_path_twice_is_refused(self):
        self.root(["apps/a", "apps/a"])
        self.write("apps/a", {"packages": {}})
        _, err = self.run_in(self.ws, "metadata", code=1)
        self.assertIn("the member \"apps/a\" is listed twice", err)

    def test_the_same_folder_spelled_two_ways_is_refused(self):
        self.root(["apps/a", "./apps/a"])
        self.write("apps/a", {"packages": {}})
        _, err = self.run_in(self.ws, "metadata", code=1)
        self.assertIn("is listed twice", err)

    def test_a_member_outside_the_root_is_refused(self):
        for text in ("../outside", "apps/../../outside", "/abs/path", "C:/abs", "apps\\a"):
            self.root([text])
            _, err = self.run_in(self.ws, "metadata", code=1)
            self.assertIn("`workspace.members` of", err, text)
            self.assertRegex(err, "leaves the folder|not a relative path", text)

    def test_a_link_that_leaves_the_root_is_refused(self):
        outside = self.dir / "outside"
        self.write("x", {"packages": {}}, root=outside)
        self.root(["apps/*"])
        (self.ws / "apps").mkdir()
        try:
            os.symlink(outside / "x", self.ws / "apps" / "x", target_is_directory=True)
        except (OSError, NotImplementedError):
            self.skipTest("this system cannot make a link")
        _, err = self.run_in(self.ws, "metadata", code=1)
        self.assertIn("is not inside the workspace folder", err)

    def test_a_path_that_is_not_a_folder_or_has_no_manifest_is_refused(self):
        self.root(["missing"])
        _, err = self.run_in(self.ws, "metadata", code=1)
        self.assertIn("the member \"missing\" is not a folder", err)
        self.root(["empty"])
        (self.ws / "empty").mkdir()
        _, err = self.run_in(self.ws, "metadata", code=1)
        self.assertIn("the member \"empty\" has no Rattle.json", err)

    def test_the_root_cannot_be_a_member(self):
        self.root(["."])
        _, err = self.run_in(self.ws, "metadata", code=1)
        self.assertIn("is the root itself", err)

    def test_a_workspace_without_a_member_is_refused(self):
        self.root(["apps/*"])
        _, err = self.run_in(self.ws, "metadata", code=1)
        self.assertIn("has no member", err)

    def test_the_root_holds_nothing_but_the_workspace(self):
        self.write(".", {"workspace": {"members": ["a"]}, "packages": {}})
        self.write("a", {"packages": {}})
        _, err = self.run_in(self.ws, "metadata", code=1)
        self.assertIn("has `packages` next to `workspace`", err)
        self.assertIn("crates.bzl refuses the key `workspace`", err)

    def test_the_table_is_checked(self):
        for table, text in (({"members": ["a"], "resolver": "2"}, "unknown key `resolver`"),
                            ({"exclude": []}, "needs `members`"),
                            ({"members": "a"}, "`workspace.members` of"),
                            ({"members": [3]}, "list of folder names"),
                            ({"members": ["a"], "default-members": ["b"]}, "not a member")):
            self.write(".", {"workspace": table})
            self.write("a", {"packages": {}})
            _, err = self.run_in(self.ws, "metadata", code=1)
            self.assertIn(text, err)
        self.write(".", {"workspace": ["a"]})
        _, err = self.run_in(self.ws, "metadata", code=1)
        self.assertIn("`workspace` of", err)

    def test_a_member_may_not_be_a_workspace_root_too(self):
        self.root(["a"])
        self.write("a", {"workspace": {"members": []}})
        _, err = self.run_in(self.ws, "metadata", code=1)
        self.assertIn("has a `workspace` of its own", err)

    def test_two_members_with_one_name_are_refused(self):
        self.root(["*"])
        self.write("a", {"name": "same", "version": "0.1.0", "crates": {}})
        self.write("b", {"name": "same", "version": "0.1.0", "crates": {}})
        _, err = self.run_in(self.ws, "metadata", code=1)
        self.assertIn("are both named \"same\"", err)

    def test_a_folder_below_the_workspace_that_is_no_member_is_refused(self):
        self.root(["a"])
        self.write("a", {"packages": {}})
        stray = self.write("stray", {"packages": {}})
        _, err = self.run_in(stray, "metadata", code=1)
        self.assertIn("is below the workspace", err)
        self.assertIn("add it to `members`, or to `exclude`", err)

    def test_an_excluded_folder_is_a_program_of_its_own(self):
        self.root(["a"], exclude=["stray"])
        self.write("a", {"packages": {}})
        stray = self.write("stray", {"packages": {}})
        out, _ = self.run_in(stray, "metadata")
        self.assertNotIn("workspace", json.loads(out))
        self.run_in(stray, "lock")
        self.assertTrue((stray / "Rattle.lock.json").is_file())
        self.assertFalse((self.ws / "Rattle.lock.json").exists())

    def test_default_members_are_the_ones_at_the_root(self):
        self.root(["*"], **{"default-members": ["b"]})
        self.write("a", {"packages": {}})
        self.write("b", {"packages": {}})
        out, _ = self.run_in(self.ws, "metadata")
        self.assertEqual(json.loads(out)["workspace"]["default_members"], ["b"])


class Lock(Case):
    def test_one_lock_is_written_at_the_root_for_all_members(self):
        core, http = self.two_programs()
        out, _ = self.run_in(self.ws, "lock")
        self.assertIn("wrote Rattle.lock.json (2 package(s))", out)
        lock = self.lock_at(self.ws)
        self.assertEqual(lock["members"], [{"path": "apps/a", "requires": {}},
                                           {"path": "apps/b", "requires": {}}])
        self.assertEqual([p["name"] for p in lock["packages"]], ["core", "http"])
        self.assertEqual(lock["packages"][1]["requires"], {"core": "0.1.0"})
        self.assertEqual(lock["requires"], {})
        for member in ("a", "b"):
            self.assertFalse((self.ws / "apps" / member / "Rattle.lock.json").exists())

    def test_in_a_member_folder_the_lock_is_still_the_roots(self):
        self.two_programs()
        out, _ = self.run_in(self.ws / "apps" / "a", "lock")
        self.assertIn("wrote Rattle.lock.json (2 package(s))", out)
        self.assertTrue((self.ws / "Rattle.lock.json").is_file())
        self.assertFalse((self.ws / "apps" / "a" / "Rattle.lock.json").exists())

    def test_a_second_run_writes_nothing(self):
        self.two_programs()
        self.run_in(self.ws, "lock")
        before = (self.ws / "Rattle.lock.json").stat().st_mtime_ns
        out, _ = self.run_in(self.ws / "apps" / "b", "lock")
        self.assertIn("is unchanged", out)
        self.assertEqual((self.ws / "Rattle.lock.json").stat().st_mtime_ns, before)

    def test_members_with_different_versions_of_one_package_are_refused(self):
        self.root(["apps/*"])
        self.write("apps/a", {"packages": {"core": self.file_entry("core", "0.1.0")}})
        self.write("apps/b", {"packages": {"core": self.file_entry("core", "0.1.1")}})
        _, err = self.run_in(self.ws, "lock", code=1)
        self.assertIn("the members disagree about 1 package(s)", err)
        self.assertIn("core: apps/a has 0.1.0", err)
        self.assertIn("apps/b has 0.1.1", err)
        self.assertFalse((self.ws / "Rattle.lock.json").exists())

    def test_the_same_version_from_another_url_is_a_disagreement_too(self):
        self.root(["apps/*"])
        one = self.file_entry("core")
        self.write("apps/a", {"packages": {"core": one}})
        self.write("apps/b", {"packages": {"core": dict(one, sha256="0" * 64)}})
        _, err = self.run_in(self.ws, "lock", code=1)
        self.assertIn("the members disagree", err)

    def test_a_path_package_is_locked_by_its_path_from_the_root(self):
        self.root(["apps/*", "libs/core"])
        self.write("libs/core", {"name": "core", "version": "0.3.0", "crates": {}})
        self.write("apps/a", {"packages": {"core": {"version": "0.3.0",
                                                    "path": "../../libs/core"}}})
        self.write("apps/b", {"packages": {"core": {"version": "0.3.0",
                                                    "path": "../../libs/core"}}})
        self.run_in(self.ws, "lock")
        self.assertEqual(self.lock_at(self.ws)["packages"], [
            {"name": "core", "version": "0.3.0", "requires": {},
             "source": {"kind": "path", "path": "libs/core"}}])

    def test_two_spellings_of_one_path_are_one_package(self):
        self.root(["apps/*", "libs/core"])
        self.write("libs/core", {"name": "core", "version": "0.3.0", "crates": {}})
        self.write("apps/a", {"packages": {"core": {"version": "0.3.0",
                                                    "path": "../../libs/core"}}})
        self.write("apps/b", {"packages": {"core": {"version": "0.3.0",
                                                    "path": "../../libs/../libs/core"}}})
        self.run_in(self.ws, "lock")

    def test_a_requirement_of_a_member_is_checked_by_member(self):
        core = self.file_entry("core")
        self.root(["apps/*"])
        self.write("apps/a", {"requires": {"core": "0.1.0", "http": "0.1.0"},
                              "packages": {"core": core}})
        self.write("apps/b", {"packages": {"core": core}})
        _, err = self.run_in(self.ws, "lock", code=1)
        self.assertIn("the member \"apps/a\" requires http 0.1.0, and `packages` has no http", err)
        self.assertFalse((self.ws / "Rattle.lock.json").exists())

    def test_the_lock_records_what_each_member_requires(self):
        core, http = self.two_programs()
        self.write("apps/a", {"requires": {"http": "0.1.0"},
                              "packages": {"http": http, "core": core}})
        self.run_in(self.ws, "lock")
        self.assertEqual(self.lock_at(self.ws)["members"][0],
                         {"path": "apps/a", "requires": {"http": "0.1.0"}})

    def test_locked_passes_when_the_lock_is_current_and_names_what_changed(self):
        core, http = self.two_programs()
        self.run_in(self.ws, "lock")
        out, _ = self.run_in(self.ws / "apps" / "b", "lock", "--locked")
        self.assertIn("Rattle.lock.json is up to date", out)
        self.write("apps/b", {"requires": {"core": "0.1.0"}, "packages": {"core": core}})
        _, err = self.run_in(self.ws, "lock", "--locked", code=1)
        self.assertIn("the member \"apps/b\": `requires` is {} in the lock, and "
                      "{\"core\": \"0.1.0\"} in its Rattle.json", err)

    def test_locked_notices_a_member_added_or_removed(self):
        self.two_programs()
        self.run_in(self.ws, "lock")
        self.write("apps/c", {"packages": {}})
        _, err = self.run_in(self.ws, "lock", "--locked", code=1)
        self.assertIn("the member \"apps/c\" is in the workspace and not in the lock", err)
        self.run_in(self.ws, "lock")
        (self.ws / "apps" / "c" / "Rattle.json").unlink()
        (self.ws / "apps" / "c").rmdir()
        _, err = self.run_in(self.ws, "lock", "--locked", code=1)
        self.assertIn("the member \"apps/c\" is in the lock and not in the workspace", err)

    def test_locked_needs_the_lock_at_the_root_not_in_the_member(self):
        self.two_programs()
        _, err = self.run_in(self.ws / "apps" / "a", "lock", "--locked", code=1)
        self.assertIn("--locked needs Rattle.lock.json, and there is none in %s" % self.ws, err)

    def test_a_lock_that_is_not_the_workspaces_is_noticed(self):
        self.two_programs()
        (self.ws / "Rattle.lock.json").write_text(json.dumps(
            {"format_version": 1, "requires": {}, "members": [{"path": 3, "requires": {}}],
             "packages": []}))
        _, err = self.run_in(self.ws, "lock", "--locked", code=1)
        self.assertIn("is not a lock file that this command wrote", err)

    def test_a_program_that_is_not_in_a_workspace_keeps_the_old_lock(self):
        prog = self.dir / "alone"
        self.write(".", {"packages": {"core": self.file_entry("core")}}, root=prog)
        self.run_in(prog, "lock")
        self.assertNotIn("members", self.lock_at(prog))


class Selection(Case):
    def setUp(self):
        super().setUp()
        self.root(["apps/*", "libs/core"])
        self.core = self.write("libs/core", {"name": "core", "version": "0.1.0", "crates": {}})
        self.write("apps/a", {"name": "alpha", "version": "1.0.0", "crates": {},
                              "packages": {"core": {"version": "0.1.0",
                                                    "path": "../../libs/core"}}})
        self.write("apps/b", {"packages": {}})

    def tree(self, folder, *argv, code=0):
        out, err = self.run_in(folder, "tree", "--charset", "ascii", *argv)
        return out

    def test_at_the_root_every_member_is_a_tree_of_its_own(self):
        out = self.tree(self.ws)
        blocks = out.strip().split("\n\n")
        self.assertEqual(len(blocks), 3)
        self.assertTrue(blocks[0].startswith("alpha v1.0.0 ("))
        self.assertIn("`-- core v0.1.0", blocks[0])
        self.assertTrue(blocks[1].startswith("program ("))
        self.assertIn("apps/b", blocks[1])
        self.assertTrue(blocks[2].startswith("core v0.1.0 ("))

    def test_in_a_member_folder_only_that_member_is_drawn(self):
        out = self.tree(self.ws / "apps" / "a")
        self.assertTrue(out.startswith("alpha v1.0.0 ("))
        self.assertNotIn("program (", out)

    def test_p_names_a_member_by_name_or_by_path(self):
        self.assertTrue(self.tree(self.ws, "-p", "alpha").startswith("alpha v1.0.0"))
        out = self.tree(self.ws, "--package", "apps/b")
        self.assertTrue(out.startswith("program ("))
        out = self.tree(self.ws, "-p", "alpha", "-p", "core")
        self.assertEqual(len(out.strip().split("\n\n")), 2)

    def test_p_in_a_member_folder_may_name_another_member(self):
        out = self.tree(self.ws / "apps" / "b", "-p", "alpha")
        self.assertTrue(out.startswith("alpha v1.0.0"))

    def test_workspace_with_exclude_leaves_members_out(self):
        out = self.tree(self.ws / "apps" / "b", "--workspace", "--exclude", "alpha")
        self.assertNotIn("alpha", out)
        self.assertEqual(len(out.strip().split("\n\n")), 2)

    def test_an_unknown_member_is_refused_with_the_list(self):
        _, err = self.run_in(self.ws, "tree", "-p", "nope", code=1)
        self.assertIn("no member \"nope\" in the workspace", err)
        self.assertIn("alpha, apps/b, core", err)

    def test_exclude_needs_workspace_and_p_cannot_join_it(self):
        _, err = self.run_in(self.ws, "tree", "--exclude", "alpha", code=1)
        self.assertIn("--exclude needs --workspace", err)
        _, err = self.run_in(self.ws, "tree", "--workspace", "-p", "alpha", code=1)
        self.assertIn("--workspace and --package cannot be used together", err)
        _, err = self.run_in(self.ws, "tree", "--workspace", "--exclude", "alpha",
                             "--exclude", "core", "--exclude", "apps/b", code=1)
        self.assertIn("no member is left after --exclude", err)

    def test_outside_a_workspace_p_has_to_name_the_package(self):
        alone = self.dir / "alone"
        self.write(".", {"name": "solo", "version": "1.0.0", "crates": {}}, root=alone)
        out, _ = self.run_in(alone, "tree", "-p", "solo")
        self.assertTrue(out.startswith("solo v1.0.0"))
        out, _ = self.run_in(alone, "tree", "--workspace")
        self.assertTrue(out.startswith("solo v1.0.0"))
        _, err = self.run_in(alone, "tree", "-p", "other", code=1)
        self.assertIn("no package \"other\" here", err)
        _, err = self.run_in(alone, "tree", "--workspace", "--exclude", "x", code=1)
        self.assertIn("is not in a workspace", err)


class Graph(Case):
    def test_metadata_lists_the_members_and_every_package_once(self):
        core, http = self.two_programs()
        out, _ = self.run_in(self.ws, "metadata")
        graph = json.loads(out)
        self.assertEqual(graph["format_version"], 1)
        self.assertEqual(graph["root"]["package"], None)
        self.assertEqual(graph["root"]["manifest_path"], (self.ws / "Rattle.json").as_posix())
        self.assertEqual([p["name"] for p in graph["packages"]], ["core", "http"])
        members = {m["path"]: m for m in graph["workspace"]["members"]}
        self.assertEqual([e["name"] for e in members["apps/a"]["dependencies"]],
                         ["core", "http"])
        self.assertEqual([e["name"] for e in members["apps/b"]["dependencies"]], ["core"])
        self.assertEqual(graph["workspace"]["root"], self.ws.as_posix())
        self.assertEqual(graph["workspace"]["default_members"], ["apps/a", "apps/b"])
        self.assertEqual([e["name"] for e in graph["root"]["dependencies"]], ["core", "http"])

    def test_in_a_member_folder_the_root_is_that_member(self):
        self.root(["libs/*"])
        self.write("libs/core", {"name": "core", "version": "0.1.0", "crates": {}})
        self.write("libs/web", {"name": "web", "version": "0.2.0", "crates": {},
                                "packages": {"core": {"version": "0.1.0",
                                                      "path": "../core"}}})
        out, _ = self.run_in(self.ws / "libs" / "web", "metadata")
        graph = json.loads(out)
        self.assertEqual(graph["root"]["package"]["name"], "web")
        self.assertEqual(graph["root"]["manifest_path"],
                         (self.ws / "libs" / "web" / "Rattle.json").as_posix())
        node = graph["packages"][0]
        self.assertEqual((node["name"], node["status"]), ("core", "path"))
        self.assertEqual(node["local_path"], (self.ws / "libs" / "core").as_posix())

    def test_a_path_dependency_between_members_must_match_the_members_version(self):
        self.root(["libs/*"])
        self.write("libs/core", {"name": "core", "version": "0.1.0", "crates": {}})
        self.write("libs/web", {"name": "web", "version": "0.2.0", "crates": {},
                                "packages": {"core": {"version": "0.9.0", "path": "../core"}}})
        out, _ = self.run_in(self.ws, "metadata")
        problems = json.loads(out)["problems"]
        self.assertEqual(problems[0]["package"], "core")
        self.assertIn("its manifest says core 0.1.0", problems[0]["message"])

    def test_metadata_refuses_members_that_disagree(self):
        self.root(["apps/*"])
        self.write("apps/a", {"packages": {"core": self.file_entry("core", "0.1.0")}})
        self.write("apps/b", {"packages": {"core": self.file_entry("core", "0.1.1")}})
        _, err = self.run_in(self.ws, "metadata", code=1)
        self.assertIn("the members disagree", err)


class Vendor(Case):
    def test_vendor_takes_every_member_once_and_prints_a_snippet_for_each(self):
        core, http = self.two_programs()
        out_dir = self.ws / "vendor"
        out, err = self.run_in(self.ws, "vendor", "--offline")
        self.assertTrue((out_dir / "core" / "Rattle.json").is_file())
        self.assertTrue((out_dir / "http" / "Rattle.json").is_file())
        self.assertIn("vendored 2 package(s)", err)
        shown = json.loads(out)["members"]
        self.assertEqual(shown["apps/a"]["packages"]["http"],
                         {"version": "0.1.0", "path": "../../vendor/http"})
        self.assertEqual(shown["apps/b"]["packages"],
                         {"core": {"version": "0.1.0", "path": "../../vendor/core"}})
        self.assertEqual(sorted(shown), ["apps/a", "apps/b"])

    def test_vendor_in_a_member_folder_is_the_whole_workspace(self):
        self.two_programs()
        out, err = self.run_in(self.ws / "apps" / "b", "vendor", "--offline", "../../vendor")
        self.assertIn("vendored 2 package(s)", err)
        self.assertIn("apps/a", json.loads(out)["members"])

    def test_vendor_locked_reads_the_lock_at_the_root(self):
        self.two_programs()
        _, err = self.run_in(self.ws / "apps" / "a", "vendor", "--locked", "--offline", code=1)
        self.assertIn("--locked needs Rattle.lock.json", err)
        self.assertFalse((self.ws / "apps" / "a" / "vendor").exists())
        self.run_in(self.ws, "lock")
        self.run_in(self.ws / "apps" / "a", "vendor", "--locked", "--offline",
                    str(self.ws / "vendor"))

    def test_a_path_member_stays_a_path_in_the_snippet(self):
        self.root(["apps/*", "libs/core"])
        self.write("libs/core", {"name": "core", "version": "0.1.0", "crates": {}})
        self.write("apps/a", {"packages": {"core": {"version": "0.1.0",
                                                    "path": "../../libs/core"}}})
        out, _ = self.run_in(self.ws, "vendor", "--offline")
        self.assertEqual(json.loads(out)["members"]["apps/a"]["packages"]["core"],
                         {"version": "0.1.0", "path": "../../libs/core"})


class Update(Case):
    def setUp(self):
        super().setUp()
        self.index = FakeIndex(self.dir / "index")
        self.index.add("core", {"0.1.0": {}, "0.1.1": {}})
        self.index.add("http", {"0.1.0": {"core": "0.1.0"}, "0.1.1": {"core": "0.1.1"}})
        self.root(["apps/*"])
        self.write("apps/a", {"packages": {"http": entry("http", "0.1.0"),
                                           "core": entry("core", "0.1.0")}})
        self.write("apps/b", {"packages": {"core": entry("core", "0.1.0")}})
        self.write("apps/c", {"packages": {}})

    def update(self, *argv, cwd=None, code=0):
        return self.run_in(cwd or self.ws, "update", "--index", str(self.index.folder),
                           *argv, code=code)

    def packages(self, member):
        return json.loads((self.ws / "apps" / member / "Rattle.json").read_text())["packages"]

    def test_a_package_moves_in_every_member_that_lists_it(self):
        out, _ = self.update()
        self.assertIn("updating core 0.1.0 -> 0.1.1", out)
        self.assertIn("wrote apps/a/Rattle.json", out)
        self.assertIn("wrote apps/b/Rattle.json", out)
        self.assertNotIn("apps/c", out)
        self.assertEqual(self.packages("a")["core"], entry("core", "0.1.1"))
        self.assertEqual(self.packages("a")["http"], entry("http", "0.1.1"))
        self.assertEqual(self.packages("b")["core"], entry("core", "0.1.1"))
        lock = self.lock_at(self.ws)
        self.assertEqual([p["version"] for p in lock["packages"]], ["0.1.1", "0.1.1"])
        self.assertEqual([m["path"] for m in lock["members"]], ["apps/a", "apps/b", "apps/c"])
        self.assertFalse((self.ws / "apps" / "a" / "Rattle.lock.json").exists())

    def test_a_package_that_a_move_needs_is_added_where_it_is_needed(self):
        self.write("apps/a", {"packages": {"http": entry("http", "0.1.0"),
                                           "core": entry("core", "0.1.0")}})
        self.write("apps/c", {"packages": {"http": entry("http", "0.1.0"),
                                           "core": entry("core", "0.1.0")}})
        self.index.add("ascii", {"0.2.0": {}})
        self.index.add("http", {"0.1.0": {"core": "0.1.0"}, "0.1.1": {"ascii": "0.2.0"}})
        out, _ = self.update("http")
        self.assertIn("adding ascii 0.2.0", out)
        self.assertIn("ascii", self.packages("a"))
        self.assertIn("ascii", self.packages("c"))
        self.assertNotIn("ascii", self.packages("b"))

    def test_a_name_with_p_in_a_member_folder_updates_the_whole_workspace(self):
        out, _ = self.update("-p", "http", cwd=self.ws / "apps" / "b")
        self.assertIn("http 0.1.0 -> 0.1.1", out)
        self.assertEqual(self.packages("a")["http"]["version"], "0.1.1")

    def test_dry_run_writes_nothing(self):
        before = (self.ws / "apps" / "a" / "Rattle.json").read_text()
        self.update("--dry-run")
        self.assertEqual((self.ws / "apps" / "a" / "Rattle.json").read_text(), before)
        self.assertFalse((self.ws / "Rattle.lock.json").exists())

    def test_members_that_need_versions_no_one_version_meets_are_refused(self):
        self.write("apps/a", {"requires": {"core": "0.1.0"},
                              "packages": {"core": entry("core", "0.1.0")}})
        self.write("apps/b", {"requires": {"core": "0.2.0"},
                              "packages": {"core": entry("core", "0.1.0")}})
        _, err = self.update(code=1)
        self.assertIn("the members need core in versions that no one version meets", err)
        self.assertIn("\"apps/a\" asks for 0.1.0", err)


class TestCommand(Case):
    TARGETS = ["//apps/a:a_test", "//apps/b:b_test", "//apps/b/sub:s_test",
               "//apps/b2:b2_test", "//libs/core:core_test", "//tools:tools_test"]

    def setUp(self):
        super().setUp()
        (self.ws / "MODULE.bazel").write_text('module(name = "demo")\n')
        self.root(["apps/*", "libs/core"])
        self.write("apps/a", {"name": "alpha", "version": "1.0.0",
                              "crates": {"alpha": {"path": ".", "deps": ["std"]}}})
        lib = self.ws / "apps" / "a" / "src" / "lib.rt"
        lib.parent.mkdir(parents=True)
        lib.write_text("pub fn f() {}\n", encoding="utf-8")
        self.write("apps/b", {"packages": {}})
        self.write("libs/core", {"name": "core", "version": "0.1.0",
                                 "crates": {"core": {"path": ".", "deps": ["std"]}}})
        core = self.ws / "libs" / "core" / "src" / "lib.rt"
        core.parent.mkdir(parents=True)
        core.write_text("pub fn g() {}\n", encoding="utf-8")
        self._run_bazel = cargo_rattle.run_bazel
        self.addCleanup(setattr, cargo_rattle, "run_bazel", self._run_bazel)
        self.fake = FakeBazel(self.dir, listed=self.TARGETS, logs={
            t: log_text(1, 0) for t in self.TARGETS})
        cargo_rattle.run_bazel = self.fake

    def run_scoped(self, folder, *argv, code=0):
        self.fake.calls.clear()
        with _cwd(folder):
            got, out, err = run_cargo_rattle("test", *argv)
        self.assertEqual(got, code, out + err)
        return self.fake.labels_of("test") if self.fake.calls and "test" in self.fake.verbs() \
            else None

    def test_at_the_root_only_the_members_are_run(self):
        self.assertEqual(self.run_scoped(self.ws), [
            "//apps/a:a_test", "//apps/b/sub:s_test", "//apps/b:b_test", "//libs/core:core_test"])

    def test_in_a_member_folder_only_that_member_is_run_with_what_is_below_it(self):
        self.assertEqual(self.run_scoped(self.ws / "apps" / "b"),
                         ["//apps/b/sub:s_test", "//apps/b:b_test"])

    def test_p_picks_members_and_a_folder_name_is_not_a_prefix_of_another(self):
        self.assertEqual(self.run_scoped(self.ws, "-p", "alpha"), ["//apps/a:a_test"])
        self.assertEqual(self.run_scoped(self.ws, "-p", "apps/b", "-p", "core"), [
            "//apps/b/sub:s_test", "//apps/b:b_test", "//libs/core:core_test"])

    def test_workspace_and_exclude(self):
        self.assertEqual(self.run_scoped(self.ws / "apps" / "a", "--workspace", "--exclude", "core",
                                     "--exclude", "apps/b"), ["//apps/a:a_test"])

    def test_no_run_is_scoped_the_same_way(self):
        self.run_scoped(self.ws, "--no-run", "-p", "core")
        args = next(c[0] for c in self.fake.calls if c[0][0] == "build")
        self.assertEqual(args[args.index("--") + 1:], ["//libs/core:core_test"])

    def test_a_filter_narrows_the_members_targets(self):
        self.assertEqual(self.run_scoped(self.ws, "--workspace", "sub"), ["//apps/b/sub:s_test"])

    def test_an_unknown_member_is_refused_before_bazel_runs(self):
        self.run_scoped(self.ws, "-p", "nope", code=1)
        self.assertEqual(self.fake.verbs(), [])

    def test_a_member_outside_the_bazel_module_is_refused(self):
        inner = self.ws / "libs" / "core"
        (inner / "MODULE.bazel").write_text('module(name = "inner")\n')
        self.run_scoped(inner, "-p", "alpha", code=1)
        self.assertEqual(self.fake.verbs(), [])

    def test_a_folder_that_is_not_in_a_workspace_runs_the_whole_module(self):
        alone = self.dir / "alone"
        alone.mkdir()
        (alone / "MODULE.bazel").write_text('module(name = "alone")\n')
        self.assertEqual(self.run_scoped(alone), sorted(self.TARGETS))
        self.run_scoped(alone, "-p", "x", code=1)


class Add(Case):
    """`add` in a workspace root: the root holds only `workspace`, so it is refused."""

    def setUp(self):
        super().setUp()
        self.root(["apps/*"])
        self.write("apps/a", {"packages": {}})
        self.before = (self.ws / "Rattle.json").read_bytes()

    def assert_refused(self, *argv):
        _, err = self.run_in(self.ws, *argv, code=1)
        self.assertIn("workspace root", err)
        self.assertEqual((self.ws / "Rattle.json").read_bytes(), self.before)

    def package(self):
        folder = self.dir / "pkg"
        (folder / "src").mkdir(parents=True)
        (folder / "Rattle.json").write_text(json.dumps(
            {"name": "tiny", "version": "0.1.0", "crates": {"tiny": {"path": "."}}}),
            encoding="utf-8")
        (folder / "src" / "lib.rt").write_text("pub fn f() {}\n", encoding="utf-8")
        return folder

    def test_add_in_a_member_still_writes_to_the_member(self):
        member = self.ws / "apps" / "a"
        self.run_in(member, "add", "--path", str(self.package()))
        data = json.loads((member / "Rattle.json").read_text(encoding="utf-8"))
        self.assertEqual(data["packages"]["tiny"]["version"], "0.1.0")
        self.assertEqual((self.ws / "Rattle.json").read_bytes(), self.before)

    def test_add_url_at_the_root_is_refused_and_changes_nothing(self):
        self.assert_refused("add", self.file_entry("tiny")["url"])

    def test_add_name_at_the_root_is_refused_and_changes_nothing(self):
        index = FakeIndex(self.dir / "index")
        index.add("tiny", {"0.1.0": {}})
        self.assert_refused("add", "tiny", "--index", str(index.folder))

    def test_add_path_at_the_root_is_refused_and_changes_nothing(self):
        self.assert_refused("add", "--path", str(self.package()))


if __name__ == "__main__":
    unittest.main()
