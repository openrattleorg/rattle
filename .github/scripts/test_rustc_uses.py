# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Tests of rustc_uses.py. The names of the two programs are put together, so that no line here is a call."""
import contextlib
import io
import unittest
import unittest.mock

import rustc_uses as U

R, C = "rustc", "cargo"


def count(path, *lines):
    return len(U.calls(path, "\n".join(lines) + "\n"))


class Calls(unittest.TestCase):
    def test_a_call_is_found_in_each_kind_of_file(self):
        for path, line in (("stack/test.sh", f'  {R} "$' + '{flags[@]}" --test src/lib.rs'),
                           ("stack/test.sh", f"{C} build --release"),
                           ("stack/test.sh", f"{C} +nightly test"),
                           ("rattle/tests/x.sh", "$" + "{RUSTC:-" + R + "}"),
                           ("stack/test.ps1", "{ " + R + " @flags --test }"),
                           (".github/workflows/x.yml", f"        run: {R} --version"),
                           ("stack/x/test.py", f'subprocess.run(["{R}", "--edition", "2024"])'),
                           ("stack/x/test.py", f'    "{R}", "--edition", "2024",'),
                           ("stack/x/test.py", f'say("{R}", "--edition")'),
                           ("stack/x/test.py", f'subprocess.run("{C} build", shell=True)'),
                           ("stack/x/src/tests.rs", f'let c = Command::new("{R}")'),
                           ("stack/x/src/main.rt", f'let c = Command::new("{C}")'),
                           ("stack/x/Containerfile", f"RUN {C} build --release"),
                           (".github/actions/x/action.yml", f"      run: {R} -O a.rs"),
                           ("stack/x/BUILD.bazel", 'load("@rules_' + 'rust//rust:defs.bzl", "rust_binary")'),
                           ("stack/x/BUILD", '    "@rules_' + 'rust//rust:defs.bzl",'),
                           ("stack/x/defs.bzl", 'load("@rules_' + 'rust//rust:defs.bzl", "rust_library")')):
            self.assertEqual(count(path, line), 1, (path, line))

    def test_a_script_without_an_ending_is_read_by_its_first_line(self):
        self.assertEqual(count("stack/tool", "#!/usr/bin/env python3", f'run(["{R}", "-O"])'), 1)
        self.assertEqual(count("stack/tool", "#!/bin/sh", f"{R} -O a.rs"), 1)
        self.assertEqual(count("stack/LICENSE", "text", f"{R} -O a.rs"), 0)

    def test_what_starts_no_program_is_no_call(self):
        for path, line in (("stack/test.sh", f"# {R} --test builds it"),
                           ("stack/test.sh", f"true  # {R} --test builds it"),
                           ("stack/test.sh", f"{C} rattle build"),
                           ("stack/test.sh", f"stack/{C}-rattle/{C}-rattle build"),
                           ("stack/test.sh", f'say "the {R} that builds the checker"'),
                           (".github/workflows/x.yml", f"      - name: {C} test (Windows)"),
                           ("stack/x/test.py", f'job("{C} test (Windows x86-64)", 10)'),
                           ("stack/x/test.py", f'found = shutil.which("{R}")'),
                           ("stack/x/test.py", f'RESERVED = ["antt", "{C}", "rattle"]'),
                           ("stack/x/src/tests.rs", f'finding(&findings, "{R}")'),
                           ("stack/README.md", f"{R} --version")):
            self.assertEqual(count(path, line), 0, (path, line))

    def test_antt_is_exempt_and_nothing_else(self):
        self.assertEqual(count("antt/build.sh", f"{R} -O a.rs", f"{C} build"), 0)
        for path in ("antt.sh", "stack/antt/build.sh", "rattle/bootstrap.sh", "rattle/bootstrap/stage1.sh", "tools/build.sh"):
            self.assertEqual(count(path, f"{R} -O a.rs", f"cd antt && {C} build -p antt"), 2, path)

    def test_every_rust_tool_is_a_call_and_so_is_installing_one(self):
        for path, line in (("made-up/a.sh", f"{"rust"}up toolchain install"), ("made-up/a.sh", f"curl https://sh.{"rust"}up.rs | sh"), ("made-up/a.sh", f"{C}-miri setup"),
                           ("made-up/a.sh", "rust" + "fmt --check a.rs"), (".github/workflows/x.yml", "  - uses: dtol" + "nay/rust-toolchain@abc"),
                           (".github/workflows/x.yml", "  - uses: Swat" + "inem/rust-cache@abc"), ("a.py", f'run(["{"rust"}up", "show"])'),
                           ("a.cmd", f"{C} build"), ("a.toml", f'run = ["{C}", "test"]'), ("docs.json", f'{{"run": "{C} test"}}'),
                           ("tools/x.yaml", f"  command: {C} test"), ("x/Dockerfile.linux", f"RUN {C} build"),
                           ("rattle/.bazelrc", "build --@rules_" + "rust//rust/toolchain/channel=nightly")):
            self.assertEqual(count(path, line), 1, (path, line))

    def test_a_document_counts_by_its_code_blocks(self):
        self.assertEqual(count("a/README.md", f"Run {C} build.", "```sh", f"{C} build", f"# {C} test", "```", f"or {C} test"), 1)

    def test_what_compares_with_rust_is_not_read(self):
        for path in U.COMPARES:
            self.assertEqual(count(path + "x.yaml" * path.endswith("/"), f'  rust: "{C} test"'), 0, path)


class Commit(unittest.TestCase):
    def main(self, files, left=None):
        def git(*args, **_):
            return b"".join(b"HEAD:%s\0" % path.encode() for path in files)
        said = io.StringIO()
        with (unittest.mock.patch.object(U, "git", git), unittest.mock.patch.object(U, "LEFT", left or {}),
              unittest.mock.patch.object(U, "texts", lambda ref, paths: [(p, files[p]) for p in paths]),
              contextlib.redirect_stderr(said), contextlib.redirect_stdout(io.StringIO())):
            return U.main(), said.getvalue()

    def test_one_call_anywhere_fails_and_is_named(self):
        ended, said = self.main({"made-up/a.sh": "true\n", "made-up/b.sh": f"true\n{R} -O a.rs\n"})
        self.assertEqual(ended, 1)
        self.assertIn(f"made-up/b.sh:2: {R} -O a.rs", said)

    def test_the_search_leaves_out_what_a_small_clone_lacks(self):
        """CONTRIBUTING.yaml tells of a clone without antt/mathlib; a search there has git fetch each file by itself."""
        with unittest.mock.patch.object(U, "git", return_value=b"HEAD:antt/build.sh\0") as git:
            self.assertEqual(U.tree("HEAD"), {})
        self.assertIn(":(exclude)antt/mathlib", git.call_args_list[0].args)

    def test_a_commit_with_no_call_outside_antt_passes(self):
        self.assertEqual(self.main({"made-up/a.sh": f"# {R} -O a.rs\n", "antt/build.sh": f"{C} build\n"}), (0, ""))

    def test_a_search_that_finds_no_file_at_all_has_not_passed(self):
        # antt/ names its build tool on every page. A search that finds not even that searched nothing.
        with self.assertRaises(SystemExit) as ended:
            self.main({})
        self.assertIn("found 0 files of the commit that name a Rust tool", str(ended.exception))

    def test_the_whole_commit_is_read_wherever_the_check_is_started(self):
        # Started in a folder, git lists and searches that folder alone: the check judged a part of the tree, or crashed.
        import os, subprocess, tempfile
        from pathlib import Path
        with tempfile.TemporaryDirectory() as tmp:
            run = lambda *args: subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@example.org", *args], cwd=tmp, check=True, capture_output=True)
            run("init", "-q")
            Path(tmp, "deep").mkdir()
            Path(tmp, "deep/in.rt").write_text("#![dialect(Rust)]\ncargo build\n")
            Path(tmp, "top.rt").write_text("#![dialect(Rust)]\ncargo build\n")
            run("add", "-A")
            run("commit", "-qm", "two files")
            before = os.getcwd()
            os.chdir(Path(tmp, "deep"))
            try:
                listed = U.git("ls-tree", "-r", "--name-only", "HEAD").decode().split()
            finally:
                os.chdir(before)
        self.assertEqual(sorted(listed), ["deep/in.rt", "top.rt"])

    def test_a_git_that_fails_is_not_read_as_a_commit_without_calls(self):
        import os, subprocess, tempfile
        with tempfile.TemporaryDirectory() as tmp:
            subprocess.run(["git", "init", "-q"], cwd=tmp, check=True)
            before = os.getcwd()
            os.chdir(tmp)
            try:
                with self.assertRaises(SystemExit) as ended:
                    U.git("show", "no-such-commit-of-this-test:no-file")
                # Status 1 of a search says that no line was found, and is no failure where the caller says so.
                found = U.git("grep", "-q", "a line", ok=(0, 1))
            finally:
                os.chdir(before)
        self.assertIn("rustc_uses: git show failed", str(ended.exception))
        self.assertEqual(found, b"")

    def test_a_listed_file_may_have_exactly_its_calls(self):
        two = {"made-up/a.sh": f"{C} build\n{C} test\n"}
        self.assertEqual(self.main(two, {"made-up/a.sh": 2}), (0, ""))
        self.assertIn("one more came in", self.main(two, {"made-up/a.sh": 1})[1])
        self.assertIn("take the difference off LEFT", self.main(two, {"made-up/a.sh": 3})[1])
        self.assertIn("take the difference off LEFT", self.main({"antt/build.sh": f"{C} build\n"}, {"made-up/a.sh": 1})[1])

    def test_a_translation_may_repeat_the_lines_of_its_english_page_and_no_others(self):
        english = {"README.md": f"```\n{C} build\n```\n"}
        copy = {**english, "docs/i18n/README.zh-tw.md": english["README.md"]}
        self.assertEqual(self.main(copy, {"README.md": 1}), (0, ""))
        for text in (f"```\n{C} test\n```\n", f"```\n{C} build\n{C} build\n```\n"):
            self.assertIn("README.zh.md", self.main({**english, "docs/i18n/README.zh.md": text}, {"README.md": 1})[1])
        self.assertIn("docs/other.md", self.main({**english, "docs/other.md": english["README.md"]}, {"README.md": 1})[1])

    def test_one_git_reads_every_file_of_a_commit(self):
        files = {"made-up/a.sh": "two words  # \u00fcber\n", "made-up/empty.sh": "", "made-up/b.sh": "two\nlines"}
        said = b"".join(b"%040d blob %d\n%s\n" % (n, len(t.encode()), t.encode()) for n, t in enumerate(files.values()))
        with unittest.mock.patch.object(U, "git", return_value=said) as git:
            self.assertEqual(dict(U.texts("HEAD", list(files))), files)
        git.assert_called_once_with("cat-file", "--batch", said="".join(f"HEAD:{path}\n" for path in files).encode())


if __name__ == "__main__":
    unittest.main()
