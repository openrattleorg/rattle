# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

"""Build the same Windows program twice, with and without edits to its inputs."""
import ast
import os
import re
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


class Keywords(unittest.TestCase):
    """The scripts that run a `program_test` without Bazel read the keywords they know and pass over the others, so a
    misspelt or missing one would be no error there, and the package would not load in Bazel."""

    def test_every_keyword_of_a_program_test_is_one_that_its_rules_have(self):
        rattle = BUILD.parents[3]
        rules = {path.name: path.read_text(encoding="utf-8") for path in (rattle / "bazel").glob("*.bzl")}
        # The attributes of a rule that `program_test` never reaches are none of its keywords.
        reached = ("_binary", "_hosted_binary", "_conditional_binary")
        rule = re.compile(r"^(\w+) = (?:repository_)?rule\(\n.*?^\)", re.M | re.S)
        known = {"tags", "visibility"}.union(*(re.findall(r'"(\w+)": attr\.', rule.sub(lambda it: it[0] if it[1] in reached else "", text))
                                 for text in rules.values()))
        self.assertNotIn("harness", known)
        for text, name in (((rattle / "tests/defs.bzl").read_text(encoding="utf-8"), "program_test"),
                           (rules["rules.bzl"], "rattle_binary")):
            known.update(arg.arg for node in ast.parse(text).body
                         if isinstance(node, ast.FunctionDef) and node.name == name for arg in node.args.args)
        unknown, seen = [], 0
        for path in sorted(rattle.rglob("BUILD.bazel")):
            text = path.read_text(encoding="utf-8")
            if not re.search(r'load\("//tests:defs\.bzl",[^)]*"program_test"', text):
                continue
            for node in ast.walk(ast.parse(text)):
                if isinstance(node, ast.Call) and getattr(node.func, "id", "") == "program_test":
                    seen += 1
                    unknown += [f"{path.relative_to(rattle)}: {k.arg}" for k in node.keywords if k.arg and k.arg not in known]
        self.assertGreater(seen, 500)
        self.assertEqual(unknown, [])


if __name__ == "__main__":
    unittest.main()
