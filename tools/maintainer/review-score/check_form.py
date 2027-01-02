#!/usr/bin/env python3
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Checks the form of a review against .github/REVIEW.md. It judges no content and uses no model.

    check_form.py review.md --info pull.json     # {"head": sha, "files": {path: lines}, "main_files": {path: lines}}
    check_form.py review.md --pr 1893            # asks GitHub instead (GET only: the head, and each file a finding names)

Exit code: 0 the form is right, 1 it is not, 2 the check could not run.
"""
import argparse
import hashlib
import itertools
import json
import os
import re
import subprocess
import sys
from collections import namedtuple
from urllib.parse import quote

CHECKED, BLOCKS, OTHER, NOT_LOOKED = (
    "### What was checked", "### Blocks the merge", "### Doesn't block", "### Not looked at")
SECTIONS = (CHECKED, BLOCKS, OTHER, NOT_LOOKED)
COMMIT = re.compile(r"\*\*Commit:\*\* `([0-9a-f]{40})`")
FINDING = re.compile(r"- `(?:(?P<description>description)|(?P<main>main:)?(?P<file>[^`:]+):(?P<line>[0-9]+))`: (?P<text>.*)")
MIN_WORDS = 4  # fewer can't say what goes wrong and with which input

Finding = namedtuple("Finding", "section side file line text")  # side: head, main or description
Review = namedtuple("Review", "commit findings problems")


def without_comments(line, rest):
    """The line without its HTML comments, and whether one is still open at its end. As on GitHub, `<!--` in code
    marks is text, and so is one inside a line that nothing closes before the next empty line (`rest`)."""
    shown, at = "", 0
    while at < len(line):
        marks = re.match(r"`+", line[at:])
        if marks:
            end = re.search(rf"(?<!`){marks[0]}(?!`)", line[at + len(marks[0]):])
            stop = at + len(marks[0]) + (end.end() if end else 0)
        elif line.startswith("<!--", at):
            end = line.find("-->", at + 4)
            if end >= 0:
                at = end + 3
                continue
            if not line[:at].strip() or "-->" in rest:
                return shown, True
            stop = at + 4
        else:
            stop = at + 1
        shown += line[at:stop]
        at = stop
    return shown, False


def visible(text):
    """The lines that a reader of the comment sees as text: no HTML comments, no code blocks."""
    lines, fence, hidden = [], None, False
    given = text.replace("\r\n", "\n").split("\n")
    for number, line in enumerate(given):
        if hidden:
            before, end, line = line.partition("-->")
            if not end:
                continue
            hidden = False
        mark = re.match(r" {0,3}(`{3,}|~{3,})", line)
        if fence:
            if mark and mark[1].startswith(fence) and not line.strip().strip(fence[0]):
                fence = None
        elif mark:
            fence = mark[1]
        else:
            rest = "\n".join(itertools.takewhile(str.strip, itertools.islice(given, number + 1, None)))
            line, hidden = without_comments(line, rest)
            lines.append(line.rstrip())
    return lines


def parse(text):
    """Reads a review. What is wrong with its form goes into `problems`."""
    lines, problems, findings = visible(text), [], []
    places = []
    for wanted in ("## Review", "**Commit:**", *SECTIONS):
        at = [i for i, line in enumerate(lines)
              if line == wanted or wanted == "**Commit:**" and line.startswith(wanted)]
        if len(at) != 1:
            problems.append(f"`{wanted}` is there {len(at)} times instead of once")
        places.append(at[0] if len(at) == 1 else None)
    if None in places:
        return Review(None, [], problems)
    if places != sorted(places):
        return Review(None, [], problems + ["the fixed lines are not in the order of the guide"])
    if any(line.strip() for line in lines[:places[0]]):
        problems.append("text stands before `## Review`, where nobody reads it")
    for line in lines[places[0]:]:
        if re.match(r"#{1,3} ", line) and line not in ("## Review", *SECTIONS):
            problems.append(f"a heading that the form doesn't have: {line[:60]}")
    commit = COMMIT.fullmatch(lines[places[1]])
    if not commit:
        problems.append("the commit is not a full one in code marks")
    ends = places[3:] + [len(lines)]
    for section, start, end in zip(SECTIONS, places[2:], ends):
        body = [line for line in lines[start + 1:end] if line.strip()]
        if not body:
            problems.append(f"nothing stands under `{section}`")
        elif section == CHECKED and not re.search(r"\w+\W+\w+", " ".join(body)):
            problems.append(f"`{section}` doesn't say what was checked and how")
        elif section == NOT_LOOKED and body != ["None."] and not re.search(r"\w+\W+\w+", " ".join(body)):
            problems.append(f"`{section}` says nothing")
        elif section in (BLOCKS, OTHER) and body != ["None."]:
            whole = []
            for line in body:  # an indented line goes on with the finding above it
                if whole and line.startswith("  "):
                    whole[-1] += " " + line.strip()
                else:
                    whole.append(line)
            for line in whole:
                found = FINDING.fullmatch(line)
                if not found:
                    problems.append(f"not a finding in the form of the guide: {line[:80]}")
                    continue
                if len(re.findall(r"\w+", found["text"])) < MIN_WORDS:
                    problems.append(f"a finding doesn't say what goes wrong: {line[:80]}")
                side = "description" if found["description"] else "main" if found["main"] else "head"
                findings.append(Finding(section, side, found["file"], int(found["line"] or 0), found["text"]))
    return Review(commit and commit[1], findings, problems)


def check(text, head, count):
    """All problems of a review. `count(side, file)` gives a file's number of lines, or None if it isn't there."""
    review = parse(text)
    problems = list(review.problems)
    if review.commit and review.commit != head:
        problems.append(f"the commit {review.commit[:12]} is not the head {head[:12]}")
    for finding in review.findings:
        if finding.side == "description":
            continue
        lines = count(finding.side, finding.file)
        place = f"{'main:' if finding.side == 'main' else ''}{finding.file}:{finding.line}"
        if lines is None:
            problems.append(f"{place}: no such file")
        elif not 1 <= finding.line <= lines:
            problems.append(f"{place}: the file has {lines} lines")
    return review, problems


def from_info(info):
    sides = {"head": info["files"], "main": info.get("main_files", {})}
    return info["head"], lambda side, file: sides[side].get(file)


def set_of(folder, cases):
    """A name for a set of cases, from all its files, so that answers can say which set they belong to."""
    name = hashlib.sha256()
    for case in sorted(cases):
        for file in (f"check/{case}.json", f"review/{case}.md"):
            with open(os.path.join(folder, file), "rb") as text:
                name.update(f"{file} {hashlib.sha256(text.read()).hexdigest()}\n".encode())
    return name.hexdigest()


def line_count(data):
    return data.count(b"\n") + (not data.endswith(b"\n") and bool(data))


def ask(path, accept="application/vnd.github+json"):
    """What GitHub answers to a GET: the type of the content and the content, or None if there is no such thing."""
    done = subprocess.run(["gh", "api", "--method", "GET", "--include", path, "-H", f"Accept: {accept}"],
                          capture_output=True)
    if done.returncode:
        if b"HTTP 404" in done.stderr:
            return None
        raise RuntimeError(done.stderr.decode().strip())
    headers, content = re.split(rb"\r?\n\r?\n", done.stdout, maxsplit=1)
    kind = re.search(rb"(?im)^content-type: *([^;\s]+)", headers)
    return kind[1].decode() if kind else "", content


def lines_at(repo, commit, file):
    """The number of lines of a file at a commit, or None if there is no such file."""
    if file.startswith("/") or {"", ".", ".."} & set(file.split("/")):
        return None
    got = ask(f"repos/{repo}/contents/{quote(file)}?ref={commit}", "application/vnd.github.raw")
    # For a folder GitHub answers with a list, as JSON. A file comes as `raw`, whatever is in it.
    return None if got is None or got[0] == "application/json" else line_count(got[1])


def from_github(repo, number):
    got = ask(f"repos/{repo}/pulls/{number}")
    if got is None:
        raise RuntimeError(f"there is no pull request {number}")
    pull = json.loads(got[1])
    commits, known = {"head": pull["head"]["sha"], "main": pull["base"]["sha"]}, {}

    def count(side, file):
        if (side, file) not in known:
            known[side, file] = lines_at(repo, commits[side], file)
        return known[side, file]

    return commits["head"], count


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("review")
    source = parser.add_mutually_exclusive_group(required=True)
    source.add_argument("--info", help="a JSON file with the head and the files")
    source.add_argument("--pr", type=int, help="a pull request to ask GitHub about")
    parser.add_argument("--repo", default="openrattleorg/rattle")
    args = parser.parse_args()
    try:
        with open(args.review, encoding="utf-8") as file:
            text = file.read()
        if args.info:
            with open(args.info, encoding="utf-8") as file:
                head, count = from_info(json.load(file))
        else:
            head, count = from_github(args.repo, args.pr)
        review, problems = check(text, head, count)
    except (OSError, ValueError, KeyError, RuntimeError) as error:
        print(f"could not check: {error!r}", file=sys.stderr)
        return 2
    for problem in problems:
        print(problem)
    print(f"{'wrong form' if problems else 'right form'}, {len(review.findings)} findings")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
