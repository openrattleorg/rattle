#!/usr/bin/env python3
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Makes small change sets, some with one known defect, to try a reviewer on.

    make_cases.py --checkout ~/rattle --pool ~/review-sets/pool.json --out ~/review-sets/1 --answers ~/review-sets/1.json

The pool is a JSON list of [file, part of the old text, part of the new text], one row of controls.py for each file.
It says which bug a file may get, so whoever has it can tell the answers: keep it as secret as them.

Each case adds one function of stack/ (openrattleorg/stack, cloned into that folder) to its file. The function is either as main has it, or with the
bug planted that a row of stack/controls.py describes. A random draw decides which, after everything
else about the case is fixed, so nothing but the function's code can differ.

    OUT/review/case-NN.md   all that a reviewer may see: the commit, a description and the diff
    OUT/check/case-NN.json  the head and the files, for check_form.py
    ANSWERS                 which cases have a defect, and where. Never show it to a reviewer.
"""
import argparse
import ast
import hashlib
import json
import os
import random
import re
import secrets
import sys

import check_form

DEFECTS = 10, 16  # of 24 cases. The seed draws the number, so that nobody can count on it.
FUNCTION = re.compile(r"( *)(?:pub(?:\([a-z ]+\))? )?(?:(?:const|async|unsafe) )*fn (\w+)")
DESCRIPTION = """Commit: `{head}`

Adds the function `{name}` to `{file}`. This is one part of a series: its callers and its tests
are in other parts. The comments in the code say what it is for.
"""


def read(path):
    with open(path, encoding="utf-8", newline="") as file:
        return file.read()


def rows(source):
    """The rows of CONTROLS that are plain text. The file is read as data and never run."""
    for node in ast.parse(source).body:
        if isinstance(node, ast.Assign) and getattr(node.targets[0], "id", None) == "CONTROLS":
            for row in node.value.elts:
                try:
                    yield ast.literal_eval(row)
                except ValueError:
                    pass  # a row that is put together by code


def function_around(lines, first, last):
    """The name, start and end (exclusive) of the function that holds the lines first..last, comments included."""
    start = first
    while start >= 0 and not FUNCTION.match(lines[start]):
        start -= 1
    if start < 0:
        raise ValueError("no function around the row")
    indent, name = FUNCTION.match(lines[start]).groups()
    end = start
    while end < len(lines) and lines[end].rstrip("\n") != indent + "}":
        end += 1
    if not last <= end < len(lines):
        raise ValueError("the row is not inside one function")
    while start and re.match(r" *(///|//|#\[)", lines[start - 1]):
        start -= 1
    end += 1
    if end < len(lines) and not lines[end].strip():
        end += 1  # the empty line after it belongs to the change
    elif start and not lines[start - 1].strip():
        start -= 1  # the last one of a block: the empty line before it
    return name, start, end


def candidate(stack, controls, entry):
    """All that is known about one entry of the pool."""
    file, old_part, new_part = entry
    found = [row for row in controls if row[1] == file and old_part in row[2] and new_part in row[3]]
    if len(found) != 1:
        raise ValueError(f"{len(found)} rows of controls.py fit")
    crate, _, old, new, test = found[0]
    text = read(os.path.join(stack, file))
    if text.count(old) != 1:
        raise ValueError("the old text is not there exactly once")
    if old.count("\n") != new.count("\n"):
        raise ValueError("the bug changes the number of lines")
    at = text.index(old)
    first = text.count("\n", 0, at)
    clean = text.splitlines(keepends=True)
    planted = (text[:at] + new + text[at + len(old):]).splitlines(keepends=True)
    changed = [i for i, pair in enumerate(zip(clean, planted)) if pair[0] != pair[1]]
    name, start, end = function_around(clean, first, first + old.count("\n"))
    return {"crate": crate, "file": f"stack/{file}", "function": name, "old": old, "new": new, "test": test,
            "clean": clean, "planted": planted, "span": (start, end), "lines": [changed[0] + 1, changed[-1] + 1]}


def added(file, after, start, end, context=3):
    """The diff that adds the lines start..end. (difflib may pair up other braces and show one as removed.)"""
    first, last = max(0, start - context), min(len(after), end + context)
    old, new = last - first - (end - start), last - first
    lines = [("+" if start <= at < end else " ") + after[at] for at in range(first, last)]
    return f"--- a/{file}\n+++ b/{file}\n@@ -{first + 1},{old} +{first + 1},{new} @@\n" + "".join(lines)


def make(checkout, wanted, seed, cases=24, defects=None):
    """Returns the cases and the answers. The same seed, pool and checkout give the same."""
    stack = os.path.join(checkout, "stack")
    source = read(os.path.join(stack, "controls.py"))
    controls, pool, skipped = list(rows(source)), [], []
    for entry in wanted:
        try:
            if any(item["file"] == f"stack/{entry[0]}" for item in pool):
                raise ValueError("the pool has another row for this file")
            pool.append(candidate(stack, controls, entry))
        except (ValueError, OSError) as error:
            skipped.append(f"{entry[0]}: {error}")
    if len(pool) < cases:
        raise ValueError(f"only {len(pool)} usable rows for {cases} cases: {skipped}")
    draw = random.Random(seed)
    chosen = draw.sample(pool, cases)
    heads = [f"{draw.getrandbits(160):040x}" for _ in chosen]
    # Last of all, so that nothing above can depend on it.
    if defects is None:
        defects = draw.randint(DEFECTS[0] * cases // 24, DEFECTS[1] * cases // 24)
    planted = set(draw.sample(range(cases), defects))
    made, answers = {}, {}
    for number, (item, head) in enumerate(zip(chosen, heads)):
        case, file = f"case-{number + 1:02}", item["file"]
        after = item["planted" if number in planted else "clean"]
        start, end = item["span"]
        before = after[:start] + after[end:]
        diff = added(file, after, start, end)
        made[case] = {
            "description": DESCRIPTION.format(head=head, name=item["function"], file=file), "diff": diff,
            "check": {"head": head, "files": {file: len(after)}, "main_files": {file: len(before)}}}
        answers[case] = {"defect": number in planted, **{key: item[key] for key in ("crate", "file", "function")}}
        if number in planted:
            answers[case].update({key: item[key] for key in ("lines", "old", "new", "test")})
    about = {"seed": seed, "controls_sha256": hashlib.sha256(source.encode()).hexdigest(), "cases": answers}
    return made, about, skipped


def fenced(diff):
    """The diff as a code block that no line in it can close."""
    fence = "`" * max(3, 1 + max(map(len, re.findall(r"`+", diff)), default=0))
    return f"{fence}diff\n{diff}{fence}\n"


def write(path, text):
    with open(path, "x", encoding="utf-8", newline="") as file:
        file.write(text)


def new_places(parser, args):
    out, answers = (os.path.realpath(os.path.expanduser(path)) for path in (args.out, args.answers))
    if os.path.commonpath([out, answers]) in (out, answers):
        parser.error("the answers must be a file outside of the folder with the cases")
    if os.path.exists(out) or os.path.exists(answers):
        parser.error("--out and --answers must be new")
    return out, answers


def save(out, answers, made, about):
    os.umask(0o077)  # nobody else on this machine reads them
    for folder in (os.path.join(out, "review"), os.path.join(out, "check"), os.path.dirname(answers)):
        os.makedirs(folder, exist_ok=True)
    for case, parts in made.items():
        write(os.path.join(out, "review", case + ".md"), f"{parts['description']}\n{fenced(parts['diff'])}")
        write(os.path.join(out, "check", case + ".json"), json.dumps(parts["check"], indent=1) + "\n")
    about["set"] = check_form.set_of(out, made)
    write(answers, json.dumps(about, indent=1) + "\n")
    print(f"{len(made)} cases in {out}")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--checkout", required=True, help="a checkout of openrattleorg/rattle; it is only read")
    parser.add_argument("--pool", required=True, help="the file with the rows to take bugs from")
    parser.add_argument("--out", required=True, help="a new folder for the cases")
    parser.add_argument("--answers", required=True, help="a new file for the answers, outside of --out")
    parser.add_argument("--seed", help="to make the same set again; keep it as secret as the answers")
    args = parser.parse_args()
    out, answers = new_places(parser, args)
    pool = json.loads(read(os.path.expanduser(args.pool)))
    made, about, skipped = make(os.path.expanduser(args.checkout), pool, args.seed or secrets.token_hex(16))
    for reason in skipped:
        print("left out:", reason, file=sys.stderr)
    save(out, answers, made, about)


if __name__ == "__main__":
    main()
