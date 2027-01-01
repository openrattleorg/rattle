#!/usr/bin/env python3
"""Checks that the shipped text of a proved file is the proved text.

A file of stack/ in the Rust dialect holds the text of a proved .rt file without its contracts, between the lines
"// BEGIN NAME.rt, ..." and "// END NAME.rt" (NAME.rt is relative to the crate's folder). The build of
the crate can't compare the two: Rattle's include_str! reads no file outside src/.

    proved_text.py [ROOT]
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
BEGIN = re.compile(r"// BEGIN (\S+\.rt)\b.*")
LABEL = re.compile(r"'[a-z_]+: (?=(?:for|while|loop)\b)")
ONLY_PROVED = ("#[total]", "#[never_panics]")
DROPPED = ("#![", "ghost {", "use ")
# The proved crate must export a function that the shipped one keeps to itself.
OWN = "pub(crate) fn "
# Fewer marks than this means that the search is broken, or that proved code lost its mark.
FEWEST = 10


def is_header(line):
    return not line.strip() or line.startswith(DROPPED) or (line.startswith("//") and not line.startswith("///"))


def without_clauses(rt):
    """The lines of rt without its header, its contracts, its ghost members and the names of its loops."""
    out, depth, after_clause, after_ghost, header = [], 0, False, False, True
    for line in rt.splitlines():
        header = header and is_header(line)
        text = line.strip()
        if header or text in ONLY_PROVED:
            continue
        braces = line.count("{") - line.count("}")
        if after_ghost and depth == 0 and not text:
            after_ghost = False  # the blank line after ghost members goes with them
            continue
        if depth > 0:
            depth += braces
            after_clause = depth == 0 and not after_ghost
        elif text.startswith("ghost "):
            depth, after_ghost = braces, True
        elif text.startswith(("requires ", "ensures ")):
            depth = braces
            after_clause = depth == 0
            if text.endswith("};"):  # the last clause of a trait's method
                out[-1] += ";"
        elif after_clause and text == "{":
            out[-1] += " {"
            after_clause = False
        else:
            out.append(LABEL.sub("", line))
            after_clause = after_ghost = False
    while out and not out[-1]:
        out.pop()
    return out


def marks(text):
    """(name, first line's number, lines) of each marked part, or (name, line, None) if its end is missing."""
    lines = text.splitlines()
    for at, line in enumerate(lines):
        if found := BEGIN.fullmatch(line):
            name = found[1]
            end = f"// END {name}"
            yield name, at + 2, lines[at + 1:lines.index(end)] if end in lines[at:] else None


def declared(line):
    """The line, with the function that it declares made public."""
    return f"pub fn {line[len(OWN):]}" if line.startswith(OWN) else line


def compare(path, name, first, here):
    """What is wrong with one marked part of the file path, or None."""
    if here is None:
        return f"{path}:{first - 1}: no line '// END {name}'"
    proved = path.parent.parent / name
    if not proved.is_file():
        return f"{path}:{first - 1}: there is no {proved}"
    here = list(here)
    while here and not here[-1]:
        here.pop()
    there = without_clauses(proved.read_text())
    for at, (a, b) in enumerate(zip(here, there)):
        if a != b and declared(a) != b:
            return f"{path}:{first + at}: differs from the proved {name}:\n  shipped: {a}\n  proved:  {b}"
    if len(here) != len(there):
        return f"{path}: {len(here)} lines between the marks of {name}, but {len(there)} proved ones"
    return None


def main(argv):
    root = Path(argv[0]) if argv else ROOT
    found = [(path, *it) for path in sorted(root.glob("stack/**/src/**/*.r[st]")) for it in marks(path.read_text())]
    wrong = [it for it in (compare(*each) for each in found) if it]
    if len(found) < FEWEST:
        wrong.append(f"only {len(found)} files hold proved text, but there were {FEWEST}")
    print("\n".join(wrong) if wrong else f"proved_text: {len(found)} shipped texts are the proved ones")
    return 1 if wrong else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
