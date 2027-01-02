#!/usr/bin/env python3
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Has a required check passed on exactly this commit? land-pr.sh asks before it merges.

    python3 -B tools/maintainer/ci_ok.py SHA           # what is known now
    python3 -B tools/maintainer/ci_ok.py SHA --wait    # until there is a verdict
    python3 -B tools/maintainer/ci_ok.py SHA --check trusted-base --rerun --wait

GitHub itself refuses a merge without the required checks, for the owner as
for everyone; this asks first, so a landing waits instead of being refused.
--rerun starts a failed check once more, one time: trusted-base fails on the
owner's paths until the owner's approval is on the commit, and nothing starts
it again when that approval arrives. Then it does the same for each older run of
the check that is still red: GitHub refuses the merge while one is, though a newer
run passed. One goes at a time, for trusted-base.yml cancels the run before it. A run that
this asked for is short, so it is asked about every 15 seconds, any other once a minute.
A run that GitHub fails to start leaves no check to wait for, so after ten minutes
without one the run is started again, twice at most. An older run that GitHub took
and then lost counts for nothing once its red check is gone and the newer one is green.

Exit 0: the check, reported by GitHub Actions, passed on SHA. 1: it ended any
other way. 2: no verdict yet, or GitHub could not be asked.
"""
import json
import os
import subprocess
import sys
import time

REPO = "openrattleorg/rattle"
CHECK = "ci-ok"
ACTIONS = 15368  # the GitHub Actions app; a check of this name from another app counts for nothing
EVERY = int(os.environ.get("CI_OK_EVERY", "60"))  # seconds between two questions
SOON = min(EVERY, 15)  # the same about a run that this landing started itself: trusted-base ends within a minute
SOON_FOR = 180  # so long after its start; a run that takes longer is asked about as any other
LONGEST = 6 * 3600
NO_START = 600  # seconds without a new check after which a started run counts as not started
REFUSALS = 5  # so often in a row GitHub may refuse to start an old red run again


def newest(runs, check=CHECK, after=0):
    """The newest run of the check by GitHub Actions with an id above `after`, or None."""
    ours = [r for r in runs if r["name"] == check and r["app"]["id"] == ACTIONS and r["id"] > after]
    return max(ours, key=lambda r: r["id"]) if ours else None


def verdict(runs, check=CHECK, after=0):
    """"passed", "failed" or "pending", from the check runs of one commit."""
    run = newest(runs, check, after)
    if run is None or run["status"] != "completed":
        return "pending"
    return "passed" if run["conclusion"] == "success" else "failed"


def old_red(runs, check=CHECK):
    """The red runs of the check beside the newest one, oldest first: the last run of each check suite counts for GitHub."""
    last = {}
    for run in sorted(runs, key=lambda r: r["id"]):
        if run["name"] == check and run["app"]["id"] == ACTIONS:
            last[(run.get("check_suite") or {}).get("id")] = run
    return [r for r in sorted(last.values(), key=lambda r: r["id"])[:-1]
            if r["status"] == "completed" and r["conclusion"] not in ("success", "neutral", "skipped")]


def pause(started, waited):
    """Seconds until the next question. A landing starts trusted-base again once or twice, half a minute
    each, and asked once a minute it waited two minutes for that one minute of work (30 Dec 2026)."""
    return SOON if started is not None and waited < SOON_FOR else EVERY


def gh(*args):
    out = subprocess.run(["gh", "api", *args], capture_output=True, text=True, timeout=60)
    if out.returncode:
        raise OSError(out.stderr.strip())
    return out.stdout


def ask(sha, check=CHECK):
    return json.loads(gh(f"repos/{REPO}/commits/{sha}/check-runs?check_name={check}&per_page=100"))["check_runs"]


def rerun(run):
    """Start a failed check's job again. For GitHub Actions the check run's id is the job's."""
    gh("-X", "POST", f"repos/{REPO}/actions/jobs/{run['id']}/rerun")


def rerun_whole(run):
    """Start the whole run of a check again. GitHub refuses while the run is still going."""
    whole = run["details_url"].partition("/runs/")[2].partition("/")[0]
    gh("-X", "POST", f"repos/{REPO}/actions/runs/{whole}/rerun")


def main(argv, ask=ask, sleep=time.sleep, clock=time.monotonic, rerun=rerun, rerun_whole=rerun_whole):
    argv = list(argv)
    wait, again, check = "--wait" in argv, "--rerun" in argv, CHECK
    if "--check" in argv[:-1]:
        check = argv.pop(argv.index("--check") + 1)
    shas = [a for a in argv if a not in ("--wait", "--rerun", "--check")]
    if len(shas) != 1 or len(shas[0]) != 40:
        print("usage: ci_ok.py FULL_SHA [--check NAME] [--rerun] [--wait]", file=sys.stderr)
        return 2
    sha, start, after, once_more, judged = shas[0], clock(), 0, again, set()
    started, since, tries = None, start, 0  # the run started last, when, and how often it was started again
    green = 0  # the newest run's id when an older red one was started again
    refused = 0  # how often in a row GitHub did not start an old red run again
    while True:
        try:
            runs = ask(sha, check)
            now = verdict(runs, check, after)
            if now == "failed" and again:
                # Only a run newer than the failed one counts from here on.
                again, failed = False, newest(runs, check, after)
                started, since, tries = failed, clock(), 0
                rerun(failed)
                after, now = failed["id"], "pending"
                print(f"{check}: failed on {sha[:9]}; started once more")
            old = [r for r in old_red(runs, check) if r["check_suite"]["id"] not in judged] if once_more else []
            if now == "passed" and old:
                again = False  # what comes back from here on has had its second run
                refused += 1
                rerun(old[0])
                # Only a request that GitHub took counts: after a refusal the old run is still red, and is asked for again.
                started, since, tries, refused = old[0], clock(), 0, 0
                judged.add(old[0]["check_suite"]["id"])
                after, now = newest(runs, check, after)["id"], "pending"
                green = after
                print(f"{check}: an older run on {sha[:9]} is red beside the newer one; started once more")
            lost = started and newest(runs, check, after) is None and clock() - since > NO_START
            red = old_red(runs, check)
            gone = started and started["id"] not in [r["id"] for r in red]
            if lost and green and gone and (newest(runs, check) or {}).get("id") == green:
                # GitHub kept such a run "queued" for good and refused to cancel it or to start it again. Its red check
                # is gone, and the newest run has passed: nothing is left to wait for, unless another old run is red.
                # That one has its turn now; else its red check held the landing for six hours (1 Jan 2027, #2222).
                after, started, now = 0, None, verdict(runs, check)
                if red and now == "passed":
                    now = "pending"
                print(f"{check}: GitHub lost the older run on {sha[:9]}; the newest one counts")
            elif lost and tries < 2:
                since, tries = clock(), tries + 1
                rerun_whole(started)
                print(f"{check}: the run started on {sha[:9]} never came; started again")
        except (OSError, ValueError, KeyError, subprocess.TimeoutExpired) as e:
            print(f"{check}: could not ask GitHub: {e}", file=sys.stderr)
            now = "failed" if refused >= REFUSALS else "pending"
        if now != "pending" or not wait or clock() - start > LONGEST:
            print(f"{check}: {now} on {sha[:9]}")
            return {"passed": 0, "failed": 1, "pending": 2}[now]
        sleep(pause(started, clock() - since))


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
