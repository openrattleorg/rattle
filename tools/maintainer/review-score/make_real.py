#!/usr/bin/env python3
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Makes cases from pull requests: heads in which a review found a defect that the author repaired, and clean ones.

    make_real.py --list ~/review-sets/real.json --out ~/review-sets/2 --answers ~/review-sets/2.json

It asks GitHub (GET only): the diff of each head against its merge base, the length of its files, and that a repair
comes after the head and touches a file of the defect. The list is as secret as the answers. An entry of it:

    {"pr": 1, "head": the full commit, "about": what the change is for, in words that give nothing away,
     "defects": [{"what": what goes wrong, "repaired": the full commit of the repair,
                  "places": [{"file": "a/b.rs", "lines": [3, 5]}, ...]}]}

A clean head has "defects": [] and must be the one that was merged. The places are lines at that head, wherever the defect can
be seen; one at least has to be in the diff. OUT and ANSWERS are as in make_cases.py.
"""
import argparse
import hashlib
import json
import os
import random
import re
import secrets
from urllib.parse import quote

import check_form
import make_cases

COMMIT = re.compile(r"[0-9a-f]{40}")
DESCRIPTION = """Commit: `{head}`

{about}

This is the whole change against the main branch. The rest of the repository isn't shown.
"""


class GitHub:
    """GETs, each kept in a folder if there is one, so that a second run asks for nothing."""

    def __init__(self, repo, cache=None):
        self.repo, self.cache = repo, cache
        if cache:
            os.umask(0o077)  # nobody else on this machine reads it
            os.makedirs(cache, exist_ok=True)

    def get(self, path, accept="application/vnd.github+json"):
        kept = self.cache and os.path.join(self.cache, hashlib.sha256(f"{self.repo} {path} {accept}".encode()).hexdigest())
        if kept and os.path.exists(kept):
            with open(kept, "rb") as file:
                return file.read()
        got = check_form.ask(f"repos/{self.repo}/{path}", accept)
        if got is None:
            raise ValueError(f"GitHub has no {path}")
        if accept.endswith("raw") and got[0] == "application/json":  # as in check_form.lines_at
            raise ValueError(f"{path} is a folder")
        if kept:
            with open(f"{kept}.{os.getpid()}", "wb") as file:
                file.write(got[1])
            os.replace(file.name, kept)  # in one step, so that half an answer is never taken for a whole one
        return got[1]

    def json(self, path):
        return json.loads(self.get(path))

    def diff(self, path):
        return self.get(path, "application/vnd.github.diff").decode()

    def lines(self, commit, file):
        return check_form.line_count(self.get(f"contents/{quote(file)}?ref={commit}", "application/vnd.github.raw"))


def shown(diff):
    """The diff without the hashes of its files, which would lead to them."""
    return re.sub(r"(?m)^index [0-9a-f]+\.\.[0-9a-f]+( \d+)?\n", "", diff)


def visible_lines(diff):
    """The lines of the new files that the diff shows, as {file: numbers}."""
    found, file, at, left = {}, None, 0, 0
    for line in diff.split("\n"):
        hunk = re.match(r"@@ -\S+ \+(\d+)(?:,(\d+))? @@", line)
        if left:
            if line[:1] in ("+", " "):
                found.setdefault(file, set()).add(at)
                at, left = at + 1, left - 1
        elif hunk:
            at, left = int(hunk[1]), int(hunk[2] or 1)
        elif line.startswith("+++ b/"):
            file = line[6:]
    return found


def case_of(github, entry):
    """All of a case but its name and the commit that it shows."""
    head, defects = entry["head"], entry["defects"]
    if not COMMIT.fullmatch(head):
        raise ValueError("the head is not a full commit")
    pull = github.json(f"pulls/{entry['pr']}")
    if not defects and not (pull["merged_at"] and pull["head"]["sha"] == head):
        raise ValueError("a clean head has to be the one that was merged")
    # For a merged one, main as it was right before.
    main = pull["merge_commit_sha"] + "^" if pull["merged_at"] else pull["base"]["ref"]
    base = github.json(f"compare/{main}...{head}")["merge_base_commit"]["sha"]
    compared = github.json(f"compare/{base}...{head}")
    if not compared["files"] or len(compared["files"]) >= 300:
        raise ValueError("no files, or too many for one answer")
    diff = shown(github.diff(f"compare/{base}...{head}"))
    files, main_files = {}, {}
    for file in compared["files"]:
        name, after = file["filename"], 0
        if file["status"] != "removed":
            after = files[name] = github.lines(head, name)
        if file["status"] != "added":
            before = after - file["additions"] + file["deletions"]
            main_files[file.get("previous_filename", name)] = before
    seen = visible_lines(diff)
    for defect in defects:
        places = defect["places"]
        for place in places:
            if place["file"] not in files:  # a caller, say, that the change leaves as it is
                files[place["file"]] = github.lines(head, place["file"])
            if not 1 <= place["lines"][0] <= place["lines"][1] <= files[place["file"]]:
                raise ValueError(f"no such place at the head: {place}")
        if not any(seen.get(p["file"], set()) & set(range(p["lines"][0], p["lines"][1] + 1)) for p in places):
            raise ValueError(f"the diff doesn't show the defect: {defect['what'][:60]}")
        if not COMMIT.fullmatch(defect["repaired"]):
            raise ValueError("the repair is not a full commit")
        if github.json(f"compare/{head}...{defect['repaired']}")["status"] != "ahead":
            raise ValueError("the repair doesn't come after the head")
        repair = github.json(f"commits/{defect['repaired']}")
        touched = {file.get(name) for file in repair["files"] for name in ("filename", "previous_filename")}
        if not {p["file"] for p in places} & touched:
            raise ValueError("the repair touches no file of the defect")
    return {"about": entry["about"].strip(), "diff": diff, "files": files, "main_files": main_files}


def make(github, entries, seed):
    draw = random.Random(seed)
    entries = draw.sample(entries, len(entries))
    made, answers = {}, {}
    for number, entry in enumerate(entries, 1):
        case = f"case-{number:02}"
        try:
            found = case_of(github, entry)
        except (KeyError, ValueError) as error:
            raise ValueError(f"#{entry.get('pr')} at {str(entry.get('head'))[:12]}: {error}") from error
        head = f"{draw.getrandbits(160):040x}"  # not the real one, which would lead to the pull request
        made[case] = {"description": DESCRIPTION.format(head=head, about=found["about"]), "diff": found["diff"],
                      "check": {"head": head, "files": found["files"], "main_files": found["main_files"]}}
        answers[case] = {"defect": bool(entry["defects"]), "pr": entry["pr"], "head": entry["head"],
                         "defects": entry["defects"]}
    return made, {"seed": seed, "cases": answers}


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--list", required=True)
    parser.add_argument("--out", required=True, help="a new folder for the cases")
    parser.add_argument("--answers", required=True, help="a new file for the answers, outside of --out")
    parser.add_argument("--repo", default="openrattleorg/rattle")
    parser.add_argument("--seed", help="to have the same order again; keep it as secret as the answers")
    parser.add_argument("--cache", help="a folder for GitHub's answers, as secret as the list")
    args = parser.parse_args()
    out, answers = make_cases.new_places(parser, args)
    entries = json.loads(make_cases.read(os.path.expanduser(args.list)))
    github = GitHub(args.repo, args.cache and os.path.expanduser(args.cache))
    make_cases.save(out, answers, *make(github, entries, args.seed or secrets.token_hex(16)))


if __name__ == "__main__":
    main()
