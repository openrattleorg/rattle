#!/usr/bin/env python3
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Which workflow runs at a pull request's newest commit hold its merge.

ci-ok answers for the jobs of its own workflow, antt.yml, and for no others. So a pull request could land while the
programs or the proofs of another workflow were red (MISTAKES: landed-beside-a-red-run). This owns the answer for every
other workflow that a pull request starts. Each of its jobs counts as its newest run at that commit left it:

  red         it failed, or was cut off on its machine. It holds until it has passed at this commit: started again, or in
              a run that a maintainer started by hand
  going       it runs, waits for a machine, or waits for a maintainer to let a first pull request run. The merge waits
  no machine  it was cancelled before a machine took it, or it waits for a Mac. Nothing of the code failed, so it holds
              nothing, and it is named

ADVISORY jobs report and hold nothing. A workflow that no pull request started at the commit is not asked for.
The landing gate is required for AnTT code and for the landing workflow itself; a skipped landing job waiting for the
pump is still going, not passed.

trusted_base.py, a required check, asks this, so it holds for every way of merging: the merge bot, the button on GitHub, and
land-pr.sh, which first waits here. trusted-base often runs before the others have ended. ci_slots.py pump then starts it
again when this answer has changed.

Usage: red_runs.py REPO HEAD_SHA [--wait] [--landing-paths FILE]
       (exit 0: free, 1: red, 2: not readable, 3: still going)
"""
import sys
if __name__ == "__main__":  # no file beside this one can stand in for a standard module, with python3 -I or without
    HERE = __file__.rpartition("/")[0] or "."
    sys.path = [p for p in sys.path if p != HERE] + [HERE]
import os
import subprocess
import sys
import time

import review_hold

REQUIRED = ("antt.yml", "trusted-base.yml")  # their own checks, ci-ok and trusted-base, are what a merge asks for
EVENTS = ("pull_request", "workflow_dispatch")
PASSING = {"success", "skipped", "neutral"}
# Jobs that report but do not gate, exactly as ci-ok treats them: the Windows lanes are known red until #16.
ADVISORY = {"release build (Windows x86-64)", "release build (Windows arm64)"}
LANDING_FILE = "landing.yml"
LANDING = "devloop --landing (Linux x86-64)"
RED, GOING, NO_MACHINE = "red", "going", "no machine"
EVERY = int(os.environ.get("CI_OK_EVERY", "60"))  # seconds between two questions, as in ci_ok.py
LONGEST = 6 * 3600


def file_of(run):
    """The workflow's file name. A run that was started by hand can have "@BRANCH" after the path."""
    return run["path"].split("@")[0].rsplit("/", 1)[-1]


def had_a_machine(job):
    """Whether a machine took this job. One that was cancelled without says nothing about the code."""
    return bool(job.get("runner_name") or job.get("steps"))


def waits_for_a_mac(job):
    """It uses none of our Linux machines, and no merge waits for it, however long GitHub has no Mac."""
    return job.get("status") == "queued" and any(label.startswith("macos") for label in job.get("labels") or [])


def says(job):
    """RED, GOING, NO_MACHINE, or None for a job that holds nothing."""
    if job.get("name") in ADVISORY:
        return None
    if job["status"] != "completed":
        return NO_MACHINE if waits_for_a_mac(job) else GOING
    if job["conclusion"] in PASSING:
        return None
    if job["conclusion"] == "action_required":
        return GOING
    return NO_MACHINE if job["conclusion"] == "cancelled" and not had_a_machine(job) else RED


def needs_landing(paths):
    """Whether a change needs the full AnTT landing gate.

    The same paths as the gate workflow and the merge bot: AnTT code,
    excluding its documentation and Markdown, and the gate workflow itself.
    """
    return any((path.startswith("antt/") and not path.startswith("antt/docs/") and not path.endswith(".md"))
               or path == f".github/workflows/{LANDING_FILE}" for path in paths)


def newest_jobs(runs, jobs_of):
    """The newest run of each job, from one workflow's runs. A job that a run skipped is still as the run before left it."""
    last = {}
    for run in sorted(runs, key=lambda r: (r["run_started_at"], r["id"])):
        jobs = jobs_of(run)
        last.pop(None, None)
        for job in jobs:
            # Nor does a run that found no machine take back what an earlier one said.
            if job["conclusion"] != "skipped" and not (says(job) == NO_MACHINE and job["name"] in last):
                last[job["name"]] = job
        # A run without a job, or one that will start more of them, speaks for itself.
        if run["conclusion"] != "skipped" and all(job["status"] == "completed" for job in jobs) \
                and (not jobs or run["status"] != "completed"):
            last[None] = run
    return last.values()


def at_commit(repo, head, ask=review_hold.pages, require_landing=None):
    """{RED: lines, GOING: lines, NO_MACHINE: lines} for the other workflows that a pull request started at head.

    require_landing None asks for the gate when a landing run exists, so callers that only have the head need no file
    read. trusted_base.py passes True or False from the changed files, which also covers the moment before the landing
    run exists.
    """
    def jobs_of(run):
        return [job for page in ask(f"repos/{repo}/actions/runs/{run['id']}/jobs?per_page=100") for job in page["jobs"]]

    workflows = {}
    for page in ask(f"repos/{repo}/actions/runs?head_sha={head}&per_page=100"):
        for run in page["workflow_runs"]:
            if run["event"] in EVENTS and file_of(run) not in REQUIRED:
                workflows.setdefault(file_of(run), []).append(run)
    landing_runs = workflows.pop(LANDING_FILE, [])
    if require_landing is None:
        require_landing = bool(landing_runs)
    found = {RED: [], GOING: [], NO_MACHINE: []}
    for name, runs in sorted(workflows.items()):
        if all(run["event"] != "pull_request" for run in runs) or all(run["conclusion"] in PASSING for run in runs):
            continue
        for job in newest_jobs(runs, jobs_of):
            if said := says(job):
                found[said].append(f"{said}: {name}, {job['name']}: {job['html_url']}")
    if require_landing:
        last = list(newest_jobs(landing_runs, jobs_of))
        gate = [job for job in last if job["name"] == LANDING]
        if not gate:
            found[GOING].append(f"going: {LANDING_FILE}, {LANDING}: the gate has not passed yet")
        for job in last:
            said = says(job)
            if job.get("name") == LANDING and job.get("status") == "completed" \
                    and job.get("conclusion") != "success":
                said = said or GOING
            if said == NO_MACHINE:
                said = GOING
            if said:
                found[said].append(f"{said}: {LANDING_FILE}, {job['name']}: {job['html_url']}")
    return found


def main(argv, ask=review_hold.pages, sleep=time.sleep, clock=time.monotonic, require_landing=None):
    wait, words = "--wait" in argv, [word for word in argv if word != "--wait"]
    if "--landing-paths" in words:
        at = words.index("--landing-paths")
        if at + 1 >= len(words):
            print(__doc__, file=sys.stderr)
            return 2
        try:
            with open(words[at + 1], "rb") as handle:
                raw = handle.read()
        except OSError as error:
            print(f"red-runs: the landing paths could not be read, so it is not free: {error!r}")
            return 2
        require_landing = needs_landing(p.decode("utf-8", "surrogateescape") for p in raw.split(b"\0") if p)
        words = words[:at] + words[at + 2:]
    if len(words) != 2:
        print(__doc__, file=sys.stderr)
        return 2
    start = clock()
    while True:
        try:
            found = at_commit(*words, ask, require_landing=require_landing)
            code = 1 if found[RED] else 3 if found[GOING] else 0
        except (subprocess.CalledProcessError, ValueError, KeyError, TypeError) as error:
            print(f"red-runs: the runs at {words[1][:9]} could not be read, so it is not free: {error!r}")
            found, code = {}, 2
        if code in (0, 1) or not wait or clock() - start > LONGEST:
            for line in (line for lines in found.values() for line in lines):
                print(line)
            return code
        sleep(EVERY)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
