# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

"""Build the same Windows program twice, with and without edits to its inputs."""
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

BUILD = Path(__file__).resolve().parents[2] / "rattle/tests/windows/programs/build.py"
TOOL = """#!/usr/bin/env python3
import sys
from pathlib import Path
with open("calls", "a") as log:
    print(sys.argv[1], sys.argv[sys.argv.index("--crate-name") + 1], file=log)
Path(sys.argv[sys.argv.index("--output") + 1]).touch()
"""


@unittest.skipIf(os.name == "nt", "the stand-ins need executable scripts")
class ProgramBuild(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name)
        for name, text in {
            "library/core/BUILD.bazel": 'rattle_library(name="core", uses_core=False)',
            "library/core/src/lib.rt": "mod one;",
            "library/core/src/one.rt": "",
            "library/std/BUILD.bazel": 'rattle_library(name="std")',
            "library/std/src/lib.rt": "",
            "tests/programs/example/BUILD.bazel": 'program_test(name="example", deps=["//library/std"])',
            "tests/programs/example/src/main.rt": "",
        }.items():
            path = self.root / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
        for name in ("compiler", "linker"):
            path = self.root / name
            path.write_text(TOOL)
            path.chmod(0o755)

    def build(self):
        calls = self.root / "calls"
        calls.write_text("")
        run = subprocess.run([sys.executable, "-B", BUILD, "compiler", "linker", ".", "out"], cwd=self.root,
                             capture_output=True, text=True, env=dict(os.environ, REBUILD=""))
        self.assertEqual(run.returncode, 0, run.stderr)
        self.assertIn("BUILT", run.stdout)
        return calls.read_text().splitlines()

    def test_an_edit_rebuilds_what_depends_on_it(self):
        first = self.build()
        self.assertIn("object core", first)
        self.assertIn("object std", first)
        self.assertEqual(self.build(), [])
        (self.root / "tests/programs/example/src/main.rt").write_text("changed")
        self.assertEqual(self.build(), ["object example", "link example"])
        (self.root / "library/core/src/one.rt").write_text("changed")
        self.assertEqual(self.build(), first)

    def test_the_tools_and_flags_are_inputs(self):
        first = self.build()
        (self.root / "compiler").write_text(TOOL + "# changed\n")
        self.assertEqual(self.build(), first)
        (self.root / "linker").write_text(TOOL + "# changed\n")
        self.assertEqual(self.build(), ["object example", "link example"])
        (self.root / "tests/programs/example/BUILD.bazel").write_text(
            'program_test(name="example", deps=["//library/std"], debug_assertions=False)')
        self.assertEqual(self.build(), ["object example", "link example"])


if __name__ == "__main__":
    unittest.main()
