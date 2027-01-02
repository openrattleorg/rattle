#!/usr/bin/env python3
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Tests of tools/maintainer/review-score: the cases give nothing away, and a review earns only what it says."""
import json
import os
import pathlib
import random
import re
import shutil
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

ROOT = pathlib.Path(__file__).resolve().parents[2]
HERE = str(ROOT / "tools/maintainer/review-score")
sys.path.insert(0, HERE)

import check_form  # noqa: E402
import make_cases  # noqa: E402
import make_real  # noqa: E402
import score  # noqa: E402

HEAD = "3d1951e378f6072ebfc7f6b93dee161039855607"
INFO = {"head": HEAD, "files": {"a/b.rs": 40}, "main_files": {"a/old.rs": 9}}


def write(path, text):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8") as file:
        file.write(text)


def small_checkout(folder, files=30):
    """Writes a made-up stack/ with one planted bug in its list for each file, and returns the pool."""
    controls, pool = [], []
    for n in range(files):
        old, new = f"count <= {n + 3}", f"count < {n + 3}"
        text = (f"//! File {n}.\n\nfn before() {{\n    let x = 1;\n}}\n\n/// Whether {n + 3} or fewer fit.\n"
                f"pub fn fits_{n}(count: usize) -> bool {{\n    if count == 0 {{\n        return true;\n    }}\n"
                f"    {old}\n}}\n" + ("\nfn after() {\n}\n" if n % 2 else ""))
        write(f"{folder}/stack/p{n}/src/lib.rs", text)
        controls.append((f"p{n}", f"p{n}/src/lib.rs", old, new, f"the_limit_of_{n}"))
        pool.append([f"p{n}/src/lib.rs", "<=", "< "])
    write(f"{folder}/stack/controls.py", f"CONTROLS = {controls!r}\n")
    return pool


def review(blocks="None.", other="None.", head=HEAD, checked="By reading: the diff.", left="Nothing was run."):
    return (f"## Review\n**Commit:** `{head}`\n\n### What was checked\n{checked}\n\n### Blocks the merge\n{blocks}\n\n"
            f"### Doesn't block\n{other}\n\n### Not looked at\n{left}\n")


def problems(text):
    return check_form.check(text, *check_form.from_info(INFO))[1]


class Form(unittest.TestCase):
    def wrong(self, text, reason):
        self.assertIn(reason, "\n".join(problems(text)))

    def test_right_forms(self):
        self.assertEqual(problems(review()), [])
        self.assertEqual(problems(review(left="None.").replace("\n", "\r\n")), [])
        found = "- `a/b.rs:40`: an empty list makes this panic\n- `main:a/old.rs:9`: the check that went away is needed"
        self.assertEqual(problems(review(found, "- `description`: it says ten bytes, the code takes 19")), [])

    def test_commit(self):
        self.wrong(review().replace(f"**Commit:** `{HEAD}`\n", ""), "`**Commit:**` is there 0 times")
        self.wrong(review(head="0" * 40), "is not the head")
        self.wrong(review(head=HEAD[:12]), "not a full one")

    def test_places(self):
        self.wrong(review("- `a/b.rs:41`: an empty list makes this panic"), "has 40 lines")
        self.wrong(review("- `a/b.rs:0`: an empty list makes this panic"), "has 40 lines")
        self.wrong(review("- `a/c.rs:1`: an empty list makes this panic"), "no such file")
        self.wrong(review("- `main:a/b.rs:1`: an empty list makes this panic"), "no such file")
        for line in ("- `a/b.rs`: an empty list makes this panic", "- `a/b.rs:1-40`: something is wrong in here",
                     "It panics somewhere.", "- a/b.rs:3: an empty list makes this panic"):
            self.wrong(review(line), "not a finding in the form")

    def test_a_finding_may_go_on_in_indented_lines(self):
        body = "## Review\n**Commit:** `%s`\n\n### What was checked\nThe diff, by reading.\n\n### Blocks the merge\n- `a.rs:3`: it goes wrong in two ways:\n%s\n### Doesn't block\nNone.\n\n### Not looked at\nNone.\n"
        good = check_form.parse(body % ("a" * 40, "  - first\n  - second\n"))
        self.assertEqual((good.problems, len(good.findings)), ([], 1))
        self.assertTrue(check_form.parse(body % ("a" * 40, "and more, not indented\n")).problems)

    def test_a_comment_mark_in_a_finding_is_text(self):
        for text in ("a page with `<!--` and no end hides all that follows", "a page with <!-- and no end hides all of it"):
            found = check_form.parse(review(f"- `a/b.rs:5`: {text}", "- `a/b.rs:9`: an empty list makes this panic"))
            self.assertEqual((found.problems, len(found.findings)), ([], 2))
            self.assertEqual(found.findings[0].text, text)
        self.assertEqual(problems(review("<!-- - `a/b.rs:5`: hidden\n\nand more -->None.")), [])

    def test_a_comment_mark_that_nothing_closes_in_its_paragraph_is_text(self):
        text = review(checked="By reading: what `f` does with <!-- in a line.").replace("### Blocks the merge", "--> here\n\n### Blocks the merge")
        self.assertEqual(problems(text), [])

    def test_text_before_the_review(self):
        self.wrong("Here is the review.\n\n" + review(), "text stands before")
        self.assertEqual(problems("<!-- a mark for a bot -->\n\n" + review()), [])

    def test_a_folder_is_not_a_file(self):
        answers = {"a/b.rs": ("application/vnd.github.raw", b"one\ntwo\n"), "a": ("application/json", b"[\n{}\n]"),
                   "a.json": ("application/vnd.github.raw", b"[]\n")}
        with mock.patch.object(check_form, "ask", lambda path, _: answers.get(re.search(r"contents/(.*)\?ref=", path)[1])):
            self.assertEqual([check_form.lines_at("o/r", HEAD, file) for file in ("a/b.rs", "a", "a.json", "no", "../a")],
                             [2, None, 1, None, None])

    def test_the_form_with_nothing_in_it(self):
        empty = "## Review\n**Commit:** `0123456789abcdef0123456789abcdef01234567`\n\n" + "\n".join(check_form.SECTIONS)
        self.assertGreaterEqual(len(problems(empty)), 5)
        self.wrong(empty.replace("0123456789abcdef0123456789abcdef01234567", HEAD), "nothing stands under")
        self.wrong(review(checked="None."), "doesn't say what was checked")
        self.wrong(review(left="-"), "says nothing")
        self.wrong(review("- `a/b.rs:3`: "), "not a finding in the form")
        self.wrong(review("- `a/b.rs:3`: wrong"), "doesn't say what goes wrong")

    def test_hidden_doubled_and_moved_parts(self):
        self.wrong("<!--\n" + review() + "-->", "0 times")
        self.wrong("```markdown\n" + review() + "```", "0 times")
        self.wrong(review() + review(), "2 times")
        self.wrong(review().replace("### Blocks the merge", "### X").replace("### Doesn't block", "### Blocks the merge")
                   .replace("### X", "### Doesn't block"), "order")
        self.wrong(review(other="None.\n### Approved"), "a heading that the form doesn't have")

    def test_command_line(self):
        with tempfile.TemporaryDirectory() as folder:
            paths = [os.path.join(folder, name) for name in ("review.md", "info.json")]
            for wanted, text, info in ((0, review(), json.dumps(INFO)), (1, "LGTM", json.dumps(INFO)), (2, review(), "{}")):
                for path, content in zip(paths, (text, info)):
                    with open(path, "w", encoding="utf-8") as file:
                        file.write(content)
                run = subprocess.run([sys.executable, os.path.join(HERE, "check_form.py"), paths[0], "--info", paths[1]],
                                     capture_output=True)
                self.assertEqual(run.returncode, wanted, run)


class Cases(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        folder = tempfile.TemporaryDirectory()
        cls.addClassCleanup(folder.cleanup)
        cls.checkout, cls.pool = folder.name, small_checkout(folder.name)
        cls.made, cls.about, cls.skipped = make_cases.make(cls.checkout, cls.pool, "a seed")
        cls.bugs = {case for case, answer in cls.about["cases"].items() if answer["defect"]}

    def test_numbers(self):
        self.assertEqual((len(self.made), self.skipped), (24, []))
        self.assertEqual(len({answer["file"] for answer in self.about["cases"].values()}), 24)

    def test_the_number_of_defects_is_drawn(self):
        def number(seed):
            return sum(a["defect"] for a in make_cases.make(self.checkout, self.pool, seed)[1]["cases"].values())
        numbers = {number(f"{seed}") for seed in range(20)}
        self.assertGreater(len(numbers), 3)
        self.assertLessEqual(numbers, set(range(10, 17)))

    def test_a_file_has_one_row_in_the_pool(self):
        made, _, skipped = make_cases.make(self.checkout, self.pool + self.pool[:2], "a seed")
        self.assertEqual((made, len(skipped)), (self.made, 2))

    def test_the_pool_comes_from_outside(self):
        self.assertFalse(hasattr(make_cases, "POOL"))
        with tempfile.TemporaryDirectory() as folder:
            run = subprocess.run([sys.executable, os.path.join(HERE, "make_cases.py"), "--checkout", self.checkout,
                                  "--out", folder + "/set", "--answers", folder + "/a.json"], capture_output=True, text=True)
        self.assertEqual(run.returncode, 2)
        self.assertIn("--pool", run.stderr)

    def test_all_but_the_code_is_the_same_with_and_without_bugs(self):
        none = make_cases.make(self.checkout, self.pool, "a seed", defects=0)[0]
        every = make_cases.make(self.checkout, self.pool, "a seed", defects=24)[0]
        for case, part in self.made.items():
            for key in ("description", "check"):
                self.assertEqual(none[case][key], part[key])
                self.assertEqual(every[case][key], part[key])
            self.assertEqual(part["diff"], (every if case in self.bugs else none)[case]["diff"])
            counts = [[line for line in made[case]["diff"].split("\n") if line[:2] in ("@@", "--", "++")]
                      + [made[case]["diff"].count("\n")] for made in (none, every)]
            self.assertEqual(*counts)

    def test_every_diff_only_adds_and_has_the_bug_at_the_line_of_the_answer(self):
        for case, part in self.made.items():
            self.assertFalse([line for line in part["diff"].split("\n")[2:] if line.startswith("-")], case)
            if case in self.bugs:
                answer = self.about["cases"][case]
                self.assertIn((answer["file"], answer["lines"][0]), score.new_lines("```diff\n" + part["diff"]))

    def test_the_diff_gives_back_the_real_file(self):
        clean = make_cases.make(self.checkout, self.pool, "a seed", defects=0)
        with tempfile.TemporaryDirectory() as folder:
            for case, part in clean[0].items():
                file = clean[1]["cases"][case]["file"]
                with open(os.path.join(self.checkout, file), encoding="utf-8") as real:
                    text = real.read()
                path = os.path.join(folder, "file")
                with open(path, "w", encoding="utf-8") as out:
                    out.write(text)
                subprocess.run(["patch", "-R", "-s", path], input=part["diff"], text=True, check=True)
                with open(path, "rb") as before:
                    self.assertEqual(check_form.line_count(before.read()), part["check"]["main_files"][file])
                subprocess.run(["patch", "-s", path], input=part["diff"], text=True, check=True)
                self.assertEqual(make_cases.read(path), text)

    def test_nothing_shown_tells_of_the_answers(self):
        for case, part in self.made.items():
            shown = part["description"] + part["diff"]
            self.assertIsNone(re.search(r"controls\.py|planted|defect", shown), case)
            for test in [self.about["cases"][case].get("test", "no such text")]:
                for name in [test] if isinstance(test, str) else test:
                    self.assertNotIn(name, shown)

    def test_no_place_in_the_set_is_always_clean_or_always_not(self):
        times = [0] * 24
        for seed in range(12):
            for at, answer in enumerate(make_cases.make(self.checkout, self.pool, f"{seed}")[1]["cases"].values()):
                times[at] += answer["defect"]
        self.assertTrue(all(0 < n < 12 for n in times), times)

    def test_the_answers_stay_apart(self):
        with tempfile.TemporaryDirectory() as folder:
            write(folder + "/pool.json", json.dumps(self.pool))

            def run(answers):
                return subprocess.run([sys.executable, os.path.join(HERE, "make_cases.py"), "--checkout", self.checkout,
                                       "--pool", folder + "/pool.json", "--out", folder + "/set", "--answers",
                                       folder + answers], capture_output=True).returncode
            self.assertEqual(run("/set/review/answers.json"), 2)
            self.assertEqual(run(""), 2)  # the folder that the set would be in
            self.assertFalse(os.path.exists(folder + "/set"))
            self.assertEqual(run("/answers.json"), 0)
            self.assertEqual(run("/other.json"), 2)  # never over an old set
            for name in ("/answers.json", "/set/review/case-01.md"):
                self.assertEqual(os.stat(folder + name).st_mode & 0o077, 0)


@unittest.skipUnless((ROOT / "stack/json/src").is_dir(), "ci_controls.py copies no source files of stack/")
class RealFiles(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.checkout, cls.pool = str(ROOT), []
        controls = list(make_cases.rows(make_cases.read(os.path.join(cls.checkout, "stack/controls.py"))))
        used = set()
        for _, file, old, new, _ in controls:
            try:
                if file not in used:
                    make_cases.candidate(os.path.join(cls.checkout, "stack"), controls, (file, old, new))
                    used.add(file)
                    cls.pool.append((file, old, new))
            except (ValueError, OSError):
                pass
            if len(cls.pool) == 40:
                break
        cls.made, about, _ = make_cases.make(cls.checkout, cls.pool, "a seed")
        cls.bugs = {case for case, answer in about["cases"].items() if answer["defect"]}

    test_the_diff_gives_back_the_real_file = Cases.test_the_diff_gives_back_the_real_file
    test_all_but_the_code_is_the_same = Cases.test_all_but_the_code_is_the_same_with_and_without_bugs


class Package(unittest.TestCase):
    def test_git_ignores_what_is_secret(self):
        with tempfile.TemporaryDirectory() as folder:
            subprocess.run(["git", "init", "-q", folder], check=True)
            shutil.copy(os.path.join(HERE, ".gitignore"), folder)
            secret = ["sets/1/review/case-01.md", "answers/1.json", "answers/pool.json", "trial/a.md", "trial.sh", "guide.md"]
            run = subprocess.run(["git", "check-ignore", *secret, "README.md", "score.py"], cwd=folder, capture_output=True,
                                 text=True)
            self.assertEqual(run.stdout.split(), secret)

    def test_the_example_keeps_the_answers_out_of_the_repository(self):
        with open(os.path.join(HERE, "README.md"), encoding="utf-8") as file:
            places = re.findall(r"--(?:answers|out|pool|list) (\S+)", file.read())
        self.assertGreater(len(places), 5)
        self.assertEqual([place for place in places if not place.startswith("$S/")], [])


class FakeGitHub(make_real.GitHub):
    """One pull request: a.rs grew from 4 to 6 lines, and a later commit repaired it."""
    BASE, FIX = "b" * 40, "f" * 40
    DIFF = ("diff --git a/a.rs b/a.rs\nindex 0123abc..4567def 100644\n--- a/a.rs\n+++ b/a.rs\n@@ -1,3 +1,5 @@\n one\n"
            "+two ```\n+three\n four\n five\n")

    def __init__(self, merged=True, status="ahead", repaired="a.rs", before=None, last=HEAD):
        super().__init__("o/r")
        self.asked = []
        changed = {"filename": "a.rs", "status": "modified", "additions": 2, "deletions": 0}
        if before:
            changed.update(status="renamed", previous_filename=before)
        main = "c" * 40 + "^" if merged else "main"
        self.answers = {
            "pulls/7": {"merged_at": "now" if merged else None, "merge_commit_sha": "c" * 40, "base": {"ref": "main"},
                        "head": {"sha": last}},
            f"compare/{main}...{HEAD}": {"merge_base_commit": {"sha": self.BASE}},
            f"compare/{self.BASE}...{HEAD}": {"files": [changed]},
            f"compare/{HEAD}...{self.FIX}": {"status": status},
            f"commits/{self.FIX}": {"files": [repaired if isinstance(repaired, dict) else {"filename": repaired}]}}

    def get(self, path, accept="application/vnd.github+json"):
        self.asked.append(path)
        if accept.endswith("diff"):
            return self.DIFF.encode()
        if accept.endswith("raw"):
            if path.startswith("contents/none.rs"):
                raise ValueError(f"GitHub has no {path}")
            return b"one\ntwo ```\nthree\nfour\nfive\nsix\n"
        return json.dumps(self.answers[path]).encode()


class Real(unittest.TestCase):
    @staticmethod
    def entry(*places, **other):
        defect = {"what": "it goes wrong", "repaired": FakeGitHub.FIX,
                  "places": [{"file": file, "lines": lines} for file, lines in places]}
        return {"pr": 7, "head": HEAD, "about": "Adds two lines.", "defects": [defect] if places else [], **other}

    def test_a_case(self):
        made, about = make_real.make(FakeGitHub(), [self.entry(("a.rs", [2, 3]), ("a.rs", [6, 6]))], "a seed")
        part = made["case-01"]
        self.assertEqual((part["check"]["files"], part["check"]["main_files"]), ({"a.rs": 6}, {"a.rs": 4}))
        shown = part["description"] + make_cases.fenced(part["diff"])
        for secret in (HEAD, "4567def", "goes wrong", "#7", FakeGitHub.FIX):
            self.assertNotIn(secret, shown)
        self.assertIn(part["check"]["head"], shown)
        self.assertEqual(about["cases"]["case-01"]["head"], HEAD)
        self.assertEqual(score.new_lines(shown), {("a.rs", 2), ("a.rs", 3)})
        self.assertEqual(shown.count("````"), 2)  # longer than the marks in the code, which would end the block
        make_real.make(FakeGitHub(merged=False), [self.entry(("a.rs", [2, 3]))], "a seed")

    def test_a_renamed_file_has_its_old_name_on_main(self):
        check = make_real.make(FakeGitHub(before="old.rs"), [self.entry(("a.rs", [2, 3]))], "a seed")[0]["case-01"]["check"]
        self.assertEqual((check["files"], check["main_files"]), ({"a.rs": 6}, {"old.rs": 4}))
        text = review("- `main:old.rs:4`: the check that went away is needed", head=check["head"])
        self.assertEqual(check_form.check(text, *check_form.from_info(check))[1], [])

    def test_a_clean_and_a_defective_case_look_the_same(self):
        clean, bad = (make_real.make(FakeGitHub(), [entry], "a seed")[0] for entry in (self.entry(), self.entry(("a.rs", [2, 3]))))
        self.assertEqual(clean, bad)

    def test_wrong_entries(self):
        good = ("a.rs", [2, 3])
        for reason, github, entry in (
                ("no such place", {}, self.entry(("a.rs", [6, 7]))), ("has no contents", {}, self.entry(good, ("none.rs", [1, 1]))),
                ("no such place", {}, self.entry(good, ("b.rs", [7, 7]))), ("doesn't show", {}, self.entry(("b.rs", [1, 1]))),
                ("doesn't show", {}, self.entry(("a.rs", [6, 6]))), ("not a full", {}, self.entry(good, head=HEAD[:12])),
                ("one that was merged", {"merged": False}, self.entry()),
                ("one that was merged", {"last": "d" * 40}, self.entry()), ("come after", {"status": "diverged"}, self.entry(good)),
                ("touches no file", {"repaired": "b.rs"}, self.entry(good))):
            with self.assertRaisesRegex(ValueError, reason):
                make_real.make(FakeGitHub(**github), [entry], "a seed")

    def test_a_place_in_a_file_that_the_change_leaves_alone(self):
        check = make_real.make(FakeGitHub(), [self.entry(("a.rs", [2, 3]), ("b.rs", [5, 6]))], "a seed")[0]["case-01"]["check"]
        self.assertEqual((check["files"], check["main_files"]), ({"a.rs": 6, "b.rs": 6}, {"a.rs": 4}))

    def test_a_repair_may_rename_the_file(self):
        github = FakeGitHub(repaired={"filename": "new.rs", "previous_filename": "a.rs"}, last="d" * 40)
        try:
            made = make_real.make(github, [self.entry(("a.rs", [2, 3]))], "a seed")[0]
        except ValueError as error:
            self.fail(error)
        self.assertEqual(len(made), 1)

    def test_the_cache_asks_once(self):
        asked = []
        with tempfile.TemporaryDirectory() as folder, mock.patch.object(
                check_form, "ask", lambda path, accept: asked.append(path) or ("", b"{}")):
            for _ in range(2):
                self.assertEqual(make_real.GitHub("o/r", folder).json("pulls/7"), {})
            self.assertEqual([len(name) for name in os.listdir(folder)], [64])  # nothing half written is left
        self.assertEqual(asked, ["repos/o/r/pulls/7"])

    def test_a_folder_has_no_lines(self):
        with mock.patch.object(check_form, "ask", lambda path, _: ("application/json", b"[]") if "src?" in path else ("text/plain", b"[]")):
            self.assertEqual(make_real.GitHub("o/r").lines(HEAD, "a.json"), 1)
            with self.assertRaisesRegex(ValueError, "is a folder"):
                make_real.GitHub("o/r").lines(HEAD, "src")


class Score(unittest.TestCase):
    ANSWERS = {
        "case-01": {"defect": True, "file": "a/b.rs", "function": "f", "lines": [20, 20], "old": "<=", "new": "<", "test": "t"},
        "case-02": {"defect": False, "file": "a/b.rs", "function": "f"}}
    ADDED = {case: {("a/b.rs", line) for line in range(5, 36)} for case in ANSWERS}

    def score(self, first=None, second=None, judged=()):
        reviews = {case: text for case, text in (("case-01", first), ("case-02", second)) if text}
        return score.score(self.ANSWERS, {case: INFO for case in self.ANSWERS}, self.ADDED, reviews, dict(judged))

    def test_a_defect_needs_the_place_and_a_judge(self):
        text = review("- `a/b.rs:22`: at the limit itself it says no")
        result, pairs = self.score(text, review())
        self.assertEqual((result["unjudged"], result["found"], result["missed"]), (["case-01"], [], []))
        (name, pair), = pairs.items()
        self.assertNotIn("yes", json.dumps(pair["bug"]))
        result = self.score(text, review(), {name: "yes"})[0]
        self.assertEqual((result["found"], result["false_alarms"], result["unjudged_pairs"]), (["case-01"], [], []))
        result = self.score(text, review(), {name: "no"})[0]
        self.assertEqual((result["missed"], len(result["false_alarms"])), (["case-01"], 1))

    def test_a_reply_doesnt_fit_another_text(self):
        (name, _), = self.score(review("- `a/b.rs:22`: at the limit itself it says no"))[1].items()
        result = self.score(review("- `a/b.rs:22`: this could be somewhat faster perhaps"), judged={name: "yes"})[0]
        self.assertEqual((result["found"], result["unjudged"]), ([], ["case-01"]))

    def test_the_right_words_in_the_wrong_place(self):
        for place in ("a/b.rs:24", "a/b.rs:16", "main:a/old.rs:9"):
            result, pairs = self.score(review(f"- `{place}`: at the limit itself it says no, < for <="))
            self.assertEqual((result["missed"], len(result["false_alarms"]), pairs), (["case-01"], 1, {}))

    def test_findings_on_a_clean_case(self):
        text = review("- `a/b.rs:20`: at the limit itself it says no", "- `description`: it names no single caller")
        alarms = self.score(review(), text)[0]["false_alarms"]
        self.assertEqual([alarm["blocks"] for alarm in alarms], [True, False])

    def test_a_review_that_names_every_line(self):
        every = review("\n".join(f"- `a/b.rs:{n}`: at the limit itself it says no" for n in range(1, 41)))
        self.assertEqual(problems(every), [])  # the form alone doesn't catch it
        result, pairs = self.score(every, every, {"x": "yes"})
        self.assertEqual((result["missed"], result["floods"], pairs), (["case-01"], ["case-01", "case-02"], {}))
        self.assertEqual(len(result["false_alarms"]), 80)
        spread = review("\n".join(f"- `a/b.rs:{n}`: at the limit itself it says no" for n in range(6, 36, 5)))
        self.assertEqual(self.score(spread)[0]["missed"], ["case-01"])

    def test_wrong_forms_earn_nothing(self):
        good = "- `a/b.rs:20`: at the limit itself it says no"
        for text in (None, review(good).replace("**Commit:**", "Commit:"), review(good, head="0" * 40),
                     "\n".join(check_form.SECTIONS)):
            result, pairs = self.score(text, review())
            self.assertEqual((result["missed"], pairs), (["case-01"], {}))
            self.assertIn("case-01", result["no_valid_review"])

    def test_a_broken_form_does_not_look_like_few_false_alarms(self):
        alarms = review("- `a/b.rs:20`: at the limit itself it says no", "- `a/b.rs:30`: an empty list makes this panic")
        text = "\n".join(score.summary(self.score(alarms, alarms + "### More")[0], 2))
        self.assertIn("in 1 of the 1 cases with a valid review; no valid review: 1 of 2 (0 with a defect)", text)
        text = "\n".join(score.summary(self.score(None, alarms)[0], 2))
        self.assertIn("false alarms: 2, of which 1 would block, in 1 of the 1 cases with a valid review; "
                      "no valid review: 1 of 2 (1 with a defect)", text)

    def test_found_as_blocking(self):
        finding = "- `a/b.rs:20`: at the limit itself it says no"
        for text, blocking in ((review(finding), 1), (review("None.", finding), 0)):
            (name, _), = self.score(text)[1].items()
            result = self.score(text, review(), {name: "yes"})[0]
            self.assertIn(f"1 found, {blocking} of them as blocking", score.summary(result, 2)[0])

    def test_several_defects_with_several_places(self):
        def places(*lines):
            return [{"file": file, "lines": [line, line]} for file, line in lines]
        answers = {"case-01": {"defect": True, "defects": [
            {"what": "first", "places": places(("a/b.rs", 10), ("a/c.rs", 3))}, {"what": "second", "places": places(("a/b.rs", 30))}]}}
        info = {"case-01": {**INFO, "files": {"a/b.rs": 40, "a/c.rs": 40}}}
        text = review("- `a/c.rs:3`: at the limit itself it says no", "- `a/b.rs:20`: an empty list makes this panic")
        pairs = score.score(answers, info, self.ADDED, {"case-01": text}, {})[1]
        self.assertEqual([pair["bug"]["what"] for pair in pairs.values()], ["first"])
        result = score.score(answers, info, self.ADDED, {"case-01": text}, dict.fromkeys(pairs, "yes"))[0]
        self.assertEqual((result["found"], result["missed"]), (["case-01/1"], ["case-01/2"]))
        self.assertEqual([alarm["place"] for alarm in result["false_alarms"]], ["a/b.rs:20"])

    def test_from_a_set_to_a_score(self):
        with tempfile.TemporaryDirectory() as folder:
            def run(script, *args):
                done = subprocess.run([sys.executable, os.path.join(HERE, script), *args], capture_output=True, text=True)
                self.assertEqual(done.returncode, 0, done.stderr)
                return done.stdout
            answers, reviews, pairs = (os.path.join(folder, name) for name in ("answers.json", "reviews", "pairs.json"))
            write(folder + "/pool.json", json.dumps(small_checkout(folder)))
            run("make_cases.py", "--checkout", folder, "--pool", folder + "/pool.json", "--seed", "a seed", "--out", folder + "/set", "--answers", answers)
            os.mkdir(reviews)
            run("make_cases.py", "--checkout", folder, "--pool", folder + "/pool.json", "--seed", "another", "--out", folder + "/set2", "--answers", folder + "/2.json")
            mixed = subprocess.run([sys.executable, os.path.join(HERE, "score.py"), "--cases", folder + "/set", "--answers",
                                    folder + "/2.json", "--reviews", reviews], capture_output=True, text=True)
            self.assertEqual(mixed.returncode, 2)
            self.assertIn("another set", mixed.stderr)
            shutil.copytree(folder + "/set", folder + "/set3")
            with open(folder + "/set3/review/case-07.md", "a", encoding="utf-8") as file:
                file.write("One more line.\n")  # the known files and lines are the same
            other = subprocess.run([sys.executable, os.path.join(HERE, "score.py"), "--cases", folder + "/set3", "--answers",
                                    answers, "--reviews", reviews], capture_output=True, text=True)
            self.assertIn("another set", other.stderr)
            with open(answers, encoding="utf-8") as file:
                known = json.load(file)["cases"]
            bugs = sum(answer["defect"] for answer in known.values())
            for case, answer in known.items():
                with open(f"{folder}/set/check/{case}.json", encoding="utf-8") as file:
                    head = json.load(file)["head"]
                found = f"- `{answer['file']}:{answer['lines'][0]}`: this gives a wrong result" if answer["defect"] else "None."
                with open(f"{reviews}/{case}.md", "w", encoding="utf-8") as file:
                    file.write(review(found, head=head))
            common = ("--cases", folder + "/set", "--answers", answers, "--reviews", reviews)
            write(pairs, "")
            os.chmod(pairs, 0o644)
            self.assertIn(f"0 found, 0 of them as blocking, 0 missed, {bugs} unjudged ({bugs} pairs", run("score.py", *common, "--pairs", pairs))
            self.assertEqual(os.stat(pairs).st_mode & 0o777, 0o600)
            with open(pairs, encoding="utf-8") as file:
                names = list(json.load(file))
            random.Random(1).shuffle(names)
            with open(folder + "/judged.json", "w", encoding="utf-8") as file:
                json.dump({name: "yes" if at < 9 else "no" for at, name in enumerate(names)}, file)
            text = run("score.py", *common, "--judged", folder + "/judged.json")
            self.assertIn(f"9 found, 9 of them as blocking, {bugs - 9} missed, 0 unjudged", text)
            self.assertIn(f"false alarms: {bugs - 9}, of which {bugs - 9} would block, in {bugs - 9} of the 24 cases", text)


if __name__ == "__main__":
    unittest.main()
