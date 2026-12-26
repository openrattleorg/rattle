#!/usr/bin/env python3
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Tests of tools/maintainer/land-queue.py: what is ready lands, and what waits holds nobody."""
import importlib.util
import json
import pathlib
import subprocess
import unittest

PATH = pathlib.Path(__file__).resolve().parents[2] / "tools/maintainer/land-queue.py"
spec = importlib.util.spec_from_file_location("land_queue", PATH)
queue = importlib.util.module_from_spec(spec)
spec.loader.exec_module(queue)

HEAD = "a" * 40


def pull(number=1, **other):
    return {"number": number, "title": f"change {number}", "isDraft": False, "mergeable": "MERGEABLE", "headRefOid": HEAD,
            "reviewDecision": "APPROVED", "body": "", "author": {"login": "someone"}, "labels": {"nodes": []},
            "reviews": {"nodes": [{"author": {"login": queue.OWNER}, "commit": {"oid": HEAD}}]},
            "reviewThreads": {"pageInfo": {"hasNextPage": False}, "nodes": []}, **other}


def check(name, conclusion="success", number=1, status="completed", app=queue.ACTIONS):
    return {"id": number, "name": name, "conclusion": conclusion, "status": status, "app": {"id": app}}


GREEN = [check("ci-ok"), check("tests")]


class FakeClone:
    def __init__(self, unproved=(), refused=()):
        self.unproved, self.refused, self.landed = unproved, refused, []

    def proofs(self, pull):
        return "proofs: started 1 proof run(s)" if pull["number"] in self.unproved else None

    def land(self, pull):
        if pull["number"] in self.refused:
            return "not landed: main moved"
        self.landed.append(pull["number"])


class LandQueue(unittest.TestCase):
    def test_a_pull_request_that_waits_never_holds_a_ready_one(self):
        def checks(head):
            if head == "b" * 40:
                raise OSError("GitHub did not answer")
            return [check("ci-ok", None, status="in_progress")] if head == "c" * 40 else GREEN
        pulls = [pull(1, isDraft=True), pull(2, headRefOid="b" * 40, author={"login": queue.OWNER}),
                 pull(3, headRefOid="c" * 40, author={"login": queue.OWNER}), pull(4), pull(5), pull(6)]
        clone = FakeClone(unproved=[4], refused=[5])
        rows = queue.one_pass(pulls, clone, checks, land=True)
        self.assertEqual(clone.landed, [6])
        self.assertEqual([state.split(":")[0] for *_, state in rows],
                         ["parked", "unread", "ci", "proofs", "not landed", "LANDED"])

    def test_without_land_nothing_lands(self):
        clone = FakeClone()
        self.assertEqual(queue.one_pass([pull()], clone, lambda head: GREEN)[0][2], "ready")
        self.assertEqual(clone.landed, [])

    def test_what_only_a_person_can_settle(self):
        thread = {"isResolved": False, "comments": {"nodes": [{"author": {"login": "asker"}}]}}
        for reason, change in {
                "draft": {"isDraft": True},
                "hold": {"labels": {"nodes": [{"name": "hold"}]}},
                "conflict": {"mergeable": "CONFLICTING"},
                "request for changes": {"reviewDecision": "CHANGES_REQUESTED"},
                "approved this commit": {"headRefOid": "b" * 40},
                "asker": {"reviewThreads": {"pageInfo": {"hasNextPage": False}, "nodes": [thread]}},
                "more conversations": {"reviewThreads": {"pageInfo": {"hasNextPage": True}, "nodes": []}}}.items():
            with self.subTest(reason):
                self.assertIn(reason, queue.waits_for_a_person(pull(**change)) or "")
        self.assertIsNone(queue.waits_for_a_person(pull()))
        others = {"nodes": [{"author": {"login": "someone-else"}, "commit": {"oid": HEAD}}]}
        self.assertIn("approved this commit", queue.waits_for_a_person(pull(reviews=others)) or "")

    def test_the_newest_check_of_a_name_counts(self):
        self.assertIsNone(queue.waits_for_ci([check("ci-ok"), check("tests", "failure", 1), check("tests", number=2)]))
        self.assertIn("tests", queue.waits_for_ci([check("ci-ok"), check("tests", number=1), check("tests", "failure", 2)]))
        self.assertIsNone(queue.waits_for_ci([check("ci-ok"), check("trusted-base", "failure", 2)]))
        self.assertIn("ci-ok", queue.waits_for_ci([check("tests")]))
        self.assertIn("ci-ok", queue.waits_for_ci([check("ci-ok", app=1)]))  # another app's word counts for nothing

    def test_one_pass_reads_each_pull_request_once(self):
        asked = []

        def ask(*args):
            asked.append(args)
            last = any(arg == "after=next" for arg in args)
            page = {"nodes": [pull(2 if not last else 1)], "pageInfo": {"hasNextPage": not last, "endCursor": "next"}}
            return json.dumps({"data": {"repository": {"pullRequests": page}}})
        self.assertEqual([it["number"] for it in queue.open_pulls(ask)], [1, 2])
        self.assertEqual(len(asked), 2)

    def proofs(self, runs):
        """What proofs() says when landing_proofs.py misses a proof, and what it asked GitHub to start."""
        started = []

        def ask(*args):
            if args[:2] == ("run", "list"):
                return json.dumps(runs)
            started.append(args)
            return ""
        clone = queue.Clone("/", ask)
        text = (f"::error::This changes what a proves.%0A  gh api repos/{queue.REPO}/git/refs -f "
                f"ref=refs/heads/prove-{HEAD[:9]} -f sha={'b' * 40}%0A  gh workflow run prove-crates.yml -R {queue.REPO} "
                f"-f commit={HEAD} -f crates=\"stack/a, stack/b\" --ref prove-{HEAD[:9]}%0A  gh repo delete {queue.REPO}")
        clone.run = lambda *command, **env: subprocess.CompletedProcess(command, int(command[0] == "python3"), text)
        return clone.proofs(pull()), started

    def test_a_missing_proof_is_started_once(self):
        said, started = self.proofs([])
        self.assertIn("started 1", said)
        self.assertEqual([args[0] for args in started], ["api", "workflow"])  # and never a line that is neither
        self.assertIn("crates=stack/a, stack/b", started[1])
        title = f"prove stack/a, stack/b at {HEAD}"
        for conclusion, reason in (("", "going"), ("failure", "failed")):
            said, started = self.proofs([{"displayTitle": title, "conclusion": conclusion}])
            self.assertIn(reason, said)
            self.assertEqual(started, [])

    def test_every_landing_goes_through_land_pr(self):
        ran = []
        clone = queue.Clone("/")
        clone.run = lambda *command, **env: ran.append(command) or subprocess.CompletedProcess(command, 0, "")
        self.assertIsNone(clone.land(pull(7)))
        self.assertEqual(ran[-1], ("bash", "tools/maintainer/land-pr.sh", "7", "--reviewed", HEAD))
        source = PATH.read_text(encoding="utf-8")
        for other in ("/merge\"", "pr\", \"merge", "--admin", "statuses/"):
            self.assertNotIn(other, source)


if __name__ == "__main__":
    unittest.main()
