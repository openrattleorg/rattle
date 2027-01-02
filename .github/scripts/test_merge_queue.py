"""merge_queue.py and what the workflows and the merge bot do with main's merge queue."""
import os
import re
import subprocess
import tempfile
import unittest
from pathlib import Path
from unittest import mock

import automerge_bot as B
import merge_queue as M
from test_ci_queue import event, group_of, jobs, step_script, triggers, workflow_texts

HEAD, GROUP, BASE = "a" * 40, "b" * 40, "c" * 40
REF = f"{M.BRANCH}main/pr-7-{BASE}"


def entry(number=7, sha=GROUP, by_bot=True):
    return {"number": number, "sha": sha, "by_bot": by_bot}


def noted(sha, times):
    """The bot's comment after it has queued one commit so often."""
    body = ""
    for _ in range(times):
        body = M.note(sha, [body])
    return body


class Answers(unittest.TestCase):
    def test_the_rule_is_read_from_mains_rules(self):
        self.assertTrue(M.is_on([{"type": "deletion"}, {"type": "merge_queue"}]))
        for rules in ([{"type": "pull_request"}], [], None):
            self.assertFalse(M.is_on(rules))

    def test_the_entries_name_their_pull_request_commit_and_who_queued_it(self):
        def answer(queue):
            return {"data": {"repository": {"mergeQueue": queue}}}
        nodes = [{"enqueuer": {"login": "github-actions"}, "headCommit": {"oid": GROUP}, "pullRequest": {"number": 7}},
                 {"enqueuer": {"login": "someone"}, "headCommit": None, "pullRequest": {"number": 8}}]
        self.assertEqual(M.entries(answer({"entries": {"nodes": nodes}})), [entry(), entry(8, None, False)])
        self.assertEqual(M.entries(answer(None)), [])

    def test_only_what_the_bot_queued_is_started_and_each_gate_once(self):
        self.assertEqual(M.unstarted(entry(), []), list(M.GATES))
        self.assertEqual(M.unstarted(entry(), [{"path": M.GATES[0] + "@refs/heads/" + REF}]), [M.GATES[1]])
        for other in (entry(by_bot=False), entry(sha=None)):
            self.assertEqual(M.unstarted(other, []), [])

    def test_a_branch_the_queue_has_rebuilt_is_not_the_entrys(self):
        refs = [{"ref": "refs/heads/" + REF, "object": {"sha": GROUP}}]
        self.assertEqual(M.branch_of(entry(), refs), REF)
        self.assertIsNone(M.branch_of(entry(sha=HEAD), refs))

    def test_the_tries_of_one_commit_are_counted(self):
        self.assertEqual(M.tried([None, "x", noted(HEAD, 2)]), {HEAD: 2})
        # The comment is replaced each time, so going A, B, A must not forget the tries of A.
        self.assertEqual(M.tried([M.note(HEAD, [M.note(BASE, [noted(HEAD, 1)])])]), {HEAD: 2, BASE: 1})


class Workflows(unittest.TestCase):
    def setUp(self):
        self.texts = {Path(gate).name: workflow_texts()[Path(gate).name] for gate in M.GATES}

    def test_both_required_checks_run_in_the_queue(self):
        for name, text in self.texts.items():
            self.assertIn("merge_group", triggers(text), name)

    def test_each_entry_has_a_group_of_its_own(self):
        """In the pull request's group a review would cancel the queue's run, and the entry would time out."""
        for name, text in self.texts.items():
            groups = {group_of(text, event(kind, f"refs/heads/{M.BRANCH}main/pr-{n}-{BASE}", pr_input=n))[0]
                      for kind in ("merge_group",) for n in ("7", "8")}
            self.assertEqual(len(groups), 2, name)
            by_hand = group_of(text, event("workflow_dispatch", "refs/heads/" + REF, pr_input="7"))[0]
            self.assertNotEqual(by_hand, group_of(text, event("pull_request", "refs/pull/7/merge", 7, "opened"))[0], name)

    def test_a_run_the_bot_started_tells_the_queue_its_verdict(self):
        for name, check in (("antt.yml", "ci-ok"), ("trusted-base.yml", "trusted-base")):
            found = jobs(self.texts[name])
            job = found["queue-status"]
            self.assertRegex(job, rf"(?m)^    needs: .*\b{check}\b")
            self.assertIn(f"STATE: ${{{{ needs.{check}.result == 'success' && 'success' || 'failure' }}}}\n", job)
            self.assertIn(f"-f context={check} ", job)
            # It alone may write a status, and it runs nothing of the repository.
            self.assertNotIn(" uses:", job)
            self.assertEqual([j for j, body in found.items() if "statuses: write" in body], ["queue-status"])
            self.assertNotIn("statuses: write", self.texts[name].split("\njobs:\n")[0])

    def test_a_hold_put_on_after_the_checks_is_in_the_verdict(self):
        """The queue merges on the status alone, and the check itself may have read the labels long before."""
        for name, check in (("antt.yml", "ci-ok"), ("trusted-base.yml", "trusted-base")):
            self.assertIn("      pull-requests: read\n", jobs(self.texts[name])["queue-status"])
            for answer, state, said in (('{"labels": []}', "success", "success"), ('{"labels": []}', "failure", "failure"),
                                        ('{"labels": [{"name": "on hold?"}]}', "success", "success"),
                                        ('{"labels": [{"name": "bug"}, {"name": "Hold"}]}', "success", "failure"),
                                        ("{}", "success", "failure"), ("", "success", "failure")):
                with self.subTest(check=check, answer=answer), tempfile.TemporaryDirectory() as tmp:
                    stub, sent = Path(tmp, "gh"), Path(tmp, "sent")
                    stub.write_text(f"""#!/bin/sh
case "$2" in
  repos/o/r/pulls/7) [ -n "$ANSWER" ] && echo "$ANSWER" ;;
  repos/o/r/statuses/{GROUP}) echo "$@" > {sent} ;;
esac
""")
                    stub.chmod(0o755)
                    env = dict(os.environ, PATH=f"{tmp}:{os.environ['PATH']}", GITHUB_REPOSITORY="o/r", GITHUB_SHA=GROUP,
                               GITHUB_SERVER_URL="https://x", GITHUB_RUN_ID="1", REF=REF, STATE=state, ANSWER=answer)
                    subprocess.run(["bash", "-e", "-c", step_script(name, "verdict")], env=env, check=True, capture_output=True)
                    self.assertIn(f"context={check} -f state={said} ", sent.read_text())

    def read(self, ref, parents=(BASE, HEAD), event_name="merge_group", number="", sha=GROUP, labels="[]"):
        """Run trusted-base.yml's first step with a stand-in for gh: (its exit code, its outputs)."""
        with tempfile.TemporaryDirectory() as tmp:
            stub = Path(tmp, "gh")
            stub.write_text(f"""#!/bin/sh
case "$2" in
  */commits/{GROUP}) case "$4" in .parents\\[0*) echo {parents[0]} ;; *) echo {parents[1]} ;; esac ;;
  */pulls/7) echo '{{"head": {{"sha": "{HEAD}"}}, "base": {{"sha": "{'0' * 40}", "ref": "main"}}, "labels": {labels}}}' ;;
  */git/ref/heads/main) echo {BASE} ;;
  *) exit 1 ;;
esac
""")
            stub.chmod(0o755)
            out = Path(tmp, "out")
            out.touch()
            env = dict(os.environ, PATH=f"{tmp}:{os.environ['PATH']}", RUNNER_TEMP=tmp, GITHUB_OUTPUT=str(out),
                       GH_REPO="o/r", PR=number, SHA=sha, EVENT=event_name, REF=ref)
            code = subprocess.run(["bash", "-e", "-c", step_script("trusted-base.yml", "pr")], env=env,
                                  capture_output=True).returncode
            return code, out.read_text()

    def test_the_queue_judges_the_pull_request_its_branch_names(self):
        for kind, number in (("merge_group", ""), ("workflow_dispatch", "7")):
            self.assertEqual(self.read(REF, event_name=kind, number=number), (0, f"ahead={BASE}\nnumber=7\nbase={BASE}\n"))

    def test_a_hold_put_on_in_the_queue_fails_the_required_check(self):
        """Before the check ends the bot's pass may not have come, and the queue would merge it."""
        for name in ("hold", "Hold"):
            for kind, number in (("merge_group", ""), ("workflow_dispatch", "7")):
                self.assertEqual(self.read(REF, event_name=kind, number=number, labels=f'[{{"name": "{name}"}}]')[0], 1)
        self.assertEqual(self.read(REF, labels='[{"name": "on hold?"}]')[0], 0)
        # Outside the queue the label holds the bot and not the check: it says nothing about the change.
        self.assertEqual(self.read("7/merge", event_name="pull_request", number="7", labels='[{"name": "hold"}]')[0], 0)

    def test_a_hold_put_on_while_the_checks_run_fails_the_last_of_them(self):
        """trusted-base read the labels an hour ago, and the job that takes it out may still wait for a machine."""
        text = self.texts["antt.yml"]
        job = text[text.index("\n  ci-ok:\n"):]
        self.assertIn("        if: startsWith(github.ref_name, 'gh-readonly-queue/')\n",
                      job[job.index("- id: hold\n"):job.index("- name: Every needed job")])
        with tempfile.TemporaryDirectory() as tmp:
            stub = Path(tmp, "gh")
            stub.write_text('#!/bin/sh\n[ "$2" = repos/o/r/pulls/7 ] && echo "$ANSWER"\n')
            stub.chmod(0o755)
            for answer, code in (('{"labels": []}', 0), ('{"labels": [{"name": "on hold?"}]}', 0),
                                 ('{"labels": [{"name": "bug"}, {"name": "Hold"}]}', 1), ("{}", 1), ("", 1)):
                env = dict(os.environ, PATH=f"{tmp}:{os.environ['PATH']}", RUNNER_TEMP=tmp, GITHUB_REPOSITORY="o/r", REF=REF,
                           ANSWER=answer)
                said = subprocess.run(["bash", "-e", "-c", step_script("antt.yml", "hold")], env=env, capture_output=True)
                self.assertEqual(said.returncode, code, answer)

    def test_the_label_hold_starts_the_job_that_takes_it_out(self):
        texts = workflow_texts()
        tells, bot = texts["queue-hold.yml"], texts["automerge.yml"]
        self.assertIn("types: [labeled]", triggers(tells)["pull_request"])
        self.assertIn('\nrun-name: "label ${{ github.event.label.name }}"\n', tells)
        self.assertIn("\npermissions: {}\n", tells)
        self.assertRegex(triggers(bot)["workflow_run"], r"workflows: \[.*\bqueue-hold\]")
        job = jobs(bot)["hold"]
        self.assertIn("workflow_run.name == 'queue-hold' && github.event.workflow_run.display_title == 'label hold'\n", job)
        self.assertIn("run: python3 -B .github/scripts/automerge_bot.py hold\n", job)
        self.assertIn("      group: automerge-hold\n", job)  # in the bot's group it would wait for a whole pass

    def test_what_the_change_ahead_changed_is_judged_too(self):
        text = self.texts["trusted-base.yml"]
        step = text[text.index("- name: A change to the trusted base says why"):]
        self.assertIn("          AHEAD: ${{ steps.pr.outputs.ahead }}\n", step[:step.index("        run: |")])
        with tempfile.TemporaryDirectory() as tmp:
            stub = Path(tmp, "git")
            stub.write_text('#!/bin/sh\necho "$@"\n')
            stub.chmod(0o755)
            command = re.search(r"(?m)^        run: (git fetch .*refs/pr/head.*)$", text)[1]
            for ahead in ("", BASE):
                env = dict(os.environ, PATH=f"{tmp}:{os.environ['PATH']}", PR="7", AHEAD=ahead)
                said = subprocess.run(["bash", "-e", "-c", command], env=env, capture_output=True, text=True).stdout.split()
                self.assertEqual(said[-1], ahead or "+refs/pull/7/head:refs/pr/head")

    def test_the_owners_are_those_of_the_change_ahead(self):
        """A change ahead gives a path an owner: this one is judged by that list, and by main's own scripts."""
        with tempfile.TemporaryDirectory() as tmp:
            Path(tmp, ".github").mkdir()
            for path in (".github/CODEOWNERS", "MAINTAINERS", ".github/x.py"):
                Path(tmp, path).write_text("main's\n")
            stub = Path(tmp, "gh")
            stub.write_text('#!/bin/sh\nfor a; do last=$a; done\ncase "$last" in *"?ref=$KNOWN") echo "$last" ;; *) exit 1 ;; esac\n')
            stub.chmod(0o755)

            def run(known):
                env = dict(os.environ, PATH=f"{tmp}:{os.environ['PATH']}", RUNNER_TEMP=tmp, GH_REPO="o/r", AHEAD=BASE, KNOWN=known)
                return subprocess.run(["bash", "-e", "-c", step_script("trusted-base.yml", "owners")], env=env, cwd=tmp).returncode
            self.assertNotEqual(run("other"), 0)
            self.assertEqual(Path(tmp, "MAINTAINERS").read_text(), "main's\n")
            self.assertEqual(run(BASE), 0)
            for path in (".github/CODEOWNERS", "MAINTAINERS"):
                self.assertEqual(Path(tmp, path).read_text(), f"repos/o/r/contents/{path}?ref={BASE}\n")
            self.assertEqual(Path(tmp, ".github/x.py").read_text(), "main's\n")
        text = self.texts["trusted-base.yml"]
        self.assertLess(text.index("actions/checkout@"), text.index("- id: owners"))
        self.assertLess(text.index("- id: owners"), text.index("trusted_base.py \"$BASE\""))

    def test_the_checks_of_the_tree_know_what_the_queue_built_on(self):
        """A run that the bot started has no base in its event, and a check without one passes over what it compares."""
        with tempfile.TemporaryDirectory() as tmp:
            stub = Path(tmp, "python3")
            stub.write_text('#!/bin/sh\necho "$@"\n')
            stub.chmod(0o755)
            for ref, base in ((REF, BASE), ("7/merge", "event")):
                env = dict(os.environ, PATH=f"{tmp}:{os.environ['PATH']}", REF=ref, BASE="event")
                said = subprocess.run(["bash", "-e", "-c", step_script("antt.yml", "tree")], env=env, capture_output=True, text=True)
                self.assertIn(f" --base {base} ", said.stdout)

    def test_an_entry_for_an_older_head_is_refused(self):
        self.assertEqual(self.read(REF, parents=(BASE, "d" * 40)), (1, f"ahead={BASE}\n"))

    def test_a_run_on_a_branch_is_for_its_newest_commit(self):
        self.assertEqual(self.read("topic", event_name="workflow_dispatch", number="7", sha=HEAD)[0], 0)
        self.assertEqual(self.read("topic", event_name="workflow_dispatch", number="7")[0], 1)
        self.assertEqual(self.read("7/merge", event_name="pull_request", number="7")[0], 0)


class Bot(unittest.TestCase):
    """merge() when main has the queue."""

    def go(self, bodies=(), waiting=(), owed=(), refused=False, held=(), lifted=(), gates_fail=False, closed=(), by_bot=True, act="merge"):
        facts = {"head_sha": HEAD, "author_id": 1, "author_login": "someone"}
        seen = {"ran": [], "said": [], "thanked": [], "gates": [], "log": [], "read": [], "out": [], "today": [], "order": []}

        def run(cmd, **_):
            seen["ran"].append(cmd)
            return mock.Mock(returncode=1 if refused else 0, stderr="no", stdout="")

        def gh(path, *args, data=None):
            if path.endswith("rules/branches/main"):
                return [{"type": "merge_queue"}]
            if path == "graphql":
                seen["out"].append(args)
                return None
            if path.endswith("pulls/5"):
                return {"head": {"sha": HEAD}, "user": {"id": 1}}
            if "/labels" in path:
                return [{"name": "Hold"}] if int(path.split("/")[4]) in set(held) - set(lifted) else []
            if data:
                seen["thanked"].append((path, data["body"]))
            return None

        def dispatch(paths):
            seen["gates"].append(paths)
            if gates_fail:
                raise subprocess.CalledProcessError(1, "gh")

        def judge(facts, files, checks, ctx):
            seen["today"].append((ctx["author_merges_today"], ctx["repo_merges_today"]))
            return "auto", []

        def merged(found):
            seen["order"].append("day")
            found.extend(owed)
            return {}, 0
        with mock.patch.multiple(
                B, REPO="o/r", git=mock.DEFAULT, log=seen["log"].append, acting=lambda: True, gh=gh,
                base_context=lambda: {"policy": {"merges_per_run": 5}}, main_red=lambda: False, merges_today=merged,
                open_prs=lambda: [
                    {"number": n, "node_id": f"ID{n}", "user": {"id": 1}, "labels": [{"name": "Hold"}] if n in held else []}
                    for n in {7, *waiting} - set(closed)], checklist_stale=lambda: (False, b""),
                pr_facts=lambda raw: seen["read"].append(raw["number"]) or facts,
                note_conflict=lambda number, facts: False, read_files=lambda *a: [], head_checks=lambda sha: [],
                broken_by_merge=lambda head: None, clear=lambda number: None, start_queued=mock.DEFAULT,
                bot_comments=lambda number: [{"body": b} for b in bodies],
                queue_entries=lambda: seen["order"].append("queue") or [entry(n, by_bot=by_bot) for n in waiting], time=mock.DEFAULT,
                gh_pages=lambda path: [{"filename": "antt/x.rs"}], dispatch_main_gates=dispatch,
                say=lambda number, text, mark=B.MARK: seen["said"].append((mark, text)),
                tell_holds=lambda: None,
                subprocess=mock.Mock(run=run, CalledProcessError=subprocess.CalledProcessError)), \
                mock.patch.object(B.G, "is_reconcile", lambda facts: False), \
                mock.patch.object(B.G, "judge", judge):
            if gates_fail:
                self.assertRaises(subprocess.CalledProcessError, B.merge)
            else:
                self.assertEqual(getattr(B, act)(), 0)
            seen["started"] = B.start_queued.call_count
        return seen

    def test_the_bot_queues_the_commit_it_judged_and_says_so(self):
        seen = self.go()
        self.assertEqual(len(seen["ran"]), 1)
        self.assertEqual(seen["ran"][0][:3], ["gh", "api", "graphql"])
        self.assertIn(f"head={HEAD}", seen["ran"][0])
        self.assertEqual(seen["said"], [(B.QUEUED_MARK, M.note(HEAD))])
        self.assertEqual((seen["thanked"], seen["gates"]), ([], []))  # it is not merged yet

    def test_what_waits_in_the_queue_is_left_alone(self):
        seen = self.go(waiting=[7])
        self.assertEqual((seen["ran"], seen["read"], seen["out"]), ([], [], []))

    def test_what_waits_in_the_queue_is_in_the_days_allowance(self):
        self.assertEqual(self.go()["today"], [(0, 0)])
        self.assertEqual(self.go(waiting=[5, 6])["today"], [(2, 2)])

    def test_what_merges_while_the_bot_counts_is_in_the_days_allowance(self):
        """Read after the day's merges, one that merged in between was in neither, and the cap let one more through."""
        self.assertEqual(self.go(waiting=[5])["order"][:2], ["queue", "day"])
        # It is no open pull request any more, and still its author's.
        self.assertEqual(self.go(waiting=[5], closed=[5])["today"], [(1, 1)])

    def test_a_hold_taken_off_since_the_list_was_read_takes_nothing_out(self):
        for act in ("hold", "merge"):
            self.assertEqual(self.go(waiting=[5, 7], held=[7], lifted=[7], act=act)["out"], [])

    def test_a_hold_takes_out_what_anyone_queued_as_soon_as_it_is_put_on(self):
        for by_bot in (True, False):
            seen = self.go(waiting=[5, 7], held=[7], by_bot=by_bot, act="hold")
            self.assertEqual([args[-1] for args in seen["out"]], ["id=ID7"])
            self.assertEqual((seen["ran"], seen["read"], seen["said"]), ([], [], []))  # and it does nothing else

    def test_a_hold_takes_what_the_bot_queued_out_again(self):
        seen = self.go(waiting=[5, 7], held=[7])
        self.assertEqual([args[-1] for args in seen["out"]], ["id=ID7"])
        self.assertEqual(seen["read"], [7])  # judged afresh, so its author is told why it waits

    def test_a_commit_that_failed_in_the_queue_is_not_queued_for_ever(self):
        self.assertEqual(len(self.go(bodies=[noted(HEAD, M.TRIES - 1)])["ran"]), 1)
        seen = self.go(bodies=[noted(HEAD, M.TRIES)])
        self.assertEqual(seen["ran"], [])
        self.assertIn("`queue`", seen["said"][0][1])
        self.assertEqual(len(self.go(bodies=[noted(BASE, M.TRIES)])["ran"]), 1)  # a new commit starts afresh

    def test_a_refusal_is_no_try(self):
        seen = self.go(refused=True)
        self.assertEqual(seen["said"], [])
        self.assertTrue(any("| #7 | hold | refused |" in line for line in seen["log"]))

    def test_what_the_queue_merged_is_thanked_and_starts_mains_gates(self):
        seen = self.go(waiting=[7], owed=[{"number": 5, "user": {"login": "someone"}}])
        self.assertEqual(seen["gates"], [["antt/x.rs"]])
        self.assertEqual(len(seen["thanked"]), 1)
        self.assertTrue(seen["thanked"][0][1].startswith(B.MERGED_MARK))
        self.assertIn("@someone", seen["thanked"][0][1])

    def test_the_thanks_wait_until_mains_gates_have_started(self):
        """The thanks say that nothing is owed: sent first, a failed start was never tried again."""
        seen = self.go(owed=[{"number": 5, "user": {"login": "someone"}}], gates_fail=True)
        self.assertEqual((len(seen["gates"]), seen["thanked"]), (1, []))
        # What waits in the queue got its own gates before that.
        self.assertEqual(seen["started"], 1)

    def test_a_merge_of_the_queue_is_owed_until_it_is_thanked(self):
        """A person's merge, or one of a commit that the bot never queued, is not the queue's, though the note stands."""
        note, old = (B.QUEUED_MARK + "\n" + M.note(sha) for sha in (HEAD, BASE))
        for bodies, by, count, owes in ((["x"], "Bot", 0, 0), ([note], "Bot", 1, 1), ([note, B.MERGED_MARK], "Bot", 1, 0),
                                        ([note], "User", 0, 0), ([old], "Bot", 0, 0)):
            owed, merged = [], {"merged_by": {"type": by}, "head": {"sha": HEAD}}
            with mock.patch.multiple(B, REPO="o/r", merged_by_people=lambda numbers: set(), gh=lambda path: merged if path == "repos/o/r/pulls/5" else
                                     {"items": [{"number": 5, "user": {"id": 1}}]},
                                     bot_comments=lambda number: [{"body": b} for b in bodies]):
                self.assertEqual(B.merges_today(owed)[1], count)
            self.assertEqual(len(owed), owes)

    def test_the_bot_starts_both_gates_on_the_queues_branch(self):
        ran = []

        def gh(path, *args):
            return {"workflow_runs": []} if "/runs?" in path else [{"ref": "refs/heads/" + REF, "object": {"sha": GROUP}}]
        with mock.patch.multiple(B, REPO="o/r", gh=gh, log=mock.DEFAULT, acting=lambda: True, subprocess=mock.Mock(
                run=lambda cmd, **_: ran.append(cmd) or mock.Mock(returncode=0))):
            B.start_queued([entry(), entry(8, by_bot=False)])
        self.assertEqual(ran, [["gh", "workflow", "run", "antt.yml", "--ref", REF],
                               ["gh", "workflow", "run", "trusted-base.yml", "--ref", REF, "-f", "pr=7"]])


if __name__ == "__main__":
    unittest.main()
