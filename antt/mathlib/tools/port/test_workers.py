# SPDX-License-Identifier: Apache-2.0
"""check.py and find.py with their worker processes, and reach.py. Run in this folder: python -m unittest test_workers"""
import json
import os
import runpy
import shutil
import subprocess
import sys
import tempfile
import unittest
from unittest import mock
from pathlib import Path

TOOLS = Path(__file__).resolve().parent.parent
sys.path.append(str(TOOLS))

# Starts a script so that its workers import it without its arguments, as the fork server does on CPython 3.13.8+,
# 3.14.1 and 3.14.2 (gh-143706). With spawn and the arguments taken out, that happens on every version.
WITHOUT_ARGUMENTS = """
import multiprocessing, runpy, sys
from multiprocessing import spawn

multiprocessing.set_start_method("spawn")
prepared = spawn.get_preparation_data


def without_arguments(name):
    data = prepared(name)
    data.pop("sys_argv", None)
    return data


spawn.get_preparation_data = without_arguments
sys.argv = sys.argv[1:]
runpy.run_path(sys.argv[0], run_name="__main__")
"""


class Workers(unittest.TestCase):
    def test_a_draft_does_not_import_itself(self):
        with tempfile.TemporaryDirectory() as tmp:
            tmp = Path(tmp)
            for name in ("tools", "src/Base", "coded/src", "work/out/draft", "no-programs"):
                (tmp / name).mkdir(parents=True)
            shutil.copy(TOOLS / "check.py", tmp / "tools")
            for name in ("src/Lib.antt", "src/Base/Choice.antt", "coded/src/Lib.antt"):
                (tmp / name).write_text("", encoding="utf-8")
            first = {"kind": "data", "name": "d1", "lean": "D1", "sig": "data d1 : Type", "uses": [], "term_uses": []}
            second = {"kind": "def", "name": "d2", "lean": "D2", "sig": "d2 : Type", "body": "d2 = d1",
                      "uses": [["d1", "proof.A"]], "term_uses": []}
            (tmp / "work/out/draft/A.jsonl").write_text(
                "".join(json.dumps(row) + "\n" for row in ({"module": "A"}, first, second)), encoding="utf-8")
            # No `antt` on PATH: the script stops at its first check, after it has written the drafts' modules.
            done = subprocess.run(
                [sys.executable, "-B", "-c", WITHOUT_ARGUMENTS, str(tmp / "tools/check.py"), "--over", str(tmp / "work"),
                 str(tmp)], env={**os.environ, "PATH": str(tmp / "no-programs"), "JOBS": "2"},
                capture_output=True, text=True, timeout=120)
            self.assertEqual(done.returncode, 3, done.stdout + done.stderr)
            written = (tmp / "work/tree/src/A.antt").read_text(encoding="utf-8")
            self.assertIn("d2 = d1", written)
            self.assertNotIn("from proof.A ", written)


class NoAffinity(unittest.TestCase):
    """macOS has no os.sched_getaffinity."""

    def setUp(self):
        patch = mock.patch.dict(os.environ)
        patch.start()
        self.addCleanup(patch.stop)
        os.environ.pop("JOBS", None)
        kept = getattr(os, "sched_getaffinity", None)
        if kept:
            del os.sched_getaffinity
            self.addCleanup(setattr, os, "sched_getaffinity", kept)

    def test_check_starts_without_jobs(self):
        with mock.patch.object(sys, "argv", ["check.py"]):
            self.assertEqual(runpy.run_path(str(TOOLS / "check.py"))["JOBS"], os.cpu_count())

    def test_find_starts_its_workers(self):
        import find

        with tempfile.TemporaryDirectory() as tmp, mock.patch.object(find, "Pool") as pool:
            pool.return_value.__enter__.return_value.imap_unordered.return_value = []
            os.environ["XDG_CACHE_HOME"] = tmp
            with mock.patch.multiple(find, ROOT=Path(tmp), sources=lambda: [], table=lambda: ([],),
                                     roots=lambda: {"std": Path(tmp)}, gathered=lambda: None):
                with mock.patch("builtins.print"):
                    find.stated([])
                find.all_simp_lemmas()
        self.assertEqual(pool.call_args_list, [mock.call(min(8, os.cpu_count()))] * 2)


class Reach(unittest.TestCase):
    def test_a_submodule_imported_through_package_mathlib_is_kept(self):
        library = TOOLS.parent
        with tempfile.TemporaryDirectory() as tmp:
            project, out = Path(tmp) / "project", Path(tmp) / "mathlib"
            project.mkdir()
            out.mkdir()
            (project / "Lib.antt").write_text(
                "from package.mathlib.Core use Prelude.DecidableEq\n", encoding="utf-8"
            )
            (out / "antt-project.json").symlink_to(library / "antt-project.json")
            subprocess.run([sys.executable, TOOLS / "reach.py", out, project], check=True)
            self.assertTrue((out / "src/Core/Prelude.antt").is_file())
            self.assertIn("pub mod Prelude\n", (out / "src/Core.antt").read_text("utf-8"))


if __name__ == "__main__":
    unittest.main()
