#!/usr/bin/env python3
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

"""Checks the language reference against its tests.

A page in rattle/docs/language/ labels each statement with a line `r[name]`, or
`r[name] differs` when Rattle departs from Rust there. A test says which
statements it shows with a comment `// reference: name, other-name`. This script
fails when

  * a statement has no test,
  * a test names a statement that no page has,
  * a statement is labelled twice, or its name isn't dotted lower case,
  * a label has no sentence under it,
  * a fenced block `rattle from=PATH` has lines that PATH doesn't have, or
  * a test that names a statement has no expected output beside it (a `.stderr`
    for a refusal in rattle/tests/errors; for a program in rattle/tests/language,
    the BUILD.bazel of its own folder, or of the folder above `src`, `proofs` or
    `specs`, and each file that the BUILD.bazel names as its `output`).

Usage: python3 .github/scripts/language_reference.py [--root DIR]

It prints one line per page and exits with 1 when anything fails. Standard
library only.
"""

import argparse
import os
import re
import sys

PAGES = "rattle/docs/language"
TESTS = "rattle/tests"
LANGUAGE_TESTS = "rattle/tests/language"
ERROR_TESTS = "rattle/tests/errors"

NAME = re.compile(r"[a-z][a-z0-9]*(?:-[a-z0-9]+)*(?:\.[a-z0-9]+(?:-[a-z0-9]+)*)+")
LABEL = re.compile(r"^r\[([^\]\s]*)\](?: +(differs))?\s*$")
ANNOTATION = re.compile(r"^\s*(?://|--)\s*reference:\s*(.*?)\s*$")
FENCE = re.compile(r"^(`{3,})(.*)$")
SOURCE = re.compile(r"(?:^|\s)from=(\S+)")
OUTPUT = re.compile(r'^\s*output\s*=\s*"([^"]+)"')
SUFFIXES = (".rt", ".rs", ".antt")


def read_lines(path):
    try:
        with open(path, encoding="utf-8", errors="replace") as handle:
            return handle.read().splitlines()
    except OSError:
        return None


def parse_page(path, text):
    """Returns (statements, snippets, problems) of one page's lines.

    statements: name -> (line number, differs)
    snippets: (line number, source path, lines of the block)
    """
    statements, snippets, problems = {}, [], []
    fence = None  # (marker, first line number, source, lines)
    for number, line in enumerate(text, 1):
        opening = FENCE.match(line)
        if fence:
            if opening and opening.group(1) == fence[0] and not opening.group(2).strip():
                if fence[2]:
                    snippets.append((fence[1], fence[2], fence[3]))
                fence = None
            else:
                fence[3].append(line)
            continue
        if opening:
            source = SOURCE.search(opening.group(2))
            fence = (opening.group(1), number, source.group(1) if source else None, [])
            continue
        label = LABEL.match(line)
        if label:
            name = label.group(1)
            if not NAME.fullmatch(name):
                problems.append(f"{path}:{number}: `{name}` is not a dotted lower case name")
            elif name in statements:
                problems.append(f"{path}:{number}: `{name}` is labelled twice (first at line {statements[name][0]})")
            else:
                statements[name] = (number, label.group(2) is not None)
            following = text[number] if number < len(text) else ""
            if not following.strip() or LABEL.match(following) or following.startswith(("#", "```")):
                problems.append(f"{path}:{number}: `{name}` has no sentence under it")
        elif line.startswith("r[") and "]" in line:
            problems.append(f"{path}:{number}: a label has to be alone on its line, as `r[name]` or `r[name] differs`")
    if fence:
        problems.append(f"{path}:{fence[1]}: a fenced block is never closed")
    return statements, snippets, problems


def annotations(root):
    """Yields (path, line number, names) for each `reference:` comment under rattle/tests."""
    base = os.path.join(root, TESTS)
    for folder, folders, files in os.walk(base):
        folders[:] = sorted(d for d in folders if not d.startswith(("bazel-", ".")))
        for name in sorted(files):
            if not name.endswith(SUFFIXES):
                continue
            path = os.path.join(folder, name)
            lines = read_lines(path)
            if lines is None:
                continue
            for number, line in enumerate(lines, 1):
                found = ANNOTATION.match(line)
                if found:
                    names = [part.strip() for part in found.group(1).split(",") if part.strip()]
                    yield os.path.relpath(path, root).replace(os.sep, "/"), number, names


def build_folder(root, path):
    """The folder whose BUILD.bazel builds the test at `path`: its own, or its parent for src, proofs or specs."""
    folder = os.path.dirname(os.path.join(root, path))
    if os.path.basename(folder) in ("src", "proofs", "specs"):
        folder = os.path.dirname(folder)
    return folder


def has_build_file(root, path):
    """True if the folder that builds the test at `path` has a BUILD.bazel."""
    return os.path.exists(os.path.join(build_folder(root, path), "BUILD.bazel"))


def missing_outputs(root, path):
    """The files that the BUILD.bazel of the test at `path` names as `output = "..."` and that are not there."""
    folder = build_folder(root, path)
    lines = read_lines(os.path.join(folder, "BUILD.bazel")) or []
    named = [m.group(1) for line in lines for m in [OUTPUT.search(line)] if m]
    return [name for name in named if not os.path.exists(os.path.join(folder, name))]


def without_marks(lines):
    return [line.strip() for line in lines if line.strip() and not ANNOTATION.match(line)]


def contains(haystack, needle):
    if not needle:
        return True
    for start in range(len(haystack) - len(needle) + 1):
        if haystack[start:start + len(needle)] == needle:
            return True
    return False


def check(root):
    """Returns (problems, rows). A row is (page, statements, differing, tested)."""
    problems, rows = [], []
    defined = {}  # name -> page
    pages = os.path.join(root, PAGES)
    names = sorted(n for n in os.listdir(pages) if n.endswith(".md") and n != "README.md") if os.path.isdir(pages) else []
    parsed = {}
    for page in names:
        path = f"{PAGES}/{page}"
        text = read_lines(os.path.join(root, path)) or []
        statements, snippets, found = parse_page(path, text)
        problems += found
        for name in statements:
            if name in defined:
                problems.append(f"{path}: `{name}` is also labelled in {defined[name]}")
            else:
                defined[name] = path
        for number, source, block in snippets:
            target = read_lines(os.path.join(root, source))
            if target is None:
                problems.append(f"{path}:{number}: the block names {source}, which isn't there")
            elif not contains(without_marks(target), without_marks(block)):
                problems.append(f"{path}:{number}: the block's lines are not in {source}")
        parsed[page] = statements

    tested = {}
    for path, number, found in annotations(root):
        if not found:
            problems.append(f"{path}:{number}: `reference:` names nothing")
        for name in found:
            if name not in defined:
                problems.append(f"{path}:{number}: no page has a statement `{name}`")
            else:
                tested.setdefault(name, []).append(path)
        if found:
            if path.startswith(ERROR_TESTS + "/"):
                if not os.path.exists(os.path.join(root, os.path.splitext(path)[0] + ".stderr")):
                    problems.append(f"{path}:{number}: the refusal has no .stderr beside it")
            elif path.startswith(LANGUAGE_TESTS + "/"):
                if not has_build_file(root, path):
                    problems.append(f"{path}:{number}: the program has no BUILD.bazel in its folder")
                else:
                    for name in missing_outputs(root, path):
                        problems.append(f"{path}:{number}: the program has no {name} beside its BUILD.bazel")
            else:
                problems.append(f"{path}:{number}: a reference test belongs in {LANGUAGE_TESTS} or {ERROR_TESTS}")

    for page in names:
        statements = parsed[page]
        for name, (number, _) in statements.items():
            if name not in tested:
                problems.append(f"{PAGES}/{page}:{number}: `{name}` has no test")
        rows.append((page, len(statements), sum(1 for _, differs in statements.values() if differs),
                     sum(1 for name in statements if name in tested)))
    return problems, rows


def main(argv):
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--root", default=os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
    args = parser.parse_args(argv)
    root = os.path.abspath(args.root)
    problems, rows = check(root)
    if not rows:
        problems.append(f"{PAGES} has no page to check")
    for page, count, differing, tested in rows:
        print(f"{page}: {count} statements, {differing} differ from Rust, {tested} tested")
    for problem in problems:
        print(f"error: {problem}")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
