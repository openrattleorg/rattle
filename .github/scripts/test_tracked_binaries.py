# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""tracked_binaries.py: no build output or huge file reaches the index."""
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

import tracked_binaries as T
import tree_checks

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
BIG = T.EXECUTABLE + 1


class Wired(unittest.TestCase):
    """Every way a commit reaches main runs the guard: the quick checks and the landing."""

    def test_the_repo_checks_run_it(self):
        self.assertIn(tree_checks.script("tracked_binaries.py"), [c.cmd for c in tree_checks.CHECKS])

    def test_the_landing_runs_it_before_the_push(self):
        text = (ROOT / "tools/maintainer/land-pr.sh").read_text(encoding="utf-8")
        self.assertIn("python3 -B .github/scripts/tree_checks.py", text)
        self.assertLess(text.index("tree_checks.py"), text.index("git push -q"))


class Rule(unittest.TestCase):
    def test_a_large_executable_is_refused(self):
        for head in (b"\x7fELF", b"\xcf\xfa\xed\xfe", b"\xca\xfe\xba\xbe", b"\xce\xfa\xed\xfe",
                     b"MZ\x90\x00", b"!<arch>\n"):
            self.assertIsNotNone(T.why_refused(BIG, head), head)

    def test_a_small_hand_made_executable_is_kept(self):
        self.assertIsNone(T.why_refused(236, b"\x7fELF"))
        self.assertIsNone(T.why_refused(T.EXECUTABLE, b"\x7fELF"))

    def test_large_text_is_kept_up_to_the_limit(self):
        self.assertIsNone(T.why_refused(4_402_127, b"Cate"))
        self.assertIsNotNone(T.why_refused(T.LARGEST + 1, b"Cate"))


class Index(unittest.TestCase):
    def run_in(self, files, **more):
        with tempfile.TemporaryDirectory() as tmp:
            env = dict(os.environ, GIT_CONFIG_GLOBAL=os.devnull, GIT_CONFIG_SYSTEM=os.devnull)
            subprocess.run(["git", "init", "-q"], cwd=tmp, check=True, env=env)
            for name, data in files.items():
                (Path(tmp) / name).parent.mkdir(parents=True, exist_ok=True)
                (Path(tmp) / name).write_bytes(data)
            subprocess.run(["git", "add", "-A"], cwd=tmp, check=True, env=env)
            return subprocess.run([sys.executable, "-B", str(HERE / "tracked_binaries.py")], cwd=tmp,
                                  capture_output=True, text=True, env=dict(env, **more))

    def test_a_staged_build_output_fails_and_is_named(self):
        out = self.run_in({"src/a.rs": b"fn main() {}\n", "build/rattle": b"\xcf\xfa\xed\xfe" + b"\0" * BIG})
        self.assertEqual(out.returncode, 1, out.stdout)
        self.assertIn("build/rattle: a Mach-O executable", out.stderr)

    def test_one_git_process_reads_every_large_file(self):
        """A process for each took minutes on this tree, so people would commit with --no-verify."""
        files = {f"names/{i}.txt": b"%d\n" % i * BIG for i in range(5)}
        files["out/lib.a"] = b"!<arch>\n" + b"\0" * BIG
        with tempfile.TemporaryDirectory() as tmp:
            log = Path(tmp) / "trace"
            out = self.run_in(files, GIT_TRACE=str(log))
            reads = [line for line in log.read_text().splitlines() if "built-in: git cat-file" in line]
        self.assertIn("out/lib.a: a static library", out.stderr)
        self.assertNotIn("names/", out.stderr)
        self.assertEqual(len(reads), 2, reads)  # the sizes, then the heads

    def test_a_clone_without_some_files_fetches_none_of_them(self):
        """Git fetches a file that a --filter clone lacks when its size is asked, one at a time: hours for mathlib's."""
        env = dict(os.environ, GIT_CONFIG_GLOBAL=os.devnull, GIT_CONFIG_SYSTEM=os.devnull)
        with tempfile.TemporaryDirectory() as tmp:
            def git(*args, cwd="from"):
                subprocess.run(["git", *args], cwd=Path(tmp, cwd), check=True, env=env, capture_output=True)
            for name, data in {"src/a.rs": b"fn main() {}\n", "left/b.txt": b"b\n"}.items():
                Path(tmp, "from", name).parent.mkdir(parents=True)
                Path(tmp, "from", name).write_bytes(data)
            git("init", "-q")
            git("config", "uploadpack.allowFilter", "true")
            git("config", "uploadpack.allowAnySHA1InWant", "true")
            git("add", "-A")
            git("-c", "user.name=t", "-c", "user.email=t", "commit", "-qm", "one")
            git("clone", "-q", "--filter=blob:none", "--no-checkout", Path(tmp, "from").as_uri(), "to", cwd=".")
            git("sparse-checkout", "set", "--no-cone", "/*", "!/left/", cwd="to")
            git("checkout", "-q", cwd="to")
            Path(tmp, "to/build").mkdir()
            Path(tmp, "to/build/rattle").write_bytes(b"\x7fELF" + b"\0" * BIG)
            Path(tmp, "to/late").mkdir()
            Path(tmp, "to/late/tool").write_bytes(b"\x7fELF" + b"\0" * BIG)
            git("add", "build", "late", cwd="to")
            # A change stays staged when its folder is left out afterwards.
            git("sparse-checkout", "set", "--no-cone", "/*", "!/left/", "!/late/", cwd="to")
            Path(tmp, "from").rename(Path(tmp, "away"))  # so a fetch fails
            out = subprocess.run([sys.executable, "-B", str(HERE / "tracked_binaries.py")], cwd=Path(tmp, "to"),
                                 capture_output=True, text=True, env=env)
        self.assertEqual(out.returncode, 1, out.stdout)
        self.assertEqual(out.stderr.count("::error::"), 2, out.stderr)
        self.assertIn("build/rattle: an ELF executable", out.stderr)
        self.assertIn("late/tool: an ELF executable", out.stderr)

    def left_out(self, promisor, commit):
        """The check's answer for an executable whose folder is left out, in a folder with a file named HEAD."""
        env = dict(os.environ, GIT_CONFIG_GLOBAL=os.devnull, GIT_CONFIG_SYSTEM=os.devnull)
        with tempfile.TemporaryDirectory() as tmp:
            def git(*args):
                subprocess.run(["git", *args], cwd=tmp, check=True, env=env, capture_output=True)
            git("init", "-q")
            git("config", "remote.origin.promisor", promisor)
            Path(tmp, "HEAD").write_bytes(b"text\n")
            Path(tmp, "left").mkdir()
            Path(tmp, "left/tool").write_bytes(b"\x7fELF" + b"\0" * BIG)
            git("add", "-A")
            if commit:
                git("-c", "user.name=t", "-c", "user.email=t", "commit", "-qm", "one")
            git("sparse-checkout", "set", "--no-cone", "/*", "!/left/")
            return subprocess.run([sys.executable, "-B", str(HERE / "tracked_binaries.py")], cwd=tmp,
                                  capture_output=True, text=True, env=env)

    def test_a_whole_clone_reads_what_its_checkout_leaves_out(self):
        """promisor=false says that nothing is missing, so a committed file that is left out is read too."""
        out = self.left_out("false", commit=True)
        self.assertEqual(out.returncode, 1, out.stdout)
        self.assertIn("left/tool: an ELF executable", out.stderr)

    def test_an_index_without_a_commit_is_read(self):
        out = self.left_out("true", commit=False)
        self.assertEqual(out.returncode, 1, out.stdout)
        self.assertIn("left/tool: an ELF executable", out.stderr)

    def test_source_and_small_fixtures_pass(self):
        out = self.run_in({"src/a.rs": b"fn main() {}\n", "examples/hello": b"\x7fELF" + b"\0" * 232})
        self.assertEqual(out.returncode, 0, out.stderr)


if __name__ == "__main__":
    unittest.main()
