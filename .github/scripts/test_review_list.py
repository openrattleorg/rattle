#!/usr/bin/env python3
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Tests of tools/maintainer/review-list.py: who is on the list, and when it stays quiet."""
import contextlib
import datetime
import importlib.util
import io
import pathlib
import subprocess
import tempfile
import unittest
from unittest import mock

PATH = pathlib.Path(__file__).resolve().parents[2] / "tools/maintainer/review-list.py"
spec = importlib.util.spec_from_file_location("review_list", PATH)
review_list = importlib.util.module_from_spec(spec)
spec.loader.exec_module(review_list)

NOW = datetime.datetime(2026, 12, 26, 12, tzinfo=datetime.timezone.utc)


def ci(conclusion="SUCCESS", hour=10):
    return {"name": "ci-ok", "conclusion": conclusion, "startedAt": f"2026-12-26T{hour:02}:00:00Z"}


def review(state, login="someone"):
    return {"state": state, "author": {"login": login}}


def pull(number=1, **other):
    return {"number": number, "title": f"change {number}", "author": {"login": "alice"}, "isDraft": False,
            "createdAt": f"2026-12-{number:02}T12:00:00Z", "additions": 5, "deletions": 2, "mergeable": "MERGEABLE",
            "latestReviews": [], "statusCheckRollup": [ci()], **other}


def run(pulls, *args):
    out = io.StringIO()
    with mock.patch.object(review_list, "pulls", return_value=pulls), mock.patch.object(review_list.time, "sleep"), \
            contextlib.redirect_stdout(out):
        assert review_list.main(list(args), NOW) == 0
    return out.getvalue()


class Waits(unittest.TestCase):
    def test_ready(self):
        for other in ({}, {"mergeable": "UNKNOWN"}, {"latestReviews": [review("COMMENTED"), review("DISMISSED")]},
                      {"latestReviews": [review("APPROVED", "coderabbitai"), review("CHANGES_REQUESTED", "x[bot]")]},
                      {"statusCheckRollup": [ci("FAILURE", 9), ci(hour=10)]}):
            self.assertTrue(review_list.waits(pull(**other)), other)

    def test_not_ready(self):
        for other in ({"isDraft": True}, {"mergeable": "CONFLICTING"}, {"statusCheckRollup": []},
                      {"statusCheckRollup": [ci(hour=9), ci("FAILURE", 10)]}, {"statusCheckRollup": [ci(hour=9), ci("", 10)]},
                      {"latestReviews": [review("APPROVED")]}, {"latestReviews": [review("CHANGES_REQUESTED")]}):
            self.assertFalse(review_list.waits(pull(**other)), other)


class Settled(unittest.TestCase):
    def ask(self, *answers):
        with mock.patch.object(review_list, "pulls", side_effect=answers) as asked, mock.patch.object(review_list.time, "sleep"):
            return review_list.settled("o/r"), asked.call_count

    def test_it_asks_again_while_a_conflict_is_unknown(self):
        unknown, conflict = [pull(mergeable="UNKNOWN")], [pull(mergeable="CONFLICTING")]
        self.assertEqual(self.ask(unknown, unknown, conflict), (conflict, 3))
        self.assertEqual(self.ask(*[unknown] * 4), (unknown, 4))

    def test_it_does_not_wait_for_one_that_is_not_ready(self):
        draft = [pull(mergeable="UNKNOWN", isDraft=True)]
        self.assertEqual(self.ask(draft), (draft, 1))


class Text(unittest.TestCase):
    def test_the_whole_message(self):
        self.assertEqual(run([pull(25), pull(20, isDraft=True), pull(3)], "--max", "1"),
                         review_list.HEADING + "\n"
                         "[#3](<https://github.com/openrattleorg/rattle/pull/3>) change 3 (alice, +5/-2, 23 days)\n"
                         "and 1 more: <https://github.com/openrattleorg/rattle/pulls>\n")

    def test_a_title_stays_plain(self):
        self.assertEqual(review_list.plain("a\n**b** [c](https://d) @everyone <@1>"),
                         r"a \*\*b\*\* \[c\]\(https\://d\) \@everyone \<\@1\>")

    def test_never_too_long(self):
        text, named = review_list.message([pull(n, title="*" * 200) for n in range(1, 29)], "o/r", 28, NOW)
        self.assertLessEqual(len(text), review_list.LIMIT)
        self.assertIn(f"and {28 - len(named)} more", text)
        self.assertTrue(named)


class Quiet(unittest.TestCase):
    def test_nothing_waits(self):
        self.assertEqual(run([pull(isDraft=True)]), "")

    def test_the_same_list_is_not_printed_again(self):
        with tempfile.TemporaryDirectory() as folder:
            state = ["--state", folder + "/state"]
            self.assertIn("[#1]", run([pull(1), pull(2)], *state))
            self.assertEqual(run([pull(2), pull(1)], *state), "")
            self.assertIn("[#3]", run([pull(1), pull(2), pull(3)], *state))

    def test_the_ones_left_out_come_first_the_next_time(self):
        with tempfile.TemporaryDirectory() as folder:
            args = ["--max", "1", "--state", folder + "/state"]
            self.assertIn("[#1]", run([pull(1), pull(2)], *args))
            self.assertIn("[#2]", run([pull(1), pull(2), pull(3)], *args))

    def test_a_damaged_state_counts_as_none(self):
        with tempfile.TemporaryDirectory() as folder:
            state = pathlib.Path(folder, "state")
            for text in ("", "[]", "{}", '{"ready": 1, "shown": []}'):
                state.write_text(text, encoding="utf-8")
                self.assertIn("[#1]", run([pull(1)], "--state", str(state)), text)

    def test_github_does_not_answer(self):
        out, err = io.StringIO(), io.StringIO()
        with mock.patch.object(review_list, "pulls", side_effect=subprocess.CalledProcessError(1, "gh")), \
                contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
            self.assertEqual(review_list.main([], NOW), 1)
        self.assertEqual(out.getvalue(), "")
        self.assertIn("can't read", err.getvalue())


if __name__ == "__main__":
    unittest.main()
