#!/usr/bin/env python3
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""What the merge bot says on a pull request with the `hold` label.

A held pull request merges nowhere, so whoever puts the label on says why, in the description or in a comment:

    Hold: waits for #1234, which changes the same files.

With no such line the bot asks for it. After HOURS without news (the label going on, or a new `Hold:` line in a
comment) the bot tells the owner, who decides whether it still waits. The bot never takes the label off.

automerge_bot.py asks this on every pass, with one query: the held pull requests, and those that changed last, where a
note of the bot is taken back once the label is off. A pull request with a longer history than that is read in full.
"""
import datetime as dt
import re

import review_hold

HOURS = 48
MARK = "<!-- automerge-label -->"
LABEL = "hold"
GONE = "Update: this pull request is no longer waiting for a word about its `hold` label."
MEMBERS = {"OWNER", "MEMBER", "COLLABORATOR"}
# Anybody may write a comment, so both readings take time in line with its length and no more.
REASON = re.compile(r"^[ \t]*(?:[-*][ \t]+)?\**hold:\**[ \t]*(\S.{9,})$", re.M | re.I)
QUERY = """query($owner: String!, $name: String!, $after: String) {
  repository(owner: $owner, name: $name) {
    held: pullRequests(states: OPEN, labels: ["hold"], first: 50, after: $after) {
      pageInfo { hasNextPage endCursor }
      nodes { number body author { login }
        timelineItems(itemTypes: LABELED_EVENT, last: 50) { pageInfo { hasPreviousPage }
          nodes { ... on LabeledEvent { createdAt label { name } actor { login } } } }
        comments(last: 100) { pageInfo { hasPreviousPage }
          nodes { createdAt body authorAssociation author { login } } } } }
    fresh: pullRequests(states: OPEN, first: 30, orderBy: {field: UPDATED_AT, direction: DESC}) {
      nodes { number labels(first: 50) { nodes { name } } comments(last: 100) { nodes { body author { login } } } } } } }"""


def when(text):
    return dt.datetime.strptime(text, "%Y-%m-%dT%H:%M:%SZ").replace(tzinfo=dt.timezone.utc)


def shown(text):
    """The text without its HTML comments."""
    kept, at = [], 0
    while (start := text.find("<!--", at)) >= 0 and (end := text.find("-->", start + 4)) >= 0:
        kept.append(text[at:start])
        at = end + 3
    return "".join(kept) + text[at:]


def reason(text):
    """The reason a `Hold:` line gives, or None. A template's own comment is no reason."""
    found = REASON.search(shown(text or ""))
    return found.group(1).strip() if found else None


def login(node):
    return ((node or {}).get("login") or "").lower()


def ours(c):
    """Whether the comment is the bot's own note, which shows the line it asks for."""
    return login(c.get("author")) in ("github-actions", "github-actions[bot]") and c["body"].startswith(MARK + "\n")


def said(pr):
    """What the bot's own note says now, or None."""
    return next((c["body"][len(MARK) + 1:] for c in pr["comments"]["nodes"] if ours(c)), None)


def in_full(pr, pages):
    """The pull request with what the query left out; pages(path) reads a list of GitHub's older interface."""
    if pr["comments"]["pageInfo"]["hasPreviousPage"]:
        pr["comments"]["nodes"] = [
            {"createdAt": c["created_at"], "body": c["body"] or "", "authorAssociation": c["author_association"],
             "author": c["user"]} for c in pages(f"issues/{pr['number']}/comments?per_page=100")]
    if pr["timelineItems"]["pageInfo"]["hasPreviousPage"]:
        pr["timelineItems"]["nodes"] = [
            {"createdAt": e["created_at"], "label": e["label"], "actor": e["actor"]}
            for e in pages(f"issues/{pr['number']}/events?per_page=100") if e["event"] == "labeled"]
    return pr


def left(fresh):
    """The numbers of the pull requests that are no longer held and still show a note of the bot."""
    return [pr["number"] for pr in fresh
            if LABEL not in {x["name"].lower() for x in pr["labels"]["nodes"]} and said(pr) not in (None, GONE)]


def note(pr, now):
    """What the bot has to say about this held pull request, or None when a fresh reason stands."""
    on = [e for e in pr["timelineItems"]["nodes"] if e and e["label"]["name"].lower() == LABEL]
    if not on:
        return None  # the event is not listed yet; the next pass reads it
    last = max(on, key=lambda e: e["createdAt"])
    may = {login(pr.get("author")), login(last.get("actor"))} - {""}
    told = [c for c in pr["comments"]["nodes"] if not ours(c) and reason(c["body"])
            and (c.get("authorAssociation") in MEMBERS or login(c.get("author")) in may)]
    # A reason written just before the label belongs to it; one from an earlier hold does not.
    since = when(last["createdAt"]) - dt.timedelta(hours=1)
    told = [c for c in told if when(c["createdAt"]) >= since]
    why = bool(told) or reason(pr.get("body")) is not None
    news = max([when(last["createdAt"])] + [when(c["createdAt"]) for c in told])
    who = login(last.get("actor"))
    if now - news >= dt.timedelta(hours=HOURS):
        return (f"@{review_hold.OWNER}: this pull request has the `hold` label, and there has been no news about it for "
                f"{HOURS} hours. " + ("The reason is given above. " if why else "No reason was given. ")
                + "Please decide whether it still waits.\n\nThanks for your patience! Whoever knows more can write a comment "
                  "with a new line `Hold: the reason`; if nothing is in the way any more, take the label off.")
    if why:
        return None
    return ((f"@{who}, thanks" if who else "Thanks") + " for looking after this one! It has the `hold` label, so it can't "
            "merge. Please say why in a comment, so that its author and the next reader know what it waits for:\n\n"
            f"    Hold: the reason\n\nAfter {HOURS} hours without news, the owner is asked to decide.")
