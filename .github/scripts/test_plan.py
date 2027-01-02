# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""plan.py: one order of work, and nothing open left on a closed issue."""

import contextlib
import io
import subprocess
import sys
import time
import re
import unittest
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent))
import plan  # noqa: E402
import tree_checks  # noqa: E402

PLAN = """schema: plan
goals:
  - issue: 10
    goal: First.
  - issue: 20
    goal: Second.
rules:
  - A rule.
"""
ROADMAP = """schema: roadmap-v1
body:
  intro:
  - text
  later:
  - text
"""
TODO = """schema: todo
items:
- id: a-chore
  task: Do the thing (#30) and then
    the rest
  done_when:
    command: test -f x
"""
CHECKLIST = """schema: functionality-checklist-v1
meta:
  areas: [backend]
  allowed_states:
    - "Yes"
    - "No"
rows:
  - id: open-row
    area: backend
    feature: "Open"
    rust: "x"
    openrattle: "No"
    issue: 40
  - id: done-row
    area: backend
    feature: "Done"
    rust: "x"
    openrattle: "Yes"
    issue: 50
"""


def written(folder, **files):
    """The folder, with the files of a plan in it; PLAN_yaml=TEXT and the like replace one."""
    texts = {"PLAN.yaml": PLAN, "ROADMAP.yaml": ROADMAP, "TODO.yaml": TODO, "FUNCTIONALITY-CHECKLIST.yaml": CHECKLIST}
    texts.update({name.replace("_", ".").replace("CHECKLIST", "FUNCTIONALITY-CHECKLIST"): text for name, text in files.items()})
    for name, text in texts.items():
        (Path(folder) / name).write_text(text)
    return Path(folder)


class Plan(unittest.TestCase):
    def found(self, closed=(), closing=(), **files):
        with TemporaryDirectory() as d:
            return plan.problems(written(d, **files), set(closed), set(closing))

    def test_a_good_plan_passes(self):
        self.assertEqual(self.found(), [])

    def test_the_order_is_the_order_of_the_file(self):
        self.assertEqual(plan.plan_goals(PLAN), [(10, "First."), (20, "Second.")])

    def test_a_goal_needs_an_issue(self):
        found = self.found(PLAN_yaml=PLAN.replace("  - issue: 20\n    goal", "  - goal"))
        self.assertTrue(any("names no issue number" in p for p in found), found)

    def test_an_issue_is_a_goal_once(self):
        found = self.found(PLAN_yaml=PLAN.replace("issue: 20", "issue: 10"))
        self.assertTrue(any("named twice" in p for p in found), found)

    def test_the_roadmap_sets_no_order_of_current_work(self):
        found = self.found(ROADMAP_yaml=ROADMAP.replace("  later:", "  now-next-8-weeks:\n  - text\n  later:"))
        self.assertTrue(any("now-next-8-weeks orders current work" in p for p in found), found)

    def test_a_chore_names_its_issue(self):
        found = self.found(TODO_yaml=TODO.replace(" (#30)", ""))
        self.assertTrue(any("a-chore names no issue" in p for p in found), found)

    def test_an_issue_in_a_later_field_is_not_the_tasks(self):
        found = self.found(TODO_yaml=TODO.replace(" (#30)", "").replace("test -f x", "gh issue view #30"))
        self.assertTrue(any("a-chore names no issue" in p for p in found), found)

    def test_nothing_open_points_at_a_closed_issue(self):
        found = self.found(closed={10, 30, 40, 50})
        self.assertEqual(len(found), 3, found)  # the goal, the chore, the open row; never the finished row
        self.assertTrue(all("which is closed" in p for p in found), found)
        self.assertFalse(any("done-row" in p for p in found), found)

    def test_a_pull_request_that_closes_an_issue_settles_its_rows(self):
        found = self.found(closing=plan.closes("Adds the thing.\n\nCloses #40."))
        self.assertEqual(len(found), 1, found)
        self.assertIn("open-row points at #40, which this pull request closes", found[0])
        self.assertEqual(self.found(closing=plan.closes("Part of #40; closes #50")), [])

    def test_a_commit_closes_an_issue_like_the_description_does(self):
        # Four commits of 24 Dec 2026 said "Closes #N", their pull requests did not, and seven open rows lost their issue.
        with TemporaryDirectory() as d:
            def git(*args):
                subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@localhost", *args], cwd=d, check=True, capture_output=True)
            git("init", "--quiet")
            for message in ("Before\n\nCloses #10", "Add the thing\n\nCloses #40.", "Tidy up"):
                git("commit", "--quiet", "--allow-empty", "-m", message)
            self.assertEqual(plan.closes(plan.messages("HEAD~2..HEAD", Path(d))), {40})

    def test_the_command_reads_the_commits_it_is_given(self):
        with TemporaryDirectory() as d, mock.patch.object(plan, "ROOT", written(d)), \
                mock.patch.object(plan, "messages", {"a..b": "Closes #40"}.get), mock.patch.dict("os.environ", PR_BODY=""), \
                contextlib.redirect_stderr(io.StringIO()) as said, contextlib.redirect_stdout(io.StringIO()):
            self.assertEqual(plan.main(["--check"]), 0)
            self.assertEqual(plan.main(["--check", "--commits", "a..b"]), 1)
        self.assertIn("open-row points at #40, which this pull request closes", said.getvalue())

    def prose(self, name, text, closed=(40,)):
        with TemporaryDirectory() as d:
            path = Path(d) / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
            return plan.prose_problems(Path(d), set(closed), [name])

    def test_a_sentence_that_waits_on_a_closed_issue_is_found(self):
        # stack/log said it had no random source "yet" (#242) for days after stack/crypto had one.
        for text in ("There is no random source yet ([#40](https://example.org/40)).", "Tracking: #40.",
                     "This is\ntracked in\n#40.", "Not yet: see openrattleorg/rattle#40.",
                     "Not yet, see [this](https://github.com/openrattleorg/rattle/issues/40).", "| a | not a check yet: #40 |", "It fails until #40."):
            with self.subTest(text=text):
                found = self.prose("stack/log/README.md", text)
                self.assertEqual(len(found), 1, found)
                self.assertIn("waits on #40, which is closed", found[0])
        self.assertEqual(self.prose("a.md", "There is no random source yet (#41)."), [])

    def test_a_sentence_that_only_names_a_closed_issue_is_fine(self):
        for text in ("Issue: #40.", "Added in #40. It is not proved yet.", "Not yet: see other/repo#40.",
                     "Not yet: see [their #40](https://github.com/other/repo/issues/40).",
                     "```\nnot yet #40\n```\n", "Runs nobody waits for are cancelled (#40)."):
            with self.subTest(text=text):
                self.assertEqual(self.prose("a.md", text), [])
        self.assertEqual(self.prose("reviews/a.md", "Not yet (#40)."), [])

    def test_only_the_comments_of_a_workflow_are_read(self):
        text = "# Not a required\n# check yet (#40).\non: push\nrun: echo 'not yet #40'\n"
        self.assertEqual(len(self.prose(".github/workflows/a.yml", text)), 1)

    def test_a_ruling_that_waits_points_at_its_issue(self):
        text = ("rulings:\n- id: one\n  findings:\n  - id: OPT-1\n    status: pending-implementation\n    issue: 60\n"
                "  - id: OPT-2\n    status: implemented\n    issue: 61\n")
        found = self.found(closed={60, 61}, OPTIMIZE_yaml=text)
        self.assertEqual(len(found), 1, found)
        self.assertIn("waiting ruling OPT-1 points at #60, which is closed", found[0])

    def test_the_release_notes_are_the_tags(self):
        with TemporaryDirectory() as d:
            (Path(d) / "RELEASE_NOTES.yaml").write_text("body:\n  v1:\n    notes: a\n  v2:\n    notes: b\n")
            self.assertEqual(plan.tag_problems(Path(d), {"v2", "v3"}),
                             ["RELEASE_NOTES.yaml: v1 is no tag of this repository", "RELEASE_NOTES.yaml: the tag v3 has no entry"])

    def test_a_chore_whose_probe_passes_is_left_over(self):
        with TemporaryDirectory() as d:
            root = written(d)
            self.assertEqual(plan.left_over(root, plan.probe(root)), [])
            (root / "x").write_text("")
            self.assertEqual(plan.left_over(root, plan.probe(root)),
                             ["TODO.yaml: item a-chore is done, its done_when command passes: delete the row"])

    def test_a_probe_of_several_lines_is_refused(self):
        with TemporaryDirectory() as d:
            root = written(d, TODO_yaml=TODO.replace("test -f x", "|\n        true\n        false"))
            self.assertEqual(plan.left_over(root, "ran"),
                             ["TODO.yaml: a done_when command is a block of lines: write it on one line"])

    def test_a_probe_that_does_not_end_is_told_and_the_next_one_runs(self):
        slow = TODO.replace("test -f x", "(sleep 1; touch late) & sleep 9")
        second = TODO[TODO.index("- id: a-chore"):].replace("a-chore", "b-chore").replace("test -f x", "true")
        with TemporaryDirectory() as d, mock.patch.object(plan, "PROBE_SECONDS", 0.2):
            root = written(d, TODO_yaml=slow + second)
            found = plan.left_over(root, plan.probe(root))
            time.sleep(1.5)
            self.assertFalse((root / "late").exists(), "what a probe started went on after it")
        self.assertEqual(len(found), 2, found)
        self.assertIn("item a-chore: its done_when command did not end", found[0])
        self.assertIn("item b-chore is done", found[1])

    def test_the_words_of_the_probes_say_only_which_items_pass(self):
        with TemporaryDirectory() as d:
            root = written(d)
            self.assertEqual(plan.left_over(root, "done:@someone done:other ran"), [])
            self.assertIn("did not all run", " ".join(plan.left_over(root, "")))
            self.assertEqual(len(plan.left_over(root, "done:a-chore")), 2)

    def test_a_command_of_the_tree_runs_where_no_token_is(self):
        text = (plan.ROOT / ".github/workflows/plan-drift.yml").read_text()
        head, probes, drift = re.split(r"(?m)^  (?:probes|drift):\n", text)
        self.assertNotIn(": write", head[head.index("\npermissions:"):])
        self.assertIn("plan.py --probes)", probes)
        for word in ("token", "secrets", "permissions"):
            self.assertNotIn(word, probes)
        # The job with the token runs none of them: it only takes the words.
        self.assertIn("issues: write", drift)
        self.assertEqual(re.findall(r"--probes\b.*", drift), re.findall(r"--probes\b.*", drift[drift.index("Check it yourself"):]))

    def test_a_pointer_to_a_number_that_is_no_issue_is_refused(self):
        with TemporaryDirectory() as d:
            root = written(d)
            self.assertEqual(plan.problems(root, known={10, 20, 40, 50}), [])  # the chore may name a pull request
            found = plan.problems(root, known={10, 20, 50})
        self.assertEqual(len(found), 1, found)
        self.assertIn("open-row points at #40, which is no issue", found[0])

    def test_a_full_snapshot_of_the_issues_proves_no_number_missing(self):
        with TemporaryDirectory() as d, mock.patch.object(plan, "ROOT", written(d)), mock.patch.dict("os.environ", PR_BODY=""), \
                contextlib.redirect_stderr(io.StringIO()), contextlib.redirect_stdout(io.StringIO()):
            rows = Path(d) / "issues.json"
            rows.write_text('[{"number": 10, "state": "OPEN"}]')
            self.assertEqual(plan.main(["--check", "--issues", str(rows)]), 1)
            with mock.patch.object(plan, "ISSUES_READ", 1):
                self.assertEqual(plan.main(["--check", "--issues", str(rows)]), 0)

    def test_the_daily_check_reads_as_many_issues_as_the_script_expects(self):
        text = (plan.ROOT / ".github/workflows/plan-drift.yml").read_text()
        # Once to read them, once in the words that tell a person how to look.
        self.assertEqual(re.findall(r"gh issue list --state all --limit (\d+)", text), [str(plan.ISSUES_READ)] * 2)

    def test_closing_keywords(self):
        self.assertEqual(plan.closes("Fixes #1, #2 and #3. resolved: #4\nCLOSED openrattleorg/rattle#5"), {1, 2, 3, 4, 5})
        self.assertEqual(plan.closes("See #6. Part of #7. Discloses #8? prefixes #9"), set())
        self.assertEqual(plan.closes(""), set())

    def test_the_real_files_pass(self):
        self.assertEqual(plan.problems(plan.ROOT), [])

    def test_the_real_plan_is_in_the_pull_request_check_and_the_daily_one(self):
        root = plan.ROOT / ".github/workflows"
        self.assertIn((tree_checks.script("plan.py", "--check"), ("--commits", "{base}..HEAD")),
                      [(c.cmd, c.with_base) for c in tree_checks.CHECKS])
        self.assertIn("PR_BODY: ${{ github.event.pull_request.body }}", (root / "antt.yml").read_text())
        self.assertIn("plan.py --check --probed \"$PROBED\" --tags \"$RUNNER_TEMP/tags.txt\" --issues", (root / "plan-drift.yml").read_text())
        # The probes run commands of the tree: never where a pull request's tree is checked.
        self.assertNotIn("--probes", str([(c.cmd, c.with_base) for c in tree_checks.CHECKS]))


if __name__ == "__main__":
    unittest.main()
