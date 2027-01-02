# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""source_language.py: each planted file or line in the wrong language is refused, and upstream's Rust is not."""
import os
import subprocess
import tempfile
import unittest
from pathlib import Path

import source_language as S


GOOD = ["antt/crates/antt/src/lib.rs", "antt/Cargo.toml", "rattle/tests/dialect/unions/src/main.rt",
        "rattle/compiler/driver/src/modules.rt", "rattle/bootstrap/image/Cargo.toml"]


def kinds(problems):
    return sorted(p.split(":", 1)[0] for p in problems)


class State(unittest.TestCase):
    def test_upstreams_rust_and_the_tree_of_today_pass(self):
        self.assertEqual(S.state_problems(GOOD), [])

    def test_a_rust_file_in_a_new_place_is_refused(self):
        for f in ("tools/fast/src/main.rs", "newthing/lib.rs", ".github/scripts/x.rs", "win-model/a.rs", "stack/http/src/lib.rs"):
            self.assertEqual(kinds(S.state_problems(GOOD + [f])), ["rust-outside"], f)

    def test_a_new_cargo_crate_is_refused_and_upstreams_are_not(self):
        for f in ("rattle/tools/new/Cargo.toml", "tools/new/Cargo.toml"):
            self.assertEqual(kinds(S.state_problems(GOOD + [f])), ["cargo"], f)
        self.assertEqual(S.state_problems(GOOD + ["antt/crates/new/Cargo.toml", "antt/crates/new/src/lib.rs"]), [])


class DocComments(unittest.TestCase):
    PATH = "rattle/orm/src/lib.rt"

    def added(self, new, old="", upstream=""):
        return S.comment_problems({self.PATH: old}, {self.PATH: new}, {self.PATH: upstream})

    def test_a_new_item_with_no_comment_is_refused(self):
        for text in ("fn a() {}", "pub struct a;", "#[inline]\nfn a() {}", "impl B {\n    pub fn a() {}\n}"):
            self.assertEqual(kinds(self.added(text)), ["no-doc-comment"], text)

    def test_a_comment_above_attributes_counts(self):
        self.assertEqual(self.added("/// Does.\n#[inline]\nfn a() {}"), [])

    def test_what_needs_no_comment_passes(self):
        for text in ("fn main() {}", "#[test]\nfn a() {}", "impl T for B {\n    fn a() {}\n}",
                     "#[cfg(test)]\nmod tests {\n    fn a() {}\n}", "/// Does.\nfn b() {\n    fn a() {}\n}"):
            self.assertEqual(self.added(text), [], text)

    def test_what_a_string_holds_is_no_item(self):
        for string in ('"\nfn a() {}\n\\"\nfn b() {}\n"', 'r#"\nfn a() {}\n"\nfn b() {}\n"#', 'br"\nfn a() {}\\"'):
            self.assertEqual(self.added(f"const S: &str = {string};"), [], string)
            # The code goes on behind the string.
            self.assertEqual(kinds(self.added(f"const S: &str = {string};\nfn c() {{}}")), ["no-doc-comment"], string)

    def test_the_indent_in_a_string_does_not_count(self):
        self.assertEqual(self.added('impl T for B {\n    fn a() {\n        let b = r#"\nc\n"#;\n    }\n    fn d() {}\n}'), [])

    def test_a_quote_outside_a_string_hides_no_item(self):
        for text in ("// one \"\nfn a() {}\n// two \"", "/* \" */\nfn a() {}\n/* \" */", "const Q: char = '\"';\nfn a() {}\nconst R: char = '\"';",
                     "fn a<'a>(b: &'a str) {}\nconst Q: u8 = b'\\'';"):
            self.assertEqual(kinds(self.added(text)), ["no-doc-comment"], text)

    def test_an_item_that_was_there_or_is_upstreams_passes(self):
        self.assertEqual(self.added("fn a() {}\n", old="fn a() {}"), [])
        self.assertEqual(self.added("fn a() {}", upstream="fn a() {}"), [])
        self.assertEqual(S.comment_problems({"stack/x.rt": "fn a() {}"}, {"stack/y.rt": "fn a() {}"}, {}), [])


class UpToDate(unittest.TestCase):
    """A pull request into another branch than main, which brings that branch up to date with main."""
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        before = os.getcwd()
        self.addCleanup(os.chdir, before)
        os.chdir(self.root)
        self.git("init", "-q", "-b", "main")
        self.commit({"rattle/http/src/lib.rt": "/// A.\npub fn a() {}\n",
                     "rattle/http/src/how.rt": '// Git finds "unwind" in every commit.\n'})
        self.git("branch", "port")
        self.commit({"tools/new.py": "1\n", "rattle/http/src/lib.rt": "/// A.\npub fn a() {}\npub fn bare() {}\n",
                     "rattle/http/src/marked.rt": "#![dialect(Rust)]\n"})
        self.git("update-ref", "refs/remotes/origin/main", "main")
        self.git("checkout", "-q", "port")
        self.commit({"rattle/http/src/port.rt": "/// P.\npub fn p() {}\n"})
        self.base = self.git("rev-parse", "HEAD")
        self.git("merge", "-q", "-m", "main", "main")

    def git(self, *args):
        return subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@example.org", *args], check=True, capture_output=True,
                              text=True).stdout.strip()

    def commit(self, files):
        for path, text in files.items():
            (self.root / path).parent.mkdir(parents=True, exist_ok=True)
            (self.root / path).write_text(text)
        self.git("add", "-A")
        self.git("commit", "-qm", "files")

    def news(self):
        """What main() would say of the change alone."""
        import contextlib
        import io
        from unittest import mock
        said = io.StringIO()
        with mock.patch.object(S, "state_problems", lambda *args: []), \
                contextlib.redirect_stderr(said), contextlib.redirect_stdout(io.StringIO()):
            S.main(["--base", self.base])
        return kinds(line.removeprefix("source_language: ") for line in said.getvalue().splitlines() if "problem(s)" not in line)

    def test_what_main_already_has_is_not_new_in_another_branch(self):
        self.assertEqual(self.news(), [])

    def test_what_the_change_itself_adds_is_still_refused(self):
        self.commit({"tools/own.py": "1\n", "rattle/http/src/port.rt": "/// P.\npub fn p() {}\npub fn own() {}\n"})
        self.assertEqual(self.news(), ["no-doc-comment", "other-language-comes-in"])

    def test_a_change_into_main_gets_no_second_list(self):
        self.assertEqual(S.taken_from_main("refs/remotes/origin/main"), "")
        self.assertEqual(S.taken_from_main("refs/remotes/origin/main~1"), "")
        self.assertEqual(S.taken_from_main(self.base), self.git("rev-parse", "main"))

    def test_without_main_here_the_check_stays_as_strict(self):
        self.git("update-ref", "-d", "refs/remotes/origin/main")
        self.assertEqual(self.news(), ["dialect-comes-in", "no-doc-comment", "other-language-comes-in"])

    def test_a_bare_item_that_both_have_excuses_no_second_one(self):
        bare = "pub fn new() {}\n"
        both = {"a.rt": bare}
        inside = "pub mod m {\n    pub fn new() {}\n}\n"
        self.assertEqual(S.comment_problems(both, both, {}, both, both), [])
        self.assertEqual(kinds(S.comment_problems(both, {"a.rt": bare + inside}, {}, both, both)), ["no-doc-comment"])
        self.assertEqual(kinds(S.comment_problems(both, {"a.rt": bare, "b.rt": bare}, {}, both, both)), ["no-doc-comment"])

    def test_bare_items_that_each_side_got_by_itself_may_both_stay(self):
        bare = "pub fn new() {}\n"
        inside = "pub mod m {\n    pub fn new() {}\n}\n"
        self.assertEqual(S.comment_problems({"a.rt": bare}, {"a.rt": bare + inside}, {}, {"a.rt": inside}, {"a.rt": ""}), [])

    def test_an_item_that_upstream_and_main_both_have_excuses_one(self):
        bare, inside = "fn a() {}\n", "mod m {\n    fn a() {}\n}\n"
        both, gained = {"a.rt": bare}, {"a.rt": ""}
        self.assertEqual(S.comment_problems(gained, both, both, both, gained), [])
        self.assertEqual(kinds(S.comment_problems(gained, {"a.rt": bare + inside}, both, both, gained)), ["no-doc-comment"])


class Delta(unittest.TestCase):
    def test_the_paths_are_read_from_a_commit(self):
        before = os.getcwd()
        with tempfile.TemporaryDirectory() as folder:
            try:
                os.chdir(folder)
                for path in ("rattle/a.rt", "b.md"):
                    Path(path).parent.mkdir(parents=True, exist_ok=True)
                    Path(path).write_text("text\n")
                for args in (["init", "-q"], ["add", "."],
                             ["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-q", "-m", "a"]):
                    subprocess.run(["git", *args], check=True)
                Path("rattle/late.rt").write_text("not in the commit\n")
                files = S.tree("HEAD")
            finally:
                os.chdir(before)
        self.assertEqual(sorted(files), ["b.md", "rattle/a.rt"])

    def test_a_proved_file_renamed_to_rs_is_refused(self):
        old, new = ["rattle/http/src/head.rt"], ["rattle/http/src/head.rs"]
        self.assertEqual(kinds(S.delta_problems(old, new)), ["contracts-lost"])
        self.assertEqual(S.delta_problems(old, ["rattle/http/src/other.rs"]), [])
        self.assertEqual(S.delta_problems(["rattle/a.rs"], ["rattle/a.rt"]), [])


class Ban(unittest.TestCase):
    def test_no_new_rust_file_comes_in(self):
        for f in ("rattle/http/src/new.rs", "rattle/tests/dialect/new/src/main.rs", "antt/crates/antt/src/new.rs",
                  "stack/ui-web/examples/new.rs", "antt/crates/new/Cargo.toml"):
            self.assertEqual(kinds(S.comes_back(GOOD, GOOD + [f])), ["rust-comes-back"], f)
        self.assertEqual(S.comes_back(GOOD, GOOD + ["rattle/http/src/new.rt"]), [])

    def test_no_new_file_of_another_language_comes_in(self):
        for f in ("tools/new.py", ".github/scripts/test_new.py", "stack/test2.sh", "rattle/bootstrap/macos/a.ps1", "a.cmd", "site/a.ts"):
            self.assertEqual(kinds(S.comes_back(GOOD, GOOD + [f])), ["other-language-comes-in"], f)
            self.assertEqual(S.comes_back(GOOD + [f], GOOD + [f]), [], f)
            self.assertEqual(S.comes_back(GOOD, GOOD + [f], [f]), [], f)
        for f in ("win-model/A.lean", "antt/tests/a.antt", "rattle/BUILD.bazel", "rattle/defs.bzl", "site/app.js",
                  "rattle/tests/ffi/a.c", "tools/new.rt", "notes.md"):
            self.assertEqual(S.comes_back(GOOD, GOOD + [f]), [], f)
        self.assertEqual(S.comes_back(GOOD, GOOD + list(S.OPEN_BEFORE_THE_REFUSAL)), [])

    def test_a_file_kept_in_another_language_with_a_reason_comes_in(self):
        from unittest import mock
        table = {"rattle/bootstrap/first.py": "runs before there is a Rattle", "web/": "why", "a.py": "  "}
        with mock.patch.object(S, "KEPT", table):
            for f in ("rattle/bootstrap/first.py", "web/deep/b.py"):
                self.assertEqual(S.comes_back(GOOD, GOOD + [f]), [], f)
            for f in ("rattle/bootstrap/first.py.sh", "web.rb", "a.py"):
                self.assertEqual(kinds(S.comes_back(GOOD, GOOD + [f])), ["other-language-comes-in"], f)
            self.assertEqual(kinds(S.comes_back(GOOD, GOOD + ["web/b.rs"])), ["rust-comes-back"])

    def test_no_new_settings_of_a_rust_tool_come_in(self):
        for f in ("tools/fast/Cargo.lock", "rust-toolchain.toml", "rattle/rustfmt.toml", "antt/crates/new/clippy.toml",
                  "antt/crates/new/miri.sh", "rattle/.cargo/config.toml"):
            self.assertEqual(kinds(S.comes_back(GOOD, GOOD + [f])), ["rust-comes-back"], f)
        self.assertEqual(S.comes_back(GOOD, GOOD + ["stack/http/config.toml"]), [])

    def test_a_crate_of_plain_rattle_stays_plain(self):
        old = ["rattle/tools/format/src/main.rt", "rattle/http/src/lib.rs", "rattle/http/src/head.rt", "rattle/tests/dialect/a/src/main.rt"]
        self.assertEqual(kinds(S.dialect_comes_in(old, [], ["rattle/tools/format/src/new.rt"])), ["dialect-comes-in"])
        self.assertEqual(kinds(S.dialect_comes_in(old, [], ["rattle/tools/format/src/main.rt"])), ["dialect-comes-in"])
        for f in ("rattle/http/src/lib.rt", "rattle/tests/dialect/a/src/more.rt", "rattle/orm/src/lib.rt"):
            self.assertEqual(S.dialect_comes_in(old, [], [f]), [], f)
        self.assertEqual(S.dialect_comes_in(old, [old[0]], [old[0], "rattle/tools/format/src/new.rt"]), [])

    def test_a_file_in_the_dialect_that_main_has_excuses_no_other(self):
        old, theirs = ["rattle/tools/format/src/main.rt"], "rattle/tools/format/src/theirs.rt"
        self.assertEqual(S.dialect_comes_in(old, [], [theirs], [theirs]), [])
        said = S.dialect_comes_in(old, [], [theirs, "rattle/tools/format/src/own.rt"], [theirs])
        self.assertEqual(len(said), 1)
        self.assertIn("src/own.rt", said[0])

    def test_the_mark_of_the_dialect_is_read_from_a_commit(self):
        before = os.getcwd()
        with tempfile.TemporaryDirectory() as folder:
            try:
                os.chdir(folder)
                Path("a.rt").write_text("// one\n#![dialect(Rust)]\n")
                Path("b.rt").write_text("// #![dialect(Rust)] is not here\n")
                for args in (["init", "-q"], ["add", "."], ["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-q", "-m", "a"]):
                    subprocess.run(["git", *args], check=True)
                self.assertEqual(S.marked("HEAD"), ["a.rt"])
            finally:
                os.chdir(before)

    def test_a_rust_file_that_moves_is_new(self):
        self.assertEqual(kinds(S.comes_back(["stack/a/src/b.rs"], ["stack/a/src/c.rs"])), ["rust-comes-back"])
        self.assertEqual(S.comes_back(["stack/a/src/b.rs"], ["stack/a/src/b.rt"]), [])

    def test_upstreams_files_and_the_open_pull_requests_of_that_day_come_in(self):
        self.assertEqual(S.comes_back(GOOD, GOOD + ["antt/crates/antt/src/new.rs"], ["antt/crates/antt/src/new.rs"]), [])
        self.assertEqual(S.comes_back(GOOD, GOOD + list(S.BEFORE_THE_BAN)), [])


class Verdict(unittest.TestCase):
    """main() itself: what the parts find is what the check ends with."""
    def ended(self, argv, **found):
        from unittest import mock
        import contextlib
        import io
        parts = {name: [] for name in ("state_problems", "delta_problems", "comes_back", "dialect_comes_in")}
        parts.update(found)
        with contextlib.ExitStack() as stack:
            for name, problems in parts.items():
                stack.enter_context(mock.patch.object(S, name, lambda *args, problems=problems: list(problems)))
            for name, value in (("tree", []), ("git", ""), ("marked", []), ("taken_from_main", "")):
                stack.enter_context(mock.patch.object(S, name, lambda *args, value=value: value))
            stack.enter_context(contextlib.redirect_stderr(io.StringIO()))
            stack.enter_context(contextlib.redirect_stdout(io.StringIO()))
            return S.main(argv)

    def test_a_tree_with_no_problem_passes_and_one_problem_of_any_part_fails(self):
        self.assertEqual(self.ended([]), 0)
        self.assertEqual(self.ended(["--base", "main"]), 0)
        for part in ("state_problems",):
            self.assertEqual(self.ended([], **{part: ["it"]}), 1, part)
        for part in ("delta_problems", "comes_back", "dialect_comes_in"):
            self.assertEqual(self.ended(["--base", "main"], **{part: ["it"]}), 1, part)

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
                listed = sorted(set(S.git("ls-tree", "-r", "--name-only", "HEAD").split()) & set(S.marked("HEAD")))
            finally:
                os.chdir(before)
        self.assertEqual(sorted(listed), ["deep/in.rt", "top.rt"])

    def test_what_a_change_brings_is_judged_only_against_a_base(self):
        self.assertEqual(self.ended([], delta_problems=["it"]), 0)


if __name__ == "__main__":
    unittest.main()
