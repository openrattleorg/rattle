#!/usr/bin/env python3
"""Fail a PR that touches the trusted base without saying why the change is sound.

The trusted paths are the patterns in .github/CODEOWNERS that name an owner, other than `*`.
A PR that changes a file under one of them must have a `## Soundness`
section in its description with some text that is not a template comment.

CI runs this from the base branch's checkout, so a PR is judged by the
script and the CODEOWNERS list it would change, never by its own copies.

A core maintainer may merge any PR with no second review (the ruleset lets
the core-maintainers team bypass code-owner review). So a PR by anyone, the
owner included, also fails here when it touches a path whose CODEOWNERS line
does not name @openrattleorg/core-maintainers: MAINTAINERS, the licence files,
README.md, site/, and what guards the owner's login or the release key (the
owner-only lines at the end of the .github/ and tools/ part of CODEOWNERS).
Judging the author would leave a hole: a core maintainer could merge
a second account's PR, or push to the owner's PR and merge it.

It passes on those paths only when the owner has approved the PR's exact head
commit: a commit status `owner-approved` that the owner's own account made on
it (tools/maintainer/land-pr.sh posts it). GitHub records who made a status
and never lets it be edited, a workflow's token makes one as github-actions,
and a new push has a new commit with none. So the check is green for the
owner's landing as for any other, and no merge needs to pass over a required
check (MISTAKES: admin-merge-skips-every-check).

Whatever the paths, a request for changes that still stands fails the PR too
(review_hold.py), and so do a change to proved code whose proof run has not
passed (landing_proofs.py) and a red or unfinished run of another workflow at
the head (red_runs.py): this is the one required check that no account may
pass over.

In the merge queue main is not yet what the PR merges into: $AHEAD names the
commit of the change ahead. What the PR changes there counts for the paths as
well, or a PR could undo a change ahead to an owner's path and look as if it
touched nothing.

Usage: trusted_base.py BASE_REV HEAD_REV   (PR body in $PR_BODY, its number in $PR)
       trusted_base.py --paths FILE...     (print the trusted ones; for tests)
"""
import sys
if __name__ == "__main__":  # no file beside this one can stand in for a standard module, with python3 -I or without
    HERE = __file__.rpartition("/")[0] or "."
    sys.path = [p for p in sys.path if p != HERE] + [HERE]
import json
import os
import re
import subprocess
import sys
from pathlib import Path

import landing_proofs
import red_runs
import review_hold

ROOT = Path(__file__).resolve().parents[2]

# The only pattern forms trusted() understands. Anything else would match
# nothing and silently leave its paths untrusted, so it is refused.
FORMS = (
    re.compile(r"^/[^*?\[\]]+/$"),      # /dir/
    re.compile(r"^/[^*?\[\]]*[^/]$"),   # /file
    re.compile(r"^\*\*/[^*?\[\]/]+/?$"),  # **/name or **/dir/
    re.compile(r"^\*\*/[^*?\[\]/]+\*$"),  # **/start*: a file whose name starts so, or a folder
)


class BadPattern(ValueError):
    pass


def patterns(text=None):
    """The trusted patterns: every CODEOWNERS line with an owner, other than `*`
    and the prose lines (comment `# prose`), which the core team may merge but
    which need no `## Soundness` section.

    A line with no owner clears ownership (the auto-merge list). It must come
    before every owned line: GitHub takes the last matching line, so an
    ownerless line after a trusted one would silently untrust its paths.
    """
    if text is None:
        text = (ROOT / ".github/CODEOWNERS").read_text()
    out = []
    seen_owned = False
    for n, line in enumerate(text.splitlines(), 1):
        parts = line.split("#", 1)[0].split()
        if not parts:
            continue
        pat = parts[0]
        if pat == "*":
            if seen_owned or out:
                raise BadPattern(f"CODEOWNERS line {n}: `*` must be the first line")
            continue
        if not any(form.match(pat) for form in FORMS):
            raise BadPattern(f"CODEOWNERS line {n}: {pat!r} is not /dir/, /file, **/name or **/start*")
        if len(parts) == 1:
            if seen_owned:
                raise BadPattern(f"CODEOWNERS line {n}: ownerless {pat!r} after an owned line "
                                 "would clear the owner of trusted paths under it")
            continue
        seen_owned = True
        if line.split("#", 1)[1:] == [" prose"]:
            continue
        out.append(pat)
    return out


def trusted(path, pats):
    for pat in pats:
        if pat.startswith("**/"):
            part = pat[3:]
            if part.endswith("/"):
                if ("/" + path).find("/" + part) >= 0:
                    return True
            elif part.endswith("*"):
                if ("/" + path).find("/" + part[:-1]) >= 0:
                    return True
            elif path == part or path.endswith("/" + part):
                return True
        elif pat.endswith("/"):
            if path.startswith(pat[1:]):
                return True
        elif path == pat[1:]:
            return True
    return False


CORE_TEAM = "@openrattleorg/core-maintainers"
OWNER_ALONE = "@" + review_hold.OWNER


def core_maintainers(text=None):
    """The GitHub logins on MAINTAINERS' `Core maintainers:` line, lower-cased."""
    if text is None:
        text = (ROOT / "MAINTAINERS").read_text()
    return review_hold.core_maintainers(text)


def owner_rules(text=None):
    """CODEOWNERS as (pattern, owners) pairs, in file order."""
    if text is None:
        text = (ROOT / ".github/CODEOWNERS").read_text()
    rules = []
    for raw in text.splitlines():
        parts = raw.split("#", 1)[0].split()
        if parts:
            rules.append((parts[0], tuple(parts[1:])))
    return rules


def _matches_owner(path, pat):
    """One reading of CODEOWNERS: a form that patterns() refuses never matches, so it never clears an owner."""
    if pat == "*":
        return True
    return any(form.match(pat) for form in FORMS) and trusted(path, [pat])


def owners_of(path, rules):
    """GitHub's rule: the last matching line decides; a line with no owner clears it.

    Fail closed: a path that no line matches is treated as the owner's alone.
    """
    found = (OWNER_ALONE,)
    for pat, names in rules:
        if _matches_owner(path, pat):
            found = names
    return found


def owners(path, text=None):
    """The owners GitHub gives path: those of the last CODEOWNERS line matching it.

    Fail closed: a path that no line matches is treated as the owner's alone.
    """
    return list(owners_of(path, owner_rules(text)))


def owner_only(files, text=None):
    """The files a core maintainer may not merge alone: owned, but not by the core team."""
    return [f for f in files if (o := owners(f, text)) and CORE_TEAM not in o]


OWNER_ID = 261244723  # @noler-projects; the account id, which a renamed login cannot take
APPROVAL = "owner-approved"


def approved(statuses, owner=OWNER_ID):
    """True when the owner's newest `owner-approved` status on the commit says success.

    statuses: the commit's statuses as GitHub lists them, newest first. One
    from any other account, or from a workflow's token, counts for nothing;
    the owner takes an approval back with a newer status that is not success.
    """
    for s in statuses or []:
        if s.get("context") == APPROVAL and (s.get("creator") or {}).get("id") == owner:
            return s.get("state") == "success"
    return False


def statuses_of(sha):
    """The statuses of a commit, or [] when GitHub cannot be asked: no approval is known."""
    repo = os.environ.get("GH_REPO", "")
    out = subprocess.run(["gh", "api", f"repos/{repo}/commits/{sha}/statuses?per_page=100"],
                         capture_output=True, text=True)
    if out.returncode:
        print(f"trusted-base: could not read the statuses of {sha[:9]}: {out.stderr.strip()[:200]}")
        return []
    return json.loads(out.stdout)


def commit(rev):
    """The full id of the commit that rev names."""
    return subprocess.run(["git", "rev-parse", f"{rev}^{{commit}}"], cwd=ROOT, check=True,
                          capture_output=True, text=True).stdout.strip()


def soundness_text(body):
    body = re.sub(r"<!--.*?-->", "", body or "", flags=re.S)
    m = re.search(r"^##\s+Soundness\s*$(.*?)(?=^##\s|\Z)", body, flags=re.M | re.S | re.I)
    return m.group(1).strip() if m else ""


# The words of a section that gives no reason.
NO_REASON = {"n", "a", "na", "no", "non", "none", "nothing", "not", "applicable", "nil", "null", "tbd", "todo", "yes", "ok", "x",
             "fine", "sound", "same", "above", "see", "is", "it", "the", "this", "change", "safe"}


def reason(body):
    """The Soundness section, or "" where it gives no reason: "n/a", an empty box, or nothing but a code block."""
    text = soundness_text(body)
    said = re.sub(r"^\s*(`{3,}|~{3,}).*?(^\s*\1[`~]*\s*$|\Z)", "", text, flags=re.S | re.M)
    said = re.sub(r"^\s*[-*]\s+\[ \].*$", "", said, flags=re.M)
    return text if set(re.findall(r"\w+", said.lower())) - NO_REASON else ""


def merged_tree(base, head, cwd=ROOT):
    """The id of the tree that merging head into base gives, or None on a merge conflict."""
    said = subprocess.run(["git", "merge-tree", "--write-tree", "--no-messages", base, head],
                          cwd=cwd, capture_output=True, text=True)
    return None if said.returncode else said.stdout.split()[0]


def changed_files(base, head, cwd=ROOT):
    """The files merging head into base changes, or None on a merge conflict.

    Judge the merge itself: a three-dot diff reads from one merge base and,
    with two (a criss-cross history), can hide a file the real merge changes.
    """
    tree = merged_tree(base, head, cwd)
    if tree is None:
        return None
    diff = subprocess.run(["git", "diff", "--name-only", "-z", "--no-renames", base, tree],
                          cwd=cwd, check=True, capture_output=True, text=True).stdout
    return [f for f in diff.split("\0") if f]


def files_to_judge(base, head, cwd=ROOT):
    """What merging head changes in base and, in the merge queue, in the change ahead ($AHEAD). None on a conflict."""
    files = {}
    for onto in filter(None, (base, os.environ.get("AHEAD"))):
        found = changed_files(onto, head, cwd)
        if found is None:
            return None
        files.update(dict.fromkeys(found))
    return list(files)


def review_holds(head):
    """1 when a request for changes still holds the PR that $PR names, else 0. By hand there is no $PR."""
    number = os.environ.get("PR", "")
    if not number:
        print("trusted-base: no pull request is named in $PR, so its reviews were not read")
        return 0
    code = review_hold.main([os.environ.get("GH_REPO", ""), number, head, str(ROOT / "MAINTAINERS")])
    if code:
        print("::error::A request for changes holds this PR, or its reviews could not be read "
              "(CICD.yaml, a-standing-request-holds-every-merge). See the lines above.")
    return 1 if code else 0


def unproved(base, head):
    """1 when landing_proofs.py holds the PR that $PR names: a proof has not passed, or is dropped unsaid. Else 0.

    In the merge queue it is read on top of the change ahead ($AHEAD), which has main in it: a theorem that the change
    ahead adds is not on main yet, and dropping it would not show.
    """
    base = os.environ.get("AHEAD") or base
    files = changed_files(base, head)
    if files is None:
        return 0  # judge() has refused it: it does not merge
    if not os.environ.get("PR"):
        print("trusted-base: no pull request is named in $PR, so its proof runs were not read")
        return 0
    return 1 if landing_proofs.main(os.environ.get("GH_REPO", ""), "main", base, head, merged_tree(base, head), files,
                                    soundness_text(os.environ.get("PR_BODY", ""))) else 0


def other_runs(head, files=()):
    """1 when a run of another workflow holds the PR that $PR names, else 0."""
    if not os.environ.get("PR"):
        print("trusted-base: no pull request is named in $PR, so the runs of the other workflows were not read")
        return 0
    code = red_runs.main([os.environ.get("GH_REPO", ""), head], require_landing=red_runs.needs_landing(files))
    if code == 3:
        print("::error::Nothing is wrong here: other checks of this commit are still going, and this one waits for them (the "
              "lines above name them). There is nothing you have to do. It is started again by itself when they have ended.")
    elif code:
        print("::error::A check of another workflow is red at this commit, or the runs could not be read (CICD.yaml, "
              "a-red-run-holds-every-merge). The lines above link to it. When it has passed, after a fix or a second "
              "run, this check is started again by itself.")
    return 1 if code else 0


def main(argv, statuses=statuses_of, holds=review_holds, proofs=unproved, runs=other_runs):
    """What the changed paths ask for, and what the reviews, the proof runs and the other runs say, whichever paths those are."""
    code = judge(argv, statuses)
    if argv[:1] == ["--paths"] or len(argv) != 2:
        return code
    head = commit(argv[1])
    files = files_to_judge(argv[0], head) or []
    return max(code, holds(head), proofs(argv[0], head), runs(head, files))


def judge(argv, statuses):
    try:
        pats = patterns()
    except BadPattern as e:
        print(f"::error file=.github/CODEOWNERS::{e}")
        return 2
    if argv[:1] == ["--paths"]:
        for p in argv[1:]:
            if trusted(p, pats):
                print(p)
        return 0
    if len(argv) != 2:
        print(__doc__, file=sys.stderr)
        return 2
    files = files_to_judge(argv[0], argv[1])
    if files is None:
        print("trusted-base: the PR does not merge cleanly into its base; merge main into it first")
        return 1
    alone = owner_only(files)
    if alone:
        for f in alone[:50]:
            print(f"  {f}")
        head = commit(argv[1])
        if not approved(statuses(head)):
            print("::error::These paths are the owner's alone, whoever wrote the PR, and the owner has "
                  f"not approved commit {head[:9]}: the owner lands it with tools/maintainer/land-pr.sh, "
                  "which records the approval on the exact commit (MAINTAINERS, core maintainers).")
            return 1
        print(f"trusted-base: the owner approved {head[:9]}, which changes the owner's paths")
    # The owner's approval is the reason for the owner's own paths; the rest of
    # the trusted base still needs its own.
    hit = [f for f in files if trusted(f, pats) and f not in alone]
    print(f"trusted-base: {len(files)} files changed, {len(hit)} in the trusted base")
    if not hit:
        return 0
    for f in hit[:50]:
        print(f"  {f}")
    if len(hit) > 50:
        print(f"  ... and {len(hit) - 50} more")
    if reason(os.environ.get("PR_BODY", "")):
        print("trusted-base: the PR explains why the change is sound")
        return 0
    print("::error::This PR changes the trusted base. Add a `## Soundness` section to the PR "
          "description saying why the change is sound (see CONTRIBUTING.yaml, The trusted base).")
    return 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
