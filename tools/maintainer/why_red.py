#!/usr/bin/env python3
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Why a commit is not green, in one line: each red check with the first reason it gave.

    python3 -B tools/maintainer/why_red.py SHA

land-pr.sh ends a refused landing with this line, and land-queue.py hands it on, so a pull request never waits for a
reason that only the log of a check holds (MISTAKES: a-landing-was-refused-without-the-reason).
"""
import sys
if __name__ == "__main__":  # no file beside this one can stand in for a standard module, with python3 -I or without
    HERE = __file__.rpartition("/")[0] or "."
    sys.path = [p for p in sys.path if p != HERE] + [HERE]
import json
import subprocess
import sys

import ci_ok

LONGEST = 240  # characters of one reason
SAYS_NOTHING = "Process completed with exit code"


def red(runs):
    """The red checks of a commit, by name: only the newest run of each counts."""
    last = {}
    for run in sorted(runs, key=lambda r: r["id"]):
        if run["app"]["id"] == ci_ok.ACTIONS:
            last[run["name"]] = run
    return [run for _, run in sorted(last.items()) if run["conclusion"] == "failure"]


def reason(notes):
    """The first thing a check said of its failure, on one line and cut short, or ""."""
    for note in notes:
        if note["annotation_level"] == "failure" and not note["message"].startswith(SAYS_NOTHING):
            said = " ".join(note["message"].split())
            return said if len(said) <= LONGEST else said[:LONGEST - 3] + "..."
    return ""


def pages(path):
    out = ci_ok.gh("--paginate", "--slurp", f"repos/{ci_ok.REPO}/{path}?per_page=100")
    return json.loads(out)


def line(sha, ask=pages):
    said = {}
    for run in red([run for page in ask(f"commits/{sha}/check-runs") for run in page["check_runs"]]):
        why = reason([note for page in ask(f"check-runs/{run['id']}/annotations") for note in page])
        said.setdefault(why, []).append(run["name"])
    return "; ".join(", ".join(names) + (why and f": {why}") for why, names in said.items()) or "no check is red; one has not ended"


if __name__ == "__main__":
    try:
        print(line(sys.argv[1]))
    except (OSError, ValueError, KeyError, subprocess.TimeoutExpired) as error:
        print(f"the reason could not be read: {error}")
