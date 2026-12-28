# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

"""What a project from somewhere else brings must not reach further than the project: links that a command
would write or read through, pipes among the sources, programs in its folder, and a finished `target`.

Run: python3 -m unittest discover -s tests -v
"""

import hashlib
import json
import os
import stat
import tempfile
import unittest
import zipfile
from pathlib import Path
from unittest import mock

from test_build import Base, write
from test_cargo_rattle import _cwd, cargo_rattle, run_cargo_rattle

POSIX = os.name != "nt"
MINE = "a file of the user, outside the project\n"
MANIFEST = {"name": "tiny", "version": "1.0.0", "crates": {"tiny": {"path": "."}}}


@unittest.skipUnless(POSIX, "links need a right on Windows")
class LinksInAProject(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory(prefix="cargo-rattle-links-")
        self.addCleanup(tmp.cleanup)
        self.tmp = Path(tmp.name).resolve()
        self.away = self.tmp / "away"
        self.away.mkdir()
        self.mine = write(self.away / "mine", MINE)
        self.here = self.tmp / "project"
        write(self.here / "src/lib.rt", "pub fn a() {}\n")
        self.manifest(MANIFEST)

    def manifest(self, data):
        write(self.here / "Rattle.json", json.dumps(data))

    def link(self, name, to=None):
        path = self.here / name
        path.parent.mkdir(parents=True, exist_ok=True)
        if path.is_file():
            path.unlink()
        path.symlink_to(to or self.mine)
        return path

    def refused(self, *argv, says="is a link"):
        with _cwd(self.here):
            code, out, err = run_cargo_rattle(*argv)
        self.assertNotEqual(code, 0, out)
        self.assertIn(says, err)
        self.assertNotIn("Traceback", err)
        self.assertEqual(self.mine.read_text(encoding="utf-8"), MINE)
        self.assertEqual(sorted(p.name for p in self.away.iterdir()), ["mine"])

    def archive(self):
        path = self.tmp / "dep-1.0.0.zip"
        with zipfile.ZipFile(path, "w") as z:
            z.writestr("dep-1.0.0/Rattle.json", json.dumps(
                {"name": "dep", "version": "1.0.0", "crates": {"dep": {"path": "."}}}))
            z.writestr("dep-1.0.0/src/lib.rt", "pub fn d() {}\n")
        return path.as_uri(), hashlib.sha256(path.read_bytes()).hexdigest()

    def test_pack_does_not_write_through_a_link(self):
        self.link("tiny-1.0.0.zip")
        self.refused("pack")

    def test_pack_takes_no_file_from_behind_a_link(self):
        for name in ("src/notes.rt", "LICENSE"):
            with self.subTest(name):
                link = self.link(name)
                self.refused("pack")
                self.assertFalse((self.here / "tiny-1.0.0.zip").exists())
                link.unlink()
        link = self.link("docs", self.away)
        self.refused("pack")
        link.unlink()
        self.mine.write_text(json.dumps(MANIFEST), encoding="utf-8")
        self.link("Rattle.json")
        with _cwd(self.here):
            code, _, err = run_cargo_rattle("pack")
        self.assertNotEqual(code, 0)
        self.assertIn("is a link", err)

    def test_pack_leaves_links_alone_that_are_no_part_of_the_package(self):
        self.link("target/debug/x")
        self.link(".git/x")
        self.link("bazel-out", self.away)
        with _cwd(self.here):
            code, _, err = run_cargo_rattle("pack")
        self.assertEqual(code, 0, err)

    def test_pack_refuses_a_pipe(self):
        os.mkfifo(self.here / "src/pipe.rt")
        self.refused("pack", says="neither a file nor a folder")

    def through_the_manifest(self, *argv, data=MANIFEST):
        """The manifest is a link to one outside: it has to stay as it is."""
        text = json.dumps(data)
        self.mine.write_text(text, encoding="utf-8")
        self.link("Rattle.json")
        with _cwd(self.here):
            code, out, err = run_cargo_rattle(*argv)
        self.assertEqual(self.mine.read_text(encoding="utf-8"), text)
        self.assertEqual(sorted(p.name for p in self.away.iterdir()), ["mine"])
        self.assertNotEqual(code, 0, out)
        self.assertIn("is a link", err)

    def test_add_does_not_write_through_the_manifest(self):
        self.through_the_manifest("add", self.archive()[0])

    def test_add_path_does_not_write_through_the_manifest(self):
        write(self.tmp / "dep/Rattle.json", json.dumps(
            {"name": "dep", "version": "1.0.0", "crates": {"dep": {"path": "."}}}))
        self.through_the_manifest("add", "--path", str(self.tmp / "dep"))

    def test_remove_does_not_write_through_the_manifest(self):
        url, digest = self.archive()
        self.through_the_manifest("remove", "dep", data={"packages": {
            "dep": {"version": "1.0.0", "url": url, "sha256": digest}}})

    def test_lock_does_not_write_through_a_link(self):
        self.link("Rattle.lock.json")
        self.refused("lock")

    def test_lock_does_not_make_the_file_that_a_link_names(self):
        self.link("Rattle.lock.json", self.away / "new")
        self.refused("lock")

    def test_update_stays_in_the_folder_of_the_manifest(self):
        url, digest = self.archive()
        old = {"packages": {"dep": {"version": "1.0.0", "url": url, "sha256": digest}}}
        text = json.dumps(old)
        (self.away / "mine").unlink()
        self.mine = write(self.away / "Rattle.json", text)
        self.link("Rattle.json")
        planned = []

        def plan(folder, *_args):
            planned.append(folder)
            return [(folder / "Rattle.json", {"packages": {}})], {"packages": []}, []
        with mock.patch.object(cargo_rattle, "plan_update", plan), _cwd(self.here):
            code, _, err = run_cargo_rattle("update")
        self.assertEqual(planned, [self.here])
        self.assertNotEqual(code, 0)
        self.assertIn("is a link", err)
        self.assertEqual(self.mine.read_text(encoding="utf-8"), text)
        self.assertEqual(sorted(p.name for p in self.away.iterdir()), ["Rattle.json"])

    def test_vendor_does_not_write_through_a_link(self):
        url, digest = self.archive()
        self.manifest({"packages": {"dep": {"version": "1.0.0", "url": url, "sha256": digest}}})
        self.link("vendor", self.away)
        self.refused("vendor")
        self.refused("vendor", "vendor/deeper")

    def test_vendor_deletes_nothing_behind_a_link(self):
        write(self.away / "old/.cargo-checksum.json", "{}")
        self.manifest({"packages": {}})
        self.link("vendor", self.away)
        before = sorted(p.as_posix() for p in self.away.rglob("*"))
        with _cwd(self.here):
            run_cargo_rattle("vendor")
        self.assertEqual(sorted(p.as_posix() for p in self.away.rglob("*")), before)

    def test_vendor_takes_an_absolute_folder_as_it_is_named(self):
        url, digest = self.archive()
        self.manifest({"packages": {"dep": {"version": "1.0.0", "url": url, "sha256": digest}}})
        disk = self.tmp / "disk"
        disk.mkdir()
        (self.tmp / "short").symlink_to(disk)
        with _cwd(self.here):
            code, _, err = run_cargo_rattle("vendor", str(self.tmp / "short"))
        self.assertEqual(code, 0, err)
        self.assertTrue((disk / "dep/src/lib.rt").is_file())

    def test_init_does_not_write_through_a_link(self):
        for name, to in ((".gitignore", self.mine), (".gitignore", self.away / "new"),
                         ("Rattle.json", self.away / "new"), ("src", self.away),
                         ("src/main.rt", self.away / "new")):
            with self.subTest(name=name, to=to.name):
                (self.here / "Rattle.json").unlink(missing_ok=True)
                (self.here / "src/lib.rt").unlink(missing_ok=True)
                if (self.here / "src").is_dir():
                    (self.here / "src").rmdir()
                link = self.link(name, to)
                self.refused("init", "--name", "tiny")
                link.unlink()


@unittest.skipUnless(POSIX, "links need a right on Windows")
class LinksInABuild(Base):
    def setUp(self):
        super().setUp()
        self.away = self.tmp / "away"
        self.away.mkdir()
        self.mine = write(self.away / "mine", MINE)
        self.folder = self.project()

    def refused(self, *argv, says="is a link"):
        code, out, err = self.run_in(self.folder, *argv, "--compiler", str(self.compiler))
        self.assertNotEqual(code, 0, out)
        self.assertIn(says, err)
        self.assertEqual(self.fake.calls, [])
        self.assertEqual(self.mine.read_text(encoding="utf-8"), MINE)
        self.assertEqual(sorted(p.name for p in self.away.iterdir()), ["mine"])

    def test_a_build_does_not_write_through_a_link(self):
        for name, to in (("target", self.away), ("target", Path("target")),
                         ("target/debug", self.away),
                         ("target/debug/hello", self.mine), ("target/debug/.hello.part", self.mine),
                         ("target/debug/.fingerprint", self.away)):
            with self.subTest(name):
                path = self.folder / name
                path.parent.mkdir(parents=True, exist_ok=True)
                path.symlink_to(to)
                self.refused("build")
                path.unlink()

    def test_a_target_folder_that_the_user_names_may_be_a_link(self):
        (self.tmp / "short").symlink_to(self.away)
        code, _, err = self.build(self.folder, "--target-dir", str(self.tmp / "short"))
        self.assertEqual(code, 0, err)
        self.assertTrue((self.away / "debug/hello").is_file())

    def test_clean_release_deletes_nothing_behind_a_link(self):
        kept = write(self.away / "release/kept", "x")
        (self.folder / "target").symlink_to(self.away)
        code, _, err = self.run_in(self.folder, "clean", "--release")
        self.assertNotEqual(code, 0)
        self.assertIn("is a link", err)
        self.assertTrue(kept.is_file())

    def test_unpacked_packages_do_not_go_through_a_link(self):
        path = self.folder / "target/packages"
        path.parent.mkdir()
        path.symlink_to(self.away)
        manifest = json.loads((self.folder / "Rattle.json").read_text(encoding="utf-8"))
        manifest["packages"] = {"dep": {"version": "1.0.0", "url": "file:///none", "sha256": "0" * 64}}
        write(self.folder / "Rattle.json", json.dumps(manifest))
        self.refused("build")

    def test_a_source_behind_a_link_is_not_built(self):
        for name, to in (("src/notes.rt", self.mine), ("src/more", self.away)):
            with self.subTest(name):
                (self.folder / name).symlink_to(to)
                self.refused("build")
                self.refused("check")
                (self.folder / name).unlink()

    def test_the_mark_of_an_open_editor_does_not_stop_a_build(self):
        (self.folder / "src/.#main.rt").symlink_to("someone@host.1234")
        code, _, err = self.build(self.folder)
        self.assertEqual(code, 0, err)
        self.fake.calls.clear()
        (self.folder / "src/.#more.rt").symlink_to(self.mine)
        self.refused("build")

    def test_a_crate_folder_behind_a_link_is_not_built(self):
        write(self.tmp / "other/src/lib.rt", "pub fn o() {}\n")
        (self.folder / "crates").symlink_to(self.tmp)
        manifest = json.loads((self.folder / "Rattle.json").read_text(encoding="utf-8"))
        manifest["crates"]["other"] = {"path": "crates/other"}
        write(self.folder / "Rattle.json", json.dumps(manifest))
        self.refused("build")

    def test_a_pipe_among_the_sources_does_not_stop_the_build_for_ever(self):
        os.mkfifo(self.folder / "src/pipe.rt")
        self.refused("build", says="neither a file nor a folder")

    def library(self):
        write(self.folder / "src/lib.rt", "/// text\npub fn a() {}\n")
        (self.folder / "src/main.rt").unlink()
        write(self.folder / "benches/speed.rt", "fn main() {}\n")
        write(self.folder / "fuzz/fuzz_targets/one.rt", "fn main() {}\n")

    def test_bench_and_fuzz_do_not_go_through_a_link(self):
        self.library()
        calls = []

        def compile_nothing(command, **_kwargs):
            calls.append(command)
            raise AssertionError("started")
        for command, name, to in (
                (("bench",), "target", self.away),
                (("bench",), "target/rattle-bench/speed.bin", self.mine),
                (("bench",), "target/rattle-bench/speed.json", self.mine),
                (("bench",), "benches/more.rt", self.mine),
                (("bench",), "src/more.rt", self.mine),
                (("fuzz", "run", "one"), "target/rattle-fuzz", self.away),
                (("fuzz", "run", "one"), "target/rattle-fuzz/one/target.bin", self.mine),
                (("fuzz", "run", "one"), "fuzz/corpus", self.away),
                (("fuzz", "run", "one"), "fuzz/artifacts/one", self.away),
                (("fuzz", "run", "one"), "fuzz/fuzz_targets/two.rt", self.mine)):
            with self.subTest(command=command[0], name=name):
                path = self.folder / name
                path.parent.mkdir(parents=True, exist_ok=True)
                path.symlink_to(to)
                with mock.patch.object(cargo_rattle.subprocess, "run", compile_nothing):
                    self.refused(*command)
                path.unlink()
        self.assertEqual(calls, [])

    def test_the_input_of_a_fuzz_run_is_not_written_through_a_link(self):
        (self.folder / "input").symlink_to(self.mine)
        with self.assertRaises(SystemExit):
            cargo_rattle.fuzz_run_input(Path("/usr/bin/true"), self.folder, b"data", 5)
        self.assertEqual(self.mine.read_text(encoding="utf-8"), MINE)

    def test_a_crate_of_a_bench_stays_inside_the_package(self):
        self.library()
        manifest = json.loads((self.folder / "Rattle.json").read_text(encoding="utf-8"))
        manifest["crates"]["hello"]["path"] = "../hello"
        write(self.folder / "Rattle.json", json.dumps(manifest))
        self.refused("bench", says="inside its package")


class ProgramsOfTheUser(unittest.TestCase):
    """`gh` and Bazel come from an absolute folder of PATH and from nowhere else."""

    def setUp(self):
        tmp = tempfile.TemporaryDirectory(prefix="cargo-rattle-path-")
        self.addCleanup(tmp.cleanup)
        self.tmp = Path(tmp.name).resolve()
        self.here, self.good = self.tmp / "project", self.tmp / "good"
        for folder in (self.here, self.here / "bin", self.good):
            folder.mkdir()
        self.started = []

        def run(command, **_kwargs):
            self.started.append(command[0])
            return mock.Mock(returncode=0, stdout="", stderr="")
        for patch in (mock.patch.object(cargo_rattle.subprocess, "run", run), _cwd(self.here)):
            patch.__enter__()
            self.addCleanup(patch.__exit__, None, None, None)

    def program(self, path):
        write(path, "x")
        path.chmod(0o755)
        return path

    def both(self, suffix):
        for start, name in ((lambda: cargo_rattle.run_gh(["api", "user"]), "gh"),
                            (lambda: cargo_rattle.run_bazel(["query"], self.here), "bazel")):
            for place in (self.here, self.here / "bin"):
                self.program(place / (name + suffix))
            path = os.pathsep.join(["", ".", "bin", str(self.good)])
            with self.subTest(name), mock.patch.dict(os.environ, {"PATH": path}):
                os.environ.pop("BAZEL", None)
                with self.assertRaises((cargo_rattle.Refusal, SystemExit)):
                    start()
                self.assertEqual(self.started, [])
                good = self.program(self.good / (name + suffix))
                start()
                self.assertEqual(self.started, [str(good)])
                self.started.clear()

    def test_not_from_the_project(self):
        with mock.patch.object(cargo_rattle, "IS_WINDOWS", False):
            self.both("")

    def test_not_from_the_project_on_windows(self):
        with mock.patch.object(cargo_rattle, "IS_WINDOWS", True):
            self.both(".exe")

    def test_the_bazel_that_the_user_names(self):
        named = self.program(self.tmp / "my/bazel-9")
        with mock.patch.object(cargo_rattle, "IS_WINDOWS", False):
            for value in (str(named), os.path.join("..", "my", "bazel-9")):
                with self.subTest(value), mock.patch.dict(os.environ, {"BAZEL": value}):
                    cargo_rattle.run_bazel(["query"], self.good)
                    self.assertEqual(self.started.pop(), str(named))
            with mock.patch.dict(os.environ, {"BAZEL": "bazel-9", "PATH": str(named.parent)}):
                cargo_rattle.run_bazel(["query"], self.good)
                self.assertEqual(self.started.pop(), str(named))


class ATargetThatCameAlong(Base):
    """What `target` holds passes for a finished build only when this user's builds made it."""

    def elsewhere(self):
        """Another user, with the same compiler at the same path: only the home folder differs."""
        return mock.patch.object(Path, "home", return_value=self.tmp / "home2")

    def test_a_program_built_by_someone_else_is_built_again(self):
        folder = self.project()
        with self.elsewhere():
            self.assertEqual(self.build(folder)[0], 0)
        write(folder / "target/debug/hello", "not what the compiler made")
        self.fake.calls.clear()
        self.assertEqual(self.build(folder)[0], 0)
        self.assertEqual(self.fake.steps(), ["build"])
        self.assertNotIn(b"not what", (folder / "target/debug/hello").read_bytes())
        self.fake.calls.clear()
        self.assertEqual(self.build(folder)[0], 0)
        self.assertEqual(self.fake.steps(), [], "a second build of the same user is fresh")

    def test_a_program_that_was_changed_is_built_again(self):
        folder = self.project()
        self.assertEqual(self.build(folder)[0], 0)
        write(folder / "target/debug/hello", "not what the compiler made")
        self.fake.calls.clear()
        self.assertEqual(self.build(folder)[0], 0)
        self.assertEqual(self.fake.steps(), ["build"])

    def test_every_output_of_a_library_counts(self):
        folder = self.two_crates()
        self.assertEqual(self.build(folder, "--lib")[0], 0)
        made = [p for p in (folder / "target/debug").iterdir() if p.is_file()]
        self.assertGreater(len(made), 4)
        for file in made:
            with self.subTest(file.name):
                was = file.read_bytes()
                file.write_bytes(b"another")
                self.fake.calls.clear()
                self.assertEqual(self.build(folder, "--lib")[0], 0)
                self.assertNotEqual(self.fake.calls, [])
                self.assertEqual(file.read_bytes(), was)

    def test_a_check_by_someone_else_does_not_count(self):
        folder = self.project()
        with self.elsewhere():
            self.assertEqual(self.run_in(folder, "check", "--compiler", str(self.compiler))[0], 0)
        self.fake.calls.clear()
        self.assertEqual(self.run_in(folder, "check", "--compiler", str(self.compiler))[0], 0)
        self.assertNotEqual(self.fake.calls, [])

    def test_the_key_is_the_users_alone(self):
        self.assertEqual(self.build(self.project())[0], 0)
        key = self.tmp / "home/.rattle/build-key"
        self.assertEqual(len(key.read_bytes()), 32)
        if POSIX:
            self.assertEqual(stat.S_IMODE(key.stat().st_mode), 0o600)

    def test_without_a_home_every_build_is_a_new_one(self):
        folder = self.project()
        write(self.tmp / "file", "x")
        with mock.patch.object(Path, "home", return_value=self.tmp / "file"):
            for _ in range(2):
                self.fake.calls.clear()
                code, _, err = self.build(folder)
                self.assertEqual(code, 0, err)
                self.assertEqual(self.fake.steps(), ["build"])


if __name__ == "__main__":
    unittest.main()
