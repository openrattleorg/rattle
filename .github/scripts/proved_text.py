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
# With its brace: each of these words may also name a variable, and a line that changes one runs.
CLAUSE = re.compile(r"(?:requires|ensures|total_if|panics_only_if) (?:\w+ )?(?:\|[^|]*\| )?\{")
# A hint to the checker, a whole statement on its line. What follows one on its line runs, and stays.
# One with a comment in it stays: a comment in a comment could hide where the hint ends.
HINT = re.compile(r"prove! \{ (?:(?!/\*|\{-).)* \};")
# What a contract sees of a type. Nothing that runs is in it.
MODEL = re.compile(r"impl(?:<[^{]*>)? Model for ")
DROPPED = ("#![", "ghost {", "use ")
# An attribute with its whole line. What follows one on its line runs, and stays.
KEYED = re.compile(r"#\[keyed_by\([^()\]]*\)\]")
# The proved crate must export an item that the shipped one keeps to itself.
OWN = re.compile(r"(\s*)pub\(crate\) (?=(?:const |unsafe )*(?:fn|struct|trait|type|const) )")
# What may hold a quotation mark or a brace that is no code: a raw text (or the rest of the line, if it does not end there),
# a whole text, a character, a comment.
CLOSED = re.compile(r"""\b[bc]?r(#*)"(?:.*?"\1|(.*))|"(?:\\.|[^"\\])*"|'(?:\\.|[^\\'])'|//.*|/\*.*?\*/""")
# A clause follows a signature. After one of these the same words begin a statement or a value.
NO_SIGNATURE = (";", "{", "}", "(")
# Fewer marks than this means that the search is broken, or that proved code lost its mark.
FEWEST = 10


def is_header(line):
    return not line.strip() or line.startswith(DROPPED) or (line.startswith("//") and not line.startswith("///"))


def bare(line):
    """The line without its texts, characters and comments. A raw text that goes on in the next line leaves its mark."""
    return CLOSED.sub(lambda found: '"' if found[2] is not None else "", line)


def left_after(line, depth):
    """How deep the braces are after the line that began at depth, and the code after the brace that closes them all."""
    code = bare(line)
    for at, sign in enumerate(code):
        depth += (sign == "{") - (sign == "}")
        if sign == "}" and depth == 0:
            return left_after(code[at + 1:], 0)[0], code[at + 1:].strip().strip(";,")
    return depth, ""


def without_clauses(rt):
    """The lines of rt without its header, its contracts, its hints, its ghost members, its models and the names of its loops."""
    out, depth, after_clause, after_ghost, header = [], 0, False, False, True
    for line in rt.splitlines():
        header = header and is_header(line)
        text = line.strip()
        if header or text in ONLY_PROVED or KEYED.fullmatch(text):
            continue
        deeper, rest = left_after(line, depth)
        if HINT.fullmatch(text) and depth == deeper == 0 and not rest:
            continue
        if after_ghost and depth == 0 and not text:
            after_ghost = False  # the blank line after ghost members goes with them
            continue
        # What is passed over goes line by line. Code that follows it on its last line runs: the whole line stays, and differs.
        if rest and (depth > 0 or text.startswith("ghost ") or MODEL.match(text)):
            out.append(line)
            depth = deeper
        elif depth > 0:
            depth = deeper
            after_clause = depth == 0 and not after_ghost
            if after_clause and text == "};":  # the last clause of a trait's method
                out[-1] += ";"
        elif text.startswith("ghost "):
            depth, after_ghost = deeper, True
        elif MODEL.match(text):
            while out and out[-1].lstrip().startswith("///"):
                out.pop()
            depth, after_ghost = deeper, True
        elif CLAUSE.match(text) and not rest and out and not out[-1].endswith(NO_SIGNATURE):
            depth = deeper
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
    """The line, with the item that it declares made public."""
    return OWN.sub(r"\1pub ", line, count=1) if OWN.match(line) else line


def open_text(lines):
    """The number of the first line, from 0, that leaves a text open, or None."""
    return next((at for at, line in enumerate(lines) if '"' in bare(line)), None)


def compare(path, name, first, here):
    """What is wrong with one marked part of the file path, or None."""
    if here is None:
        return f"{path}:{first - 1}: no line '// END {name}'"
    proved = path.parent.parent / name
    if not proved.is_file():
        return f"{path}:{first - 1}: there is no {proved}"
    # In a text over several lines, a line may look like a contract or a declaration and would be passed over.
    for file, start, lines in ((path, first, here), (proved, 1, proved.read_text().splitlines())):
        if (at := open_text(lines)) is not None:
            return f"{file}:{start + at}: a text goes on in the next line, and this check reads line by line"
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
