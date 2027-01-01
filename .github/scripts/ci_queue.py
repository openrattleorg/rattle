#!/usr/bin/env python3
"""Keep the queue of workflow runs short: cancel the runs nobody waits for.

All pull requests and main share the free runners (.github/ci-budget.yaml says how many). A run nobody needs still
stands in the queue, and enough of them stop every pull request (#793).
Concurrency groups cancel what they can the moment it happens; this script
is the sweep for everything a group cannot reach: runs of workflows that
live outside this repository's files (code scanning), runs whose pull
request closed while they waited, and the `always()` job a cancelled run
still waits to start.

  sweep        cancel, among the runs that are waiting or running:
               1. runs of a pull request that is closed, or whose commit is
                  no longer the head of an open one;
               2. on main, each run that has not started while a newer run
                  of the same workflow waits (a started run is never touched:
                  the merge bot needs finished runs of main);
               3. runs on a branch of this repository with no open pull
                  request; of those started by hand or by a workflow, only
                  the pull request gates (BRANCH_GATES);
               4. runs of code scanning's default setup, which is off
                  (force-cancelled at once);
               5. runs in the merge queue for a commit it has dropped;
               and deletes the Actions caches of pull requests that are no
               longer open. GC.yaml lists these rules and sets the limits.
  lost         print the runs GitHub has lost track of, with their check
               suites, as a table to send to GitHub Support.
  passed-base WORKFLOW
               print the commit of the newest finished run of WORKFLOW
               on main if its ci-ok passed, or exit 1. A push to main is
               judged by what it changes from that commit, so a push that
               leaves antt/ and stack/ alone starts none of their jobs.
  passed-merges WORKFLOW BASE
               print BASE:TESTED for each merge on main since BASE whose
               pull request passed WORKFLOW: the commit of main which that
               run started from, and the tree which it tested (the merge
               itself when the merge queue tested it). stack_scope.py leaves out the planted bugs those runs caught.

Run by .github/workflows/ci-sweep.yml and antt.yml from a checkout of main,
with GITHUB_TOKEN in GH_TOKEN. It reads runs and pull requests as API data
and never checks out or runs a file from a pull request.

Environment: GH_REPO (owner/name), DRY_RUN (`true` to only report),
GITHUB_RUN_ID (this run, never cancelled), GITHUB_STEP_SUMMARY (optional).
"""
from __future__ import annotations

import datetime as dt
import functools
import json
import os
import re
import subprocess
import sys
import time
from pathlib import Path

# A run is "active" in any of these states. `queued` does not mean "not
# started": a run goes back to queued each time its next job waits for a
# runner, so only its jobs tell (see started()).
ACTIVE = ("queued", "in_progress", "pending", "requested", "waiting")
TESTED_AS = re.compile(r" \[tested as ([0-9a-f]{40})\]$")  # the run-name of antt.yml
MAX_MERGES = 40  # passed-merges asks GitHub up to three times for each
PULL_REF = re.compile(r"^refs/pull/\d+/(head|merge)$")
GC_YAML = Path(__file__).resolve().parents[2] / "GC.yaml"


def gc_limits(text: str) -> dict[str, int]:
    """The integers under `limits:` in GC.yaml."""
    block = re.search(r"^limits:\n((?:(?:  .*)?\n)+)", text, re.M)
    return {m[1]: int(m[2]) for m in re.finditer(r"^  ([a-z_]+): (\d+)\s*$", block[1] if block else "", re.M)}


LIMITS = gc_limits(GC_YAML.read_text(encoding="utf-8"))
# How old a run must be before the absence of an open pull request counts
# against it, and the share of the API budget one sweep may spend: GC.yaml.
PULL_GRACE = dt.timedelta(minutes=LIMITS["pull_grace_minutes"])
BRANCH_GRACE = dt.timedelta(minutes=LIMITS["branch_grace_minutes"])
GHOST_AFTER = dt.timedelta(hours=LIMITS["ghost_after_hours"])
MAX_CANCELS = LIMITS["max_cancels"]
MAX_JOB_READS = LIMITS["max_job_reads"]
MAX_CACHE_DELETES = LIMITS["max_cache_deletes"]
SETTLE_SECONDS = LIMITS["settle_seconds"]
ORPHAN_AFTER = dt.timedelta(minutes=LIMITS["orphan_after_minutes"])
MAX_ORPHAN_READS = LIMITS["max_orphan_reads"]
MAX_REPORT_ROWS = 50
DEFAULT_SCAN = "dynamic/github-code-scanning/"
# Runs made before this that are still queued are the known ones of 20 December 2026, reported to GitHub.
LOST_KNOWN_BEFORE = dt.datetime(2026, 12, 21, tzinfo=dt.timezone.utc)
# From this day they fail the sweep like any other: a run may wait 35 days at most, so by then they are gone or need a push.
LOST_KNOWN_UNTIL = dt.datetime(2027, 1, 25, tzinfo=dt.timezone.utc)
# The checks that our workflows start on a branch for its pull request. Without
# one nobody waits for them. Any other dispatched run was started by someone who
# waits for it, such as check-branch.yml or bootstrap.yml.
# A branch the merge queue makes for a commit it tests, and what is in the queue now (merge_queue.py).
QUEUE_BRANCH = "gh-readonly-queue/"
QUEUE_ENTRIES = """query($owner: String!, $name: String!) {
  repository(owner: $owner, name: $name) { mergeQueue(branch: "main") { entries(first: 100) { nodes {
    enqueuer { login } headCommit { oid } pullRequest { number } } } } } }"""
# The two required checks the merge queue runs. The landing gate is a PR gate
# that trusted-base carries; the queue does not start it for every entry.
REQUIRED_GATES = (".github/workflows/antt.yml", ".github/workflows/trusted-base.yml")
BRANCH_GATES = REQUIRED_GATES + (".github/workflows/landing.yml",)


def when(stamp: str) -> dt.datetime:
    return dt.datetime.fromisoformat(stamp.replace("Z", "+00:00"))


def kind(run: dict, repo: str) -> str | None:
    """`pull`, `main`, `queue`, `branch`, or None for a run the sweep leaves alone.

    Scheduled runs, runs started by another run, and runs for issues and
    comments are never swept: each has a group of its own or is one small job.
    Nor is a dispatched run, but for BRANCH_GATES: whoever started it waits
    for it, often on a branch that has no pull request yet and for longer than
    the grace period (bootstrap.yml takes hours). Each has a timeout.
    """
    event = run.get("event")
    branch = run.get("head_branch") or ""
    path = (run.get("path") or "").split("@")[0]
    if event == "dynamic" and path.startswith(DEFAULT_SCAN):
        return "scan"
    if event in ("pull_request", "pull_request_target"):
        return "pull"
    if branch.startswith(QUEUE_BRANCH) and (event != "workflow_dispatch" or path in BRANCH_GATES):
        return "queue"
    # A workflow from outside the repository's files (code scanning) runs for
    # a pull request on refs/pull/N/head and for main on `main`.
    if event == "dynamic" and PULL_REF.match(branch):
        return "pull"
    if event not in ("push", "dynamic", "workflow_dispatch"):
        return None
    if event == "workflow_dispatch" and path not in BRANCH_GATES:
        return None
    if (run.get("head_repository") or {}).get("full_name") != repo or not branch:
        return None
    if branch == "main":
        # A dispatched run on main is the merge bot's own gate run.
        return None if event == "workflow_dispatch" else "main"
    return "branch"


def started(jobs: list[dict]) -> bool:
    """True once any job of a run got a runner (or finished with a verdict)."""
    for job in jobs:
        if job.get("status") == "in_progress":
            return True
        if job.get("status") == "completed" and job.get("conclusion") not in ("skipped", "cancelled"):
            return True
    return False


def plan(runs, open_prs, closed_prs, repo, now, has_started, own=None, queued=None):
    """The runs to cancel, oldest first: a list of (run id, reason, force).

    runs: active workflow runs; open_prs: every open pull request;
    closed_prs: the pull requests closed most recently; has_started(run) says
    whether any job of a run has started; own: the id of the run doing the
    sweep; queued: the commits in the merge queue, or None if not known.
    `force` marks a run that may be force-cancelled if it still waits
    after a plain cancel (only runs no open pull request needs); `now`
    marks one a plain cancel does nothing to.
    """
    heads = {p["head"]["sha"] for p in open_prs}
    branches = {p["head"]["ref"] for p in open_prs
                if (p["head"].get("repo") or {}).get("full_name") == repo}
    closed: dict[str, dt.datetime] = {}
    for p in closed_prs:
        if p.get("closed_at"):
            sha, at = p["head"]["sha"], when(p["closed_at"])
            closed[sha] = max(at, closed.get(sha, at))
    live = [r for r in runs if r.get("status") != "completed" and r["id"] != own]
    live.sort(key=lambda r: (r["created_at"], r["id"]))
    newest: dict[object, dict] = {}
    for run in live:
        if kind(run, repo) == "main":
            newest[run.get("workflow_id")] = run
    out = []
    for run in live:
        what = kind(run, repo)
        made = when(run["created_at"])
        if what == "scan":
            # Default setup is off; code scanning is codeql.yml. An old one
            # is a run GitHub never queued and will not cancel.
            if now - made <= GHOST_AFTER:
                out.append((run["id"], "code scanning's default setup is off", "now"))
        elif what == "pull":
            sha = run.get("head_sha")
            if sha in heads:
                continue
            # A run made after the pull request closed belongs to another
            # one with the same commit, perhaps opened a moment ago.
            if sha in closed and made <= closed[sha]:
                out.append((run["id"], "its pull request is closed", True))
            elif now - made > PULL_GRACE:
                out.append((run["id"], "no open pull request has this commit as its head", True))
        elif what == "queue":
            # The queue builds a new commit when a change ahead leaves it, and nobody reads the old one's checks.
            if queued is not None and run.get("head_sha") not in queued:
                out.append((run["id"], "the merge queue dropped this commit", True))
        elif what == "branch":
            if run["head_branch"] not in branches and now - made > BRANCH_GRACE:
                out.append((run["id"], "its branch has no open pull request", False))
        elif what == "main":
            if newest[run.get("workflow_id")] is run or run.get("status") == "in_progress":
                continue
            if not has_started(run):
                out.append((run["id"], "a newer run of this workflow waits on main", False))
    return out


def orphans(runs, now, jobs_of, own=None):
    """The queued runs that GitHub made no job for, oldest first: their check suite is out of sync and nothing starts them.

    A run that waits for a machine has a queued job, so an old run with none is lost. jobs_of(run_id) is the API's
    answer or None; what cannot be read counts as waiting. Only the oldest MAX_ORPHAN_READS runs are read.
    """
    waiting = sorted((r for r in runs if r.get("status") == "queued" and r["id"] != own
                      and now - when(r["created_at"]) > ORPHAN_AFTER and when(r["created_at"]) >= LOST_KNOWN_BEFORE),
                     key=lambda r: (r["created_at"], r["id"]))
    return [r for r in waiting[:MAX_ORPHAN_READS] if (jobs_of(r["id"]) or {}).get("total_count") == 0]


def lost_report(runs):
    """A row for each lost run with what GitHub Support needs to end it."""
    return [(str(r["id"]), str(r.get("check_suite_id")), r["created_at"], r.get("path") or "", r.get("head_branch") or "")
            for r in sorted(runs, key=lambda r: (r["created_at"], r["id"]))]


def lost_message(runs, how):
    return (f"::error::{len(runs)} run(s) queued for over {how}, such as {runs[0]['id']}: GitHub has lost track of their "
            "check suites, so cancel, force-cancel and delete are refused. Stop pushing and re-running until a job starts "
            "again. Send GitHub Support the list below: answer on a ticket where an engineer has already helped, or open "
            "one that names ticket 5187676, and ask them to mark the check suites completed. A new ticket alone is closed "
            "on the Free plan (MISTAKES.yaml stuck-scan-runs-left-unsaid)")


def passed_base(runs, repo, jobs_of):
    """The commit of the newest run of main with a verdict, if that is green; else None.

    runs: finished runs newest first; jobs_of(run_id) lists a run's jobs. The
    merge bot's own answer decides (automerge_gate.main_verdict), so the two
    never differ on whether main passed: after a red run the next push runs
    every job again, and a run that says nothing is passed over.
    """
    import automerge_gate as G  # here, not above: tools/gc/gc.py runs a sweep from this file alone
    said, sha = G.main_verdict(runs, repo, jobs_of)
    return sha if said == "green" else None


def passed_merges(log, runs_of, tested_as):
    """[(base, what was tested)] for the merges whose pull request's run was green.

    log: lines `COMMIT PARENT...` of main; runs_of(sha) lists the finished green runs on a commit.
    Only a run of a pull request or of the merge queue counts: that is what let it merge.
    A pull request is tested merged into the main of its day, and its run's name holds that
    merge (antt.yml, run-name): tested_as(commit, head) is the main and the tree of it, or None.
    Where that is not known the run counts for nothing: which crates it tested is a guess then.
    """
    out = []
    for line in log.splitlines():
        merge, *parents = line.split()
        if len(parents) != 2:
            continue
        for tested, event in ((merge, "merge_group"), (parents[1], "pull_request")):
            run = next((run for run in runs_of(tested) if run.get("event") == event
                        and run.get("conclusion") == "success" and run.get("head_sha") == tested), None)
            if run is None:
                continue
            name = TESTED_AS.search(run.get("display_title") or "")
            pair = (parents[0], merge) if event == "merge_group" else name and tested_as(name[1], tested)
            if pair:
                out.append(pair)
            break
    return out


def merged_tree(base, head):
    """The tree of head merged into base, a commit of main; None when base is none or they conflict."""
    if subprocess.run(["git", "merge-base", "--is-ancestor", base, "HEAD"], capture_output=True).returncode:
        return None
    done = subprocess.run(["git", "merge-tree", "--write-tree", "--no-messages", base, head], capture_output=True, text=True)
    return done.stdout.split()[0] if done.returncode == 0 else None


def tested_as(repo, commit, head, api):
    """(the commit of main, the tree) of the merge that GitHub made of a pull request for its test; None when unsure."""
    said = api(f"repos/{repo}/commits/{commit}", check=False) or {}
    parents = [parent["sha"] for parent in said.get("parents", [])]
    if len(parents) != 2 or parents[1] != head:
        return None
    tree = merged_tree(parents[0], head)
    return (parents[0], tree) if tree and tree == said["commit"]["tree"]["sha"] else None


# ---------- the API ----------

def gh(*args, check=True):
    done = subprocess.run(["gh", "api", "-H", "Accept: application/vnd.github+json", *args],
                          check=check, capture_output=True, text=True)
    if done.returncode != 0:
        return None
    return json.loads(done.stdout) if done.stdout.strip() else {}


def gh_pages(path):
    out = subprocess.run(["gh", "api", "--paginate", "--slurp", path], check=True,
                         capture_output=True, text=True).stdout
    items = []
    for page in json.loads(out):
        items.extend(page if isinstance(page, list)
                     else page.get("workflow_runs", page.get("actions_caches", [])))
    return items


def log(msg):
    print(msg, flush=True)
    summary = os.environ.get("GITHUB_STEP_SUMMARY")
    if summary:
        with open(summary, "a", encoding="utf-8") as fh:
            fh.write(msg + "\n")


def active_runs(repo, pages=gh_pages):
    runs = {}
    for status in ACTIVE:
        for run in pages(f"repos/{repo}/actions/runs?status={status}&per_page=100"):
            runs[run["id"]] = run
    return list(runs.values())


def stale_caches(caches, open_prs):
    """The caches of pull requests that are no longer open, oldest first."""
    live = {f"refs/pull/{p['number']}/merge" for p in open_prs} | {f"refs/pull/{p['number']}/head" for p in open_prs}
    old = [c for c in caches if re.match(r"^refs/pull/\d+/(merge|head)$", c.get("ref") or "")
           and c["ref"] not in live]
    return sorted(old, key=lambda c: (c.get("last_accessed_at") or "", c["id"]))


def sweep(repo, dry_run, own=None, now=None, api=gh, pages=gh_pages, sleep=time.sleep):
    # The runs are read before the pull requests: every run in the list was
    # made before the pull requests were read, so its pull request is in them.
    runs = active_runs(repo, pages)
    open_prs = pages(f"repos/{repo}/pulls?state=open&per_page=100")
    closed_prs = api(f"repos/{repo}/pulls?state=closed&sort=updated&direction=desc&per_page=100") or []
    # Read after the runs, too: the commit of each run in the list was in the queue before this answer.
    owner, _, name = repo.partition("/")
    answer = api("graphql", "-f", f"query={QUEUE_ENTRIES}", "-f", f"owner={owner}", "-f", f"name={name}", check=False)
    try:
        queue = answer["data"]["repository"]["mergeQueue"] or {"entries": {"nodes": []}}
        queued = {(n["headCommit"] or {}).get("oid") for n in queue["entries"]["nodes"]}
    except (KeyError, TypeError):
        queued = None   # not known, so not cancelled
    reads = 0

    def has_started(run):
        nonlocal reads
        if run.get("status") == "pending":   # held by its concurrency group
            return False
        if reads >= MAX_JOB_READS:
            return True   # not known, so not cancelled
        reads += 1
        jobs = api(f"repos/{repo}/actions/runs/{run['id']}/jobs?per_page=100", check=False)
        return True if jobs is None else started(jobs.get("jobs", []))

    now = now or dt.datetime.now(dt.timezone.utc)
    todo = plan(runs, open_prs, closed_prs, repo, now, has_started, own, queued)
    # Said every time: a run that nothing can end must not be left to be found by someone counting the queue.
    # Any workflow's run can be lost that way: one still queued after GHOST_AFTER fails the sweep that same day.
    old = [r for r in runs if r.get("status") == "queued" and r["id"] != own and now - when(r["created_at"]) > GHOST_AFTER]
    known = [r for r in old if when(r["created_at"]) < LOST_KNOWN_BEFORE and now < LOST_KNOWN_UNTIL]
    if known:
        log(f"::warning::{len(known)} run(s) of 20 December 2026 wait for GitHub (ticket 5187676)")
    lost = [r for r in old if r not in known]
    if lost:
        log(lost_message(lost, f"{LIMITS['ghost_after_hours']} hours"))
    # Seen within the hour, before more pushes add to them: a run that has no job at all is not waiting for a machine.
    jobless = [r for r in orphans(runs, now, lambda run_id: api(
        f"repos/{repo}/actions/runs/{run_id}/jobs?per_page=1", check=False), own) if r not in lost]
    if jobless:
        log(lost_message(jobless, f"{LIMITS['orphan_after_minutes']} minutes with no jobs"))
    if lost or jobless:
        rows = lost_report(lost + jobless)
        log("| run | check suite | made | workflow | branch |\n|---|---|---|---|---|\n"
            + "\n".join("| " + " | ".join(row) + " |" for row in rows[:MAX_REPORT_ROWS])
            + f"\n\n{len(rows)} in all; `ci_queue.py lost` prints every one")
    back_on = sum(1 for r in runs if r.get("status") != "completed" and kind(r, repo) == "scan"
                  and now - when(r["created_at"]) <= GHOST_AFTER)
    if back_on:
        log(f"::error::{back_on} new run(s) of code scanning's default setup: turn it off in Settings, Code security "
            "(MISTAKES.yaml stuck-scan-runs-left-unsaid)")
    failed = 1 if back_on or lost or jobless else 0
    by_id = {r["id"]: r for r in runs}
    log(f"sweep: {len(runs)} run(s) waiting or running, {len(todo)} nobody waits for"
        + (f"; cancelling the first {MAX_CANCELS}" if len(todo) > MAX_CANCELS else ""))
    todo = todo[:MAX_CANCELS]
    if todo:
        log("| run | workflow | branch | why |\n|---|---|---|---|")
    for run_id, why, force in todo:
        run = by_id[run_id]
        log(f"| {run_id} | {run.get('name')} | {run.get('head_branch')} | {why} |")
        if not dry_run:
            how = "force-cancel" if force == "now" else "cancel"
            api(f"repos/{repo}/actions/runs/{run_id}/{how}", "-X", "POST", check=False)
    caches = stale_caches(pages(f"repos/{repo}/actions/caches?per_page=100"), open_prs)[:MAX_CACHE_DELETES]
    if caches:
        log(f"sweep: deleting {len(caches)} cache(s) of pull requests no longer open")
    for cache in caches:
        if not dry_run:
            api(f"repos/{repo}/actions/caches/{cache['id']}", "-X", "DELETE", check=False)
    forced = {run_id for run_id, _, force in todo if force is True}
    if dry_run or not forced:
        return failed
    # A cancelled run still waits for a runner when a job of it says
    # `if: always()` (ci-ok does, so a cancelled run reports as failed, not
    # as skipped). For a run no open pull request needs, that wait is waste.
    sleep(SETTLE_SECONDS)
    for run in active_runs(repo, pages):
        if run["id"] in forced:
            log(f"sweep: {run['id']} still waits after the cancel; force-cancelling")
            api(f"repos/{repo}/actions/runs/{run['id']}/force-cancel", "-X", "POST", check=False)
    return failed


def main(argv):
    repo = os.environ.get("GH_REPO", "")
    if not repo:
        sys.exit("GH_REPO is not set")
    if argv[1:] == ["sweep"]:
        own = os.environ.get("GITHUB_RUN_ID", "")
        return sweep(repo, os.environ.get("DRY_RUN") == "true", int(own) if own.isdigit() else None)
    if argv[1:] == ["lost"]:
        now, runs = dt.datetime.now(dt.timezone.utc), active_runs(repo)
        old = [r for r in runs if r.get("status") == "queued" and now - when(r["created_at"]) > GHOST_AFTER]
        young = orphans([r for r in runs if r not in old], now, lambda run_id: gh(
            f"repos/{repo}/actions/runs/{run_id}/jobs?per_page=1", check=False))
        print("\n".join("\t".join(row) for row in [
            ("run_id", "check_suite_id", "created_at", "workflow", "branch"), *lost_report(old + young)]))
        return 0
    if len(argv) == 3 and argv[1] == "passed-base":
        import automerge_gate as G
        # Most finished runs of main are ones a newer push replaced while
        # they waited; read on until a run has a verdict. The reader is
        # cached because passed_base reads the same runs' jobs again.
        jobs_of = functools.cache(lambda run_id: (gh(
            f"repos/{repo}/actions/runs/{run_id}/jobs?per_page=100", check=False) or {}).get("jobs", []))
        runs = G.main_runs(lambda page: (gh(
            f"repos/{repo}/actions/workflows/{argv[2]}/runs?branch=main&status=completed"
            f"&per_page=100&page={page}", check=False) or {}).get("workflow_runs", []), repo, jobs_of)
        sha = passed_base(runs, repo, jobs_of)
        if not sha:
            return 1
        print(sha)
        return 0
    if len(argv) == 4 and argv[1] == "passed-merges":
        merges = subprocess.run(["git", "log", "--first-parent", "--merges", f"--max-count={MAX_MERGES}", "--format=%H %P",
                                 f"{argv[3]}..HEAD"], check=True, capture_output=True, text=True).stdout
        for base, tested in passed_merges(merges, lambda sha: (gh(
                f"repos/{repo}/actions/workflows/{argv[2]}/runs?head_sha={sha}&status=success&per_page=20",
                check=False) or {}).get("workflow_runs", []), lambda commit, head: tested_as(repo, commit, head, gh)):
            print(f"{base}:{tested}")
        return 0
    sys.exit(__doc__)


if __name__ == "__main__":
    sys.exit(main(sys.argv))
