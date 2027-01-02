#!/usr/bin/env python3
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""One place for each part of the plan, and a check that they do not drift.

  What to build      an issue
  Is it done         its row in FUNCTIONALITY-CHECKLIST.yaml
  Who works on it    the issue's assignee and its `claimed` label
  In what order      PLAN.yaml, top to bottom
  Far ahead          ROADMAP.yaml (targets and tiers; it holds no order of
                     current work)
  Chores             TODO.yaml (work with no feature row; each names its issue)

  plan.py --check                  what the files alone can show
  plan.py --check --issues FILE    also: nothing points at a closed issue.
                                   FILE is `gh issue list --state all --limit
                                   20000 --json number,state`
  PR_BODY=... plan.py --check      also: an issue this pull request closes
                                   ("Closes #12") is left behind by nothing
  plan.py --check --commits RANGE  the same for the messages of its commits:
                                   GitHub closes the issues they name as well

What it refuses:
  - a PLAN.yaml goal without an issue number, or an issue named twice there
  - an order of current work in ROADMAP.yaml (a section whose name starts with
    "now"): on 22 Dec 2026 it named two closed issues and disagreed with
    PLAN.yaml and with the "Start here" issue
  - a TODO.yaml item that names no issue (#N) in its task
  - an open ("No") checklist row, a PLAN.yaml goal, a TODO.yaml item or a
    waiting ruling in OPTIMIZE.yaml that points at an issue which is closed, or which this pull request closes.
    Thirteen open rows pointed at closed issues on 22 Dec 2026: the work was
    done or dropped, the issue was closed, and the row still said "No"
  - with --issues: a goal, an open row or a waiting ruling that points at a
    number which is no issue of ours (a pull request's, or a slip)
  - with --issues: a sentence in a document or a workflow's comment that says
    something is not done yet, and gives as its reason an issue that is closed
  - with --tags FILE (one tag a line): an entry of RELEASE_NOTES.yaml for a
    tag that does not exist, or a tag with no entry
  - with --probed WORDS: a TODO.yaml item whose own done_when command passes, so
    the work is done and the row is left over. WORDS is what plan.py --probes
    prints. That one runs those commands: only on main, and in a job with no token

Standard library only.
"""

from __future__ import annotations

import argparse
import json
import os
import re
import signal
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import functionality_checklist  # noqa: E402
import project_yaml  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
CLOSING = re.compile(r"(?i)\b(?:close[sd]?|fix(?:e[sd])?|resolve[sd]?)\s*:?\s+((?:openrattleorg/rattle)?#\d+(?:\s*(?:,|and)\s*(?:openrattleorg/rattle)?#\d+)*)")
NUMBER = re.compile(r"#(\d+)")
# Words that say something is still to come. "Issue: #12" stays true when the issue closes; "Tracking: #12" does not.
NOT_YET = re.compile(r"(?i)\bnot? (?:[^.;]* )?yet\b|\buntil\b|\btracking:|\btracked (?:in|by|as|#)|\bpending\b|\bwhen it lands\b|(?<!nobody )\bwaits for\b")
# "#12", "openrattleorg/rattle#12" and a link to our issue 12; upstream-owner/repo#12 is another repository's.
OUR_ISSUE = re.compile(r"(?:(?<![\w/])(?:openrattleorg/rattle)?#|github\.com/openrattleorg/rattle/issues/)(\d+)")
OTHER_LINK = re.compile(r"\[[^\]]*\]\(https://github\.com/(?!openrattleorg/rattle/)[^)]*\)")
PROBE_SECONDS = 60
ISSUES_READ = 20000  # as many as the snapshot asks for; one that is full may lack the oldest
# Folders with their own history or somebody else's words, and lists whose rows are read by their fields.
NO_PROSE = ("rattle/", "antt/", "x86-model/", "reviews/", "third_party/", "fork-changes/", "rfcs/", "docs/templates/",
            "MISTAKES.yaml", "FORK-CHANGES.yaml", "HIGHER-MODEL-OPINION.yaml", "OPTIMIZE.yaml", "PLAN.yaml", "TODO.yaml",
            functionality_checklist.NAME)


def plan_goals(text: str) -> list[tuple[int | None, str]]:
    """(issue, goal) of each PLAN.yaml goal, in the file's order."""
    goals: list[tuple[int | None, str]] = []
    inside = False
    for line in text.splitlines():
        if not line.startswith(" ") and line.strip():
            inside = line.startswith("goals:")
            continue
        if not inside:
            continue
        stripped = line.strip()
        if stripped.startswith("- "):
            goals.append((None, ""))
            stripped = stripped[2:]
        if not goals:
            continue
        key, _, value = stripped.partition(":")
        issue, goal = goals[-1]
        if key == "issue":
            goals[-1] = (int(value) if value.strip().isdigit() else None, goal)
        elif key == "goal":
            goals[-1] = (issue, value.strip())
    return goals


def todo_items(text: str) -> list[tuple[str, list[int]]]:
    """(id, issues named in its task) of each TODO.yaml item."""
    items: list[tuple[str, list[int]]] = []
    for block in re.split(r"(?m)^- id:", text)[1:]:
        name = block.splitlines()[0].strip()
        task = re.search(r"(?ms)^  task:(.*?)(?=^  \w+:|\Z)", block)
        items.append((name, [int(n) for n in NUMBER.findall(task[1] if task else "")]))
    return items


def roadmap_orders(text: str) -> list[str]:
    """Sections of ROADMAP.yaml that set an order of current work."""
    return re.findall(r"(?m)^  (now[\w-]*):", text)


def closes(body: str) -> set[int]:
    """Issues that a pull request's description or a commit's message closes with a GitHub keyword."""
    found: set[int] = set()
    for group in CLOSING.findall(body or ""):
        found.update(int(n) for n in NUMBER.findall(group))
    return found


def messages(commits: str, root: Path = ROOT) -> str:
    """The messages of a range of commits."""
    return subprocess.run(["git", "log", "--format=%B", commits, "--"], cwd=root, check=True, capture_output=True, text=True).stdout


def pointers(root: Path) -> list[tuple[str, int]]:
    """(what points, issue) for every open row, goal and chore."""
    out: list[tuple[str, int]] = []
    for issue, goal in plan_goals((root / "PLAN.yaml").read_text()):
        if issue is not None:
            out.append((f"PLAN.yaml goal {goal[:50]!r}", issue))
    for name, issues in todo_items((root / "TODO.yaml").read_text()):
        out.extend((f"TODO.yaml item {name}", n) for n in issues)
    _, rows = functionality_checklist.parse((root / functionality_checklist.NAME).read_text())
    for row in rows:
        if row.get("openrattle") == "No" and isinstance(row.get("issue"), int):
            out.append((f"{functionality_checklist.NAME} open row {row.get('id')}", row["issue"]))
    if (root / "OPTIMIZE.yaml").is_file():
        for ruling in load(root, "OPTIMIZE.yaml").get("rulings") or []:
            for finding in ruling.get("findings") or []:
                if finding.get("status") == "pending-implementation" and str(finding.get("issue")).isdigit():
                    out.append((f"OPTIMIZE.yaml waiting ruling {finding.get('id')}", int(finding["issue"])))
    return out


def load(root: Path, name: str) -> dict:
    return project_yaml.checker().load((root / name).read_text(encoding="utf-8"), name)


def sentences(name: str, text: str) -> list[str]:
    """The sentences and table cells of a document, or of a workflow's comments, each on one line."""
    if name.startswith(".github/workflows/"):
        text = "\n".join(line.strip().lstrip("#") if line.strip().startswith("#") else "" for line in text.splitlines())
    text = re.sub(r"(?ms)^```.*?^```", "", text)
    blocks = re.split(r"\n\s*\n|\n(?=\s*[-*|] )", text)
    return [" ".join(s.split()) for b in blocks for s in re.split(r"(?<=[.!?;])\s+| \| ", b) if s.strip()]


def prose_problems(root: Path, closed: set[int], tracked: list[str]) -> list[str]:
    """Each sentence that says "not yet" because of an issue that is closed."""
    out: list[str] = []
    for name in tracked:
        document = name.endswith(".md") or name.startswith(".github/workflows/") or ("/" not in name and name.endswith(".yaml"))
        if not document or name.startswith(NO_PROSE):
            continue
        for sentence in sentences(name, (root / name).read_text(encoding="utf-8")):
            gone = sorted({int(n) for n in OUR_ISSUE.findall(OTHER_LINK.sub("", sentence))} & closed) if NOT_YET.search(sentence) else []
            if gone:
                out.append(f"{name}: {sentence[:160]!r} waits on {', '.join(f'#{n}' for n in gone)}, which is closed: say what is true now")
    return out


def tag_problems(root: Path, tags: set[str]) -> list[str]:
    """RELEASE_NOTES.yaml has one entry for each tag, and no other."""
    noted = set(load(root, "RELEASE_NOTES.yaml").get("body") or {})
    return ([f"RELEASE_NOTES.yaml: {t} is no tag of this repository" for t in sorted(noted - tags)]
            + [f"RELEASE_NOTES.yaml: the tag {t} has no entry" for t in sorted(tags - noted)])


def probe(root: Path) -> str:
    """Runs the done_when command of each TODO.yaml item: "done:ID" for one that passes, "slow:ID" for one that does
    not end in time, and "ran" as the last word. The commands are text that a maintainer may write, so this runs where
    no token is, and what it prints is only believed for the items that left_over() finds in TODO.yaml itself."""
    said: list[str] = []
    for item in load(root, "TODO.yaml").get("items") or []:
        command = (item.get("done_when") or {}).get("command")
        if not command:
            continue
        ran = subprocess.Popen(["bash", "-c", command], cwd=root, stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL,
                               stderr=subprocess.DEVNULL, start_new_session=True)
        try:
            if ran.wait(timeout=PROBE_SECONDS) == 0:
                said.append(f"done:{item.get('id')}")
        except subprocess.TimeoutExpired:
            said.append(f"slow:{item.get('id')}")
        try:  # with what it started, which could still change the files that the next one reads
            os.killpg(ran.pid, signal.SIGKILL)
        except ProcessLookupError:
            pass
        ran.wait()
    return " ".join(said + ["ran"])


def left_over(root: Path, said: str) -> list[str]:
    """What the words of probe() say of the items of TODO.yaml."""
    # The reader joins the lines of a block with spaces, which makes another command of it.
    if re.search(r"(?m)^\s+command:\s*[|>]", (root / "TODO.yaml").read_text(encoding="utf-8")):
        return ["TODO.yaml: a done_when command is a block of lines: write it on one line"]
    words, out = said.split(), []
    for item in load(root, "TODO.yaml").get("items") or []:
        name = item.get("id")
        if f"done:{name}" in words:
            out.append(f"TODO.yaml: item {name} is done, its done_when command passes: delete the row")
        elif f"slow:{name}" in words:
            out.append(f"TODO.yaml: item {name}: its done_when command did not end in {PROBE_SECONDS} seconds: make it shorter")
    return out if words[-1:] == ["ran"] else out + ["TODO.yaml: the done_when commands did not all run: see the job probes"]


def problems(root: Path, closed: set[int] = frozenset(), closing: set[int] = frozenset(),
             known: set[int] | None = None) -> list[str]:
    out: list[str] = []
    goals = plan_goals((root / "PLAN.yaml").read_text())
    if not goals:
        out.append("PLAN.yaml: no goals; it is the one place that orders current work")
    seen: set[int] = set()
    for issue, goal in goals:
        if issue is None:
            out.append(f"PLAN.yaml: goal {goal[:50]!r} names no issue number")
        elif issue in seen:
            out.append(f"PLAN.yaml: issue #{issue} is named twice")
        else:
            seen.add(issue)
    for section in roadmap_orders((root / "ROADMAP.yaml").read_text()):
        out.append(f"ROADMAP.yaml: section {section} orders current work; the order is PLAN.yaml alone")
    for name, issues in todo_items((root / "TODO.yaml").read_text()):
        if not issues:
            out.append(f"TODO.yaml: item {name} names no issue (#N) in its task")
    for what, issue in pointers(root):
        if issue in closed:
            out.append(f"{what} points at #{issue}, which is closed: finish the row, or point it at the open issue that holds the rest")
        elif known is not None and issue not in known and not what.startswith("TODO.yaml"):  # a chore may name a pull request
            out.append(f"{what} points at #{issue}, which is no issue of this repository: name the open issue that holds the work")
        elif issue in closing:
            out.append(f"{what} points at #{issue}, which this pull request closes, in its text or in a commit's message: settle it in the same pull request, or do not close the issue")
    return out


def main(argv: list[str]) -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--check", action="store_true")
    ap.add_argument("--issues", help="JSON list of {number, state} for every issue")
    ap.add_argument("--commits", help="git rev range of the change, whose messages may close issues")
    ap.add_argument("--tags", help="file with the name of each tag, one a line")
    ap.add_argument("--probes", action="store_true", help="run each done_when command of TODO.yaml and print which pass, and nothing else")
    ap.add_argument("--probed", help="what --probes printed")
    args = ap.parse_args(argv)
    if args.check == args.probes:
        ap.error("give one of --check and --probes")
    if args.probes:
        print(probe(ROOT))
        return 0
    closed: set[int] = set()
    known: set[int] | None = None
    if args.issues:
        rows = json.loads(Path(args.issues).read_text())
        closed = {i["number"] for i in rows if i["state"].upper() == "CLOSED"}
        known = {i["number"] for i in rows} if len(rows) < ISSUES_READ else None
    closing = closes(os.environ.get("PR_BODY", "")) | closes(messages(args.commits) if args.commits else "")
    found = problems(ROOT, closed, closing, known)
    if closed:
        listed = subprocess.run(["git", "ls-files", "-z"], cwd=ROOT, check=True, capture_output=True, text=True).stdout
        found += prose_problems(ROOT, closed, [p for p in listed.split("\0") if p])
    if args.tags:
        found += tag_problems(ROOT, set(Path(args.tags).read_text().split()))
    if args.probed is not None:
        found += left_over(ROOT, args.probed)
    for p in found:
        print(f"plan: {p}", file=sys.stderr)
    if found:
        return 1
    print(f"plan: {len(pointers(ROOT))} open rows, goals and chores, each on an issue" + (" that is open" if args.issues else ""))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
