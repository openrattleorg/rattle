# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""STACK_PROGRAMS: the programs that a script of stack/ asks rattle.sh to build, and stack/programs.py,
which asks. The compiler and host linker are stand-ins that record their arguments.
"""
import importlib.util
import os
import stat
import subprocess
import tempfile
import unittest
from pathlib import Path
from unittest import mock

from test_stack_controls import rattle_sh_runs_here

STACK = Path(__file__).resolve().parents[2] / "stack"

# Each call is one line of $BUILT, with the unit separator after every argument. FAIL names a crate that does not build.
STAND_IN = """#!/bin/sh
printf '%s\\037' "$@" >> "$BUILT"
echo >> "$BUILT"
name=; out=
while [ $# -gt 0 ]; do
  case $1 in
    --crate-name) shift; name=$1 ;;
    -o|--output) shift; out=$1 ;;
    --codegen-output|--export-output) shift; : > "$1" ;;
  esac
  shift
done
if [ -n "$name" ] && [ "$name" = "${FAIL:-}" ]; then echo "error: $name does not build" >&2; exit 1; fi
printf '#!/bin/sh\\nexit 0\\n' > "$out"
chmod +x "$out"
"""


def load_programs():
    spec = importlib.util.spec_from_file_location("stack_programs", STACK / "programs.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def stand_in(path):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(STAND_IN)
    path.chmod(path.stat().st_mode | stat.S_IEXEC)


class Asked(unittest.TestCase):
    """A tree with the scripts alone, a stand-in compiler and one source file."""

    scripts = ("test.sh", "reach.sh", "rattle.sh")

    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        (self.root / "stack").mkdir()
        for name in self.scripts:
            (self.root / "stack" / name).write_bytes((STACK / name).read_bytes())
        self.source = self.root / "with a space" / "form.rs"
        self.source.parent.mkdir()
        self.source.write_text("fn main() {}\n")
        self.log = self.root / "built"
        self.out = self.root / "out"

    def run_script(self, command, programs, **env):
        """The run, and each call of the stand-in as the list of its arguments."""
        self.log.write_text("")
        result = subprocess.run(
            command, capture_output=True, text=True,
            env=dict(os.environ, BUILT=str(self.log),
                     STACK_OUT=str(self.out), STACK_BUILD_ONLY="1", STACK_PROGRAMS=programs, **env))
        return result, [line.split("\x1f")[:-1] for line in self.log.read_text().splitlines()]

    def line(self, name, *options, source=None):
        return "\t".join([name, str(source or self.source), *options])


@unittest.skipUnless(rattle_sh_runs_here(), "rattle.sh needs bash 4 and the realpath of GNU")
class WhatRattleShBuildsWhenAsked(Asked):
    def setUp(self):
        super().setUp()
        (self.root / "package" / "std-unwind").mkdir(parents=True)
        (self.root / "package" / "std-unwind" / "std.rti").write_text("")
        stand_in(self.root / "package" / "rattle")
        stand_in(self.root / "cc")
        harness = self.root / "rattle" / "bazel" / "harness"
        harness.mkdir(parents=True)
        for name in ("plain.rt", "protocol.rt"):
            (harness / name).write_text("")

    def run_rattle_sh(self, *crates, programs, **env):
        return self.run_script(
            ["bash", str(self.root / "stack" / "rattle.sh"), str(self.root / "package"), *crates],
            programs, CC=str(self.root / "cc"), **env)

    def test_a_program_is_built_on_the_named_crates_and_what_they_use(self):
        result, calls = self.run_rattle_sh("ui-web", programs=self.line("form"))
        self.assertIn("  form: built", result.stdout)
        steps = [call for call in calls if "--crate-name" in call and call[call.index("--crate-name") + 1] == "form"]
        self.assertEqual([call[0] for call in steps], ["interface", "bodies", "object", "link"])
        for call in calls:
            self.assertIn("--panic unwind", " ".join(call))
            self.assertEqual({Path(part).parent.name for part in call if Path(part).stem in ("core", "std")}, {"std-unwind"})
        self.assertEqual(calls[-4:], steps, "after the libraries")
        optimized = [call[call.index("--crate-name") + 1] for call in calls if "-O3" in call]
        self.assertEqual(optimized, ["crypto"])
        asked = self.out / "asked"
        self.assertIn(str(self.source), steps[0])
        self.assertEqual([Path(part).name for part in steps[0] if part.endswith(".rti") and "/lib/" in part],
                         ["ui_web.rti"])
        link = steps[-1]
        self.assertEqual(link[link.index("--output") + 1], str(asked / "form"))
        self.assertEqual([Path(part).name for part in link if "/lib/" in part],
                         ["ui.rts", "ui_state.rts", "json.rts", "ui_web.rts"])
        self.assertTrue(os.access(asked / "form", os.X_OK))
        self.assertNotIn("form:", "".join(line for line in result.stdout.splitlines() if line.startswith("ERROR")))

    def test_a_gpu_program_links_the_image_built_from_its_imports(self):
        result, calls = self.run_rattle_sh("gpu", programs=self.line("add"))
        self.assertIn("  add: built", result.stdout, result.stderr)
        imports, cc, link = calls[-3:]
        self.assertEqual((imports[0], link[0]), ("imports", "link"))
        self.assertEqual(cc[0], imports[imports.index("--output") + 1])
        self.assertIn("-pthread", cc)
        self.assertIn("-ldl", cc)
        image = cc[cc.index("-o") + 1]
        self.assertTrue(os.access(image, os.X_OK))
        self.assertEqual(link[link.index("--image") + 1], image)

    def test_options_are_refused_before_anything_is_built(self):
        result, calls = self.run_rattle_sh("ui-web", programs=self.line("form", "--cfg", "rpc_server"))
        self.assertEqual(result.returncode, 2)
        self.assertIn("form has options (--cfg rpc_server), and Rattle takes none", result.stderr)
        self.assertEqual(calls, [])

    def test_a_line_that_names_no_program_ends_the_run_before_anything_is_built(self):
        for name in ("json", "a/b"):
            result, calls = self.run_rattle_sh("ui-web", programs=self.line(name))
            self.assertEqual(result.returncode, 2, name)
            self.assertIn("rattle.sh: STACK_PROGRAMS", result.stderr)
            self.assertEqual(calls, [], name)

    def test_a_program_may_have_the_name_of_a_crate_that_the_run_does_not_build(self):
        result, calls = self.run_rattle_sh("json", programs=self.line("app"))
        self.assertIn("  app: built", result.stdout, result.stderr)
        result, calls = self.run_rattle_sh(programs=self.line("app"))
        self.assertEqual((result.returncode, calls), (2, []))

    def test_a_source_that_is_no_file_ends_the_run_before_anything_is_built(self):
        for programs in (self.line("form", source=self.root / "missing.rs"), "form"):
            result, calls = self.run_rattle_sh("json", programs=programs)
            self.assertEqual(result.returncode, 2, programs)
            self.assertIn("form has no source file", result.stderr)
            self.assertEqual(calls, [], programs)

    def test_a_program_that_does_not_build_is_an_error_of_the_run(self):
        result, _ = self.run_rattle_sh("json", programs=self.line("form"), FAIL="form")
        self.assertEqual(result.returncode, 1)
        self.assertIn("ERROR: form: the program that STACK_PROGRAMS asks for does not build: error: form does not",
                      result.stdout)


class WhatProgramsPyAsksFor(unittest.TestCase):
    def setUp(self):
        self.programs = load_programs()

    def test_a_program_is_a_line_of_its_name_its_source_and_its_options(self):
        lines = self.programs.lines({"shop": "/x/server.rs", "shop_server": (Path("/x/server.rs"), "--cfg", "rpc_server")})
        self.assertEqual(lines, "shop\t/x/server.rs\nshop_server\t/x/server.rs\t--cfg\trpc_server")

    def test_a_part_that_would_break_the_line_is_refused(self):
        for options in (("a\tb",), ("a\nb",), ("",)):
            with self.assertRaises(ValueError):
                self.programs.lines({"form": ("/x/form.rs", *options)})

    def test_the_compiler_that_compiler_sh_finds_builds_with_rattle_sh(self):
        with mock.patch.object(self.programs.subprocess, "run") as run:
            run.return_value.stdout = "/package\n"
            given = self.programs.build("/out", ["ui-live"], {"form": "/x/form.rs"})
        self.assertEqual(given, {"form": Path("/out/asked/form")})
        (found, found_options), (built, options) = run.call_args_list
        self.assertEqual(found[0], ["bash", str(STACK / "compiler.sh")])
        self.assertEqual(built[0], ["bash", str(STACK / "rattle.sh"), "/package", "ui-live"])
        self.assertTrue(found_options["check"] and options["check"])
        env = options["env"]
        self.assertEqual((env["STACK_OUT"], env["STACK_BUILD_ONLY"], env["STACK_PROGRAMS"]),
                         ("/out", "1", f"form\t{Path('/x/form.rs').resolve()}"))

    def test_a_system_that_rattle_does_not_build_for_is_refused_before_anything_runs(self):
        with mock.patch.object(self.programs.subprocess, "run") as run, self.assertRaises(SystemExit) as refused:
            self.programs.build("/out", ["image"], {}, system="Windows")
        self.assertIn("Rattle does not build for Windows yet", str(refused.exception))
        run.assert_not_called()


if __name__ == "__main__":
    unittest.main()
