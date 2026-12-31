#!/usr/bin/env python3
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Tests of tools/maintainer/land-queue.py: what is ready lands, and what waits holds nobody."""
import importlib.util
import json
import os
import pathlib
import subprocess
import tempfile
import time
import unittest
from unittest import mock

PATH = pathlib.Path(__file__).resolve().parents[2] / "tools/maintainer/land-queue.py"
spec = importlib.util.spec_from_file_location("land_queue", PATH)
queue = importlib.util.module_from_spec(spec)
spec.loader.exec_module(queue)
import landing_proofs  # noqa: E402  (land-queue.py has put its folder on the path)

HEAD = "a" * 40


def pull(number=1, **other):
    return {"number": number, "title": f"change {number}", "isDraft": False, "mergeable": "MERGEABLE", "headRefOid": HEAD,
            "reviewDecision": "APPROVED", "body": "", "author": {"login": "someone"}, "labels": {"nodes": []},
            "reviews": {"nodes": [{"author": {"login": queue.OWNER}, "commit": {"oid": HEAD}}]},
            "reviewThreads": {"pageInfo": {"hasNextPage": False}, "nodes": []}, "createdAt": "2026-12-01T00:00:00Z",
            "commits": {"nodes": [{"commit": {"oid": HEAD, "status": None}}]}, **other}


def alive(process):
    """Whether the process still runs; one that ended and that nobody has collected yet does not."""
    stat = subprocess.run(["ps", "-o", "stat=", "-p", str(process)], capture_output=True, text=True).stdout.strip()
    return bool(stat) and not stat.startswith("Z")


def check(name, conclusion="success", number=1, status="completed", app=queue.ACTIONS):
    return {"id": number, "name": name, "conclusion": conclusion, "status": status, "app": {"id": app}}


GREEN = [check("ci-ok"), check("tests")]


class FakeClone:
    def __init__(self, unproved=(), refused=()):
        self.unproved, self.refused, self.landed = unproved, refused, []

    def proofs(self, pull, start=False):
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
        rows = queue.one_pass(pulls, clone, checks, land=True, file_list=lambda number: [])
        self.assertEqual(clone.landed, [6])
        self.assertEqual([state.split(":")[0] for *_, state in rows],
                         ["parked", "unread", "ci", "proofs", "not landed", "LANDED"])

    def test_without_land_nothing_lands(self):
        clone = FakeClone()
        self.assertEqual(queue.one_pass([pull()], clone, lambda head: GREEN)[0][2], "ready")
        self.assertEqual(clone.landed, [])

    def test_an_unfinished_landing_gate_stops_before_the_serial_landing(self):
        runs = GREEN + [check(queue.red_runs.LANDING, None, status="in_progress")]
        clone = FakeClone()
        rows = queue.one_pass([pull()], clone, lambda head: runs, land=True,
                              file_list=lambda number: [{"filename": "antt/src/a.rt"}])
        self.assertTrue(rows[0][2].startswith("landing:"))
        self.assertEqual(clone.landed, [])

    def test_an_antt_rename_keeps_the_landing_hold_through_its_old_path(self):
        runs = GREEN + [check(queue.red_runs.LANDING, None, status="in_progress")]
        clone = FakeClone()
        files = [{"filename": "antt/docs/a.rt", "previous_filename": "antt/src/a.rt"}]
        rows = queue.one_pass([pull()], clone, lambda head: runs, land=True, file_list=lambda number: files)
        self.assertTrue(rows[0][2].startswith("landing:"))
        self.assertEqual(clone.landed, [])

    def test_a_landing_check_outside_the_scope_does_not_hold_the_queue(self):
        runs = [check("ci-ok"), check(queue.red_runs.LANDING, "failure")]
        clone = FakeClone()
        rows = queue.one_pass([pull()], clone, lambda head: runs, land=True,
                              file_list=lambda number: [{"filename": "docs/a.md"}])
        self.assertEqual(rows[0][2], "LANDED")
        self.assertEqual(clone.landed, [1])

    def test_changed_files_keeps_both_names(self):
        asked = []

        def ask(*args):
            asked.append(args)
            return json.dumps([[{"filename": "antt/docs/a.rt", "previous_filename": "antt/src/a.rt"}]])

        got = queue.changed_files(7, ask=ask)
        self.assertEqual(got[0]["previous_filename"], "antt/src/a.rt")
        self.assertTrue(asked[0][-1].endswith("/pulls/7/files?per_page=100"))

    def test_a_missing_proof_is_named_without_land_and_not_started(self):
        said, started = self.proofs(start=False)
        self.assertIn("1 proof run(s) to start", said)
        self.assertEqual(started, [])
        clone = FakeClone(unproved=[1])
        self.assertIn("proofs", queue.one_pass([pull()], clone, lambda head: GREEN)[0][2])

    def test_a_landing_that_waits_too_long_is_left_for_the_next_pass(self):
        rows, limits, _ = self.stopped_landing("OPEN")
        self.assertIn("next pass", rows[0][2])
        self.assertEqual(limits[-1], queue.LANDING)

    def test_a_stopped_command_ends_with_all_it_started(self):
        with tempfile.TemporaryDirectory() as folder:
            clone, begun = queue.Clone(folder), time.monotonic()
            with self.assertRaises(subprocess.TimeoutExpired):
                clone.run("sh", "-c", "sleep 60 & echo $! >child; wait", limit=2)
            child = int(pathlib.Path(folder, "child").read_text())
            try:
                while alive(child) and time.monotonic() - begun < 20:
                    time.sleep(0.1)
                self.assertFalse(alive(child), "what the command started still runs")
            finally:
                if alive(child):
                    os.kill(child, 9)

    def test_no_command_can_hold_the_pass(self):
        clone = queue.Clone("/", lambda *args: "[]")
        with mock.patch.object(queue.subprocess, "Popen") as started:
            started.return_value.__enter__.return_value.communicate.side_effect = subprocess.TimeoutExpired("git", 600)
            with mock.patch.object(queue.os, "killpg") as killed:
                rows = queue.one_pass([pull(1), pull(2)], clone, lambda head: GREEN)
        self.assertEqual(["too slow" in state for *_, state in rows], [True, True])
        self.assertEqual(killed.call_count, 2)
        for call in started.return_value.__enter__.return_value.communicate.call_args_list:
            self.assertEqual(call.kwargs["timeout"], queue.QUICK)

    def stopped_landing(self, state, publishes=True):
        """A landing that reaches its limit, when GitHub then says the pull request is in `state`."""
        clone, limits, ran = queue.Clone("/", lambda *args: json.dumps({"state": state})), [], []

        def run(*command, limit=None, **env):
            limits.append(limit)
            ran.append(command)
            if limit:
                raise subprocess.TimeoutExpired(command, limit)
            return subprocess.CompletedProcess(command, int("deploy" in command[-1] and not publishes), "")
        clone.run, clone.proofs, clone.recover = run, lambda pull, start: None, lambda: None
        return queue.one_pass([pull()], clone, lambda head: GREEN, land=True,
                              file_list=lambda number: []), limits, ran

    def test_a_landing_stopped_after_its_merge_still_publishes_the_site(self):
        rows, _, ran = self.stopped_landing("MERGED")
        self.assertEqual(rows[0][2], "LANDED")
        self.assertEqual(ran[-1], ("bash", "tools/maintainer/deploy-site.sh"))
        self.assertIn("did not publish", self.stopped_landing("MERGED", publishes=False)[0][0][2])

    def test_a_killed_landing_leaves_nothing_in_the_way_of_the_next(self):
        with tempfile.TemporaryDirectory() as top:
            def git(*args, folder):
                subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@example.org", *args], cwd=folder, check=True,
                               capture_output=True)
            there, here = pathlib.Path(top, "there"), pathlib.Path(top, "here")
            there.mkdir()
            git("init", "-q", "-b", "main", folder=there)
            (there / "text").write_text("one\n")
            git("add", "text", folder=there)
            git("commit", "-q", "-m", "one", folder=there)
            git("clone", "-q", str(there), str(here), folder=top)
            git("switch", "-q", "-c", "land-7", folder=here)
            (here / "text").write_text("half a merge\n")
            (here / "new").write_text("half a merge\n")
            for lock in ("index.lock", "refs/heads/main.lock"):
                (here / ".git" / lock).write_text("")
            clone = queue.Clone(str(here))
            try:
                clone.fresh()
            except OSError as error:
                self.fail(f"the next pass cannot start: {error}")
            self.assertEqual((here / "text").read_text(), "one\n")
            self.assertFalse((here / "new").exists())
            self.assertEqual(clone.must("git", "for-each-ref", "--format=%(refname:short)", "refs/heads"), "main")
            (here / "mine").write_text("work\n")  # without a trace of a landing nothing is thrown away
            clone.fresh()
            self.assertTrue((here / "mine").exists())

    def test_the_approval_of_a_commit_that_the_landing_pushed_counts(self):
        def pushed(who, state="SUCCESS", oid=HEAD):
            status = {"context": {"state": state, "creator": {"login": who}}}
            return pull(reviews={"nodes": []}, commits={"nodes": [{"commit": {"oid": oid, "status": status}}]})
        self.assertIsNone(queue.waits_for_a_person(pushed(queue.OWNER)))
        for other in (pushed("someone-else"), pushed(queue.OWNER, "FAILURE"), pushed(queue.OWNER, oid="b" * 40),
                      pull(reviews={"nodes": []})):
            self.assertIn("approved this commit", queue.waits_for_a_person(other) or "")

    def test_a_report_knows_main_as_it_is_now(self):
        ran = []
        with tempfile.TemporaryDirectory() as folder, mock.patch.object(queue, "open_pulls", return_value=[]), \
                mock.patch.object(queue.Clone, "run", lambda clone, *command, **more: ran.append(command) or
                                  subprocess.CompletedProcess(command, 0, "")):
            self.assertEqual(queue.main(["--clone", folder + "/clone"]), 0)
        self.assertEqual(ran, [("git", "fetch", "-q", "origin", "main")])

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

    def test_a_landing_failure_is_left_to_the_path_check(self):
        self.assertIsNone(queue.waits_for_ci([check("ci-ok"), check(queue.red_runs.LANDING, "failure")]))

    def test_a_check_that_neither_passed_nor_failed_by_name_is_red(self):
        for conclusion in ("startup_failure", "action_required", "stale", "cancelled", "timed_out"):
            self.assertIn("red: tests", queue.waits_for_ci([check("ci-ok"), check("tests", conclusion)]) or "")
        for conclusion in queue.red_runs.PASSING:
            self.assertIsNone(queue.waits_for_ci([check("ci-ok"), check("tests", conclusion)]))
        for name in queue.red_runs.ADVISORY:  # it reports, and ci-ok does not ask for it either
            self.assertIsNone(queue.waits_for_ci([check("ci-ok"), check(name, "failure")]))

    def test_one_pass_reads_each_pull_request_once(self):
        asked = []

        def ask(*args):
            asked.append(args)
            last = any(arg == "after=next" for arg in args)
            page = {"nodes": [pull(2 if not last else 1)], "pageInfo": {"hasNextPage": not last, "endCursor": "next"}}
            return json.dumps({"data": {"repository": {"pullRequests": page}}})
        self.assertEqual([it["number"] for it in queue.open_pulls(ask)], [1, 2])
        self.assertEqual(len(asked), 2)

    def proofs(self, lacking=None, refused=None, start=True):
        """What proofs() says when landing_proofs.py misses a proof, and what it asked GitHub to start.

        lacking: {a crate without a proof that passed: how its newest run stands, or None}, as landing_proofs.missing()
        gives it. The verdict that the queue reads is the real one, of landing_proofs.verdict().
        """
        started = []

        def ask(*args):
            if refused and args[0] == "api":
                raise OSError(refused)
            started.append(args)
            return ""
        clone = queue.Clone("/", ask)
        self.ran = []
        lacking = {"stack/a": None, "stack/b": None} if lacking is None else lacking
        text = ("::error::This changes what a proves." + landing_proofs.verdict(lacking, HEAD, "b" * 40, queue.REPO, True)
                + f"%0A  gh repo delete {queue.REPO}")
        clone.run = lambda *command, **env: self.ran.append(command) or subprocess.CompletedProcess(
            command, int(command[0] == "python3"), text)
        return clone.proofs(pull(), start), started

    def lacking(self, *runs, needed=("stack/a", "stack/b")):
        """What landing_proofs.missing() finds when GitHub lists these runs of prove-crates.yml, newest first:
        (crates, conclusion, commit)."""
        listed = [{"display_title": f"prove {crates} at {commit}", "conclusion": conclusion, "head_sha": "c" * 40, "id": 7}
                  for crates, conclusion, commit in runs]

        def answer(path):
            if "/runs?" in path:
                return [{"workflow_runs": listed}]
            return [{"jobs": []}] if "/jobs?" in path else [{"tree": {"sha": "t"}, "parents": []}]
        return landing_proofs.missing(queue.REPO, "main", set(needed), HEAD, lambda *commits: False, lambda commit: True, answer)

    def test_a_missing_proof_is_started_once(self):
        said, started = self.proofs()
        self.assertIn("started 1", said)
        self.assertEqual([args[0] for args in started], ["api", "workflow"])  # and never a line that is neither
        self.assertIn("crates=stack/a, stack/b", started[1])
        for conclusion, reason in ((None, "going"), ("failure", "failed")):
            said, started = self.proofs(self.lacking(("stack/a, stack/b", conclusion, HEAD)))
            self.assertIn(reason, said)
            self.assertEqual(started, [])
        said, started = self.proofs({"stack/a": "passed"})
        self.assertIn("do not count", said)
        self.assertEqual(started, [])

    def test_no_run_starts_beside_one_that_goes_on_under_another_list_of_crates(self):
        # MISTAKES: a-second-proof-run-beside-one-going. The run that goes on names stack/a with a crate that nobody
        # needs here: another list, so another concurrency group in prove-crates.yml, and the same proof.
        lacking = self.lacking(("stack/a, stack/z", None, HEAD))
        self.assertEqual(lacking, {"stack/a": "going", "stack/b": None})
        said, started = self.proofs(lacking)
        self.assertIn("started 1", said)
        self.assertIn("crates=stack/b", started[1])  # and not stack/a, which has its run
        said, started = self.proofs(self.lacking(("stack/b", None, HEAD), ("stack/a, stack/z", None, HEAD)))
        self.assertIn("going", said)
        self.assertEqual(started, [])

    def test_the_newest_run_of_a_crate_at_this_commit_counts_and_no_other(self):
        self.assertEqual(self.lacking(("stack/a", None, HEAD), ("stack/a, stack/b", "failure", HEAD), ("stack/b", None, "d" * 40)),
                         {"stack/a": "going", "stack/b": "failed"})
        # GitHub dates each run. The order of a list that someone put together otherwise does not decide.
        dated = [({"conclusion": "failure", "created_at": "2026-12-01T00:00:00Z"}, HEAD, {"stack/a"}),
                 ({"conclusion": None, "created_at": "2026-12-02T00:00:00Z"}, HEAD, {"stack/a"})]
        self.assertEqual(landing_proofs.newest(dated, HEAD, {"stack/a"}), {"stack/a": "going"})
        said, started = self.proofs(self.lacking(("stack/a", None, "d" * 40)))  # a run of another commit proves nothing here
        self.assertIn("started 1", said)
        self.assertIn("crates=stack/a, stack/b", started[1])

    def test_the_queue_asks_github_for_no_list_of_runs_of_its_own(self):
        # landing_proofs.py found the runs. A second lookup here once read them otherwise, and started a run beside one.
        _, started = self.proofs({"stack/a": "going", "stack/b": None})
        self.assertEqual([args[:2] for args in started], [("api", f"repos/{queue.REPO}/git/refs"), ("workflow", "run")])

    def test_a_run_of_only_some_of_the_crates_does_not_stand_for_the_rest(self):
        for state in ("going", "passed", "failed"):
            said, started = self.proofs({"stack/a": state, "stack/b": None})
            self.assertIn("started 1", said)
            self.assertEqual([args[0] for args in started], ["api", "workflow"])
            self.assertIn("crates=stack/b", started[1])
        said, started = self.proofs({"stack/a": "passed", "stack/b": "going"})
        self.assertIn("going", said)
        self.assertEqual(started, [])
        said, started = self.proofs({"stack/a": "failed", "stack/b": "going"})
        self.assertIn("failed", said)

    def test_a_verdict_that_names_neither_a_command_nor_a_run_is_passed_on(self):
        said, started = self.proofs({})
        self.assertEqual(said, "proofs: ::error::This changes what a proves.")
        self.assertEqual(started, [])

    def test_a_branch_that_is_already_there_does_not_stop_its_run(self):
        try:
            said, started = self.proofs(refused="gh: Reference already exists (HTTP 422)")
        except OSError as error:
            self.fail(f"the branch stopped the run: {error}")
        self.assertIn("started 1", said)
        self.assertEqual([args[0] for args in started], ["workflow"])
        with self.assertRaises(OSError):
            self.proofs(refused="gh: Bad credentials (HTTP 401)")

    def test_a_forks_commit_is_never_stored_as_a_branch_of_ours(self):
        self.proofs()
        fetch = next(command for command in self.ran if command[:2] == ("git", "fetch"))
        self.assertEqual(fetch[-1], "+refs/pull/1/head:refs/pull/1/head")

    def test_every_landing_goes_through_land_pr(self):
        ran = []
        clone = queue.Clone("/")
        clone.recover = lambda: None
        clone.run = lambda *command, **env: ran.append(command) or subprocess.CompletedProcess(command, 0, "")
        self.assertIsNone(clone.land(pull(7)))
        self.assertEqual(ran[-1], ("bash", "tools/maintainer/land-pr.sh", "7", "--reviewed", HEAD))
        source = PATH.read_text(encoding="utf-8")
        for other in ("/merge\"", "pr\", \"merge", "--admin", "statuses/"):
            self.assertNotIn(other, source)


if __name__ == "__main__":
    unittest.main()
