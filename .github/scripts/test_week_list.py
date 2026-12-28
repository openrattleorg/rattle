#!/usr/bin/env python3
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Tests of tools/maintainer/week-list.py: which days count, who is new, and what the text says."""
import contextlib
import datetime
import importlib.util
import io
import pathlib
import subprocess
import unittest
from unittest import mock

PATH = pathlib.Path(__file__).resolve().parents[2] / "tools/maintainer/week-list.py"
spec = importlib.util.spec_from_file_location("week_list", PATH)
week_list = importlib.util.module_from_spec(spec)
spec.loader.exec_module(week_list)


def pull(login="alice", kind="User"):
    return {"number": 1, "author": {"login": login, "__typename": kind} if login else None}


def issue(number, **other):
    return {"number": number, "title": f"start {number}", **other}


def run(merged, *args, new=(), issues=(), today=datetime.date(2026, 12, 27)):
    """The text for `merged`, a list for each day that has any; and the days that were asked for."""
    out, days = io.StringIO(), []

    def on(repo, day):
        days.append(day.isoformat())
        return merged.get(day.isoformat(), [])

    with mock.patch.object(week_list, "merged_on", on), mock.patch.object(week_list, "newcomers", return_value=list(new)), \
            mock.patch.object(week_list, "starters", return_value=list(issues)), contextlib.redirect_stdout(out):
        assert week_list.main(list(args), today) == 0
    return out.getvalue(), sorted(days)


class Week(unittest.TestCase):
    def test_the_whole_message(self):
        text, days = run({"2026-12-20": [pull(), pull("x_y")], "2026-12-26": [pull(), pull("robot", "Bot"), pull(None)]},
                         new=["x_y"], issues=[issue(n) for n in range(1, 8)])
        self.assertEqual(days, [f"2026-12-{n}" for n in range(20, 27)])
        self.assertEqual(text.splitlines(), [
            "**This week in Open Rattle** (20 December to 26 December)",
            "3 pull requests merged, by 2 people. Thank you!",
            r"**Merged here for the first time, welcome:** x\_y",
            "**Good first issues that nobody has claimed** (comment `/claim` to take one)",
            *(f"[#{n}](<https://github.com/openrattleorg/rattle/issues/{n}>) start {n}" for n in range(1, 6)),
            "and 2 more: <https://github.com/openrattleorg/rattle/labels/good%20first%20issue>"])

    def test_nobody_new_and_nothing_to_start_with(self):
        text, days = run({"2026-12-24": [pull()]}, "--until", "2026-12-24")
        self.assertEqual((days[0], days[-1]), ("2026-12-18", "2026-12-24"))
        self.assertEqual(text.splitlines()[1:], ["1 pull request merged, by 1 person. Thank you!"])

    def test_a_week_without_a_merge_is_quiet(self):
        self.assertEqual(run({"2026-12-21": [pull("robot", "Bot")]}, issues=[issue(1)])[0], "")

    def test_never_too_long(self):
        day = datetime.date(2026, 12, 26)
        text = week_list.message("o/r", day, day, 1, ["a"], ["*" * 39] * 30, [issue(n, title="*" * 200) for n in range(9)])
        self.assertLessEqual(len(text), week_list.LIMIT)
        self.assertIn("and 10 more", text)


class GitHub(unittest.TestCase):
    def test_every_page_of_a_day(self):
        def page(nodes, more):
            return {"data": {"search": {"issueCount": 3, "pageInfo": {"hasNextPage": more, "endCursor": "c"}, "nodes": nodes}}}
        with mock.patch.object(week_list, "gh", side_effect=[page([1, 2], True), page([3], False)]) as asked:
            self.assertEqual(week_list.merged_on("o/r", "2026-12-20"), [1, 2, 3])
        self.assertIn("after=c", asked.call_args.args)
        with mock.patch.object(week_list, "gh", return_value=page([1, 2], False)), self.assertRaises(ValueError):
            week_list.merged_on("o/r", "2026-12-20")

    def test_new_is_who_had_nothing_merged_before(self):
        people = [f"p{n}" for n in range(25)]
        answers = [{"data": {f"n{i}": {"issueCount": i % 2} for i in range(size)}} for size in (20, 5)]
        with mock.patch.object(week_list, "gh", side_effect=answers) as asked:
            self.assertEqual(week_list.newcomers("o/r", people, "2026-12-20"), people[0:20:2] + people[20::2])
        self.assertIn("author:p24 merged:<2026-12-20", asked.call_args.args[-1])

    def test_a_pull_request_is_no_starter(self):
        with mock.patch.object(week_list, "gh", return_value=[issue(1), issue(2, pull_request={})]):
            self.assertEqual([i["number"] for i in week_list.starters("o/r")], [1])

    def test_github_does_not_answer(self):
        out, err = io.StringIO(), io.StringIO()
        with mock.patch.object(week_list, "gh", side_effect=subprocess.CalledProcessError(1, "gh")), \
                contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
            self.assertEqual(week_list.main([], datetime.date(2026, 12, 27)), 1)
        self.assertEqual(out.getvalue(), "")
        self.assertIn("can't read", err.getvalue())


if __name__ == "__main__":
    unittest.main()
