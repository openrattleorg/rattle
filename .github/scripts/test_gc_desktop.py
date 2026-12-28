# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""tools/gc/gc.py: the collector on a maintainer's desktop gets one narrow token and nothing else."""
import importlib.util
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parents[2]
spec = importlib.util.spec_from_file_location("gc_desktop", ROOT / "tools/gc/gc.py")
G = importlib.util.module_from_spec(spec)
spec.loader.exec_module(G)

FINE = "github_pat_" + "x" * 40


class Token(unittest.TestCase):
    def test_only_a_fine_grained_token_is_used(self):
        self.assertIsNone(G.usable(FINE))
        for broad in ("gho_abc", "ghp_abc", "ghs_abc", "ghu_abc", "abc", "", None):
            self.assertIsNotNone(G.usable(broad), broad)


class Environment(unittest.TestCase):
    def test_the_collector_gets_the_token_and_nothing_of_the_users(self):
        work = Path("/w")
        with mock.patch.dict(os.environ, {"GITHUB_TOKEN": "ghp_leak", "AWS_SECRET_ACCESS_KEY": "k",
                                          "HOME": "/Users/me", "PATH": "/bin"}, clear=True):
            env = G.child_env(FINE, work)
        self.assertEqual(env["GH_TOKEN"], FINE)
        self.assertEqual(env["GH_REPO"], G.REPO)
        self.assertEqual(env["GH_CONFIG_DIR"], "/w/gh")  # not the user's gh login
        self.assertEqual(env["HOME"], "/w")
        self.assertNotIn("ghp_leak", env.values())
        self.assertNotIn("AWS_SECRET_ACCESS_KEY", env)

    @unittest.skipUnless(sys.platform == "darwin", "sandbox-exec is macOS only")
    def test_the_sandbox_takes_the_keychain_and_credential_files(self):
        with tempfile.TemporaryDirectory() as home, tempfile.TemporaryDirectory() as work:
            home, work = Path(home).resolve(), Path(work).resolve()
            (home / ".ssh").mkdir()
            (home / ".ssh/id").write_text("secret")
            (home / "ok").write_text("fine")
            def run(code):
                return subprocess.run(["/usr/bin/sandbox-exec", "-D", f"WORK={work}", "-p", G.sandbox_profile(home),
                                       sys.executable, "-I", "-c", code], capture_output=True, text=True)
            self.assertEqual(run(f"print(open('{home}/ok').read())").stdout.strip(), "fine")
            self.assertNotEqual(run(f"open('{home}/.ssh/id').read()").returncode, 0)
            self.assertNotEqual(run(f"open('{home}/new','w').write('x')").returncode, 0)
            self.assertEqual(run(f"open('{work}/new','w').write('x')").returncode, 0)
            keychain = subprocess.run(["/usr/bin/sandbox-exec", "-D", f"WORK={work}", "-p", G.sandbox_profile(home),
                                       "/usr/bin/security", "find-generic-password", "-s", "openrattle-gc-absent", "-w"],
                                      capture_output=True, text=True)
            self.assertNotEqual(keychain.returncode, 0)

    def test_it_runs_mains_collector_in_the_temp_folder(self):
        cmd = G.command(Path("/w"))
        self.assertIn("/w/.github/scripts/ci_queue.py", cmd)
        self.assertEqual(cmd[-1], "sweep")
        self.assertEqual(set(G.FILES), {".github/scripts/ci_queue.py", "GC.yaml"})


class Schedule(unittest.TestCase):
    def test_every_desktop_system_gets_a_five_minute_schedule(self):
        for name in ("Darwin", "Linux"):
            with mock.patch.object(G, "system", return_value=name):
                files = G.schedule_files(Path("/r/tools/gc/gc.py"), "/py")
            text = "".join(files.values())
            self.assertTrue(files, name)
            self.assertIn("/r/tools/gc/gc.py", text)
            self.assertIn("once", text)
            self.assertTrue("300" in text or "5min" in text, name)
        task = G.windows_task(Path("C:/r/tools/gc/gc.py"), "C:/py.exe")
        self.assertEqual(task[task.index("/MO") + 1], "5")
        self.assertIn("once", task[-1])

    def test_the_policy_names_this_scheduler(self):
        self.assertIn("tools/gc/gc.py install", (ROOT / "GC.yaml").read_text(encoding="utf-8"))


if __name__ == "__main__":
    unittest.main()
