#!/usr/bin/env python3
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Print the week in Open Rattle as one short Discord message: what was merged, who is new, where to start.

    python3 -B tools/maintainer/week-list.py                      # the seven days up to yesterday, UTC
    python3 -B tools/maintainer/week-list.py --until 2026-12-26   # the seven days up to that one

It only reads, with `gh`, and prints. Whoever posts the text turns pings off:
names and titles are escaped, but only the sender can keep one from notifying.

New is who had no pull request merged here before these seven days. Bots are
not counted. A week without a merge prints nothing.

It exits with 1, and prints nothing on standard output, when GitHub can't be read.
"""
import argparse
import concurrent.futures
import datetime
import json
import re
import subprocess
import sys

REPO = "openrattleorg/rattle"
LIMIT = 2000  # Discord refuses a longer message
DAY = datetime.timedelta(days=1)
MERGED = """query($q:String!,$after:String){search(type:ISSUE,first:100,after:$after,query:$q){
  issueCount pageInfo{hasNextPage endCursor} nodes{...on PullRequest{number author{login __typename}}}}}"""


def gh(*args):
    return json.loads(subprocess.run(["gh", "api", *args], capture_output=True, text=True, timeout=60, check=True).stdout)


def merged_on(repo, day):
    """The pull requests merged on one day. A search ends after 1,000 results, and a week can have more."""
    found, after = [], None
    while True:
        more = ["-f", f"after={after}"] if after else []
        page = gh("graphql", "-f", f"query={MERGED}", "-f", f"q=repo:{repo} is:pr is:merged merged:{day}", *more)["data"]["search"]
        found += page["nodes"]
        if not page["pageInfo"]["hasNextPage"]:
            if len(found) < page["issueCount"]:
                raise ValueError(f"{day}: {len(found)} of {page['issueCount']} pull requests")
            return found
        after = page["pageInfo"]["endCursor"]


def newcomers(repo, logins, start):
    """Those of `logins` who had nothing merged before `start`."""
    new = []
    for at in range(0, len(logins), 20):
        part = logins[at:at + 20]
        asks = " ".join(f'n{i}:search(type:ISSUE,first:1,query:{json.dumps(f"repo:{repo} is:pr is:merged author:{who} merged:<{start}")})'
                        "{issueCount}" for i, who in enumerate(part))
        data = gh("graphql", "-f", f"query=query{{{asks}}}")["data"]
        new += [who for i, who in enumerate(part) if data[f"n{i}"]["issueCount"] == 0]
    return new


def starters(repo):
    """The open good first issues that nobody has claimed, newest first."""
    found = gh(f"repos/{repo}/issues?labels=good+first+issue&state=open&assignee=none&per_page=100")
    return [i for i in found if "pull_request" not in i]


def plain(text):
    """A name or title as Discord shows it literally: no formatting, no link."""
    short = " ".join(text.split())[:80]
    return re.sub(r"([\\*_~`|>\[\]()#@<]|:(?=//))", r"\\\1", short)


def count(number, thing):
    return f"{number:,} {thing}{'' if number == 1 else 's'}"


def message(repo, start, end, merged, people, new, issues, names=20, most=5):
    span = f"{start.day} {start:%B} to {end.day} {end:%B}"
    lines = [f"**This week in Open Rattle** ({span})",
             f"{count(merged, 'pull request')} merged, by {len(people)} {'person' if len(people) == 1 else 'people'}. Thank you!"]
    if new:
        rest = f" and {len(new) - names} more" if len(new) > names else ""
        lines.append(f"**Merged here for the first time, welcome:** {', '.join(plain(n) for n in new[:names])}{rest}")
    if issues:
        lines.append("**Good first issues that nobody has claimed** (comment `/claim` to take one)")
        lines += [f"[#{i['number']}](<https://github.com/{repo}/issues/{i['number']}>) {plain(i['title'])}" for i in issues[:most]]
        if len(issues) > most:
            lines.append(f"and {len(issues) - most} more: <https://github.com/{repo}/labels/good%20first%20issue>")
    while len("\n".join(lines)) > LIMIT:
        lines.pop()
    return "\n".join(lines)


def main(argv=None, today=None):
    parser = argparse.ArgumentParser(description=__doc__.split("\n", 1)[0])
    parser.add_argument("--repo", default=REPO)
    parser.add_argument("--until", type=datetime.date.fromisoformat, metavar="DATE", help="the last day (yesterday, UTC)")
    args = parser.parse_args(argv)
    end = args.until or (today or datetime.datetime.now(datetime.timezone.utc).date()) - DAY
    start = end - 6 * DAY
    try:
        with concurrent.futures.ThreadPoolExecutor(4) as pool:
            days = pool.map(lambda n: merged_on(args.repo, start + n * DAY), range(7))
            merged = [p for day in days for p in day if p["author"] and p["author"]["__typename"] != "Bot"]
        people = sorted({p["author"]["login"] for p in merged}, key=str.lower)
        if not people:
            return 0
        text = message(args.repo, start, end, len(merged), people, newcomers(args.repo, people, start), starters(args.repo))
    except (OSError, ValueError, KeyError, TypeError, subprocess.SubprocessError) as error:
        print(f"week-list: can't read the week: {type(error).__name__}", file=sys.stderr)
        return 1
    print(text)
    return 0


if __name__ == "__main__":
    sys.exit(main())
