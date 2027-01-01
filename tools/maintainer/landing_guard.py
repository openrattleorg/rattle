#!/usr/bin/env python3
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Is the commit land-pr.sh is about to push the one it made from what was reviewed?

    python3 -I -B landing_guard.py REVIEWED MAIN HEAD BRANCH GENERATED...

The push and the merge use the owner's login, and repo code that a core
maintainer may have merged ran just before them. That code runs in
sandboxed.sh, which cannot write the git folder; this checks the outcome, so
one gap in the box does not become a commit of ours. It refuses unless
  - BRANCH is checked out at HEAD, and no tracked file differs from it;
  - HEAD is REVIEWED merged with MAIN, plus the GENERATED files, each still a
    plain file, in at most two commits of ours (the merge, the regeneration);
  - every owner-only path the landing changes on MAIN is one that the reviewed
    pull request itself changed. The rules are MAIN's, not the pull request's.

Exit 0: push it. 1: do not; the reasons are printed.
"""
import sys
if __name__ == "__main__":  # no file beside this one can stand in for a standard module, with python3 -I or without
    HERE = __file__.rpartition("/")[0] or "."
    sys.path = [p for p in sys.path if p != HERE] + [HERE]
import subprocess
import sys
import types

RULES = ".github/scripts/trusted_base.py"  # owner-only, so main's copy may run here
OWNERS = ".github/CODEOWNERS"
# land-pr.sh resolves a conflict in these itself, keeping both sides' rows.
MERGED_BY_US = {"FORK-CHANGES.yaml", "MISTAKES.yaml", "NAMING.yaml", "stack/README.md", "stack/test.sh", "stack/controls.py"}


def git(*args, ok=(0,)):
    out = subprocess.run(["git", *args], capture_output=True, text=True)
    if out.returncode not in ok:
        raise SystemExit(f"landing-guard: git {args[0]} failed: {out.stderr.strip()}")
    return out.stdout


def names(*args):
    return {n for n in git("diff", "--name-only", "--no-renames", "-z", *args).split("\0") if n}


def owner_only(files, main):
    rules = types.ModuleType("trusted_base")
    rules.__file__ = RULES
    exec(compile(git("show", f"{main}:{RULES}"), RULES, "exec"), rules.__dict__)
    return set(rules.owner_only(sorted(files), git("show", f"{main}:{OWNERS}")))


def problems(reviewed, main, head, branch, generated):
    bad = []
    if git("symbolic-ref", "-q", "HEAD", ok=(0, 1)).strip() != f"refs/heads/{branch}":
        bad.append(f"{branch} is not checked out")
    if git("rev-parse", "HEAD").strip() != head:
        bad.append(f"HEAD is no longer {head[:9]}, the commit land-pr.sh made")
    dirty = names("HEAD")
    if dirty:
        bad.append("a check changed files in the checkout: " + ", ".join(sorted(dirty)))
    made = git("rev-list", head, f"^{reviewed}", f"^{main}").split()
    if len(made) > 2:
        bad.append(f"{len(made)} commits are neither the pull request's nor main's; land-pr.sh makes at most two")
    # The merge again, computed from the two commits alone.
    merge = git("merge-tree", "--write-tree", "--no-messages", "--name-only", "-z", reviewed, main, ok=(0, 1))
    tree, *conflicts = [part for part in merge.split("\0") if part]
    allowed = set(generated) | (MERGED_BY_US & set(conflicts))
    extra = names(tree, head) - allowed
    if extra:
        bad.append("not in the reviewed commit or main: " + ", ".join(sorted(extra)))
    for entry in git("ls-tree", "-z", head, "--", *sorted(allowed)).split("\0"):
        if entry and not entry.startswith(("100644 ", "100755 ")):
            bad.append("not a plain file: " + entry.split("\t", 1)[1])
    unseen = owner_only(names(main, head), main) - names(f"{main}...{reviewed}")
    if unseen:
        bad.append("owner-only paths the pull request does not change itself: " + ", ".join(sorted(unseen)))
    return bad


def main(argv):
    if len(argv) < 5:
        print(__doc__, file=sys.stderr)
        return 1
    reviewed, base, head, branch, *generated = argv
    bad = problems(reviewed, base, head, branch, generated)
    for b in bad:
        print(f"landing-guard: {b}", file=sys.stderr)
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
