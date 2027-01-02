# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

"""Build the same Windows program twice, with and without edits to its inputs."""
import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

BUILD = Path(__file__).resolve().parents[2] / "rattle/tests/windows/programs/build.py"
TOOL_SCRIPT = """import sys
from pathlib import Path
with open("calls", "a", encoding="utf-8") as log:
    print(sys.argv[1], sys.argv[sys.argv.index("--crate-name") + 1], file=log)
Path(sys.argv[sys.argv.index("--output") + 1]).write_bytes(b"ok")
"""


class ProgramBuild(unittest.TestCase):
    """Exercise build.py caching on both Windows (.cmd stand-ins) and POSIX (executable scripts)."""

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
            path.write_text(text, encoding="utf-8")
        if os.name == "nt":
            (self.root / "tool_script").write_text(TOOL_SCRIPT, encoding="utf-8")
            self.compiler = "compiler.cmd"
            self.linker = "linker.cmd"
            wrapper = f'@"{sys.executable}" -B "%~dp0tool_script" %*\r\n'
            for name in (self.compiler, self.linker):
                (self.root / name).write_text(wrapper, encoding="utf-8")
        else:
            self.compiler = "compiler"
            self.linker = "linker"
            script = "#!/usr/bin/env python3\n" + TOOL_SCRIPT
            for name in (self.compiler, self.linker):
                path = self.root / name
                path.write_text(script, encoding="utf-8")
                path.chmod(0o755)

    def build(self, compiler=None, linker=None, rebuild=""):
        calls = self.root / "calls"
        calls.write_text("", encoding="utf-8")
        run = subprocess.run(
            [sys.executable, "-B", str(BUILD), compiler or self.compiler, linker or self.linker, ".", "out"],
            cwd=self.root, capture_output=True, text=True, env=dict(os.environ, REBUILD=rebuild),
        )
        self.assertEqual(run.returncode, 0, run.stderr)
        self.assertIn("BUILT", run.stdout)
        return calls.read_text(encoding="utf-8").splitlines()

    def test_an_edit_rebuilds_what_depends_on_it(self):
        first = self.build()
        self.assertIn("object core", first)
        self.assertIn("object std", first)
        self.assertEqual(self.build(), [])
        self.assertEqual(self.build(rebuild="0"), [])
        (self.root / "tests/programs/example/src/main.rt").write_text("changed", encoding="utf-8")
        self.assertEqual(self.build(), ["object example", "link example"])
        (self.root / "library/core/src/one.rt").write_text("changed", encoding="utf-8")
        self.assertEqual(self.build(), first)
        stamp = self.root / "out/exe/programs_example__example.exe.key"
        stamp.write_bytes(b"corrupt")
        self.assertEqual(self.build(), ["object example", "link example"])
        stamp.unlink()
        self.assertEqual(self.build(), ["object example", "link example"])
        self.assertEqual(self.build(rebuild="1"), first)

    def test_the_tools_and_flags_are_inputs(self):
        first = self.build()
        tool_file = self.root / self.compiler
        if os.name == "nt":
            # Windows hashes the .cmd wrapper itself; modify compiler.cmd content.
            tool_file.write_text(tool_file.read_text(encoding="utf-8") + "rem changed\r\n", encoding="utf-8")
        else:
            tool_file.write_text(tool_file.read_text(encoding="utf-8") + "# changed\n", encoding="utf-8")
            tool_file.chmod(0o755)
        self.assertEqual(self.build(), first)
        alt_compiler = "compiler_alt.cmd" if os.name == "nt" else "compiler_alt"
        alt_path = self.root / alt_compiler
        shutil.copy2(self.root / self.compiler, alt_path)
        self.assertEqual(self.build(compiler=alt_compiler), first)
        linker_file = self.root / self.linker
        if os.name == "nt":
            linker_file.write_text(linker_file.read_text(encoding="utf-8") + "rem changed\r\n", encoding="utf-8")
        else:
            linker_file.write_text(linker_file.read_text(encoding="utf-8") + "# changed\n", encoding="utf-8")
            linker_file.chmod(0o755)
        self.assertEqual(self.build(compiler=alt_compiler), ["object example", "link example"])
        (self.root / "tests/programs/example/BUILD.bazel").write_text(
            'program_test(name="example", deps=["//library/std"], debug_assertions=False)', encoding="utf-8")
        self.assertEqual(self.build(compiler=alt_compiler), ["object example", "link example"])


if __name__ == "__main__":
    unittest.main()
