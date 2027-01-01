#!/usr/bin/env python3
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Tests of tools/maintainer/merge_tier.py: which tier a change gets, and that nothing doubtful is ever a yes."""
import contextlib
import importlib.util
import io
import json
import pathlib
import unittest
from unittest import mock

PATH = pathlib.Path(__file__).resolve().parents[2] / "tools/maintainer/merge_tier.py"
spec = importlib.util.spec_from_file_location("merge_tier", PATH)
merge_tier = importlib.util.module_from_spec(spec)
spec.loader.exec_module(merge_tier)
gate = merge_tier.gate

HEAD, OTHER = "a" * 40, "b" * 40
CRATES = {"ui": set(), "ui-web": {"ui"}, "redis": set()}
BEFORE = '''#!/usr/bin/env python3
"""Plants bugs."""
import sys

LIMIT = 3
CONTROLS = [
    # The first crate.
    ("ui", "ui/src/lib.rs", "a < b", "a <= b",
     "a_limit_is_kept"),
    ("ui-web", "ui-web/src/js.rs", "one()", "two()", ("js::a_call_runs_once", "js::it_ends")),
    ("redis", "redis/src/lib.rs", "x", "", "a_reply_is_read"),
]


def main():
    return run(CONTROLS, LIMIT)
'''
LAST = '    ("redis", "redis/src/lib.rs", "x", "", "a_reply_is_read"),\n'
ROW = '    ("ui", "ui/src/tree.rs", "next()", "back()", "tree::a_key_moves_on"),\n'
FRESH = ("ui", "ui/src/tree.rs", "next()", "back()", ("tree::a_key_moves_on",))
RULES = """* @noler-projects @openrattleorg/core-maintainers
/stack/
/docs/
/stack/crypto/ @noler-projects @openrattleorg/core-maintainers
/stack/controls.py @noler-projects @openrattleorg/core-maintainers
/antt/examples/
/tools/ @noler-projects
/.github/ @noler-projects
"""
CTX = {"policy": gate.load_policy((merge_tier.ROOT / ".github/automerge.yaml").read_text(encoding="utf-8")),
       "owners": gate.owner_rules(RULES), "packages": {}, "tree_lower": {}, "known_hosts": set()}
PR = {"state": "open", "draft": False, "base_ref": "main", "mergeable": True, "labels": [], "changes_requested": False,
      "open_threads": 0, "moved": False, "author_id": 7, "author_login": "alice", "author_type": "User",
      "commit_author_ids": [7], "commits": 1, "age_minutes": 9.0}
CHECKS = [{"name": name, "app": "github-actions", "status": "completed", "conclusion": "success", "started": "1"}
          for name in ("ci-ok", "trusted-base", "stack library tests (part 1)")]


def file(path, new="new\n", old="old\n", status="M"):
    return {"path": path, "status": status, "old_mode": "100644", "new_mode": "100644",
            "old": old.encode(), "data": new.encode()}


MODS = "// (a test reads it too)\npub(crate) mod tree;\n" + "".join(
    f"mod {name};\n" for name in ("a", "twice", "inline", "one", "below", "helper", "late", "many", "deep"))
SOURCES = {"ui/src/lib.rs": MODS + "#[cfg(test)]\n// why\n#[allow(dead_code)]\nmod hello_vectors;\n"
           "#[cfg(all(unix, test))]\nmod tests;\nfn f() { a }\n", "ui-web/src/lib.rs": "mod a;", "redis/src/lib.rs": "x",
           "ui/src/tree.rs": "fn go() { next() }\n", "ui/src/a.rs": "fn f() { a }\n", "ui-web/src/a.rs": "a",
           "ui/src/tests.rs": "a", "ui/tests/a.rs": "a", "ui/src/twice.rs": "a a", "ui/src/hello_vectors.rs": "a",
           "ui/src/nowhere.rs": "a", "ui/src/deep/mod.rs": "mod inner;\n#[cfg(test)]\nmod hidden;\n",
           "ui/src/deep/inner.rt": "a", "ui/src/deep/hidden.rt": "a", "ui/src/deep/hidden/more.rt": "a",
           "ui/src/ui.js": "a", "ui/src/deep/hidden.rs": "mod more;",
           "ui/src/inline.rs": "fn b() {}\n#[cfg(test)]\nmod tests {\n    fn f() { a }\n}\n",
           "ui/src/late.rs": "#[cfg(all(unix, test))]\n#[allow(dead_code)]\nmod tests {\n    fn f() { a }\n}\n",
           "ui/src/helper.rs": "fn b() {}\n#[cfg(test)]\nconst A: u8 = a;\n",
           "ui/src/many.rs": "#[cfg(test)]\nmod x;\n#[cfg(test)]\nfn f() { a }\n",
           "ui/src/one.rs": "fn b() {}\n#[test]\nfn f() { a }\n",
           "ui/src/below.rs": "#[cfg(test)]\n#[allow(dead_code)]\nmod tests;\nfn f() { a }\n"}


def tier(*files):
    return merge_tier.tier(list(files), CTX, CRATES, SOURCES.get)


def controls(after, before=BEFORE):
    return tier(file("stack/ui/src/tree.rt"), file(merge_tier.CONTROLS, after, before))


def with_row(row, before=BEFORE):
    return before.replace(LAST, LAST + row)


class Tiers(unittest.TestCase):
    def test_no_owner_is_tier_0(self):
        self.assertEqual(tier(file("stack/ui/src/lib.rt"), file("docs/a.md"))[0], 0)

    def test_a_new_row_alone_is_tier_1(self):
        for after in (with_row(ROW), BEFORE.replace("CONTROLS = [\n", "CONTROLS = [\n    # A new part.\n" + ROW)):
            level, reasons, rows = controls(after)
            self.assertEqual((level, rows), (1, [FRESH]), reasons)

    def test_another_owned_path_is_tier_2(self):
        self.assertEqual(controls(with_row(ROW))[0], 1)
        for path in ("stack/crypto/src/lib.rs", "MODULE.bazel", "ptx-model/a.md"):
            self.assertEqual(tier(file(path), file(merge_tier.CONTROLS, with_row(ROW), BEFORE))[0], 2, path)
            self.assertEqual(tier(file(path))[0], 2, path)

    def test_people_only_is_tier_3(self):
        for path in ("antt/lib/a.antt", "rattle/logic/a.antt", ".github/CODEOWNERS", "tools/check.py", "LICENSE",
                     "stack/ui/LICENSE-MIT", "stack/ui/licence.txt", "stack/NOTICE_ui", "stack/ui/licenses/MIT.txt",
                     "RELEASE_NOTES.yaml"):
            self.assertEqual(tier(file("docs/a.md"), file(path))[0], 3, path)
        for path in ("antt/examples/a.md", "stack/ui/src/notice.rs", "docs/Copying.antt"):
            self.assertEqual(tier(file(path))[0], 0, path)

    def test_an_axiom_is_tier_3_wherever_it_is(self):
        text = "axiom cheat : False\n"
        self.assertIn("axiom", gate.file_reasons(file("antt/examples/a.lean", text), CTX))
        self.assertEqual(tier(file("antt/examples/a.lean", text))[0], 3)

    def test_the_reason_shows_no_odd_file_name(self):
        self.assertEqual(tier(file("x y\n::set z"), file("MODULE.bazel"))[1], ["with an owner: MODULE.bazel, 1 more"])
        self.assertEqual(tier(file(".github/a.yml"))[1], ["people only: .github/a.yml"])


class Rows(unittest.TestCase):
    def refused(self, after, why, before=BEFORE):
        self.assertNotEqual(after, before)
        level, reasons, rows = controls(after, before)
        self.assertEqual((level, rows), (2, []), reasons)
        self.assertIn(why, reasons[0])

    def test_a_row_of_main_stays_as_it_is(self):
        gone = "is gone, changed or in another place"
        for old, new in ((LAST, ""), ('"a <= b"', '"a < b "'), ('"a <= b"', '"a >= b"'),
                         ('("js::a_call_runs_once", "js::it_ends")', '("js::a_call_runs_once", "?js::it_ends")'),
                         ('("js::a_call_runs_once", "js::it_ends")', '"js::a_call_runs_once"'),
                         ("    # The first crate.\n", "")):
            self.refused(BEFORE.replace(old, new), gone)
            self.refused(with_row(ROW).replace(old, new), gone)

    def test_the_rows_of_main_keep_their_order(self):
        self.refused(BEFORE.replace(LAST, "").replace("    # The first crate.\n", LAST + "    # The first crate.\n"),
                     "in another place")

    def test_a_row_put_inside_another_or_commented_out_is_refused(self):
        self.refused(BEFORE.replace(LAST, "    #" + LAST), "is gone")
        self.refused(BEFORE.replace('"a <= b",\n', '"a <= b",\n     "not_"\n'), "is gone")  # "not_" "a_limit_is_kept"
        self.refused(BEFORE.replace('"a <= b",\n', '"a <= b",\n     # why\n'), "gets no row")

    def test_the_rest_of_the_file_stays_as_it_is(self):
        for old, new in (("LIMIT = 3", "LIMIT = 4"), ("return run(CONTROLS, LIMIT)", "return 0"),
                         ('"""Plants bugs."""', '"""Plants bugs"""'), ("import sys\n", "import sys  # noqa\n"),
                         ("]\n", "][:1]\n"), ("]\n", "]; LIMIT = 0\n"), ("CONTROLS = [", "CONTROLS = X = ["),
                         ("    return run", "    CONTROLS.pop()\n    return run")):
            with self.subTest(new):
                level, reasons, _ = controls(with_row(ROW).replace(old, new, 1))
                self.assertEqual(level, 2, reasons)

    def test_a_new_row_is_plain_text(self):
        for row in ('    ("ui", "ui/src/a.rs", "a", str(1), "t"),\n', '    ("ui", "ui/src/a.rs", "a", f"{LIMIT}", "t"),\n',
                    '    ("ui", "ui/src/a.rs", "a", "b" * 2, "t"),\n', '    *[("ui", "ui/src/a.rs", "a", "b", "t")],\n',
                    '    ["ui", "ui/src/a.rs", "a", "b", "t"],\n', '    ("ui", "ui/src/a.rs", "a", "b", ["t"]),\n',
                    '    ("ui", "ui/src/a.rs", "a", b"b", "t"),\n', '    ("ui", "ui/src/a.rs", "a", "b"),\n',
                    '    ("ui", "ui/src/a.rs", "a", "b", "t", "u"),\n', '    ("ui", "ui/src/a.rs", "a", "b", ("t", 1)),\n',
                    '    ("ui", "ui/src/a.rs", "a", "b", ("t", exit())),\n', '    ("ui", "ui/src/a.rs", "a", "b", ()),\n',
                    '    exit(),\n', '    None,\n'):
            with self.subTest(row):
                self.refused(with_row(row), "a new row")

    def test_a_new_row_stays_in_a_crate(self):
        for crate, path in (("ui", "ui/../../x.rs"), ("ui", "/etc/x/y"), ("ui", "../ui/src/a.rs"), ("ui", "ui//a.rs"),
                            ("ui", "tools/a/b.rs"), ("nothing", "ui/src/a.rs"), ("ui", "ui/lib.rs"),
                            ("ui", "ui/./src/a.rs"),
                            ("ui", "test.sh"), ("ui", "ui\\\\src/a/b.rs"), ("ui", "ui/src/a b.rs")):
            with self.subTest(path):
                self.refused(with_row(f'    ("{crate}", "{path}", "a", "b", "t"),\n'), "names no file of a crate")
        self.assertEqual(controls(with_row('    ("ui", "ui-web/src/a.rs", "a", "b", "t"),\n'))[0], 1)

    def test_a_new_row_plants_a_bug_of_its_own(self):
        for old, new in (("a", "a"), ("", "b")):
            self.refused(with_row(f'    ("ui", "ui/src/a.rs", "{old}", "{new}", "t"),\n'), "plants no bug")
        self.refused(with_row('    ("ui", "ui/src/a.rs", "a", "unsafe { b }", "t"),\n'), "unsafe")
        self.refused(with_row('    ("ui", "ui/src/a.rs", "a", "b\\x1b[0m", "t"),\n'), "control character")
        self.refused(with_row('    ("ui", "ui/src/a.rs", "a", "b\\r", "t"),\n'), "control character")
        # the same bug as a row of main or as another new one, with another test
        self.refused(with_row(LAST.replace("a_reply_is_read", "another")), "another row has already")
        self.refused(with_row(ROW + ROW.replace("a_key_moves_on", "another")), "another row has already")

    def test_a_module_that_is_only_there_for_tests_is_no_code(self):
        def code(text):
            return merge_tier.is_code("a/src/x.rs", {"a/src/lib.rs": text}.get)
        for text in ("mod x;", "pub mod x;", "#[cfg(test)]\nmod y;\nmod x;",
                     "#[cfg(test)]\nmod y { }\n#[cfg(unix)]\npub(crate) mod x;",
                     "// a test {\n/* { test */\nmod x;", "const A: &str = \"{ test\"; mod x;",
                     "const A: char = '{';\nmod x;",
                     'const A: &str = r#"" { "#;\nmod x;', "#![cfg_attr(not(test), no_std)]\nuse a::{b};\nmod x;"):
            self.assertTrue(code(text), text)
        for text in ("", "mod xx;", "// mod x;", "/* mod x; */", "#[cfg(test)] mod x;",
                     "#[cfg(test)]\n\nmod x;",
                     "#[cfg(all(\n    test,\n    unix\n))]\nmod x;", "#[cfg(test)]\n/* a; b */\nmod x;",
                     "#[cfg(test)]\n// a; b }\nmod x;", '#[cfg(test)]\n#[doc = "a; b"]\nmod x;',
                     "cfg_test! {\n    mod x;\n}",
                     "cfg_test! {\n    mod y;\n    mod x;\n}", "mod x;\n#[cfg(test)]\nmod x;",
                     "#![cfg(test)]\nmod y;\nmod x;"):
            self.assertFalse(code(text), text)

    def test_a_new_row_plants_its_bug_in_code(self):
        for name in ("twice", "missing"):
            self.refused(with_row(f'    ("ui", "ui/src/{name}.rs", "a", "b", "t"),\n'), "exactly once")
        for name in ("src/tests.rs", "tests/a.rs", "src/inline.rs", "src/one.rs", "src/helper.rs", "src/many.rs",
                     "src/ui.js", "src/hello_vectors.rs", "src/nowhere.rs", "src/deep/hidden.rt",
                     "src/deep/hidden/more.rt"):
            self.refused(with_row(f'    ("ui", "ui/{name}", "a", "b", "t"),\n'), "in a test")
        self.refused(with_row('    ("ui", "ui/src/late.rs", "{ a }", "b", "t"),\n'), "in a test")
        for name, old in (("below.rs", "{ a }"), ("deep/inner.rt", "a"), ("lib.rs", "{ a }")):
            self.assertEqual(controls(with_row(f'    ("ui", "ui/src/{name}", "{old}", "b", "t"),\n'))[0], 1, name)

    def test_a_new_row_names_tests_that_must_fail(self):
        for tests in ('"?t"', '("t", "?u")', '""', '"T t"', '"t -> u"', '"t\\n"'):
            self.refused(with_row(f'    ("ui", "ui/src/a.rs", "a", "b", {tests}),\n'), "need not fail")

    def test_a_file_that_cannot_be_read_is_refused(self):
        self.refused(with_row(ROW) + "def (\n", "can't be read")
        self.refused(with_row(ROW).replace("\n", "\r\n"), "unusual line ends")
        self.refused(with_row(ROW) + "CONTROLS = []\n", "not one list")
        self.refused(with_row(ROW).replace("CONTROLS = [", "CONTROLS = list(["), "")
        for change in ({"status": "A"}, {"status": "D"}, {"old": None}, {"data": None}, {"data": b"\xff"}):
            level, reasons, _ = tier({**file(merge_tier.CONTROLS, with_row(ROW), BEFORE), **change})
            self.assertEqual(level, 2, change)


class Answers(unittest.TestCase):
    files = [file("stack/ui/src/tree.rt"), file(merge_tier.CONTROLS, with_row(ROW), BEFORE)]

    def answer(self, level=1, checks=CHECKS, ran=("yes", []), unknown=(), files=None, **pr):
        return merge_tier.answer(level, {**PR, **pr}, files or self.files, checks, CTX, ran, unknown)[0]

    def test_yes_needs_everything(self):
        self.assertEqual(self.answer(), "yes")
        self.assertEqual(self.answer(0, files=self.files[:1], ran=None), "yes")

    def test_a_person_decides_from_tier_2_on(self):
        for level in (2, 3):
            self.assertEqual(self.answer(level), "no")
            self.assertEqual(self.answer(level, files=self.files[:1]), "no")

    def test_an_owned_path_is_never_tier_0s_yes(self):
        self.assertEqual(self.answer(0), "no")
        self.assertEqual(self.answer(1, files=[*self.files, file("ptx-model/a.md")]), "no")
        self.assertEqual(self.answer(0, files=[self.files[0], file("docs/a.md")]), "yes")

    def test_an_approval_changes_nothing(self):
        self.assertEqual(self.answer(1, files=[*self.files, file("ptx-model/a.md")], approved_by_core="carol"), "no")

    def test_what_holds_it(self):
        for held in ({"moved": True}, {"open_threads": 1}, {"labels": ["Hold"]}, {"changes_requested": True},
                     {"draft": True},
                     {"state": "closed"}, {"base_ref": "other"}, {"commit_author_ids": [7, 8]}, {"author_type": "Bot"}):
            for level, files in ((1, self.files), (0, self.files[:1])):
                self.assertEqual(self.answer(level, files=files, **held), "no", held)

    def test_a_check_that_is_missing_red_or_running(self):
        for i in range(2):
            self.assertEqual(self.answer(checks=CHECKS[:i] + CHECKS[i + 1:]), "no")
        for change in ({"conclusion": "failure"}, {"status": "in_progress", "conclusion": None}):
            for i in range(3):
                self.assertEqual(self.answer(checks=CHECKS[:i] + [{**CHECKS[i], **change}] + CHECKS[i + 1:]), "no")

    def test_unknown_is_no_yes(self):
        self.assertEqual(self.answer(unknown=["something"]), "unknown")
        self.assertEqual(self.answer(ran=("unknown", ["the log is gone"])), "unknown")
        self.assertEqual(self.answer(ran=("no", ["skipped"]), unknown=["something"]), "no")
        self.assertEqual(self.answer(open_threads=1, unknown=["something"]), "no")


def log(*lines, shard="1/1"):
    text = ["##[group]Run actions/checkout", "x", "##[endgroup]", "##[group]Run # shellcheck",
            "\x1b[36;1m# shellcheck\x1b[0m", f'\x1b[36;1mpython3 -B stack/controls.py --shard {shard} $CRATES\x1b[0m',
            "##[endgroup]", *lines, "controls: 1 of 1 caught", "##[group]Run python3 other", "##[endgroup]", "end"]
    return "\ufeff" + "".join(f"2026-12-27T10:43:23.0000682Z {line}\n" for line in text)


def listed(rows):
    return merge_tier.ast.parse(repr(list(rows))).body[0].value.elts


SAID = "ok   ui/src/tree.rs: back() -> tree::a_key_moves_on"


class Ran(unittest.TestCase):
    def ran(self, run=None, jobs=None, logs=None, rows=(FRESH,), runs=None, others=(), at="5"):
        run = {"id": 5, "head_sha": HEAD, "event": "pull_request", "created_at": "2", **(run or {})}
        answers = {"actions/workflows/antt.yml/runs": [{"workflow_runs": [run] if runs is None else runs}],
                   "actions/runs/5/jobs": [{"jobs": [self.job()] if jobs is None else jobs}]}

        def get(path):
            return next(answer for part, answer in answers.items() if part in path)

        def read_log(path):
            text = (logs or {11: log(SAID)})[int(path.split("/")[-2])]
            if text is None:
                raise merge_tier.Unknown("gone")
            return text
        return merge_tier.controls_ran("o/r", HEAD, list(rows), listed([*rows, *others]), at, get, read_log)[0]

    @staticmethod
    def job(part=1, conclusion="success", step="success", name=None):
        steps = [{"name": "Set up job", "conclusion": "success"}]
        if step:
            steps.append({"name": merge_tier.STEP, "conclusion": step})
        return {"id": 10 + part, "name": name or f"stack library tests (part {part})", "conclusion": conclusion,
                "steps": steps}

    def test_each_new_row_was_caught(self):
        self.assertEqual(self.ran(), "yes")
        self.assertEqual(self.ran(jobs=[self.job(1), self.job(2)], logs={11: log("x"), 12: log(SAID)}), "yes")
        gone = ("ui", "ui/src/a.rs", "a", " ", ("t", "u::v"))
        said = log(SAID, "ok   ui/src/a.rs: (deleted) -> t, u::v")
        self.assertEqual(self.ran(rows=[FRESH, gone], logs={11: said}), "yes")
        lines = ("ui", "ui/src/a.rs", "a", "  b\n  c\n", ("t",))
        self.assertEqual(self.ran(rows=[lines], logs={11: log("ok   ui/src/a.rs: b", "  c -> t")}), "yes")

    def test_a_skipped_job_or_step_is_a_no(self):
        for jobs in ([], [self.job(conclusion="skipped", step=None)], [self.job(step="skipped")], [self.job(step=None)],
                     [self.job(conclusion="failure")], [self.job(step="failure")], [self.job(conclusion=None)],
                     [self.job(name="stack library tests (part ${{ matrix.part }})", conclusion="skipped", step=None)],
                     [self.job(1), self.job(2, step="skipped")], [self.job(2)], [self.job(1), self.job(3)]):
            self.assertEqual(self.ran(jobs=jobs, logs={n: log(SAID) for n in (11, 12, 13)}), "no", jobs)

    def test_only_a_run_of_this_commit_counts(self):
        self.assertEqual(self.ran(runs=[]), "no")
        self.assertEqual(self.ran(run={"head_sha": OTHER}), "no")
        self.assertEqual(self.ran(run={"event": "workflow_dispatch"}), "no")
        self.assertEqual(self.ran(run={"created_at": "6"}), "no")
        self.assertEqual(self.ran(run={"created_at": "6"}, at=None), "yes")

    def test_the_newest_run_counts(self):
        run = {"id": 5, "head_sha": HEAD, "event": "pull_request", "created_at": "2"}
        self.assertEqual(self.ran(runs=[{**run, "id": 4, "created_at": "1"}, run]), "yes")
        self.assertEqual(self.ran(runs=[{**run, "created_at": "3"}, run], jobs=[self.job(step="skipped")]), "no")

    def test_a_row_that_waits_or_is_not_named_is_unknown(self):
        for text in (log("x"), log(SAID.replace("ok  ", "FAIL")), log(SAID + ", another"), log("  " + SAID),
                     log(SAID) + log("x"),
                     log(SAID.replace("back()", "back(1)")), log("x") + log(SAID), "", None,
                     log("x").replace("##[group]Run actions", SAID + "\n##[group]Run actions"),
                     log("x").replace("end\n", SAID + "\n")):
            self.assertEqual(self.ran(logs={11: text}), "unknown", text)
        self.assertEqual(self.ran(rows=[FRESH, ("ui", "ui/src/a.rs", "a", "b", ("t",))]), "unknown")


    def test_the_line_of_another_row_does_not_count(self):
        # the text of one row holds the line of another, whose test waits
        for text in ("q() /*\n" + SAID + "\n*/", "q() /*\n" + SAID.split(" ->")[0]):
            row = ("ui", "ui/src/a.rs", "a", text, FRESH[4])
            said = f"ok   ui/src/a.rs: {text} -> {FRESH[4][0]}".split("\n")
            self.assertEqual(self.ran(rows=[row, FRESH], logs={11: log(*said)}), "unknown", text)
            self.assertEqual(self.ran(rows=[FRESH], others=[row], logs={11: log(*said)}), "unknown", text)
        # the first line of a longer text is the whole report of another row, new or old
        long = ("ui", "ui/src/b.rs", "a", "r() /* -> waits\n*/", ("t",))
        short = ("ui-web", "ui/src/b.rs", "a", "r() /*", ("waits",))
        said = log("ok   ui/src/b.rs: r() /* -> waits", "*/ -> t")
        self.assertEqual(self.ran(rows=[long, short], logs={11: said}), "unknown")
        self.assertEqual(self.ran(rows=[short], others=[long], logs={11: said}), "unknown")
        self.assertEqual(self.ran(rows=[long], logs={11: said}), "yes")
        # a text that is what controls.py says for an empty one
        gone, word = ("ui", "ui/src/b.rs", "x", "", "t"), ("ui-web", "ui/src/b.rs", "y", "(deleted)", ("t",))
        self.assertEqual(self.ran(rows=[word], others=[gone], logs={11: log("ok   ui/src/b.rs: (deleted) -> t")}),
                         "unknown")
        # a row of main prints the same line
        for tests in ("tree::a_key_moves_on", ("tree::a_key_moves_on", "waits"), ("?tree::a_key_moves_on",)):
            old = ("ui-web", "ui/src/tree.rs", "y", " back()", tests)
            self.assertEqual(self.ran(others=[old]), "unknown", tests)
            self.assertEqual(self.ran(others=[old], logs={11: log(SAID, SAID)}), "yes", tests)
        self.assertEqual(self.ran(others=[("ui", "ui/src/tree.rs", "y", "back()", "another")]), "yes")
        self.assertEqual(self.ran(others=[("ui", "ui/src/tree.rs", "y", "other()", FRESH[4])]), "yes")
        self.assertEqual(self.ran(others=[("ui", "ui/src/a.rs", "y", "back()", FRESH[4])]), "yes")


def check(name="ci-ok", start="2", end="3", conclusion="success", suite=1):
    return {"name": name, "app": {"slug": "github-actions"}, "check_suite": {"id": suite}, "started_at": start,
            "completed_at": end, "status": "completed" if end else "in_progress", "conclusion": conclusion}


class Then(unittest.TestCase):
    """What GitHub tells about an earlier moment. Here the times are single digits."""

    def test_checks(self):
        def at(moment, *runs):
            found, unknown = merge_tier.checks_at(list(runs), moment)
            return [(c["name"], c["conclusion"]) for c in found], bool(unknown)
        self.assertEqual(at("5", check()), ([("ci-ok", "success")], False))
        self.assertEqual(at("1", check()), ([], False))
        self.assertEqual(at("5", check(), check(start="4", end="4", conclusion="failure"))[0], [("ci-ok", "failure")])
        self.assertEqual(at("3", check(), check(start="4", end="4", conclusion="failure"))[0], [("ci-ok", "success")])
        # one that ran on then counts with its later result
        self.assertEqual(at("2", check(conclusion="failure"))[0], [("ci-ok", "failure")])
        # but not trusted-base, which reads the reviews
        red = check("trusted-base", conclusion="failure")
        self.assertEqual(at("3", red), ([("trusted-base", "failure")], False))
        self.assertEqual(at("2", red), ([("trusted-base", "success")], True))
        self.assertEqual(at("4", check("trusted-base"), check("trusted-base", "4", "5", "failure")),
                         ([("trusted-base", "success")], True))
        self.assertEqual(at("4", check("trusted-base"), check("trusted-base", "4", "5")),
                         ([("trusted-base", "success")], False))
        self.assertEqual(at("4", check("trusted-base"), check("trusted-base", "4", None, None)),
                         ([("trusted-base", None)], False))

    def test_now_counts_everything(self):
        found, unknown = merge_tier.checks_at([check("trusted-base"), check("trusted-base", "8", None, None)], None)
        self.assertEqual(([c["conclusion"] for c in found], unknown), ([None], []))
        found, unknown = merge_tier.checks_at([check("trusted-base"), check("trusted-base", "8", "9", "failure")], None)
        self.assertEqual(([c["conclusion"] for c in found], unknown), (["failure"], []))

    def test_conversations(self):
        def thread(resolved, said="2", sent=None):
            return {"isResolved": resolved, "comments": {"nodes": [
                {"createdAt": said, "pullRequestReview": {"submittedAt": sent} if sent else None}]}}

        def at(moment, *threads):
            count, unknown = merge_tier.threads_at(list(threads), moment)
            return count, bool(unknown)
        self.assertEqual(at("5", thread(False), thread(True)), (1, False))
        self.assertEqual(at("5", thread(True)), (0, True))
        self.assertEqual(at(None, thread(True)), (0, False))
        self.assertEqual(at(None, thread(True), thread(False)), (1, False))
        self.assertEqual(at("1", thread(True), thread(False)), (0, False))
        self.assertEqual(at("3", thread(False, sent="4")), (0, False))

    def test_a_switch(self):
        events = [{"event": "labeled", "created_at": "2"}, {"event": "x", "created_at": "3"},
                  {"event": "unlabeled", "created_at": "4"}]
        self.assertEqual([merge_tier.was(events, "labeled", "unlabeled", t, False) for t in "12345"],
                         [False, True, True, False, False])
        self.assertTrue(merge_tier.was([], "labeled", "unlabeled", "3", True))
        self.assertTrue(merge_tier.was(events, "labeled", "unlabeled", None, True))


class Facts(unittest.TestCase):
    pull = {"state": "open", "draft": False, "labels": [], "base": {"ref": "main"}, "head": {"sha": HEAD},
            "user": {"id": 7, "login": "alice", "type": "User"}}

    def facts(self, at=None, pull=(), events=(), reviews=(), total=1):
        answers = {"/timeline": [list(events)], "/compare/": [{"commits": [{"author": {"id": 7}}], "total_commits": total}],
                   "/check-runs": [{"check_runs": [check()]}], "/pulls/3": [{**self.pull, **dict(pull)}]}

        def hold(repo, number, head, roles, ask):
            return [r for page in ask("reviews") for r in page], []
        with mock.patch.object(merge_tier, "read", lambda path: next(a for part, a in answers.items() if part in path)), \
                mock.patch.object(merge_tier, "git", return_value=""), \
                mock.patch.object(merge_tier, "threads_of", return_value=[]), \
                mock.patch.object(merge_tier.review_hold, "on_pull_request", hold), \
                mock.patch.object(merge_tier.review_hold, "pages", return_value=[list(reviews)]):
            return merge_tier.facts("o/r", 3, HEAD, OTHER, at)

    def test_a_quiet_pull_request(self):
        pr, checks, unknown = self.facts()
        self.assertEqual((pr["moved"], pr["labels"], pr["changes_requested"]), (False, [], False))
        self.assertEqual((len(checks), unknown), (1, []))

    def test_a_head_that_moved_is_seen(self):
        self.assertTrue(self.facts(pull={"head": {"sha": OTHER}})[0]["moved"])
        self.assertFalse(self.facts("5", pull={"head": {"sha": OTHER}})[0]["moved"])

    def test_a_hold_label_counts_when_it_was_there(self):
        on = {"event": "labeled", "created_at": "4", "label": {"name": "Hold"}}
        self.assertEqual(self.facts(pull={"labels": [{"name": "Hold"}]}, events=[on])[0]["labels"], ["hold"])
        self.assertEqual(self.facts("3", pull={"labels": [{"name": "Hold"}]}, events=[on])[0]["labels"], [])
        off = {**on, "event": "unlabeled", "created_at": "6"}
        self.assertEqual(self.facts("5", events=[on, off])[0]["labels"], ["hold"])

    def test_a_request_for_changes_counts_from_its_time(self):
        self.assertTrue(self.facts("5", reviews=[{"submitted_at": "5"}])[0]["changes_requested"])
        self.assertTrue(self.facts(reviews=[{"submitted_at": "5"}])[0]["changes_requested"])
        self.assertFalse(self.facts("4", reviews=[{"submitted_at": "5"}])[0]["changes_requested"])

    def test_a_list_of_commits_that_is_cut_short_is_unknown(self):
        self.assertEqual(self.facts(total=2)[2], ["who wrote each commit"])


def files_of(path):
    return with_row(ROW) if path == "controls.py" else SOURCES.get(path)


class Whole(unittest.TestCase):
    def look(self, files=Answers.files, conflicts=(), collect=None, facts=None, ran=("yes", [])):
        with mock.patch.object(merge_tier, "git", return_value=""), \
                mock.patch.object(merge_tier, "main_at", return_value=OTHER), \
                mock.patch.object(merge_tier, "stack_file", return_value=files_of), \
                mock.patch.object(merge_tier.stack_scope, "crates", return_value=CRATES), \
                mock.patch.object(gate, "conflicts", return_value=list(conflicts)), \
                mock.patch.object(gate, "collect", side_effect=collect, return_value=files), \
                mock.patch.object(merge_tier, "facts", side_effect=facts, return_value=(PR, CHECKS, [])), \
                mock.patch.object(merge_tier, "controls_ran", return_value=ran), \
                mock.patch.object(merge_tier, "read", return_value=[{"head": {"sha": HEAD}}]):
            return merge_tier.look("o/r", 3, CTX)

    def test_the_answers(self):
        self.assertEqual([self.look()[k] for k in ("tier", "would_merge", "head")], [1, "yes", HEAD])
        self.assertEqual([self.look(ran=("no", ["x"]))[k] for k in ("tier", "would_merge")], [1, "no"])
        self.assertEqual([self.look([file("MODULE.bazel")])[k] for k in ("tier", "would_merge")], [2, "no"])
        self.assertEqual([self.look(conflicts=["a"])[k] for k in ("tier", "would_merge")], [3, "no"])

    def test_no_files_are_no_tier_0(self):
        self.assertEqual([self.look([])[k] for k in ("tier", "would_merge")], [3, "unknown"])

    def test_main_is_taken_from_before_the_merge(self):
        def git(*args):
            return "m3\nm2\nm1" if args[0] == "rev-list" else HEAD if args[1] in holds else OTHER
        for holds, want in ((), "m3"), (("m3",), "m2"), (("m3", "m2"), "m1"):
            with mock.patch.object(merge_tier, "git", git):
                self.assertEqual(merge_tier.main_at("9", HEAD), want)
        holds = ("m3", "m2", "m1")
        with mock.patch.object(merge_tier, "git", git), self.assertRaises(merge_tier.Unknown):
            merge_tier.main_at("9", HEAD)
        for at, want in (("9", ["--before=9"]), (None, [])):
            with mock.patch.object(merge_tier, "git", side_effect=["m1", OTHER]) as git:
                merge_tier.main_at(at, HEAD)
            self.assertEqual([a for a in git.call_args_list[0].args if a.startswith("--before")], want)

    def test_what_cannot_be_read_is_unknown(self):
        failed = merge_tier.subprocess.CalledProcessError(1, "git")
        for error in (merge_tier.Unknown("x"), ValueError("x"), KeyError("x"), failed):
            said = self.look(collect=error)
            self.assertEqual((said["tier"], said["would_merge"]), (3, "unknown"), error)
            said = self.look(facts=error)
            self.assertEqual((said["tier"], said["would_merge"]), (1, "unknown"), error)

    def test_it_only_reads(self):
        with mock.patch.object(merge_tier.subprocess, "run") as run:
            run.return_value = mock.Mock(returncode=0, stdout="[]", stderr="")
            merge_tier.read("repos/o/r")
            self.assertEqual(run.call_args.args[0][:4], ["gh", "api", "--method", "GET"])

    def test_what_it_prints(self):
        said = {"pull_request": 3, "head": HEAD, "at": "9", "tier": 1, "reasons": ["r"], "would_merge": "no", "why": ["w"]}
        for args, want in ((["3"], "#3 at aaaaaaaaaaaa: tier 1 (r). Would have merged without a person: no (w)\n"),
                           (["3", "--json"], json.dumps(said) + "\n")):
            out = io.StringIO()
            with mock.patch.object(merge_tier, "git"), mock.patch.object(merge_tier, "context"), \
                    mock.patch.object(merge_tier, "look", return_value=said), contextlib.redirect_stdout(out):
                self.assertEqual(merge_tier.main(args), 0)
            self.assertEqual(out.getvalue(), want)

    def test_without_todays_main_it_says_nothing(self):
        failed, out = merge_tier.subprocess.CalledProcessError(1, "git"), io.StringIO()
        with mock.patch.object(merge_tier, "git", side_effect=failed), contextlib.redirect_stdout(out), \
                contextlib.redirect_stderr(io.StringIO()):
            self.assertEqual(merge_tier.main(["3"]), 2)
        self.assertEqual(out.getvalue(), "")

    def test_an_earlier_moment_needs_its_commit(self):
        at = "2026-12-26T21:10:00Z"
        for args in (["3", "--head", HEAD], ["3", "--at", at], ["3", "4", "--head", HEAD, "--at", at],
                     ["3", "--head=--upload-pack=x", "--at", at], ["3", "--head", HEAD, "--at", "yesterday"]):
            with self.assertRaises(SystemExit), contextlib.redirect_stderr(io.StringIO()), \
                    mock.patch.object(merge_tier, "git", side_effect=AssertionError):
                merge_tier.main(args)


if __name__ == "__main__":
    unittest.main()
