#!/usr/bin/env python3
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""A check that looks for its own subjects has not passed when it finds none.

Most checks here list what they judge: the files with one ending, the folders with one file, the rows of one
table. When a rename or a move takes all of those away, such a check judges nothing, finds nothing wrong and
prints ok. So each of them gives its list to `some` before it judges it:

    paths = subjects.some("flaky-tests", "source files of stack/", tracked("stack/*.rs", "stack/*.rt"))

`some` returns the list, or ends the check with status 1 and one line that says what was looked for. A check
that is given its files as arguments does not ask: whoever names the files knows how many there are.
"""
import shutil
import subprocess


def some(check, what, found, fewest=1):
    """`found` as a list, when it has `fewest` entries or more; else the check ends here, red."""
    found = list(found)
    if len(found) < fewest:
        raise SystemExit(f"{check}: found {len(found)} {what}, and needs {fewest} or more. A check with nothing to judge "
                         f"has not passed: say where they went, in the list that {check} reads them from")
    return found


def tracked(root, *patterns):
    """The tracked files of the checkout at `root` that match one of git's patterns; all of them with none."""
    listed = subprocess.run(["git", "ls-files", "-z", "--", *patterns], cwd=root, capture_output=True, check=True).stdout
    return [path for path in listed.decode("utf-8", "surrogateescape").split("\0") if path]


def copy_tree(src, dst, ignore=()):
    """Copy a directory tree, skipping any names matching the patterns in `ignore`."""
    return shutil.copytree(src, dst, ignore=shutil.ignore_patterns(*ignore) if ignore else None)


def replace_once(text, old, new, where=None):
    """Replace `old` with `new` in `text`, raising ValueError unless `old` appears exactly once."""
    count = text.count(old)
    if count != 1:
        place = f" in {where}" if where else ""
        raise ValueError(f"the text to change occurs {count} times{place}, not once: {old}")
    return text.replace(old, new, 1)


def top(check):
    """The root of the repository the check was started in. Git lists and searches only the folder it runs in, so a check started in a folder judged that folder alone."""
    done = subprocess.run(["git", "rev-parse", "--show-toplevel"], capture_output=True, text=True)
    if done.returncode:
        raise SystemExit("{}: not started inside a git repository: {}".format(check, done.stderr.strip()[:300]))
    return done.stdout.strip()
