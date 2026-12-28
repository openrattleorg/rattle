#!/usr/bin/env python3
# Copyright 2026 Anthropic PBC
# SPDX-License-Identifier: Apache-2.0

"""Lists the recursions of a crate that neither check the stack budget nor are excused with a bound.

README.md says what it reads, what it prints and what it cannot see. Below, a function that checks the
stack budget "asks".

usage: recursion_audit.py [--allowed FILE] [--list-allowed-unused] [--list-excused] CRATE.ll ...
status: 0 nothing to report; 1 something; 2 it could not tell
"""

import os
import re
import subprocess
import sys
import traceback

DEFINE = re.compile(r'^define .*?@"?([A-Za-z0-9_.$]+)"?\(')
SYMBOL = re.compile(r'@"?([A-Za-z0-9_.$]+)"?')
CALL = re.compile(r'\b(?:call|invoke)\b[^@%\n]*?@"?([A-Za-z0-9_.$]+)"?\(')
LABEL = re.compile(r'^"?([A-Za-z0-9_.$-]+)"?:')
TARGET = re.compile(r'label %"?([A-Za-z0-9_.$-]+)"?')
ASKS = re.compile(r"::stack_address\b|::probe_stack\b")
HELPER = re.compile(r"::(probe|gives_out|descend)(::<.*>)?$|termmap::Steps>::step$")
CLOSURE = re.compile(r"^(.*)::\{closure#\d+\}$")
OURS = re.compile(
    r"^<?[&(\[]*(?:mut )?antt_| as antt_|^core::ptr::drop_in_place::<antt_"
)


def fail(why):
    """It could not tell: status 2, where 1 says that something is open."""
    print(why, file=sys.stderr)
    sys.exit(2)


def read(paths):
    """For every function and every constant that the files define: the symbols that it names

    Not only what a body calls: a function whose address is taken (a function pointer, a slot of a
    vtable, a table in a static, what 'write!' puts into its arguments) may be called by whoever is
    handed it. A constant is a node, so that a body that names a vtable reaches the vtable's slots.
    """
    graph = {}
    for i, path in enumerate(paths):
        # (a constant's name, '@vtable.3', is the file's own)
        with open(path, errors="replace") as f:
            constants = {m.group(1) for m in map(SYMBOL.match, f) if m}

        def named(text, i=i, constants=constants):
            return {
                f"{i}:{s}" if s in constants else s
                for s in SYMBOL.findall(text)
                if not s.startswith("llvm.")
            }

        here = None
        with open(path, errors="replace") as f:
            for line in f:
                if here is None:
                    if line.startswith("define "):
                        m = DEFINE.match(line)
                        if m:
                            here = graph.setdefault(m.group(1), set())
                    elif line.startswith("@"):
                        m = SYMBOL.match(line)
                        graph.setdefault(f"{i}:{m.group(1)}", set()).update(
                            named(line[m.end() :])
                        )
                elif line.startswith("}"):
                    here = None
                elif "@" in line:
                    here |= named(line)
    return graph


def plain(n):
    """A demangled name without its type arguments, and a closure's as the function's that it is written in."""

    def level(
        s,
    ):  # for each character, how many '<' are open before it ('->' closes none)
        depth, out = 0, []
        for i, c in enumerate(s):
            if c == ">" and s[i - 1] != "-":
                depth -= 1
            out.append(depth)
            if c == "<":
                depth += 1
        return out

    # '<F as Trait>::method': F stands for it if F is a closure
    if n.startswith("<"):
        at = level(n)
        i = next(
            (i for i in range(len(n)) if at[i] == 1 and n.startswith(" as ", i)), None
        )
        if i is not None and "::{closure#" in plain_args(n[1:i], level):
            n = re.sub(r"^&(mut )?", "", n[1:i])
    return re.sub(r"::\{closure#\d+\}.*$", "", plain_args(n, level))


def plain_args(n, level):
    """'n' without each '::<..>' or '<..>' that stands outside every other, but for one that it begins with."""
    at, out, i = level(n), [], 0
    while i < len(n):
        if i and at[i] == 0 and (n.startswith("::<", i) or n[i] == "<"):
            i = n.index("<", i) + 1
            while i < len(n) and at[i] > 0:
                i += 1
            i += 1
        else:
            out.append(n[i])
            i += 1
    return "".join(out)


def demangled(symbols):
    # ('-i': without it binutils prints each crate's disambiguator, as in 'antt_elab[846817f741e279d3]::')
    # (macOS's c++filt, which is LLVM's, doesn't print it and refuses '-i')
    for tool in (["rustfilt"], ["llvm-cxxfilt"], ["c++filt", "-i"], ["c++filt"]):
        try:
            out = subprocess.run(
                tool,
                input="\n".join(symbols),
                capture_output=True,
                text=True,
                check=True,
            )
        except (FileNotFoundError, subprocess.CalledProcessError):
            continue
        # (Rust 1.99 names the compiler's drop code 'drop_glue'; the list goes by the older name)
        names = out.stdout.replace(
            "core::ptr::drop_glue::", "core::ptr::drop_in_place::"
        ).split("\n")
        # (an older c++filt leaves many v0 symbols as they are)
        if sum(n.startswith("_R") for n in names) * 100 < len(symbols):
            return dict(zip(symbols, names, strict=False))
    fail(
        "recursion-audit: needs a rustfilt, llvm-cxxfilt or c++filt that reads Rust's v0 symbols"
    )


def cycles(nodes, out):
    """the strongly connected components that hold a cycle (Tarjan's, by a loop)"""
    index, low, on, stack, found = {}, {}, set(), [], []
    for root in nodes:
        if root in index:
            continue
        index[root] = low[root] = len(index)
        stack.append(root)
        on.add(root)
        work = [(root, iter(out(root)))]
        while work:
            v, rest = work[-1]
            for w in rest:
                if w not in index:
                    index[w] = low[w] = len(index)
                    stack.append(w)
                    on.add(w)
                    work.append((w, iter(out(w))))
                    break
                if w in on:
                    low[v] = min(low[v], index[w])
            else:
                work.pop()
                if work:
                    low[work[-1][0]] = min(low[work[-1][0]], low[v])
                if low[v] == index[v]:
                    part = []
                    while True:
                        w = stack.pop()
                        on.discard(w)
                        part.append(w)
                        if w == v:
                            break
                    if len(part) > 1 or v in out(v):
                        found.append(part)
    return found


def asks_late(paths, wanted, is_ask, same_cycle):
    """For each function of 'wanted': what it may call of its own cycle before it has asked, if anything

    Over the function's basic blocks: "has asked on every path to here", by the usual forward fixpoint.
    A call asks; whatever the body NAMES before that, called or handed on, counts as called.
    """
    bodies, file_of = {}, {}
    for path in paths:
        here = None
        with open(path, errors="replace") as f:
            for line in f:
                if here is None:
                    m = DEFINE.match(line) if line.startswith("define ") else None
                    if m and m.group(1) in wanted and m.group(1) not in bodies:
                        here = bodies.setdefault(m.group(1), [])
                        file_of[m.group(1)] = paths.index(path)
                elif line.startswith("}"):
                    here = None
                else:
                    here.append(line)
    late = {}
    for f, lines in bodies.items():
        blocks, order = {}, []
        for line in lines:
            m = LABEL.match(line)
            if m or not order:
                order.append(m.group(1) if m else "")
                blocks[order[-1]] = []
            if not m:
                blocks[order[-1]].append(line)
        calls = {
            b: [m.group(1) for m in map(CALL.search, ls) if m]
            for b, ls in blocks.items()
        }
        names = {
            b: [(CALL.search(l), SYMBOL.findall(l)) for l in ls if "@" in l]
            for b, ls in blocks.items()
        }
        before = {b: set() for b in blocks}
        for b, ls in blocks.items():
            for t in TARGET.findall("".join(ls)):
                if t in before:
                    before[t].add(b)
        asked_in = {b: any(map(is_ask, cs)) for b, cs in calls.items()}
        # (a block that nothing reaches counts as asked)
        asked_at = {b: b != order[0] for b in blocks}
        moved = True
        while moved:
            moved = False
            for b in order[1:]:
                v = all(asked_at[p] or asked_in[p] for p in before[b])
                moved, asked_at[b] = moved or v != asked_at[b], v
        for b in order:
            asked = asked_at[b]
            for m, symbols in names[b]:
                asked = asked or bool(m and is_ask(m.group(1)))
                for c in (
                    ()
                    if asked
                    else [x for s in symbols for x in (s, f"{file_of[f]}:{s}")]
                ):
                    if same_cycle(f, c):
                        late.setdefault(f, set()).add(c)
    return late


def main():
    args = sys.argv[1:]
    allowed_file, list_unused, list_excused = None, False, False
    if "--allowed" in args:
        i = args.index("--allowed")
        if i + 1 == len(args):
            fail(__doc__)
        allowed_file = args[i + 1]
        del args[i : i + 2]
    if "--list-allowed-unused" in args:
        args.remove("--list-allowed-unused")
        list_unused = True
    if "--list-excused" in args:
        args.remove("--list-excused")
        list_excused = True
    if not args:
        fail(__doc__)
    crates = [re.sub(r"-[0-9a-f]+\.ll$", "", os.path.basename(a)) for a in args]
    for a, crate in zip(args, crates, strict=False):
        if a.startswith("-"):
            fail(f"recursion-audit: no such option: {a}\n{__doc__}")
        if not os.path.isfile(a):
            fail(
                f"recursion-audit: no such file: {a} (was the crate built with --emit=llvm-ir?)"
            )
        if crates.count(crate) > 1:
            both = ", ".join(
                b for b, c in zip(args, crates, strict=False) if c == crate
            )
            fail(
                f"recursion-audit: two files of {crate}: one is of an older build; remove it: {both}"
            )
    graph = read(args)
    if not graph:
        fail("recursion-audit: the files define no function")
    name = demangled(sorted(set(graph) | {c for cs in graph.values() for c in cs}))
    by_name = {}
    for s in graph:
        by_name.setdefault(name[s], s)
    for s in list(graph):
        m = CLOSURE.match(name[s])
        if m and m.group(1) in by_name:
            graph[by_name[m.group(1)]].add(s)

    direct = {
        f
        for f, cs in graph.items()
        if ":" not in f and any(ASKS.search(name[c]) for c in cs)
    }
    helpers = {f for f in direct if HELPER.search(name[f])}
    asks = direct | {f for f, cs in graph.items() if ":" not in f and cs & helpers}

    allowed, whole, may_ask_late = [], [], []
    if allowed_file:
        with open(allowed_file) as f:
            for n, line in enumerate(f, 1):
                line = line.rstrip("\n")
                if not line or line.startswith("#"):
                    continue
                pattern, tab, reason = line.partition("\t")
                if not tab or not reason.strip():
                    fail(
                        f"{allowed_file}:{n}: a line is PATTERN, a tab, and the reason"
                    )
                if pattern.startswith("whole cycle: "):
                    whole.append(
                        [re.compile(pattern[len("whole cycle: ") :]), pattern, 0]
                    )
                elif pattern.startswith("asks late: "):
                    may_ask_late.append(
                        [re.compile(pattern[len("asks late: ") :]), pattern, 0]
                    )
                else:
                    allowed.append([re.compile(pattern), pattern, 0])

    taken_out = {}

    def is_allowed(f):
        hit = False
        for entry in allowed:
            if entry[0].search(name[f]):
                entry[2] += 1
                taken_out.setdefault(entry[1], set()).add(name[f])
                hit = True
        return hit

    # (only what stands in some cycle that passes no asker is held against the list, so that an entry
    # that no longer excuses anything shows as unused)
    rest = [f for f in graph if f not in asks]
    first = cycles(
        rest, lambda v: [w for w in graph[v] if w in graph and w not in asks]
    )
    excused = {f for part in first for f in part if is_allowed(f)}
    rest = [f for part in first for f in part if f not in excused]
    inside = set(rest)
    left = []
    for part in cycles(rest, lambda v: [w for w in graph[v] if w in inside]):
        entry = next(
            (
                e
                for e in whole
                if all(e[0].search(name[f]) and not OURS.search(name[f]) for f in part)
            ),
            None,
        )
        if entry:
            entry[2] += 1
        else:
            left.append(part)

    def some(names):
        # (the library's own keep their type arguments, which alone say whose they are)
        return "; ".join(
            plain(n) if re.match(r"<?antt_", plain(n)) else n for n in names[:4]
        ) + (f"; and {len(names) - 4} more" if len(names) > 4 else "")

    def ours(part):
        """the functions of antt's in a cycle ('plain'); if there is none, the members that name a type of antt's"""
        names = set()
        for f in part:
            n = plain(name[f])
            if re.match(r"<?antt_", n):
                names.add(n)
        # (the drop glue and the library's impls for a type of antt's are nobody's functions: they stand for the type)
        return sorted(names or {name[f] for f in part if "antt_" in name[f]})

    print(
        f"recursion-audit: {sum(':' not in f for f in graph)} functions; {len(asks)} check the stack budget. "
        f"{len(first)} recursions (cycles of the call graph)\npass through none of those. allowed.txt excuses all but {len(left)}:"
    )
    # (sorted by what is printed, then by every member's name: one order on every run)
    shown = sorted(
        (
            ours(part) or sorted(name[f] for f in part)[:3],
            sorted(name[f] for f in part),
            part,
        )
        for part in left
    )
    for names, _, part in shown:
        print(
            f"  a cycle of {len(part)} functions and constants; those of antt's:"
            if "antt_" in names[0]
            else f"  a cycle of {len(part)} functions and constants; none of antt's:"
        )
        for n in names:
            print("    " + n)
        members = set(part)
        callers = sorted(
            {name[f] for f, cs in graph.items() if f not in members and cs & members}
        )
        print("    entered from: " + (some(callers) or "nothing in these crates"))
    if left:
        print(
            'What to do with one: tools/recursion-audit/README.md, "If it reddens your change".'
        )
    # does each function that asks, and stands in a cycle, ask before it calls back into that cycle?
    cycle_of = {
        f: i
        for i, part in enumerate(
            cycles(list(graph), lambda v: [w for w in graph[v] if w in graph])
        )
        for f in part
    }
    late = asks_late(
        args,
        {f for f in asks if f in cycle_of},
        lambda c: c in helpers or bool(ASKS.search(name.get(c, ""))),
        lambda f, c: cycle_of.get(c) == cycle_of[f],
    )
    for f in list(late):
        for c in list(late[f]):
            for entry in may_ask_late:
                if entry[0].search(f"{name[f]} -> {name.get(c, c)}"):
                    entry[2] += 1
                    late[f].discard(c)
        if not late[f]:
            del late[f]
    print(
        f"recursion-audit: of the {sum(f in cycle_of for f in asks)} functions that check the stack budget and stand in a cycle, "
        f"{len(late)} may go back\ninto it before they have checked"
    )
    for f in sorted(late, key=lambda f: name[f]):
        print(
            f"  {plain(name[f])}\n    may first call: "
            + some(sorted(name.get(c, c) for c in late[f]))
        )
    if late:
        print(
            'Have each check as its first statement, or list the call in allowed.txt as "asks late: FUNCTION -> CALLEE"\n'
            "(one pattern), a tab, and what bounds it."
        )
    unused = [p for _, p, n in allowed + whole + may_ask_late if n == 0]
    if unused and list_unused:
        print("recursion-audit: entries of the list that excuse nothing:")
        for p in unused:
            print("  " + p)
    if list_excused:
        print("recursion-audit: what each entry of the list takes out of the graph:")
        for p, names in taken_out.items():
            print("  " + p)
            for n in sorted(names):
                print("    " + n)
    # (one line for a program to read)
    print(
        f"recursion-audit: summary cycles={len(left)} functions={len({n for part in left for n in ours(part)})} "
        f"late={len(late)} idle={len(unused) if list_unused else 0}"
    )
    sys.exit(1 if left or late or (unused and list_unused) else 0)


if __name__ == "__main__":
    try:
        main()
    except Exception:  # a fault of this program's is no finding either
        try:
            traceback.print_exc()
        finally:
            sys.exit(2)
