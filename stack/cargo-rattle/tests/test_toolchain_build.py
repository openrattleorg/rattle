# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

"""`build`, `run` and `check` take the compiler that `cargo rattle toolchain` chooses, as `test`,
`bench` and `fuzz` do: +NAME, then $RATTLE_COMPILER, then rattle-toolchain.toml, then the default.

Run: python3 -m unittest discover -s tests -p "test_toolchain_build.py" -v
"""

import os
import unittest
from pathlib import Path
from unittest import mock

from test_build import POSIX, Base, make_compiler, write
from test_cargo_rattle import cargo_rattle


@unittest.skipUnless(POSIX, "a toolchain is linked with a symbolic link")
class ToolchainBuildTests(Base):
    def setUp(self):
        super().setUp()
        home = mock.patch.object(cargo_rattle, "_toolchains_home", lambda: self.tmp / "home" / ".rattle")
        home.start()
        self.addCleanup(home.stop)
        self.mine = make_compiler(self.tmp / "mine")
        self.other = make_compiler(self.tmp / "other")
        for folder in (self.mine, self.other):
            (folder / "rattle").chmod(0o755)
        self.project_folder = self.project()

    def used(self):
        """The `rattle` program that the last build started."""
        self.assertTrue(self.fake.calls)
        return Path(self.fake.calls[-1][0][0]).resolve()

    def link(self, name, folder):
        code, out, err = self.run_in(self.work, "toolchain", "link", name, str(folder))
        self.assertEqual(code, 0, out + err)

    def test_the_default_toolchain_builds_when_nothing_else_is_named(self):
        self.link("mine", self.mine)
        self.assertEqual(self.run_in(self.work, "toolchain", "default", "mine")[0], 0)
        code, out, err = self.run_in(self.project_folder, "build")
        self.assertEqual(code, 0, out + err)
        self.assertEqual(self.used(), (self.mine / "rattle").resolve())

    def test_plus_name_beats_the_default_and_the_environment(self):
        self.link("mine", self.mine)
        self.link("other", self.other)
        with mock.patch.dict(os.environ, {"RATTLE_COMPILER": str(self.mine)}):
            code, out, err = self.run_in(self.project_folder, "+other", "build")
        self.assertEqual(code, 0, out + err)
        self.assertEqual(self.used(), (self.other / "rattle").resolve())

    def test_the_environment_beats_the_default_and_compiler_beats_both(self):
        self.link("mine", self.mine)
        with mock.patch.dict(os.environ, {"RATTLE_COMPILER": str(self.other)}):
            self.assertEqual(self.run_in(self.project_folder, "build")[0], 0)
            self.assertEqual(self.used(), (self.other / "rattle").resolve())
            self.assertEqual(self.run_in(self.project_folder, "build", "--compiler", str(self.mine))[0], 0)
            self.assertEqual(self.used(), (self.mine / "rattle").resolve())

    def test_the_pin_of_the_folder_beats_the_default(self):
        self.link("mine", self.mine)
        self.link("other", self.other)
        write(self.project_folder / "rattle-toolchain.toml", '[toolchain]\nchannel = "other"\n')
        code, out, err = self.run_in(self.project_folder, "check")
        self.assertEqual(code, 0, out + err)
        self.assertEqual(self.used(), (self.other / "rattle").resolve())

    def test_a_pin_that_is_not_installed_is_named_and_the_default_does_not_stand_in(self):
        self.link("mine", self.mine)
        write(self.project_folder / "rattle-toolchain.toml", '[toolchain]\nchannel = "gone"\n')
        code, out, err = self.run_in(self.project_folder, "build")
        self.assertEqual(code, 1)
        self.assertIn("the toolchain gone", err)
        self.assertEqual(self.fake.calls, [])

    def test_with_no_toolchain_the_search_goes_on_as_before(self):
        code, out, err = self.run_in(self.project_folder, "build")
        self.assertEqual(code, 1)
        self.assertIn("no Rattle compiler found", err)


if __name__ == "__main__":
    unittest.main()
