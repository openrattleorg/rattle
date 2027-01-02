"""automerge_bot.py: boxes, notes, merges and the caps the search answer feeds."""
import datetime as dt
import fnmatch
import re
import subprocess
import unittest
from pathlib import Path
from unittest import mock

import automerge_bot as B


class Boxes(unittest.TestCase):
    """boxes(): a PR without the tools/check.py line is sent back; one that has it now gets its runs."""

    def go(self, body, step="failure", minutes=5, files=(), started_by=(), runs=1, refused=(), **run):
        sha = "0123456789ab" + "c" * 28
        pr = {"number": 7, "head": {"sha": sha}, "body": body, "created_at": "2026-12-24T00:00:00Z",
              "user": {"type": "User", "login": "someone"}, "commits": [sha], "files": list(files),
              "started_by": list(started_by)}
        run = {"id": 1, "name": "platforms", "head_sha": sha, "run_attempt": 1, "run_started_at": "2026-12-24T00:00:00Z",
               "updated_at": f"2026-12-24T{minutes // 60:02}:{minutes % 60:02}:00Z", **run}
        posts, said = [], []

        def gh(path, *args, data=None):
            if "-X" in args:
                posts.append(path)
                if path.split("/")[-2] in refused:
                    raise subprocess.CalledProcessError(1, "gh", stderr="This workflow is already running")
                return None
            return {"jobs": [{"steps": [{"name": B.BOX_STEP, "conclusion": step}]}, {"steps": None}]}
        with mock.patch.object(B, "gh", gh), mock.patch.object(B, "acting", lambda: True), \
                mock.patch.object(B, "open_prs", lambda: [pr]), mock.patch.object(B, "log"), \
                mock.patch.object(B, "gh_pages", lambda path: [dict(run, id=n + 1) for n in range(runs)]), \
                mock.patch.object(B.pr_box, "read", lambda repo, number: pr), \
                mock.patch.object(B, "say", lambda number, text, mark: said.append(text)):
            B.boxes()
        return posts, said

    def test_a_pr_nobody_ran_the_checks_on_is_sent_back_and_starts_nothing(self):
        posts, said = self.go("no line")
        self.assertEqual(posts, [])
        self.assertIn("python3 tools/check.py", said[0])

    def test_the_held_run_starts_once_the_line_is_there(self):
        posts, said = self.go(B.pr_box.receipt("0123456789ab") + "\n- [x] No LLM was used.")
        self.assertEqual([p.rsplit("/", 1)[1] for p in posts], ["rerun-failed-jobs"])
        self.assertEqual(said, [])

    def test_a_held_run_that_was_started_already_holds_up_no_other(self):
        try:
            posts, _ = self.go(B.pr_box.receipt("0123456789ab") + "\n- [x] No LLM was used.", runs=2, refused=["1"])
        except subprocess.CalledProcessError:
            self.fail("one refused run ended the step")
        self.assertEqual([p.split("/")[-2] for p in posts], ["1", "2"])

    def test_protected_files_wait_until_a_core_maintainer_starts_them(self):
        line, files = B.pr_box.receipt("0123456789ab") + "\n- [x] No LLM was used.", ["tools/x.sh"]
        posts, said = self.go(line, files=files)
        self.assertEqual(posts, [])
        self.assertIn("/ci", said[0])
        posts, said = self.go(line, files=files, started_by=["DavidNiessen"])
        self.assertEqual((len(posts), said), (1, []))

    def test_a_run_that_failed_for_another_reason_is_left_alone(self):
        for change in ({"step": "success"}, {"minutes": 200}, {"run_attempt": 9}, {"name": "trusted-base"}, {"name": "antt"}):
            self.assertEqual(self.go(B.pr_box.receipt("0123456789ab") + "\n- [x] No LLM was used.", **change), ([], []), change)


class MergedTree(unittest.TestCase):
    """broken_by_merge(): two changes that each pass alone and break a check of the tree together."""

    def test_two_changes_that_only_break_together_are_held(self):
        for passed in (True, False):
            with mock.patch.object(B.tree_checks, "on_merge", return_value=(passed, "said")) as asked, \
                    mock.patch.object(B, "log"):
                self.assertEqual(B.broken_by_merge("HEAD"), not passed)
            # As data: the pull request's own scripts never run here.
            asked.assert_called_once_with("origin/main", "HEAD", B.ROOT)
        self.assertNotIn("merged-tree", B.G.TRANSIENT)  # its author is told


class ConflictNote(unittest.TestCase):
    """note_conflict(): the author of a pull request that conflicts with main is told where and whose move it is."""

    SHA = "ab" * 20

    def go(self, files, comments=(), **facts):
        """(what note_conflict returned, the comments it wrote) for a pull request that conflicts in `files`."""
        facts = {"state": "open", "draft": False, "base_ref": "main", "mergeable": False, "head_sha": self.SHA, **facts}
        wrote = []

        def gh(path, *args, data=None):
            wrote.append((args[1], path.rsplit("/", 1)[-1], data["body"]))

        def conflicts(base, head, cwd):
            if files is None:
                raise subprocess.CalledProcessError(128, "git")
            return files
        with mock.patch.multiple(B, gh=gh, log=mock.DEFAULT, acting=lambda: True, REPO="o/r",
                                 fetch_head=lambda number: "refs/pr/7",
                                 git=lambda *a, **k: mock.Mock(stdout=self.SHA + "\n"),
                                 bot_comments=lambda number: [{"id": 5, "body": c} for c in comments]), \
                mock.patch.object(B.G, "conflicts", conflicts):
            return B.note_conflict(7, facts), wrote

    def test_a_conflict_is_said_once_with_its_files(self):
        told, wrote = self.go(["stack/client/src/lib.rt"])
        self.assertTrue(told)
        self.assertEqual(wrote, [("POST", "comments", B.CONFLICT_MARK + "\n" + B.G.conflict_text(["stack/client/src/lib.rt"]))])
        # The same files on the next run: the comment that is there stays as it is.
        self.assertEqual(self.go(["stack/client/src/lib.rt"], comments=[wrote[0][2]]), (True, []))
        # Other files: the one comment is rewritten, no second one is added.
        told, again = self.go(["FORK-CHANGES.yaml"], comments=[wrote[0][2]])
        self.assertEqual([(how, where) for how, where, _ in again], [("PATCH", "5")])
        self.assertIn("you don't need to do anything", again[0][2])

    def test_it_is_taken_back_once_the_pull_request_merges_cleanly(self):
        before = B.CONFLICT_MARK + "\n" + B.G.conflict_text(["a"])
        self.assertEqual(self.go([], comments=[before], mergeable=True),
                         (False, [("PATCH", "5", B.CONFLICT_MARK + "\n" + B.CONFLICT_GONE)]))
        self.assertEqual(self.go([], comments=[B.CONFLICT_MARK + "\n" + B.CONFLICT_GONE], mergeable=True), (False, []))
        # The bot's other comment is not this one's to clear.
        self.assertEqual(self.go([], comments=[B.MARK + "\nheld"], mergeable=True), (False, []))

    def test_nothing_is_said_when_the_bot_does_not_know(self):
        self.assertEqual(self.go(["a"], mergeable=None), (False, []))        # GitHub has not worked it out yet
        self.assertEqual(self.go(["a"], draft=True), (False, []))            # its author says it is not ready
        self.assertEqual(self.go(["a"], state="closed"), (False, []))
        self.assertEqual(self.go(["a"], base_ref="other"), (False, []))
        self.assertEqual(self.go(["a"], head_sha="cd" * 20), (False, []))   # a newer push: judged next run
        self.assertEqual(self.go(None), (False, []))                          # git could not answer
        self.assertEqual(self.go([]), (False, []))                            # GitHub says no, git finds no file

    def merge(self, conflicting):
        """What merge() says on a pull request the gate holds as `state, unreadable`."""
        said, cleared = [], []
        facts = {"head_sha": self.SHA, "author_id": 1}
        with mock.patch.multiple(B, tell_holds=lambda: None,
                                 git=mock.DEFAULT, log=mock.DEFAULT, base_context=lambda: {"policy": {"merges_per_run": 5}},
                                 main_red=lambda: False, merges_today=lambda owed: ({}, 0), open_prs=lambda: [{"number": 7}],
                                 checklist_stale=lambda: (False, b""), pr_facts=lambda raw: facts, gh=lambda path: [],
                                 read_files=lambda *a: None, head_checks=lambda sha: [],
                                 note_conflict=lambda number, facts: conflicting,
                                 say=lambda number, text: said.append(text), clear=cleared.append), \
                mock.patch.object(B.G, "is_reconcile", lambda facts: False), \
                mock.patch.object(B.G, "judge", lambda *a: ("hold", ["state", "unreadable"])):
            self.assertEqual(B.merge(), 0)
        return said, cleared

    def test_a_conflict_is_not_also_called_unreadable_with_nothing_to_do(self):
        self.assertEqual(self.merge(conflicting=True), ([], [7]))
        said, cleared = self.merge(conflicting=False)
        self.assertEqual(cleared, [])
        self.assertIn("`unreadable`", said[0])


class MergeCap(unittest.TestCase):
    """merge(): past the per-run cap, nothing more is read, so the shared API budget is not spent."""

    def test_no_facts_are_read_past_the_cap(self):
        facts = {"head_sha": "ab" * 20, "author_id": 1, "author_login": "someone"}
        read, noted = [], []
        with mock.patch.multiple(
                B, tell_holds=lambda: None, git=mock.DEFAULT, log=mock.DEFAULT,
                base_context=lambda: {"policy": {"merges_per_run": 1}},
                main_red=lambda: False, merges_today=lambda owed: ({}, 0),
                open_prs=lambda: [{"number": n} for n in (7, 8, 9)],
                checklist_stale=lambda: (False, b""),
                pr_facts=lambda raw: read.append(raw["number"]) or facts,
                note_conflict=lambda number, facts: noted.append(number) or False,
                read_files=lambda *a: None, head_checks=lambda sha: [],
                broken_by_merge=lambda sha: None, acting=lambda: True,
                clear=lambda number: None, gh=lambda *a, **k: None,
                say=lambda *a: None, dispatch_main_gates=lambda paths: None,
                subprocess=mock.Mock(run=lambda *a, **k: mock.Mock(returncode=0))), \
                mock.patch.object(B.G, "is_reconcile", lambda facts: False), \
                mock.patch.object(B.G, "judge", lambda *a: ("auto", [])):
            self.assertEqual(B.merge(), 0)
        # #7 merged and filled the cap; #8 and #9 cost no pr_facts or note_conflict call.
        self.assertEqual(read, [7])
        self.assertEqual(noted, [7])


class Requests(unittest.TestCase):
    def test_the_gate_is_told_of_a_request_that_still_holds(self):
        raw = {"number": 7, "state": "open", "base": {"ref": "main"}, "mergeable": True, "created_at": "2026-12-24T00:00:00Z",
               "head": {"sha": "a" * 40, "ref": "topic"}, "user": {"id": 1, "login": "someone", "type": "User"}}
        for held, told in (([], False), ([("ann", 5, "held: @ann asked for changes")], True)):
            with mock.patch.multiple(B, gh=lambda path: raw, gh_pages=lambda path: [], log=mock.DEFAULT,
                                     open_threads=lambda number: 0), \
                    mock.patch.object(B.review_hold, "on_pull_request", return_value=(held, [])) as asked:
                self.assertIs(B.pr_facts({"number": 7})["changes_requested"], told)
            self.assertEqual(asked.call_args.args[1:3], (7, "a" * 40))


class Approver(unittest.TestCase):
    """approved_by(): whose approval the gate is told of."""

    COMMITS = [{"author": {"login": "someone"}, "committer": {"login": "helper"}}]

    def ask(self, who, count=1):
        review = {"user": {"login": who}, "state": "APPROVED", "commit_id": "a" * 40}
        with mock.patch.object(B, "gh_pages", lambda path: [review]):
            return B.approved_by(7, "a" * 40, {"login": "someone"}, self.COMMITS, count, "Core maintainers: @ann @helper\n")

    def test_a_core_maintainer_with_no_commit_in_it_approves(self):
        self.assertEqual(self.ask("ann"), "ann")
        self.assertIsNone(self.ask("bob"))

    def test_someone_with_a_commit_in_it_does_not_approve_it(self):
        self.assertIsNone(self.ask("helper"))

    def test_an_incomplete_list_of_commits_approves_nothing(self):
        self.assertIsNone(self.ask("ann", count=2))

    def test_the_gate_is_told_of_the_approval(self):
        raw = {"number": 7, "state": "open", "base": {"ref": "main"}, "mergeable": True, "created_at": "2026-12-24T00:00:00Z",
               "head": {"sha": "a" * 40, "ref": "topic"}, "user": {"id": 1, "login": "someone", "type": "User"}}
        for who, by_owner, told in (("ann", False, ("ann", False)), ("ann", True, ("ann", True)), (None, True, (None, False))):
            with mock.patch.multiple(B, gh=lambda path: raw, gh_pages=lambda path: [], log=mock.DEFAULT,
                                     open_threads=lambda number: 0, approved_by=lambda *a: who), \
                    mock.patch.object(B.review_hold, "on_pull_request", return_value=([], [])), \
                    mock.patch.object(B.trusted_base, "approved", return_value=by_owner):
                facts = B.pr_facts({"number": 7})
            self.assertEqual((facts["approved_by_core"], facts["approved_by_owner"]), told)

    def test_the_comment_offers_an_approval_only_where_one_is_enough(self):
        self.assertIn("For core maintainers", B.hold_text(["owned", "size"]))
        self.assertNotIn("For core maintainers", B.hold_text(["owned", "unproved"]))
        self.assertIn("you can merge it yourself", B.hold_text(["unproved"]))


class RefusedChecklist(unittest.TestCase):
    def go(self, refuse):
        """merge() with nothing to merge and a stale checklist, whose pull request GitHub may refuse."""
        def reconcile():
            if refuse:
                raise subprocess.CalledProcessError(1, "gh", stderr="HTTP 403")
        with mock.patch.multiple(B, tell_holds=lambda: None,
                                 git=mock.DEFAULT, log=mock.DEFAULT, base_context=lambda: {"policy": {}}, gh=lambda path: [],
                                 main_red=lambda: False, merges_today=lambda owed: ({}, 0), open_prs=lambda: [],
                                 checklist_stale=lambda: (True, b""), reconcile=reconcile):
            return B.merge()

    def test_a_refused_checklist_fails_the_run_after_the_merging(self):
        self.assertEqual(self.go(refuse=True), 1)
        self.assertEqual(self.go(refuse=False), 0)


class MainGates(unittest.TestCase):
    """merge(): a merged pull request starts main's push gates, stale checklist or not.

    A merge through GITHUB_TOKEN starts no push runs, so platforms.yml, landing.yml
    and stack-cloud.yml only run if dispatch_main_gates() is called for it.
    """

    def go(self, stale, refuse=False):
        """(the paths dispatched, whether reconcile ran, the exit code, the log) for one merged pull request."""
        facts = {"head_sha": "ab" * 20, "author_id": 1, "author_login": "someone"}
        dispatched, reconciled, logs = [], [], []

        def reconcile():
            reconciled.append(True)
            if refuse:
                raise subprocess.CalledProcessError(1, "gh", stderr="HTTP 403")
        with mock.patch.multiple(
                B, tell_holds=lambda: None, git=mock.DEFAULT, log=logs.append, acting=lambda: True,
                base_context=lambda: {"policy": {"merges_per_run": 5}}, main_red=lambda: False,
                merges_today=lambda owed: ({}, 0), open_prs=lambda: [{"number": 7}],
                checklist_stale=lambda: (stale, b"fresh"), pr_facts=lambda raw: facts,
                note_conflict=lambda number, facts: False, read_files=lambda *a: [{"path": "antt/x.rs"}],
                head_checks=lambda sha: [], broken_by_merge=lambda head: None, say=mock.DEFAULT,
                clear=lambda number: None, gh=lambda *a, **k: None,
                subprocess=mock.Mock(run=lambda *a, **k: mock.Mock(returncode=0, stderr=""),
                                     CalledProcessError=subprocess.CalledProcessError),
                dispatch_main_gates=dispatched.append, reconcile=reconcile), \
                mock.patch.object(B.G, "is_reconcile", lambda facts: False), \
                mock.patch.object(B.G, "judge", lambda *a: ("auto", [])):
            code = B.merge()
        return dispatched, bool(reconciled), code, logs

    def test_a_merge_starts_main_gates_when_the_checklist_is_stale(self):
        self.assertEqual(self.go(stale=True)[:3], ([["antt/x.rs"]], True, 0))
        self.assertEqual(self.go(stale=False)[:3], ([["antt/x.rs"]], False, 0))

    def test_a_refused_checklist_still_starts_main_gates_and_is_reported(self):
        """The merge happened: main's gates start even when the checklist update is refused, the log says so, and the run ends red.

        Its exit code is checked here directly: RefusedChecklist's run has no open pull request to merge.
        """
        dispatched, _, code, logs = self.go(stale=True, refuse=True)
        self.assertEqual(code, 1)
        self.assertEqual(dispatched, [["antt/x.rs"]])
        self.assertTrue(any("refused" in line for line in logs), logs)


class MainGateDispatch(unittest.TestCase):
    """dispatch_main_gates(): a merge starts landing only when the change needs its gate."""

    def dispatched(self, paths):
        with mock.patch.object(B, "subprocess") as subprocess:
            subprocess.run.return_value = mock.Mock(returncode=0)
            B.dispatch_main_gates(paths)
            return [call.args[0][3] for call in subprocess.run.call_args_list]

    def test_landing_is_dispatched_only_for_antt_code(self):
        self.assertEqual(self.dispatched(["antt/crates/a.rs"]), ["antt.yml", "platforms.yml", "landing.yml"])
        self.assertEqual(self.dispatched(["antt/README.md", "antt/docs/a.rs"]), ["antt.yml"])
        self.assertEqual(self.dispatched([".github/workflows/landing.yml"]), ["antt.yml", "landing.yml"])
        self.assertEqual(self.dispatched(["stack/a.rs"]), ["antt.yml", "stack-cloud.yml"])

    def test_platforms_starts_for_the_files_that_the_bot_starts_it_for(self):
        text = (Path(B.__file__).parents[1] / "workflows" / "platforms.yml").read_text(encoding="utf-8")
        lists = re.findall(r"^    paths: \[(.*)\]$", text, re.M)
        self.assertEqual(len(lists), 2)   # of a push and of a pull request
        for line in lists:
            rows = [row.strip().strip('"') for row in line.split(",")]
            for path in ("antt/crates/a.rs", "antt/lib/a.antt", "antt/Cargo.lock", "antt/README.md", "antt/crates/a/README.md",
                         "antt/docs/a.rs", "docs/a.rs", "stack/a.rt"):
                starts = False
                for row in rows:   # (the last row that matches decides; fnmatch's star crosses folders, like **)
                    if fnmatch.fnmatchcase(path, row.lstrip("!")):
                        starts = not row.startswith("!")
                self.assertEqual(starts, "platforms.yml" in self.dispatched([path]), path)

    def test_the_old_path_of_a_rename_also_asks_for_landing(self):
        self.assertEqual(self.dispatched(["antt/docs/a.rt", "antt/src/a.rt"]),
                         ["antt.yml", "platforms.yml", "landing.yml"])


class QueuedMainGates(unittest.TestCase):
    def test_the_queued_handoff_reads_both_paths_of_a_rename(self):
        dispatched = []
        with mock.patch.multiple(
                B, gh_pages=lambda path: [{"filename": "antt/docs/a.rt", "previous_filename": "antt/src/a.rt"}],
                dispatch_main_gates=dispatched.append, thank=mock.Mock(),
                gh=lambda *args, **kwargs: {"head": {"sha": "a" * 40}}):
            B.finish([{"number": 7, "user": {"login": "someone"}}])
        self.assertEqual(dispatched, [["antt/docs/a.rt", "antt/src/a.rt"]])


class MergesToday(unittest.TestCase):
    """merges_today(): the search answer is read to its last page, so the caps see every merge."""

    def test_every_page_of_the_search_answer_counts(self):
        """The clock moves on between the pages, and both ask for the same closed 24 hours in one order."""
        moment = dt.datetime(2026, 12, 24, 12, 0, tzinfo=dt.timezone.utc)
        clock = [moment]
        pages = [[{"number": n, "user": {"id": 1}, "merged_at": "2026-12-24T11:00:00Z"} for n in range(1, 101)],
                 [{"number": 101, "user": {"id": 2}, "merged_at": "2026-12-23T12:10:00Z"}]]
        asked = []

        def gh(path, *args, data=None):
            asked.append(path)
            query, page = path.rsplit("&page=", 1)
            cutoff, _, until = query.rsplit("merged:", 1)[1].split("&", 1)[0].partition("..")
            # As GitHub's search does, drop what is outside the interval in the query.
            found = [item for item in pages[int(page) - 1]
                     if item["merged_at"] >= cutoff and (not until or item["merged_at"] <= until)]
            if page == "2" and not until:
                # A merge made while page 1 was read appears in front, so page 2
                # repeats an item: without the upper end it would be counted twice.
                found.insert(0, {"number": 102, "user": {"id": 3},
                                 "merged_at": clock[0].strftime("%Y-%m-%dT%H:%M:%SZ")})
            if page == "1":
                clock[0] += dt.timedelta(minutes=20)  # reading a page and its comments takes time
            return {"items": found}

        with mock.patch.multiple(B, REPO="o/r", gh=gh, now=lambda: clock[0],
                                 merged_by_people=lambda numbers: set(),
                                 bot_comments=lambda number: [{"body": B.MERGED_MARK}]):
            per, total = B.merges_today()
        # The merge at 23h50m before the start is still inside the 24 hours on page 2.
        self.assertEqual((total, per), (101, {1: 100, 2: 1}))
        self.assertEqual([p.rsplit("&page=", 1)[1] for p in asked], ["1", "2"])
        self.assertEqual({p.rsplit("&page=", 1)[0] for p in asked}, {asked[0].rsplit("&page=", 1)[0]})
        self.assertIn("merged:2026-12-23T12:00:00Z..2026-12-24T12:00:00Z", asked[0])
        self.assertIn("sort=created&order=asc", asked[0])

    def test_a_timed_out_search_holds_off_instead_of_counting(self):
        """100 results, then incomplete_results: the counts are not final."""
        pages = [{"items": [{"number": n, "user": {"id": 1}} for n in range(1, 101)]},
                 {"items": [], "incomplete_results": True}]

        def gh(path, *args, data=None):
            return pages[int(path.rsplit("page=", 1)[1]) - 1]

        with mock.patch.multiple(B, REPO="o/r", gh=gh,
                                 merged_by_people=lambda numbers: set(),
                                 bot_comments=lambda number: [{"body": B.MERGED_MARK}]):
            with self.assertRaises(B.SearchIncomplete):
                B.merges_today()


    def test_only_the_comments_of_what_no_person_merged_are_read(self):
        """A merge whose merger GitHub doesn't name is read too, so the caps never count too few."""
        mergers = {1: {"__typename": "User"}, 2: {"__typename": "Bot"}, 3: None}
        read, asked = [], []

        def gh(path, *args, data=None):
            if path == "graphql":
                asked.append(args)
                return {"data": {"repository": {f"p{n}": {"mergedBy": who} for n, who in mergers.items()}}}
            return {"items": [{"number": n, "user": {"id": n}} for n in mergers]}

        with mock.patch.multiple(B, REPO="o/r", gh=gh,
                                 bot_comments=lambda number: read.append(number) or [{"body": B.MERGED_MARK}]):
            self.assertEqual(B.merges_today(), ({2: 1, 3: 1}, 2))
        self.assertEqual((read, len(asked)), ([2, 3], 1))


class QuickPass(unittest.TestCase):
    """merge() after a gate run: what has a red or a running check costs one question."""

    GREEN = [{"name": name, "status": "completed", "conclusion": "success", "app": "github-actions"}
             for name in B.G.REQUIRED_CHECKS]
    # The landing gate counts only for antt code, which the quick look doesn't know.
    LANDING = [*GREEN, {"name": B.G.LANDING, "status": "completed", "conclusion": "failure", "app": "github-actions"}]
    RED = [*GREEN, {"name": "other", "status": "completed", "conclusion": "failure", "app": "github-actions"}]
    RUNNING = [*GREEN, {"name": "other", "status": "in_progress", "conclusion": None, "app": "github-actions"}]

    def go(self, event, runs=()):
        """(the pull requests that were read, the workflows that were started)."""
        checks = {"a": self.GREEN, "b": self.RED, "c": self.RUNNING, "d": self.LANDING, "e": []}
        read, started = [], []

        def gh(path, *args, **more):
            return {"workflow_runs": [r for r in runs if f"event={r['event']}&" in path]} if "/automerge.yml/runs" in path else []
        with mock.patch.dict(B.os.environ, {"EVENT": event}), mock.patch.multiple(
                B, tell_holds=lambda: None, git=mock.DEFAULT, log=mock.DEFAULT, acting=lambda: True,
                base_context=lambda: {"policy": {"merges_per_run": 5}}, main_red=lambda: False,
                merges_today=lambda owed: ({}, 0), checklist_stale=lambda: (False, b""), gh=gh,
                open_prs=lambda: [{"number": n, "head": {"sha": sha}} for n, sha in enumerate("abcde")],
                head_checks=checks.get, pr_facts=lambda raw: read.append(raw["number"]) or {"head_sha": "a", "author_id": 1},
                note_conflict=lambda number, facts: False, read_files=lambda *a: [], clear=lambda number: None,
                subprocess=mock.Mock(run=lambda args, **k: started.append(args[3]),
                                     CalledProcessError=subprocess.CalledProcessError)), \
                mock.patch.object(B.G, "is_reconcile", lambda facts: False), \
                mock.patch.object(B.G, "judge", lambda *a: ("hold", ["ci"])):
            self.assertEqual(B.merge(), 0)
        return read, started

    def test_only_those_with_green_checks_are_read(self):
        recent = [{"event": "schedule", "conclusion": "success"}]
        self.assertEqual(self.go("workflow_run", recent)[0], [0, 3])
        self.assertEqual(self.go("schedule")[0], [0, 1, 2, 3, 4])

    def test_a_whole_pass_is_started_when_an_hour_had_none(self):
        self.assertEqual(self.go("workflow_run")[1], ["automerge.yml"])
        for run, due in (("success", False), (None, False), ("failure", False), ("cancelled", True)):
            for event in ("schedule", "workflow_dispatch"):
                with self.subTest(run=run, event=event):
                    started = self.go("workflow_run", [{"event": event, "conclusion": run}])[1]
                    self.assertEqual(started, ["automerge.yml"] if due else [])
        self.assertEqual(self.go("workflow_dispatch")[1], [])  # a whole pass starts no other


class IncompleteSearch(unittest.TestCase):
    """merge(): a timed-out search holds the whole run off instead of trusting its counts."""

    def test_the_run_stops_before_any_pull_request_is_read_or_merged(self):
        opened = mock.Mock()
        with mock.patch.multiple(B, tell_holds=lambda: None,
                                 git=mock.DEFAULT, log=mock.DEFAULT,
                                 base_context=lambda: {"policy": {}}, main_red=lambda: False,
                                 gh=lambda path: [],  # main has no merge queue
                                 merges_today=mock.Mock(side_effect=B.SearchIncomplete("page 2")),
                                 open_prs=opened):
            self.assertEqual(B.merge(), 0)
        self.assertFalse(opened.called)


class ApproveCi(unittest.TestCase):
    def approve(self, runs, post):
        pull = {"number": 7, "head": {"sha": "abc", "ref": "fix", "repo": {"full_name": "x/r"}},
                "user": {"id": 5, "login": "someone", "type": "User"}}
        counts, messages = [], []

        def reasons(facts, files, ctx):
            counts.append((ctx["author_ci_today"], ctx["repo_ci_today"]))
            return set()

        with mock.patch.multiple(
                B, REPO="o/r", base_context=lambda: {"policy": {}}, open_prs=lambda: [pull],
                gh_pages=lambda path: runs if "action_required" in path else [],
                read_files=lambda *a: [], log=messages.append, acting=lambda: True, gh=post), \
                mock.patch.object(B.G, "ci_reasons", reasons):
            self.assertEqual(B.approve_ci(), 0)
        return counts, messages

    def test_a_review_on_the_same_head_is_left_alone(self):
        post = mock.Mock()
        counts, _ = self.approve([{"id": 1, "head_sha": "abc", "event": "pull_request_review"},
                                  {"id": 2, "head_sha": "abc"}], post)
        post.assert_not_called()
        self.assertEqual(counts, [])

    def test_a_refusal_takes_no_slot_and_the_next_run_starts(self):
        runs = [{"id": i, "head_sha": "abc", "event": "pull_request"} for i in (1, 2, 3)]
        refused = subprocess.CalledProcessError(1, "gh", stderr="gh: Forbidden (HTTP 403)\n")
        post = mock.Mock(side_effect=[refused, None, None, None])
        counts, messages = self.approve(runs, post)
        self.assertEqual([c.args[0] for c in post.call_args_list],
                         ["repos/o/r/actions/runs/1/approve", "repos/o/r/actions/runs/2/approve",
                          "repos/o/r/issues/7/comments", "repos/o/r/actions/runs/3/approve"])
        self.assertEqual(counts, [(0, 0), (0, 0)])
        self.assertTrue(any("run 1" in m and "Forbidden (HTTP 403)" in m for m in messages))
        self.assertFalse(any("run 1 approved" in m for m in messages))

    def test_a_failure_to_record_a_start_still_stops_approvals(self):
        runs = [{"id": i, "head_sha": "abc", "event": "pull_request"} for i in (1, 2)]
        post = mock.Mock(side_effect=[None, subprocess.CalledProcessError(1, "gh")])
        with self.assertRaises(subprocess.CalledProcessError):
            self.approve(runs, post)


class HeadAndCaps(unittest.TestCase):
    def test_files_are_judged_only_at_the_commit_the_checks_ran_on(self):
        # The checks and the merge are for one commit. A head pushed during the read is another, and its files were not checked.
        fetched = mock.Mock(stdout="b" * 40 + "\n")
        with mock.patch.object(B, "fetch_head", lambda number: "refs/pr/7"), mock.patch.object(B, "git", lambda *a, **k: fetched), \
                mock.patch.object(B, "log"), mock.patch.object(B.G, "collect", lambda base, ref, max_files: ["a.rt"]):
            self.assertIsNone(B.read_files(7, {"max_files": 9}, "a" * 40))
            self.assertEqual(B.read_files(7, {"max_files": 9}, "b" * 40), ["a.rt"])
            self.assertEqual(B.read_files(7, {"max_files": 9}), ["a.rt"])

    def test_only_the_bots_own_comments_count_as_ci_starts_of_an_author(self):
        # Anyone can write the mark into a comment. Counted, it would use up the starts of another author for a day.
        pull = {"number": 2, "head": {"sha": "sha2", "ref": "fix", "repo": {"full_name": "x/r"}},
                "user": {"id": 5, "login": "someone", "type": "User"}}
        mark = f"{B.CI_MARK} 5 sha0 -->\nCI started."
        comments = [{"user": {"login": "github-actions[bot]"}, "body": mark}, {"user": {"login": "another"}, "body": mark},
                    {"user": None, "body": mark}, {"user": {"login": "github-actions[bot]"}, "body": "no mark"}]
        seen = []

        def reasons(facts, files, ctx):
            seen.append((ctx["author_ci_today"], ctx["repo_ci_today"]))
            return {"author"}
        with mock.patch.multiple(
                B, REPO="o/r", base_context=lambda: {"policy": {}}, open_prs=lambda: [pull],
                gh_pages=lambda path: [{"id": 12, "head_sha": "sha2", "event": "pull_request"}]
                if "action_required" in path else comments,
                read_files=lambda *a: [], log=lambda msg: None, say=lambda number, body, mark=None: None), \
                mock.patch.object(B.G, "ci_reasons", reasons):
            self.assertEqual(B.approve_ci(), 0)
        self.assertEqual(seen, [(1, 1)])

    def test_a_run_that_github_refuses_to_start_holds_up_no_other(self):
        # A review on a first contribution makes a run that waits too, and GitHub refused to start one (#2301).
        # The step ended there, so on every pass the runs after it and all merges were skipped.
        pulls = [{"number": n, "head": {"sha": f"sha{n}", "ref": "fix", "repo": {"full_name": "x/r"}},
                  "user": {"id": n, "login": f"author{n}", "type": "User"}} for n in (2, 3)]
        waiting = [{"id": i, "head_sha": s, "event": "pull_request"} for i, s in ((12, "sha2"), (13, "sha2"), (14, "sha3"))]
        asked, comments, said = [], [], []

        def gh(path, *args, data=None):
            if path.endswith("/approve"):
                asked.append(path.split("/")[-2])
                if asked[-1] in ("12", "14"):
                    raise subprocess.CalledProcessError(1, ["gh", "api", path], stderr="gh: not this one (HTTP 403)\n")
            else:
                comments.append(path)
        with mock.patch.multiple(
                B, REPO="o/r", base_context=lambda: {"policy": {}}, open_prs=lambda: pulls, acting=lambda: True, gh=gh,
                gh_pages=lambda path: waiting if "action_required" in path else [],
                read_files=lambda *a: [], log=said.append), \
                mock.patch.object(B.G, "ci_reasons", lambda facts, files, ctx: set()):
            try:
                self.assertEqual(B.approve_ci(), 0)
            except subprocess.CalledProcessError:
                self.fail("one refused run ended the step")
        self.assertEqual(asked, ["12", "13", "14"])
        self.assertEqual(comments, ["repos/o/r/issues/2/comments"], "only a run that started is said to have")
        self.assertEqual([line.split(" ")[3:5] for line in said], [["12", "refused"], ["13", "approved"], ["14", "refused"]])
        self.assertIn("not this one (HTTP 403)", said[0])


if __name__ == "__main__":
    unittest.main()
