#!/usr/bin/env python3
"""main's merge queue: what the auto-merge bot and the sweep ask of it.

GitHub's merge queue builds main as it will be after each waiting pull request,
on a branch of its own (gh-readonly-queue/main/pr-N-BASE), runs the required
checks there, and moves main only when they pass. Two changes that are each
green alone and break each other never both reach main.

A pull request that a person queues starts those checks by itself. One that
the bot queues does not: GitHub starts no workflow for what GITHUB_TOKEN does,
workflow_dispatch aside. So the bot starts them by hand on the queue's branch
(unstarted()). The queue ignores the check runs of such a run and takes a commit
status, so the last job of antt.yml and of trusted-base.yml posts one.

Decisions only: automerge_bot.py and ci_queue.py call the API.
"""
import re

import ci_queue  # which needs no other file, so what both use is there

BRANCH = ci_queue.QUEUE_BRANCH
ENTRIES = ci_queue.QUEUE_ENTRIES
GATES = ci_queue.REQUIRED_GATES
BOT = "github-actions"  # as GraphQL gives the login; REST adds [bot]
TRIES = 2  # how often one commit is queued before a person has to look

DEQUEUE = """mutation($id: ID!) { dequeuePullRequest(input: {id: $id}) { clientMutationId } }"""
ENQUEUE = """mutation($id: ID!, $head: GitObjectID!) {
  enqueuePullRequest(input: {pullRequestId: $id, expectedHeadOid: $head}) { clientMutationId } }"""


def is_on(rules):
    """Whether main's rules, as `rules/branches/main` lists them, hold a merge queue."""
    return any(r.get("type") == "merge_queue" for r in rules or [])


def entries(answer):
    """[{number, sha (None until GitHub built the commit), by_bot}] from the answer to ENTRIES."""
    queue = answer["data"]["repository"]["mergeQueue"] or {"entries": {"nodes": []}}
    return [{"number": n["pullRequest"]["number"], "sha": (n.get("headCommit") or {}).get("oid"),
             "by_bot": (n.get("enqueuer") or {}).get("login") == BOT} for n in queue["entries"]["nodes"]]


def unstarted(entry, runs):
    """The gates nobody started yet for an entry the bot queued; runs: the runs on its commit."""
    if not entry["by_bot"] or not entry["sha"]:
        return []
    there = {(r.get("path") or "").split("@")[0] for r in runs}
    return [g for g in GATES if g not in there]


def branch_of(entry, refs):
    """The queue's branch that stands at the entry's commit, or None when the queue has rebuilt it since."""
    for ref in refs or []:
        if ref["object"]["sha"] == entry["sha"]:
            return ref["ref"].removeprefix("refs/heads/")
    return None


def tried(bodies):
    """{commit: how often the bot has queued it}, from the bodies of its own comments."""
    found = {}
    for body in bodies:
        for sha, count in re.findall(r"<!-- queued (\w+) (\d+) -->", body or ""):
            found[sha] = max(int(count), found.get(sha, 0))
    return found


def note(sha, bodies=()):
    """The bot's comment on a pull request it queues now. It replaces the last one, so its hidden
    lines carry the tries of every commit: going back to an older one gives it no new tries."""
    counts = tried(bodies)
    counts[sha] = counts.get(sha, 0) + 1
    return ("".join(f"<!-- queued {s} {n} -->\n" for s, n in counts.items()) +
            f"In the merge queue at {sha[:7]}. The checks run once more, on main as it will be with this change "
            "and the ones ahead of it, and it merges by itself when they pass. That takes about half an hour, "
            "longer when many wait for a machine. You don't need to do anything.")
