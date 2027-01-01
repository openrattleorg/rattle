#!/usr/bin/env python3
# Copyright 2026 Anthropic PBC
# SPDX-License-Identifier: Apache-2.0

"""Compares the debug-only checks in antt's crates with docs/debug-only-checks.md.

A debug-only place is a line of code that mentions debug_assert!, debug_assert_eq!, debug_assert_ne!
or debug_assertions. Places are counted by file and enclosing item, not by line, so that an edit
elsewhere in the file changes nothing. It reads src and build.rs of each crate under crates/ and kernels/, but
for folders that hold a file NOT-LISTED, and except the files of a module declared under #[cfg(test)]. A test inside another file is read like any other code:
to skip it the program would have to find where it ends, and a slip there would hide real code.

  places.py --check   compare with the table; exit 1 and say what to do if they differ
  places.py --list    print what is found: file, item, number of places (tab-separated)
  places.py --cases   run the program's own cases (below); exit 1 if one fails
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
TABLE = ROOT / "docs" / "debug-only-checks.md"
LETTERS = "KPRNSDOLT"
PLACE = re.compile(r"\bdebug_assert(?:_eq|_ne)?\s*!|\bdebug_assertions\b")
HEADER = re.compile(
    r"^[ \t]*(?:pub(?:\([^)]*\))?[ \t]+)?(?:(?:unsafe|const|async|default|extern)[ \t]+)*"
    r"(fn\b|mod\b|struct\b|enum\b|union\b|trait\b|impl\b|macro_rules!)\s*((?:<[^{;]*?>\s*)?[^{;(]*)",
    re.M,
)
# A line comment, a string or a char literal, or the start of a block comment or of a raw string, whose #s are group 1.
NOT_CODE = re.compile(
    r"""//[^\n]*|/\*|[bc]?r(#*)"|"[^"\\]*(?:\\[\s\S][^"\\]*)*\\?"?|'(?:\\.[^']*|[^\\'])'"""
)
BLOCK_COMMENT_MARK = re.compile(r"/\*|\*/")
TEST_MODULE = re.compile(
    r"#\[cfg\(test\)\]\s*(?:#\[[^\]]*\]\s*)*(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*;"
)


class Unreadable(Exception):
    pass


def blanked(src):
    """src with comments, strings and char literals, delimiters included, turned to spaces (newlines
    kept). Raises Unreadable if the brackets of what is left do not pair up: then some code may have
    been taken for a string or a comment, and a place in it would be missed."""
    out, i, n = [], 0, len(src)
    while m := NOT_CODE.search(src, i):
        j = m.end()
        if m[0] == "/*":
            depth = 1
            while depth and (mark := BLOCK_COMMENT_MARK.search(src, j)):
                depth, j = depth + (1 if mark[0] == "/*" else -1), mark.end()
            j = n if depth else j
        elif m[1] is not None:
            j = src.find('"' + m[1], j)
            j = n if j < 0 else j + 1 + len(m[1])
        out += src[i : m.start()], re.sub(r"[^\n]", " ", src[m.start() : j])
        i = j
    code, open_ = "".join(out) + src[i:], []
    for c in re.findall(r"[][(){}]", code):
        if c in "([{":
            open_.append(c)
        elif not open_ or open_.pop() + c not in ("()", "[]", "{}"):
            raise Unreadable
    if open_:
        raise Unreadable
    return code


def test_modules(path, code):
    """The files and folders of the modules that the file at path declares under #[cfg(test)]."""
    home = (
        path.parent if path.stem in ("lib", "main", "mod") else path.parent / path.stem
    )
    for m in TEST_MODULE.finditer(code):
        yield home / (m.group(1) + ".rs")
        yield home / m.group(1)


def name_of(kind, rest):
    rest = " ".join(rest.split())
    for _ in range(4):
        rest = re.sub(r"<[^<>]*>", "", rest)
    rest = rest.split(" where ")[0].strip()
    if kind == "impl":
        return rest.split(" for ")[-1].split("::")[-1].strip()
    return re.match(r"\w*", rest).group(0)


def groups_in(code):
    """{item: number of places} for one file's blanked code. The item is the innermost fn around the
    place, with the type or trait whose block it stands in; outside any fn, the innermost named item."""
    found, stack, pending, round_, line, seen = {}, [], None, 0, 1, set()
    places = {m.start() for m in PLACE.finditer(code)}
    if not places:
        return found
    headers = {m.start(1): m for m in HEADER.finditer(code)}
    for i, c in enumerate(code):
        if i in headers:
            m = headers[i]
            pending = (m.group(1), name_of(m.group(1), m.group(2)))
        if i in places and line not in seen:
            seen.add(line)
            fns = [k for k, (kind, _) in enumerate(stack) if kind == "fn"]
            named = [s for s in stack if s[1]]
            if fns:
                owner = next(
                    (
                        s[1]
                        for s in reversed(stack[: fns[-1]])
                        if s[0] in ("impl", "trait")
                    ),
                    None,
                )
                item = (owner + "::" if owner else "") + stack[fns[-1]][1]
            else:
                item = named[-1][1] if named else "(file)"
            found[item] = found.get(item, 0) + 1
        if c == "{":
            stack.append(pending or ("", ""))
            pending = None
        elif c == "}":
            stack.pop()
            pending = None
        elif c in "([":
            round_ += 1
        elif c in ")]":
            round_ -= 1
        elif c == ";" and round_ == 0:
            pending = None
        elif c == "\n":
            line += 1
    return found


def found():
    """({(file, item): places}, [what is wrong]) for the tree, but for folders that hold a file NOT-LISTED."""
    files = [
        p
        for part in ("src/**/*.rs", "build.rs")
        for at in ("crates/*", "kernels/*", "kernels/*/*")
        for p in sorted(ROOT.glob(f"{at}/{part}"))
        if not any((it / "NOT-LISTED").exists() for it in p.parents)
    ]
    codes, bad = {}, []
    for p in files:
        try:
            codes[p] = blanked(p.read_text())
        except Unreadable:
            bad.append(
                f"{p.relative_to(ROOT)}: places.py cannot read this file: once comments and strings are taken out, "
                "its brackets do not pair up. If the file compiles, the tool is wrong: fix blanked() in "
                "tools/debug-only-places/places.py and add this shape to CASES"
            )
    tests = {t for p, code in codes.items() for t in test_modules(p, code)}
    out = {}
    for p, code in codes.items():
        if p in tests or tests & set(p.parents):
            continue
        for item, n in groups_in(code).items():
            out[(p.relative_to(ROOT).as_posix(), item)] = n
    return out, bad


def listed(text):
    """({(file, item): places}, [what is wrong]) for the table's text."""
    out, bad = {}, []
    for k, row in enumerate(text.splitlines(), 1):
        cells = [c.strip().strip("`") for c in row.strip().strip("|").split("|")]
        if len(cells) < 5 or not cells[0].startswith(("crates/", "kernels/")):
            continue
        at = f"docs/{TABLE.name} line {k}"
        if (
            not cells[2].isdigit()
            or cells[2] == "0"
            or not cells[3]
            or set(cells[3]) - set(LETTERS + " ")
            or not cells[4]
        ):
            bad.append(
                f"{at}: this row needs a number above 0 under 'places', one or more of the letters "
                f"{' '.join(LETTERS)} under 'letter', and a reason"
            )
        elif (cells[0], cells[1]) in out:
            bad.append(f"{at}: a second row for {cells[1]} in {cells[0]}: keep one")
        else:
            out[(cells[0], cells[1])] = int(cells[2])
    return out, bad


# Made-up Rust, and what groups_in finds in it ("unreadable": blanked refuses it).
CASES = [
    (
        "fn f() { debug_assert!(a); debug_assert_eq!(b, c);\n debug_assert_ne!(d, e); }",
        {"f": 2},
    ),
    (
        "impl<T: Copy> Tr<T> for Ty<T> {\n fn g(&self) {\n if cfg!(debug_assertions) {}\n }\n}",
        {"Ty::g": 1},
    ),
    (
        "impl<A, B> Ty<A, B>\nwhere\n A: Copy,\n B: Copy,\n{\n fn g() {\n debug_assert!(a);\n }\n}",
        {"Ty::g": 1},
    ),
    ("impl Ty {\n #[cfg(debug_assertions)]\n fn only(&self) {}\n}", {"Ty": 1}),
    (
        '#[cfg(all(debug_assertions, feature = "x"))]\nconst A: bool = true;',
        {"(file)": 1},
    ),
    (
        "#[cfg(not(debug_assertions))]\nconst A: u8 = 1 << 4;\nfn f() {\n debug_assert!(a < b);\n}",
        {"(file)": 1, "f": 1},
    ),
    (
        "fn f(h: impl FnMut(u8)) {\n fn inner() {\n debug_assert!(x);\n }\n}",
        {"inner": 1},
    ),
    ("fn f(x: [u8; 4]) -> [u8; 4] {\n debug_assert!(x);\n x\n}", {"f": 1}),
    ('pub unsafe extern "C" fn f() {\n debug_assert!(x);\n}', {"f": 1}),
    ("macro_rules! m {\n () => {\n debug_assert!(x)\n };\n}", {"m": 1}),
    (
        'fn f() {\n // debug_assert!(a)\n /* x /* y */ debug_assert!(b) */\n let s = "debug_assert!(d)";\n}',
        {},
    ),
    ('fn f() {\n let s = "a \\" debug_assert!(b)";\n debug_assert!(c);\n}', {"f": 1}),
    (
        'fn f() {\n let s = r#"a " debug_assert!(d)"#;\n let c = \'"\';\n let l: &\'static str = s;\n debug_assert!(e);\n}',
        {"f": 1},
    ),
    (
        'fn f() {\n let s = cr"C:\\";\n let t = br##"x"# "##;\n}\nfn g() {\n debug_assert!(e);\n}',
        {"g": 1},
    ),
    ("fn f() {\n let a = '{';\n let b = '\\'';\n debug_assert!(e);\n}", {"f": 1}),
    # (test code inside a file is read like the rest)
    (
        "#[cfg(test)]\nmod tests {\n fn t() {\n debug_assert!(a);\n }\n}\nfn f() {\n debug_assert!(b);\n}",
        {"t": 1, "f": 1},
    ),
    (
        "struct T(#[cfg(test)] Option<u8>);\nimpl S {\n fn real() {\n debug_assert!(a);\n }\n}",
        {"S::real": 1},
    ),
    ("fn f() {\n my_debug_assert!(a);\n let debug_assertions_on = 1;\n}", {}),
    ('fn f() {\n let s = "never closed;\n}', "unreadable"),
    ("fn f() {\n debug_assert!(a);\n", "unreadable"),
]
# A file's path and text, and the module files that test_modules leaves out.
MODULE_CASES = [
    (
        "src/lib.rs",
        "#[cfg(test)]\n#[allow(\n clippy::x,\n)]\nmod tests;\nmod real;",
        ["src/tests.rs", "src/tests"],
    ),
    ("src/a/mod.rs", "#[cfg(test)]\npub(crate) mod t;", ["src/a/t.rs", "src/a/t"]),
    (
        "src/interval.rs",
        '#[cfg(test)] mod dense;\n#[cfg(feature = "x")]\nmod other;',
        ["src/interval/dense.rs", "src/interval/dense"],
    ),
]
# A table's text, the rows that listed reads, and how many faults it finds.
TABLE_CASES = [
    (
        "| `crates/a/src/x.rs` | `T::f` | 2 | R P | why \\| so |",
        {("crates/a/src/x.rs", "T::f"): 2},
        0,
    ),
    (
        "| crates/a/src/x.rs | f | 1 | R | why |\n| crates/a/src/x.rs | f | 2 | N | why |",
        {("crates/a/src/x.rs", "f"): 1},
        1,
    ),
    ("| crates/a/src/x.rs | f | 0 | R | why |", {}, 1),
    ("| crates/a/src/x.rs | f | 1 | Z | why |", {}, 1),
    ("| crates/a/src/x.rs | f | 1 | R | |", {}, 1),
    ("| file | item | places | letter | why |\n|---|---|---|---|---|", {}, 0),
]


def cases():
    bad = []
    for src, want in CASES:
        try:
            got = groups_in(blanked(src))
        except Unreadable:
            got = "unreadable"
        if got != want:
            bad.append((src, want, got))
    for path, src, want in MODULE_CASES:
        got = [
            p.as_posix()
            for p in test_modules(pathlib.PurePosixPath(path), blanked(src))
        ]
        if got != want:
            bad.append((src, want, got))
    for text, rows, faults in TABLE_CASES:
        got = listed(text)
        if (got[0], len(got[1])) != (rows, faults):
            bad.append((text, (rows, faults), got))
    for src, want, got in bad:
        print(
            f"places.py's own case fails, so the tool is wrong, not the crates: on {src!r} it found {got}, "
            f"expected {want}. Fix tools/debug-only-places/places.py."
        )
    return 1 if bad else 0


def main():
    if sys.argv[1:] == ["--cases"]:
        return cases()
    here, bad = found()
    if sys.argv[1:] == ["--list"]:
        for (f, item), n in sorted(here.items()):
            print(f"{f}\t{item}\t{n}")
        print("\n".join(bad), file=sys.stderr)
        return 1 if bad else 0
    table, more = listed(TABLE.read_text())
    bad += more
    for key in sorted(set(here) | set(table)):
        have, want = here.get(key, 0), table.get(key, 0)
        if want == 0:
            bad.append(
                f"{key[0]}: {key[1]} has {have} line(s) that mention debug_assert or debug_assertions, and no row"
            )
        elif have != want:
            bad.append(
                f"{key[0]}: {key[1]} has {have} line(s) that mention debug_assert or debug_assertions; its row says {want}"
            )
    if bad:
        print("docs/debug-only-checks.md does not match the code:")
        print("\n".join("  " + b for b in bad))
        print(
            "For each line above: if you removed or moved a check, or renamed the function it is in, fix that row's "
            "count or item (delete the row if none are left).\n"
            "For a new debug_assert!: if a false condition could let a release build give a silent wrong answer, "
            "make it assert!.\n"
            'Otherwise give its item a row with a letter and a reason ("How to read a row" in that file).\n'
            "Run again: python3 tools/debug-only-places/places.py --check   (--list prints every item and count found)"
        )
        return 1
    print(
        f"   ok: all {sum(here.values())} lines that mention debug_assert or debug_assertions, in {len(here)} items, have their rows"
    )
    return 0


if __name__ == "__main__":
    sys.dont_write_bytecode = True
    sys.exit(main())
