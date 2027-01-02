#!/usr/bin/env python3
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Print the pull requests that pass their checks and wait for a review, as one short Discord message.

    python3 -B tools/maintainer/review-list.py                 # print the list
    python3 -B tools/maintainer/review-list.py --state FILE    # print nothing if it is the same list as last time

It only reads, with `gh`, and prints. Whoever posts the text turns pings off:
titles are escaped, but only the sender can keep a name in one from notifying.

A pull request is on the list when it is no draft, has no conflict, its newest
ci-ok is green and no person's approval or request for changes stands. The
oldest come first. FILE remembers the last list, so that the ones it left out
come first the next time. It is written before the text is posted: if posting
fails, delete FILE to get the text again.

It exits with 1, and prints nothing on standard output, when GitHub can't be read.
"""
import argparse
import datetime
import json
import os
import pathlib
import re
import subprocess
import sys
import time

REPO = "openrattleorg/rattle"
HEADING = "**Ready for a review** (checks pass, nobody has reviewed yet)"
LIMIT = 2000  # Discord refuses a longer message
FIELDS = "number,title,author,isDraft,createdAt,additions,deletions,mergeable,latestReviews,statusCheckRollup"
BOTS = {"coderabbitai", "copilot-pull-request-reviewer"}  # gh gives these without "[bot]"


def pulls(repo):
    out = subprocess.run(["gh", "pr", "list", "-R", repo, "--state", "open", "--limit", "500", "--json", FIELDS],
                         capture_output=True, text=True, timeout=120, check=True).stdout
    return json.loads(out)


def settled(repo, tries=4, pause=10):
    """The open pull requests, asked again while GitHub is still working out whether a ready one conflicts.

    It starts on that only when somebody asks, so the first answer of the day says UNKNOWN for many."""
    for left in reversed(range(tries)):
        found = pulls(repo)
        if not left or not any(waits(p) and p["mergeable"] == "UNKNOWN" for p in found):
            return found
        time.sleep(pause)


def is_bot(login):
    return login.lower().endswith("[bot]") or login.lower() in BOTS


def waits(pull):
    """Whether this pull request is ready and has no person's verdict yet."""
    if pull["isDraft"] or pull["mergeable"] == "CONFLICTING":
        return False
    runs = [c for c in pull["statusCheckRollup"] or [] if c.get("name") == "ci-ok"]
    if not runs or max(runs, key=lambda c: c.get("startedAt") or "").get("conclusion") != "SUCCESS":
        return False
    return not any(r["state"] in ("APPROVED", "CHANGES_REQUESTED") and not is_bot((r.get("author") or {}).get("login", ""))
                   for r in pull["latestReviews"] or [])


def plain(title):
    """A title as Discord shows it literally: no formatting, no link."""
    short = " ".join(title.split())[:80]
    return re.sub(r"([\\*_~`|>\[\]()#@<]|:(?=//))", r"\\\1", short)


def line(pull, repo, now):
    days = max(0, (now - datetime.datetime.fromisoformat(pull["createdAt"].replace("Z", "+00:00"))).days)
    author = plain((pull.get("author") or {}).get("login") or "ghost")
    return (f"[#{pull['number']}](<https://github.com/{repo}/pull/{pull['number']}>) {plain(pull['title'])} "
            f"({author}, +{pull['additions']}/-{pull['deletions']}, {days} day{'' if days == 1 else 's'})")


def message(ready, repo, most, now):
    """The text, and the numbers of the pull requests that fit into it."""
    lines = [line(p, repo, now) for p in ready[:most]]
    while True:
        left = len(ready) - len(lines)
        text = "\n".join([HEADING, *lines, *([f"and {left} more: <https://github.com/{repo}/pulls>"] if left else [])])
        if len(text) <= LIMIT or not lines:
            return text, [p["number"] for p in ready[:len(lines)]]
        lines.pop()


def remembered(path):
    """The last list and which of it was shown; empty when there is no such file or it is damaged."""
    try:
        old = json.loads(path.read_text(encoding="utf-8"))
        return set(old["ready"]), set(old["shown"])
    except (OSError, ValueError, KeyError, TypeError):
        return set(), set()


def main(argv=None, now=None):
    parser = argparse.ArgumentParser(description=__doc__.split("\n", 1)[0])
    parser.add_argument("--repo", default=REPO)
    parser.add_argument("--max", type=int, default=8, help="how many to name (8)")
    parser.add_argument("--state", type=pathlib.Path, help="the file that remembers the last list")
    args = parser.parse_args(argv)
    if args.max < 1:
        parser.error("--max is at least 1")
    try:
        ready = [p for p in settled(args.repo) if waits(p)]
    except (OSError, ValueError, subprocess.SubprocessError) as error:
        print(f"review-list: can't read the pull requests: {type(error).__name__}", file=sys.stderr)
        return 1
    before, shown = remembered(args.state) if args.state else (set(), set())
    numbers = {p["number"] for p in ready}
    if not ready or numbers == before:
        return 0
    ready.sort(key=lambda p: (p["number"] in shown, p["createdAt"]))
    text, named = message(ready, args.repo, args.max, now or datetime.datetime.now(datetime.timezone.utc))
    if args.state:
        new = args.state.with_name(args.state.name + ".new")
        new.write_text(json.dumps({"ready": sorted(numbers), "shown": named}), encoding="utf-8")
        os.replace(new, args.state)
    print(text)
    return 0


if __name__ == "__main__":
    sys.exit(main())
