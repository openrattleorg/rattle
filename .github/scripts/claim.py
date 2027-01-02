#!/usr/bin/env python3
"""Take or release an issue on /claim and /release, the way claim.yml does it.

    GH_REPO=owner/name GH_TOKEN=... ISSUE=42 WHO=ada BODY='/claim' \\
        python3 -B .github/scripts/claim.py

claim.yml runs this for one comment at a time. The work it does:

  * refuse a closed issue, a tracking issue, or a person who already holds
    ten open claimed issues, or 300 of documentation, which are counted
    apart (one comment cannot claim several: GitHub assigns an outside
    contributor only to an issue on which that person has commented);
  * assign the issue and label it `claimed`;
  * count the person's open claims again afterwards, and when that pushes
    them over the limit, give the issue back with a friendly answer, so that
    two claims that both passed the first count together cannot leave one
    person above the limit.

The limit is held per person, not per issue: a concurrency group per issue
serialises claims on one issue, but claims on different issues of the same
person race, and the second count is what catches that.

Every read and write goes through the injected `call` and `read`, and a
failed read stops the request instead of looking like an empty plate.
"""
import json
import os
import re
import subprocess
import sys

LIMIT = 10
DOCS = "A-docs"
DOCS_LIMIT = 300  # its issues are small and there are thousands (owner, 2 Jan 2027)
BOT = "github-actions[bot]"


def _first(body):
    line = (body or "").splitlines()[0] if (body or "").strip() else ""
    line = line.replace("\r", "")
    line = re.sub(r"^[A-Za-z]:/.*/Git/(claim|release)([ \t]|$)", r"/\1\2", line)
    parts = line.split()
    return parts[0] if parts else ""


def gh(*args, **fields):
    if fields:
        args = args + ("--input", "-")
    done = subprocess.run(["gh", "api", *args], input=json.dumps(fields) if fields else None,
                          capture_output=True, text=True, timeout=120)
    if done.returncode:
        raise RuntimeError("gh api %s: %s" % (" ".join(args), done.stderr.strip()))
    return done.stdout


def pages(path):
    out = gh("--paginate", path, "--jq", ".[] | tojson")
    return [json.loads(line) for line in out.splitlines() if line.strip()]


def open_claims(who, repo, read=pages, docs=False):
    """How many open, non-pull-request issues `who` holds with the `claimed` label: those of documentation, or the others."""
    # 100 on a page: two counts of 300 claims take six of the requests that all our workflows share, not twenty.
    path = "repos/%s/issues?assignee=%s&labels=claimed&state=open&per_page=100" % (repo, who)
    items = read(path)
    if isinstance(items, str):
        items = json.loads(items)
    if not isinstance(items, (list, tuple)):
        raise ValueError("open_claims: expected a list of issues, got %s" % type(items).__name__)
    count = 0
    for item in items:
        if not isinstance(item, dict):
            raise ValueError("open_claims: expected an issue object, got %s" % type(item).__name__)
        if item.get("pull_request") is None and (DOCS in _labels(item)) == docs:
            count += 1
    return count


def _labels(issue):
    out = []
    for label in (issue.get("labels") or []):
        if isinstance(label, dict):
            out.append(label.get("name"))
        else:
            out.append(label)
    return [x for x in out if x is not None]


def _assignees(issue):
    out = []
    for user in (issue.get("assignees") or []):
        if isinstance(user, dict):
            out.append(user.get("login"))
        else:
            out.append(user)
    return [x for x in out if x is not None]


def _state(issue):
    return str(issue.get("state", "OPEN")).upper()


def _number(issue):
    return int(issue.get("number")) if isinstance(issue, dict) and "number" in issue else int(issue)


def _others(assignees, who):
    return [user for user in assignees if user != who]


class LabelCleanupError(RuntimeError):
    """Assignee was removed, but removing the claimed label failed."""


def _read_issue(call, repo, number):
    out = call("repos/%s/issues/%d" % (repo, number))
    issue = out if isinstance(out, dict) else json.loads(out)
    if not isinstance(issue, dict):
        raise ValueError("issue %s: expected an object, got %s" % (number, type(issue).__name__))
    return issue


def _issue(issue, repo, call):
    if isinstance(issue, dict):
        return issue
    return _read_issue(call, repo, int(issue))


def _count(who, repo, read, count=None, docs=False):
    if count is None:
        return open_claims(who, repo, read=read, docs=docs)
    if callable(count):
        return int(count(who, repo))
    return int(count)


def _remove_assignee(call, repo, number, who, remove_label):
    """Remove `who`, then re-read the assignees before touching the label.

    On label-cleanup failure after assignee removal, raises LabelCleanupError.
    """
    path = "repos/%s/issues/%d" % (repo, number)
    call("-X", "DELETE", path + "/assignees", assignees=[who])
    try:
        current = _read_issue(call, repo, number)
        others = _others(_assignees(current), who)
        if remove_label and not others:
            call("-X", "DELETE", path + "/labels/claimed")
    except Exception as err:
        raise LabelCleanupError("assignee removed but claimed label cleanup failed: %s" % err) from err
    return others


def _undo_claim(call, repo, number, who, *, added_assignment, added_label):
    """Undo only what this request added. Returns what was removed."""
    path = "repos/%s/issues/%d" % (repo, number)
    if added_assignment:
        _remove_assignee(call, repo, number, who, remove_label=added_label)
        return "assignment"
    if added_label:
        current = _read_issue(call, repo, number)
        if not _others(_assignees(current), who):
            call("-X", "DELETE", path + "/labels/claimed")
        return "label"
    return "nothing"


def claim(issue, who, repo, *, call=gh, read=pages, dry=False, count=None):
    """Claim `issue` for `who`. Returns a short status string."""
    issue = _issue(issue, repo, call)
    number = _number(issue)
    state = _state(issue)
    labels = _labels(issue)
    assignees = _assignees(issue)
    path = "repos/%s/issues/%d" % (repo, number)

    if state != "OPEN":
        if not dry:
            call("-X", "POST", path + "/comments",
                 body="@%s this issue is closed, so there is nothing to claim." % who)
        return "closed"

    if "C-tracking-issue" in labels:
        if not dry:
            call("-X", "POST", path + "/comments",
                 body="@%s tracking issues are too big for one person — pick one of the sub-issues linked above instead." % who)
        return "tracking"

    docs = DOCS in labels
    limit = DOCS_LIMIT if docs else LIMIT
    before = _count(who, repo, read, count=count, docs=docs)
    if before >= limit:
        if not dry:
            call("-X", "POST", path + "/comments",
                 body="@%s you already have %d open claimed issues; finish or `/release` one before claiming another." % (who, before))
        return "limit"

    if dry:
        return "claimed"

    was_assigned = who in assignees
    added_label = False
    call("-X", "POST", path + "/assignees", assignees=[who])
    added_assignment = not was_assigned
    try:
        call("-X", "POST", path + "/labels", labels=["claimed"])
        added_label = "claimed" not in labels
    except Exception:
        rollback_note = ""
        if added_assignment:
            try:
                _remove_assignee(call, repo, number, who, remove_label=False)
            except LabelCleanupError:
                rollback_note = " The assignment was removed, but the `claimed` label could not be cleaned up; please ask a maintainer to remove it."
            except Exception:
                rollback_note = " The new assignment could not be removed automatically; please `/release` this issue."
        try:
            call("-X", "POST", path + "/comments",
                 body=("@%s GitHub did not let us finish claiming this issue. Please try `/claim` again.%s"
                       % (who, rollback_note)))
        except Exception:
            pass
        raise

    try:
        after = _count(who, repo, read, count=count, docs=docs)
    except Exception:
        rollback_note = ""
        try:
            removed = _undo_claim(call, repo, number, who, added_assignment=added_assignment, added_label=added_label)
        except LabelCleanupError:
            removed = "assignment"
            rollback_note = " The assignment was removed, but the `claimed` label could not be cleaned up; please ask a maintainer to remove it."
        except Exception:
            removed = None
        try:
            if removed is None:
                body = ("@%s we could not check the open claim limit just now, and this claim could not be released automatically. "
                        "Please `/release` this issue." % who)
            else:
                body = ("@%s we could not check the open claim limit just now, so this claim was not kept. "
                        "Please try `/claim` again.%s" % (who, rollback_note))
            call("-X", "POST", path + "/comments", body=body)
        except Exception:
            pass
        raise

    if after > limit:
        try:
            _undo_claim(call, repo, number, who, added_assignment=added_assignment, added_label=added_label)
        except LabelCleanupError:
            try:
                call("-X", "POST", path + "/comments",
                     body=("@%s this claim is over the limit of %d. The assignment was removed, but the `claimed` label "
                           "could not be cleaned up automatically. Please ask a maintainer to remove the `claimed` label.") % (who, limit))
            except Exception:
                pass
            raise
        except Exception:
            try:
                call("-X", "POST", path + "/comments",
                     body=("@%s this claim is over the limit of %d, but releasing it automatically failed. "
                           "Please `/release` this issue so others can claim it.") % (who, limit))
            except Exception:
                pass
            raise
        call("-X", "POST", path + "/comments",
             body=("@%s this claim was released to keep you within the limit of %d. "
                   "You can `/release` one and `/claim` again whenever you like.") % (who, limit))
        return "over-limit"

    others = _others(assignees, who)
    if others:
        note = "Also assigned: %s. Please coordinate here so the work isn't done twice." % ", ".join(others)
    else:
        note = "Thanks! Comment here if you get stuck, and `/release` if you stop, so someone else can pick it up."
    call("-X", "POST", path + "/comments", body="@%s claimed this issue. %s" % (who, note))
    return "claimed"


def release(issue, who, repo, *, call=gh, read=pages, dry=False):
    issue = _issue(issue, repo, call)
    number = _number(issue)
    assignees = _assignees(issue)
    path = "repos/%s/issues/%d" % (repo, number)

    if who not in assignees:
        if not dry:
            call("-X", "POST", path + "/comments",
                 body="@%s you aren't assigned to this issue, so there was nothing to release." % who)
        return "not-yours"

    if dry:
        return "released"

    left = _remove_assignee(call, repo, number, who, remove_label=True)
    call("-X", "POST", path + "/comments",
         body=("@%s released this issue; it's open for anyone to `/claim`." % who) if not left
         else "@%s released this issue. Still assigned: %s." % (who, ", ".join(left)))
    return "released"


def handle(issue, who, repo, body, *, call=gh, read=pages, dry=False, count=None):
    first = _first(body)
    if first == "/claim":
        return claim(issue, who, repo, call=call, read=read, dry=dry, count=count)
    if first == "/release":
        return release(issue, who, repo, call=call, read=read, dry=dry)
    return "ignored"


def main():
    repo = os.environ["GH_REPO"]
    issue_number = int(os.environ["ISSUE"])
    who = os.environ["WHO"]
    body = os.environ.get("BODY", "")
    dry = "--dry-run" in sys.argv[1:]
    handle(issue_number, who, repo, body, call=gh, read=pages, dry=dry)
    return 0


if __name__ == "__main__":
    sys.exit(main())
