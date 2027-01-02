# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Exercise Mac package selection without running native code on the test host."""
import json
from pathlib import Path
from unittest import mock

from test_build import Base, STD, cargo_rattle, write


class MacPackage(Base):
    def setUp(self):
        super().setUp()
        host = mock.patch.object(cargo_rattle.sys, "platform", "darwin")
        host.start()
        self.addCleanup(host.stop)
        attrs = mock.patch.object(cargo_rattle, "mac_attributes", return_value=[], create=True)
        attrs.start()
        self.addCleanup(attrs.stop)
        write(self.compiler / "libantt_facade.dylib", "library")
        for lib in STD:
            write(self.compiler / "std" / (lib + ".rtb"), "body")

    def test_release_targets_native_whole_program(self):
        folder = self.project()
        code, _, err = self.build(folder, "--release")
        self.assertEqual(code, 0, err)
        command, = self.fake.commands("build")
        self.assertIn("--unproved", command)
        self.assertIn("-O3", command)
        self.assertIn("--whole-program", command)
        self.assertEqual(command[command.index("--target") + 1], "arm64-macos")

    def test_library_build_leaves_bodies_and_never_asks_for_an_x86_object(self):
        folder = self.two_crates()
        code, _, err = self.build(folder, "--lib")
        self.assertEqual(code, 0, err)
        self.assertEqual(self.fake.steps(), ["interface", "bodies"] * 2)
        for lib in ("app_a", "app_b"):
            self.assertTrue((folder / "target/debug" / (lib + ".rtb")).is_file())

    def test_replacing_a_body_of_the_same_size_invalidates_a_build(self):
        folder = self.project()
        self.assertEqual(self.build(folder)[0], 0)
        self.assertEqual(self.build(folder)[0], 0)
        self.assertEqual(len(self.fake.calls), 1)
        write(self.compiler / "std/core.rtb", "edit")
        self.assertEqual(self.build(folder)[0], 0)
        self.assertEqual(len(self.fake.calls), 2)

    def test_incomplete_mac_package_never_falls_back_to_linux(self):
        folder = self.project()
        (self.compiler / "std/os.rtc").unlink()
        code, _, err = self.build(folder)
        self.assertNotEqual(code, 0)
        self.assertIn("os.rtc", err)
        self.assertFalse(self.fake.calls)

    def test_full_check_catches_a_broken_library(self):
        folder = self.two_crates()
        self.fake.fail_on = "bodies"
        code, _, err = self.run_in(folder, "check", "--compiler", str(self.compiler))
        self.assertEqual(code, 101, err)
        self.assertNotIn("object", self.fake.steps())
        self.assertIn("expected", err)

    def test_check_includes_a_library_unused_by_the_selected_program(self):
        folder = self.two_crates()
        manifest = folder / "Rattle.json"
        data = json.loads(manifest.read_text(encoding="utf-8"))
        data["crates"]["app"]["deps"] = ["std"]
        write(manifest, json.dumps(data))
        self.assertEqual(self.build(folder, "--bin", "app")[0], 0)
        self.assertEqual(self.fake.steps(), ["build"])
        code, _, err = self.run_in(folder, "check", "--compiler", str(self.compiler))
        self.assertEqual(code, 0, err)
        bodies = self.fake.commands("bodies")
        self.assertCountEqual([cmd[cmd.index("--crate-name") + 1] for cmd in bodies],
                              ["app", "app_a", "app_b"])
        for cmd in bodies:
            self.assertEqual(cmd[cmd.index("--target") + 1], "arm64-macos")

    def test_unreadable_target_is_a_package_error(self):
        marker = self.compiler / "TARGET"
        write(marker, "arm64-macos\n")
        folder = self.project()
        read = Path.read_bytes
        def denied(path):
            if path == marker:
                raise PermissionError("access denied")
            return read(path)
        with mock.patch.object(Path, "read_bytes", denied):
            code, _, err = self.build(folder)
        self.assertNotEqual(code, 0)
        self.assertIn(str(marker), err)
        self.assertIn("access denied", err)
        self.assertFalse(self.fake.calls)

    def test_unreadable_body_during_cache_check_stops_the_build(self):
        folder = self.project()
        body = self.compiler / "std/core.rtb"
        digest = cargo_rattle.sha256_file
        def denied(path):
            if path == body:
                raise PermissionError("access denied")
            return digest(path)
        with mock.patch.object(cargo_rattle, "sha256_file", denied):
            code, _, err = self.build(folder)
        self.assertNotEqual(code, 0)
        self.assertIn(str(body), err)
        self.assertIn("access denied", err)
        self.assertFalse(self.fake.calls)

    def test_the_mac_hint_does_not_recommend_downloading_a_linux_binary(self):
        with mock.patch.object(cargo_rattle, "locate_compiler", return_value=None), \
                mock.patch.object(cargo_rattle, "compiler_nearby", return_value=None):
            code, _, err = self.run_in(self.project(), "build")
        self.assertNotEqual(code, 0)
        self.assertIn("rattle-aarch64-macos", err)
        self.assertIn("--compiler", err)
        self.assertNotIn("download rattle-x86_64-linux", err)

    def test_quarantined_facade_is_reported_before_launch(self):
        folder = self.project()
        marker = self.compiler / "libantt_facade.dylib"
        with mock.patch.object(cargo_rattle, "mac_attributes",
                               side_effect=lambda path: ["com.apple.quarantine"] if path == marker else []):
            code, _, err = self.build(folder)
        self.assertNotEqual(code, 0)
        self.assertIn(str(marker), err)
        self.assertIn("quarantine", err)
        self.assertFalse(self.fake.calls)

    def test_nearby_hint_keeps_the_order_and_deduplicates(self):
        names = cargo_rattle._with_unpacked([self.work, self.work], nearby=True)
        mac = self.work / "rattle-aarch64-macos"
        self.assertEqual(names[:3], [self.work, mac, mac / mac.name])
        self.assertEqual(len(names), len(set(names)))

    def test_named_package_missing_both_identifiers_is_refused(self):
        folder = self.project()
        (self.compiler / "libantt_facade.dylib").unlink()
        self.compiler = self.compiler.rename(self.work / "rattle-aarch64-macos")
        code, _, err = self.build(folder)
        self.assertNotEqual(code, 0)
        self.assertIn("libantt_facade.dylib", err)
        self.assertFalse(self.fake.calls)

    def test_a_directory_alias_keeps_the_package_identity(self):
        # Simulate the link on Windows too, where creating one can require privileges.
        folder = self.project()
        (self.compiler / "libantt_facade.dylib").unlink()
        resolve = Path.resolve

        def linked(path, *args, **kwargs):
            if path == self.compiler:
                return self.work / "rattle-aarch64-macos"
            return resolve(path, *args, **kwargs)

        with mock.patch.object(Path, "resolve", linked):
            code, _, err = self.build(folder)
        self.assertNotEqual(code, 0)
        self.assertIn("libantt_facade.dylib", err)
        self.assertFalse(self.fake.calls)

    def test_download_requires_explicit_selection(self):
        downloads = Path.home() / "Downloads"
        downloads.mkdir(parents=True, exist_ok=True)
        self.compiler = self.compiler.rename(downloads / "rattle-aarch64-macos")
        self.assertNotIn(self.compiler, cargo_rattle._package_folders())
        self.assertNotIn(self.compiler / self.compiler.name, cargo_rattle._package_folders())
        folder = self.project()
        self.assertIsNone(cargo_rattle.locate_compiler(None))
        self.assertEqual(self.build(folder)[0], 0)
        command, = self.fake.commands("build")
        self.assertEqual(command[command.index("--target") + 1], "arm64-macos")

    def test_legacy_package_keeps_its_target(self):
        (self.compiler / "libantt_facade.dylib").unlink()
        compiler = cargo_rattle.compiler_or_die(str(self.compiler))
        self.assertEqual(compiler.target, cargo_rattle.compiler_names()[2])
        self.assertFalse(compiler.macos)

    def test_wrong_target_is_refused_before_launch(self):
        write(self.compiler / "TARGET", "x86_64-linux\n")
        code, _, err = self.build(self.project())
        self.assertNotEqual(code, 0)
        self.assertIn("wrong target", err)
        self.assertFalse(self.fake.calls)
