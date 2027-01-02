#!/usr/bin/env python3
"""Check that every workflow job has a time limit and every workflow a
concurrency group.

A job without `timeout-minutes` runs for GitHub's default of six hours when
it hangs, holding a runner the whole time. A workflow without a
`concurrency` group, at the top or on every job, can run twice at once and
race itself. A job that calls a reusable workflow (`uses:`) takes its limit
from that workflow, so it is skipped.

Reads the workflow files as text, by indentation, so it needs no YAML
library: jobs sit at two spaces under `jobs:`, their keys at four.
"""
import argparse
import re
import sys
from pathlib import Path

import subjects

ROOT = Path(__file__).resolve().parents[2]
TOP_KEY = re.compile(r"([A-Za-z0-9_-]+):")
JOB = re.compile(r"  ([A-Za-z0-9_-]+):\s*(?:#.*)?")
JOB_KEY = re.compile(r"    ([A-Za-z0-9_-]+):")


def jobs(text):
    """Map each job name to the set of its own keys."""
    found = {}
    current = None
    in_jobs = False
    for line in text.splitlines():
        top = TOP_KEY.match(line)
        if top:
            in_jobs = top.group(1) == "jobs"
            current = None
            continue
        if not in_jobs:
            continue
        job = JOB.fullmatch(line)
        if job:
            current = found.setdefault(job.group(1), set())
            continue
        key = JOB_KEY.match(line)
        if key and current is not None:
            current.add(key.group(1))
    return found


def top_keys(text):
    return {m.group(1) for line in text.splitlines() if (m := TOP_KEY.match(line))}


def problems(name, text):
    out = []
    found = jobs(text)
    if not found:
        out.append(f"{name}: no jobs found under `jobs:`")
    for job, keys in found.items():
        if "uses" not in keys and "timeout-minutes" not in keys:
            out.append(f"{name}: job `{job}` has no timeout-minutes")
    if "concurrency" not in top_keys(text) and not all(
        "concurrency" in keys for keys in found.values()
    ):
        out.append(f"{name}: no concurrency group, at the top or on every job")
    return out


def triggers(text):
    """The event names under the workflow's top-level `on:`."""
    found, inside = set(), False
    for line in text.splitlines():
        top = TOP_KEY.match(line)
        if top:
            inside = top.group(1) == "on"
            continue
        if inside and (m := re.match(r"  ([A-Za-z_]+):", line)):
            found.add(m.group(1))
    return found


# The workflows of code scanning, and the languages that each one scans. Rust has its own, since its scan takes
# the longest and most pushes change none of it.
CODEQL = {"codeql.yml": {"actions", "javascript-typescript", "python"}, "codeql-rust.yml": {"rust"}}


def codeql_problems(root):
    """Code scanning lives in the repo, never in GitHub's default setup.

    Default setup scanned every pull request ref in eight languages and
    queued runs no API could cancel. Each file of CODEQL must exist, run on
    main and a schedule, never on a pull request, and scan its languages.
    """
    out = []
    for name, languages in CODEQL.items():
        path = root / ".github" / "workflows" / name
        if not path.exists():
            out.append(f"{name}: missing; code scanning must be a workflow in the repo")
            continue
        text = path.read_text()
        events = triggers(text)
        for event in ("pull_request", "pull_request_target"):
            if event in events:
                out.append(f"{name}: runs on {event}; scan main and a schedule only")
        if not {"push", "schedule"} <= events:
            out.append(f"{name}: must run on push to main and on a schedule")
        scanned = re.search(r"^ +language: \[(.*)\]$", text, re.M)
        if not scanned or set(scanned[1].split(", ")) != languages:
            out.append(f"{name}: must scan {', '.join(sorted(languages))}, in its line language: [...]")
    return out


STEP = re.compile(r"      - ")
GATE = re.compile(r"python3 (?:-B )?\.github/scripts/([a-z_]+\.py)")
EVEN_AFTER_A_FAILURE = re.compile(r"        if: .*(?:!cancelled\(\)|always\(\))")


def steps(text):
    """The steps of a workflow, each as its own lines (steps sit at six spaces)."""
    found = []
    for line in text.splitlines():
        if STEP.match(line):
            found.append([line])
        elif found and (line.startswith("        ") or not line.strip()):
            found[-1].append(line)
        elif found and line.strip():
            found.append([])  # a line that is no step's ends the list of steps
    return ["\n".join(s) for s in found if s]


def judges_problems(name, text):
    """Each gate of a job that judges a pull request gives its own verdict.

    trusted-base.yml runs three gates in one job. A step runs only while
    every step before it passed, unless it says otherwise. So when the first
    gate failed, as it does for every pull request that touches an owner's
    path, the scan for keys did not run at all, and the red check hid that.
    Every gate after the first must run whatever the ones before it said.
    """
    out = []
    seen = False
    for step in steps(text):
        gate = GATE.search(step)
        if not gate:
            continue
        if seen and not any(EVEN_AFTER_A_FAILURE.match(line) for line in step.splitlines()):
            out.append(f"{name}: the step that runs {gate.group(1)} is skipped when an earlier gate "
                       "fails; give it `if: ${{ !cancelled() }}`")
        seen = True
    return out


JUDGES = ("trusted-base.yml",)
SCAN = "no_secrets.py"


def check(root):
    out = codeql_problems(root)
    for name in JUDGES:
        path = root / ".github" / "workflows" / name
        if not path.exists():
            continue  # a tree made for another test
        text = path.read_text()
        out += judges_problems(name, text)
        if not any((g := GATE.search(s)) and g.group(1) == SCAN for s in steps(text)):
            out.append(f"{name}: no step runs {SCAN}; every pull request is scanned for keys here")
    for path in workflows(root):
        out += problems(path.name, path.read_text())
    return out


def workflows(root):
    return sorted((root / ".github" / "workflows").glob("*.y*ml"))


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--check", action="store_true", help="exit 1 on any problem")
    ap.parse_args()
    subjects.some("workflow limits", "workflows (.github/workflows/*.yml)", workflows(ROOT))
    out = check(ROOT)
    for line in out:
        print(line, file=sys.stderr)
    if out:
        return 1
    print("workflow limits: every job has a time limit, every workflow a concurrency group")
    return 0


if __name__ == "__main__":
    sys.exit(main())
