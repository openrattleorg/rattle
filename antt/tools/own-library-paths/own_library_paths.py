#!/usr/bin/env python3
# Copyright 2026 Anthropic PBC
# SPDX-License-Identifier: Apache-2.0

"""Writes the paths of the 'use' and 'from' lines of antt's texts whole, so that each begins with a library's name.

  own_library_paths.py [--check] [--leave-covered] [--keep LIST]... [--project FILE]... [--beside PROJECT LIBRARY DIR]... DIR...
  own_library_paths.py --cases

In a file below its library's root, 'from Top use T' becomes 'from c.Top use T', where 'c' is the file's own library. README.md beside
this file says why (a path's first name is looked up in the scope of the module that writes it).

The tool finds every 'antt-project.json' under each DIR. From those files it learns each library's name, its folder of texts and the
names at which it mounts others. It visits each folder of texts once, however many files name it. A library whose folder of texts lies
outside the folders that were named, links resolved, is neither read nor written: the tool names it at the end. The folders that were named
are each DIR, the folder of each --project FILE, and the DIR of each --beside. The tool changes 'use' and 'from' lines alone, and puts nothing but
'c.', 'package.' or 'package.c.' in front of a path, so no line of a text moves to another line.

  --check          change nothing; print each line that the tool would change, and exit 1 if there is one
  --leave-covered  leave the lines that want 'package.' as they are, and list them (README.md, "Lines that want package.")
  --keep LIST      LIST names texts that keep their paths, one path a line, relative to LIST's own folder; '#' begins a comment
  --project FILE   FILE lists libraries that a program makes up and no project file declares, as
                   {"libraries": [{"name": NAME, "src": DIR, "deps": [NAME, ...]}, ...]}. A library's entry may hold "top-modules": [NAME, ...], the modules at its top that no 'mod' line declares
  --beside PROJECT LIBRARY DIR
                   the texts under DIR lie in no library's folder, and are read as modules below the root of LIBRARY, a library
                   of PROJECT/antt-project.json
  --cases          run this tool's own cases, which need no antt

A path whose first name is neither a library in reach nor a module at the top of the file's library was refused before that rule. Under
the rule it may mean a child of the file, or a name that another leaf brings. The tool leaves it, and says so.

Exit status: 0 nothing is left to change but lines whose first name the tool cannot place, or the cases pass; 1 --check found a line to change, --leave-covered left one, one file is a
text of two libraries that want different paths in it, a text or a header could not be read, or a case fails; 2 nothing can be said, and
nothing was written: the tool was called incorrectly, no folder of texts lies in the folders that were named, a folder of texts is not
there, a file that it needs cannot be read, or two project files disagree about a library.
"""

import contextlib
import io
import json
import os
import re
import shutil
import sys
import tempfile

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
# (importing antt_words must leave no __pycache__ in the source tree)
sys.dont_write_bytecode = True
try:
    from ..antt_words import (
        ALONE,
        BYTE,
        CLOSERS,
        DELIMITERS,
        LINE_COMMENT,
        MARKS,
        MARKS_OF_A_USE_LINE,
        OPENERS,
        RESERVED,
        TEXT,
        leading_marks,
        use_of_a_from_line,
    )
except ImportError:  # run by its path
    from antt_words import (
        ALONE,
        BYTE,
        CLOSERS,
        DELIMITERS,
        LINE_COMMENT,
        MARKS,
        MARKS_OF_A_USE_LINE,
        OPENERS,
        RESERVED,
        TEXT,
        leading_marks,
        use_of_a_from_line,
    )


class Unread(Exception):
    """The header does not go on as the grammar of docs/packaging.md §1.1 says."""


# ------------------------------------------------------------------------------------------------ reading a header


def name_char(c):
    return not c.isspace() and c not in DELIMITERS


def comment_end(t, i):
    """Where the block comment whose '{-' stands at 'i' ends. Block comments nest. One that nothing closes runs to the text's end."""
    depth = 0
    while i < len(t):
        if t.startswith("{-", i):
            depth, i = depth + 1, i + 2
        elif t.startswith("-}", i):
            depth, i = depth - 1, i + 2
            if depth == 0:
                return i
        else:
            i += 1
    return len(t)


def line_end(t, i):
    end = t.find("\n", i)
    return len(t) if end < 0 else end


def skip(t, i):
    """The place of the next token at or after 'i', which is a place where a token may begin: white space and comments are passed over."""
    while i < len(t):
        if t[i].isspace():
            i += 1
        elif t.startswith("{-", i):
            i = comment_end(t, i)
        elif t.startswith("--", i):
            i = line_end(t, i)
        else:
            break
    return i


def segment(t, i):
    """Where the segment of a name that begins at 'i' ends: a run of name characters and escapes, «…»."""
    while i < len(t):
        if t[i] == "«":
            close = t.find("»", i)
            if close < 0 or "\n" in t[i:close]:
                raise Unread
            i = close + 1
        elif name_char(t[i]):
            i += 1
        else:
            break
    return i


def path(t, i):
    """The segments of the dotted name that begins at 'i', as written, and where it ends. A dot before a '{' is not taken."""
    segments = []
    while True:
        end = segment(t, i)
        if end == i:
            raise Unread
        segments.append(t[i:end])
        if (
            t.startswith(".", end)
            and end + 1 < len(t)
            and (t[end + 1] == "«" or name_char(t[end + 1]))
        ):
            i = end + 1
        else:
            return segments, end


def plain(written):
    """A segment without the marks of an escape that encloses all of it: «Top» is the name Top."""
    whole = (
        written.startswith("«") and written.endswith("»") and written.count("«") == 1
    )
    return written[1:-1] if whole else written


TOKEN = re.compile(f"[{ALONE}]|[^\\s{ALONE}]+")


def rest_of_the_line(t, i, column):
    """The tokens from 'i' to the end of the line that begins at 'column', its further lines too, as matches."""
    tokens, depth = [], 0
    while (at := skip(t, i)) < len(t):
        if "\n" in t[i:at] and at - t.rfind("\n", 0, at) - 1 <= column:
            if depth == 0 or t[at] not in CLOSERS:
                break
        if depth == 0 and t[at] == ";":
            break
        tokens.append(BYTE.match(t, at) or TEXT.match(t, at) or TOKEN.match(t, at))
        depth += (tokens[-1][0] in OPENERS) - (tokens[-1][0] in CLOSERS)
        i = tokens[-1].end()
    return tokens


def outside_brackets(tokens):
    """The tokens outside all brackets, and the outermost brackets themselves."""
    outside, depth = [], 0
    for token in tokens:
        depth -= token[0] in CLOSERS
        outside += [token] * (depth == 0)
        depth += token[0] in OPENERS
    if depth:
        raise Unread
    return outside


def tree(t, i, leaves, behind=None):
    """Reads the tree of a 'use' line that begins at 'i', adds the name that each of its leaves brings to 'leaves', and returns its end.
    'behind': where the arguments of its first path end, if it has any."""
    segments, end = path(t, i)
    end = behind or end
    if t.startswith(".{", end) and not t.startswith(".{-", end):
        i = skip(t, end + 2)
        while not t.startswith("}", i):
            if marks_syntax(t, i):
                i = syntax_leaf_end(t, i)
            else:
                i = tree(t, i, leaves)
            i = skip(t, i)
            if t.startswith(",", i):
                i = skip(t, i + 1)
            elif not t.startswith("}", i):
                raise Unread
        return i + 1
    after = skip(t, end)
    if t[after : segment(t, after)] == "as":
        renamed, end = path(t, skip(t, after + 2))
        segments = renamed
    leaves.append(plain(segments[-1]))
    return end


def marks_syntax(t, i):
    """Whether the word at 'i', where a leaf of a group begins, is the mark 'syntax'. It is one only before a name: 'syntax as s' and 'syntax.x'
    are paths."""
    end = segment(t, i)
    after = skip(t, end)
    follows = t[after : segment(t, after)]
    return t[i:end] == "syntax" and bool(follows) and follows not in RESERVED


def syntax_leaf_end(t, i):
    """Where a leaf 'syntax quote {_}' ends: before the comma or the brace that closes its group. It brings no name."""
    depth = 0
    while i < len(t):
        i = skip(t, i)
        c = t[i : i + 1]
        if depth == 0 and c in (",", "}"):
            return i
        depth += (c == "{") - (c == "}")
        i += 1
    raise Unread


def listed(t, tokens, leaves):
    """Adds to 'leaves' the names that the list of a 'from' line brings. 'tokens': those behind its 'use'."""
    begins = True
    for token in outside_brackets(tokens):
        if begins and not marks_syntax(t, token.start()):
            tree(t, token.start(), leaves)
        begins = token[0] == ","


class Use:
    """One 'use' or 'from' line: that word, where its path begins, the path's segments as written, and the names that its leaves bring."""

    def __init__(self, word, at, segments, leaves):
        self.word, self.at, self.segments, self.leaves = word, at, segments, leaves


def header(t):
    """A text's 'use' and 'from' lines, the names of its children, where its header ends or the reading stopped, and whether the header was read to its end."""
    uses, children, i = [], [], skip(t, 0)
    try:
        while i < len(t):
            at = i
            word = t[at : segment(t, at)]
            while word in MARKS_OF_A_USE_LINE:
                at = skip(t, at + len(word))
                word = t[at : segment(t, at)]
            if word not in ("use", "from", "mod", "module"):
                return uses, children, i, True
            line = rest_of_the_line(t, at, i - t.rfind("\n", 0, i) - 1)
            words = [token[0] for token in line]
            at, leaves, end = skip(t, at + len(word)), [], line[-1].end()
            if word == "use":
                outside = outside_brackets(line)
                if words[1:2] == ["("]:
                    at, behind = skip(t, at + 1), outside[2].end()
                elif words[1:2] and words[1].endswith("."):
                    behind = None
                else:
                    behind = outside[-3 if words[-2:-1] == ["as"] else -1].end()
                end = tree(t, at, leaves, behind)
                uses.append(Use(word, at, path(t, at)[0], leaves))
            elif its_use := use_of_a_from_line(words):
                listed(t, line[its_use + 1 :], leaves)
                uses.append(Use(word, at, path(t, at)[0], leaves))
            elif word == "from" or words[1:2] == ["_"]:
                return uses, children, i, True
            elif word == "mod" and words[-1] != "where":
                segments, end = path(t, at)
                children.append(plain(segments[0]))
            i = skip(t, end)
    except (Unread, RecursionError):
        return uses, children, i, False
    return uses, children, i, True


# how a block comment and each match of LINE_COMMENT, BYTE and TEXT begins
MAY_BE_NO_CODE = re.compile("\\{-|--|b'|\"")


def without_comments_and_quotes(t):
    """'t' with each comment, quoted text and byte literal blanked, line ends kept."""
    out, last, i = [], 0, 0
    while begins := MAY_BE_NO_CODE.search(t, i):
        i = begins.start()
        if begins[0] == "{-":
            end = comment_end(t, i)
        elif m := LINE_COMMENT.match(t, i) or BYTE.match(t, i) or TEXT.match(t, i):
            end = m.end()
        else:
            i += 1
            continue
        out += t[last:i], re.sub(r"[^\n]", " ", t[i:end])
        last = i = end
    return "".join(out) + t[last:]


def declared(body):
    """The names that 'body' declares as names of its module; 'body' is a text from its header's end on. They are its definitions, its data types with
    their constructors, its records, its rulesets and what its 'open' lines bring, in 'mod _' and 'mutual'
    blocks too. A record's field and a 'where' function are no names of the module.

    Blocks are found as antt's layout finds them: 'where' and 'mutual' open one at the column of the next token, a line that begins at a
    block's column begins the block's next item, and a line that begins left of it ends the block. A block whose first token would stand no
    further right than the block around it is empty."""
    names = set()
    # the column and the kind of each block that the token at hand stands in
    blocks = []
    # the words of the item at hand, and the kinds of the blocks that it began in
    item, kinds = [], []
    # the kind of the block that the next token opens, if it opens one
    opens = "section"

    def item_ends():
        words = item[leading_marks(item) :]
        at_the_top = all(kind == "section" for kind in kinds)
        in_a_type = kinds[-1:] in (["data"], ["record"]) and all(
            kind == "section" for kind in kinds[:-1]
        )
        if words[:1] in (["data"], ["record"], ["ruleset"]):
            names.update(words[1:2] if at_the_top else [])
        elif words[:1] == ["open"]:
            # ('open r use a, b as c, d.{e}' brings 'a', 'c' and 'e')
            brought = " ".join(
                words[words.index("use") + 1 :] if at_the_top and "use" in words else []
            )
            names.update(
                entry.split()[-1]
                for entry in brought.replace("}", " ").replace("{", " ").split(",")
                if entry.split()
            )
        elif ":" in words and (at_the_top or (in_a_type and kinds[-1] == "data")):
            before = words[: words.index(":")]
            if before[-1:] == ["}"] and "{" in before:
                before = before[: before.index("{")]
            if all(
                w not in RESERVED and w not in ALONE and "." not in w for w in before
            ):
                names.update(before)
        del item[:]

    for line in without_comments_and_quotes(body).split("\n"):
        for k, m in enumerate(TOKEN.finditer(line)):
            first_on_its_line = k == 0
            if opens and blocks and first_on_its_line and m.start() <= blocks[-1][0]:
                opens = None  # (the block is empty: what would begin it stands no further right than the block around it)
            if opens:
                item_ends()
                blocks.append((m.start(), opens))
                kinds, opens = [kind for _, kind in blocks], None
            elif first_on_its_line:
                while blocks and m.start() < blocks[-1][0]:
                    blocks.pop()
                if not blocks or m.start() == blocks[-1][0]:
                    item_ends()
                    blocks = blocks or [(m.start(), "section")]
                    kinds = [kind for _, kind in blocks]
            item.append(m[0])
            if m[0] in ("where", "mutual"):
                head = next((w for w in item if w not in MARKS), "")
                opens = {
                    "mod": "section",
                    "module": "section",
                    "mutual": "section",
                    "data": "data",
                    "record": "record",
                }.get(head, "other")
    item_ends()
    return {plain(n) for n in names}


# ------------------------------------------------------------------------------------------------ rewriting a text


def written(library):
    """A library's name as the first segment of a path. Unescaped, the word 'package' stands for the libraries themselves, and '--' begins a comment."""
    return (
        f"«{library}»" if library == "package" or library.startswith("--") else library
    )


class Change:
    """One line that the tool changes, would change or cannot place: its number, its word, its path as it was, its path as it is to be (None:
    the tool cannot place its first name), and what covers that path's first name, if anything, or why the tool cannot place it."""

    def __init__(self, line, word, was, now, cover):
        self.line, self.word, self.cover = line, word, cover
        self.was, self.now = was, now


def rewritten(t, own, reach, tops, is_root, leave_covered=False):
    """'t', a text of the library 'own', with the paths of its header written whole. 'reach' holds the names of the libraries that the text may name, its
    own among them. 'tops' holds the names of the modules at the top of 'own'.
    Returns the new text; the changes made; the changes left undone, because of 'leave_covered' or because the path's first name is nothing
    that the tool knows; and the number of the line at which the reading of the header stopped, or None if it was read to its end."""
    uses, children, end, whole = header(t)
    own_names = None
    pieces, last, made, left = [], 0, [], []
    for k, use in enumerate(uses):
        rooted = use.segments[0] == "package" and len(use.segments) > 1
        head = plain(use.segments[1 if rooted else 0])
        at = use.at + len("package.") if rooted else use.at
        # (what today's resolver answers: a library in reach, the prelude, or else a module at the top of the file's own library)
        short = head not in reach and head != "Prim"
        if short and is_root and not rooted:
            continue
        shown = ".".join(use.segments)
        behind = use.segments[1:] if rooted else use.segments
        alone_and_reserved = len(behind) == 1 and behind[0] in RESERVED
        if short and (head not in tops or alone_and_reserved):
            # (refused today: a text that is meant to be refused, or a slip)
            why = "a reserved word" if alone_and_reserved else None
            line = t.count("\n", 0, use.at) + 1
            left.append(Change(line, use.word, shown, None, why))
            continue
        first = own if short else head
        cover = None
        if not rooted:
            others = [n for j, u in enumerate(uses) if j != k for n in u.leaves]
            # (a leaf's own name is no candidate for its own head; its fellows in a group are)
            others += use.leaves if len(use.leaves) > 1 else []
            if own_names is None:
                own_names = declared(t[end:])
            cover = (
                "a child of this module" if first in children
                else "a name that another leaf of the header brings" if first in others
                else "a declaration of this file" if first in own_names
                else None
            )  # fmt: skip
        front = ("package." if cover else "") + (written(own) + "." if short else "")
        if not front:
            continue
        change = Change(
            t.count("\n", 0, use.at) + 1,
            use.word,
            shown,
            ("package." if rooted else "")
            + front
            + shown[len("package.") if rooted else 0 :],
            cover,
        )
        if cover and leave_covered:
            left.append(change)
            continue
        made.append(change)
        pieces += [t[last:at], front]
        last = at
    stopped = None if whole else t.count("\n", 0, end) + 1
    return "".join(pieces) + t[last:], made, left, stopped


# ------------------------------------------------------------------------------------------------ the libraries


def fail(words):
    print("own-library-paths: " + words, file=sys.stderr)
    sys.exit(2)


def libraries_of(project):
    """The libraries of one project file: name -> (folder of texts, with links resolved; names in reach; modules at its top that the file itself states)."""
    folder = os.path.dirname(os.path.abspath(project))
    try:
        with open(project, encoding="utf-8") as f:
            said = json.load(f)
        listed = [l for l in said.get("libraries", []) if "src" in l]
        if "name" in said:
            reach = [at.split(".")[0] for at in said.get("mounts", {})]
            own = {"name": said["name"], "src": said.get("src", "src"), "deps": reach}
            listed.append(own)
        for l in listed:
            strings = [
                l["name"],
                l["src"],
                *l.setdefault("deps", []),
                *l.setdefault("top-modules", []),
            ]
            lists = isinstance(l["deps"], list) and isinstance(l["top-modules"], list)
            if not lists or not all(isinstance(s, str) for s in strings):
                raise ValueError(
                    '"name" and "src" are to be strings, "deps" and "top-modules" lists of strings'
                )
    except (OSError, ValueError, KeyError, TypeError, AttributeError) as why:
        fail(f"{project} cannot be read as a project file: {type(why).__name__}: {why}")
    return {
        l["name"]: (
            os.path.realpath(os.path.join(folder, l["src"])),
            frozenset([l["name"], *l["deps"]]),
            frozenset(l["top-modules"]),
        )
        for l in listed
    }


def found_libraries(dirs, projects=()):
    """Every library that a project file under 'dirs', or a file of 'projects', lists: folder of texts -> (name, names in reach, stated tops)."""
    files = list(projects)
    for top in dirs:
        if not os.path.isdir(top):
            fail(f"{top} is no folder")
        for folder, subfolders, names in os.walk(top):
            subfolders[:] = sorted(
                d
                for d in subfolders
                if d not in ("target", "node_modules") and not d.startswith(".")
            )
            if "antt-project.json" in names:
                files.append(os.path.join(folder, "antt-project.json"))
    found = {}
    for project in files:
        for name, (src, reach, tops) in libraries_of(project).items():
            if found.setdefault(src, (name, reach, tops)) != (name, reach, tops):
                told = lambda v: f"{v[0]}, which reaches {sorted(v[1])}" + (
                    f" and has the top modules {sorted(v[2])}" if v[2] else ""
                )
                fail(
                    f"{project} lists {src} as {told((name, reach, tops))}; another project file lists it as {told(found[src])}"
                )
    return found


def tops_of(src, stated):
    """The names of the modules at the top of the library whose texts lie in 'src': the 'mod' lines of its root, and what its project file states."""
    root = os.path.join(src, "Lib.antt")
    if not os.path.isfile(root):
        return stated
    with open(root, encoding="utf-8", errors="replace") as f:
        return stated | frozenset(header(f.read())[1])


def texts_under(src, others):
    """The surface texts under 'src', but for those in a folder of 'others', which are other libraries' folders of texts."""
    for folder, subfolders, files in os.walk(src):
        subfolders[:] = sorted(
            d for d in subfolders if os.path.join(folder, d) not in others
        )
        for f in sorted(files):
            if f.endswith(".antt") and not f.endswith(".core.antt"):
                yield os.path.join(folder, f)


def kept_texts(lists):
    kept = set()
    for l in lists:
        try:
            with open(l, encoding="utf-8") as f:
                lines = f.read().split("\n")
        except (OSError, ValueError) as why:
            fail(f"the list {l} cannot be read: {why}")
        folder = os.path.dirname(os.path.abspath(l))
        named = [line.split("#")[0].strip() for line in lines]
        kept.update(os.path.realpath(os.path.join(folder, n)) for n in named if n)
    return kept


def within(path, folders):
    """Whether 'path' is one of 'folders' or lies in one. All have their links resolved."""
    return any(path == folder or path.startswith(folder + os.sep) for folder in folders)


def so_many(n, what):
    return f"{n} {what}" + ("" if n == 1 else "s")


def replace(file, text):
    """Gives 'file' the contents 'text': written beside it under another name and moved into its place, so that no half of it is ever there."""
    # (a name of the system's making, made anew: a name that could be foreseen might be there already, as a link that leads out of the folders that were named)
    handle, beside = tempfile.mkstemp(
        dir=os.path.dirname(file), prefix=".own-library-paths-"
    )
    try:
        with os.fdopen(handle, "w", encoding="utf-8", newline="") as f:
            f.write(text)
        shutil.copymode(file, beside)
        os.replace(beside, file)
    except BaseException:
        os.unlink(beside)
        raise


def run(dirs, projects, beside, keep, check, leave_covered, say=print):
    found = found_libraries(dirs, projects)
    # (a project file may list a library of another tree, by '..' or through a link: that one is its own tree's to rewrite)
    named = [os.path.realpath(d) for d in dirs]
    named += [os.path.dirname(os.path.realpath(p)) for p in projects]
    named += [os.path.realpath(folder) for _, _, folder in beside]
    outside = sorted((v[0], src) for src, v in found.items() if not within(src, named))
    work = [
        (name, reach, tops_of(src, tops), src, os.path.join(src, "Lib.antt"))
        for src, (name, reach, tops) in sorted(found.items())
        if within(src, named)
    ]
    for project, library, folder in beside:
        listed = libraries_of(os.path.join(project, "antt-project.json"))
        if library not in listed:
            fail(f"{project}/antt-project.json lists no library {library}")
        src, reach, tops = listed[library]
        work.append(
            (library, reach, tops_of(src, tops), os.path.realpath(folder), None)
        )
    if not work:
        fail(
            "no library's folder of texts lies in the folders that were named, so there is nothing to look at. Name a folder that holds "
            "the project file and the texts: a library's own folder of texts holds no project file"
        )
    for name, _, _, src, _ in work:
        if not os.path.isdir(src):
            fail(f"{src}, where the texts of {name} are to lie, is no folder")
    kept, met = kept_texts(keep), set()
    # Every text is read, and every rewriting worked out, before the first is written. One file may be a text of two libraries,
    # through a link: 'visits' holds, for each file by its real place, what each of them wants it to be.
    visits, unread = {}, 0
    for name, reach, tops, src, root in work:
        for file in texts_under(src, set(found) - {src}):
            real, shown = os.path.realpath(file), os.path.relpath(file)
            if real in kept:
                met.add(real)
            elif not within(real, named):
                unread += 1
                say(
                    f"{shown}: left: it is a link that leads out of the folders that were named"
                )
            else:
                try:
                    with open(file, encoding="utf-8", newline="") as f:
                        text = f.read()
                except UnicodeDecodeError:
                    unread += 1
                    say(f"{shown}: left: it is not UTF-8")
                    continue
                except OSError as why:
                    fail(f"{shown} cannot be read: {why}. Nothing was written")
                wanted = rewritten(text, name, reach, tops, file == root, leave_covered)
                visits.setdefault(real, []).append((name, src, shown, wanted))
    lines = files = covered = unknown = torn = 0
    by_folder = {}
    for real, seen in visits.items():
        name, src, shown, (new, made, left, stopped) = seen[0]
        if len({wanted[0] for _, _, _, wanted in seen}) > 1:
            torn += 1
            as_what = " and ".join(
                f"{shown} (a text of {name})" for name, _, shown, _ in seen
            )
            say(
                f"{as_what}: left: they are one file, and the libraries want different paths in it. Make them two files, or write its paths by hand"
            )
            continue
        if stopped:
            unread += 1
            say(
                f"{shown}:{stopped}: this line of the header cannot be read: it and the lines below it are left as they are"
            )
        for c in left:
            if c.cover == "a reserved word":
                word = c.was.split(".")[-1]
                say(
                    f"{shown}:{c.line}: left: {c.word} {c.was}: {word} is a reserved word, which antt refuses where it stands alone. The module is written «{word}»"
                )
            elif c.now is None:
                say(
                    f"{shown}:{c.line}: left: {c.word} {c.was}: its first name is no library that {name} reaches and no module at the top of {name}"
                )
            else:
                say(
                    f"{shown}:{c.line}: left: {c.word} {c.was} wants {c.word} {c.now}: the library's name is spelled like {c.cover}"
                )
        for c in made if check else []:
            say(
                f"{shown}:{c.line}: {c.word} {c.was} is to be {c.word} {c.now}"
                + (f": the library's name is spelled like {c.cover}" if c.cover else "")
            )
        if made:
            here = by_folder.setdefault((name, src), [0, 0])
            here[0], here[1] = here[0] + len(made), here[1] + 1
        lines, files = lines + len(made), files + bool(made)
        covered += sum(c.now is not None for c in left)
        unknown += sum(c.now is None for c in left)
        if made and not check:
            replace(real, new)
    for (name, src), (n, m) in by_folder.items():
        say(
            f"{name} ({os.path.relpath(src)}): {so_many(n, 'line')} in {so_many(m, 'file')}"
        )
    for file in sorted(kept - met):
        say(
            f"{os.path.relpath(file)}: a list of --keep names it, and it is no text of these libraries"
        )
    for name, src in outside:
        say(
            f"{name} ({os.path.relpath(src)}): not looked at: its texts lie outside the folders that were named"
        )
    say(
        f"{'to change' if check else 'changed'}: {so_many(lines, 'line')} in {so_many(files, 'file')} of {so_many(len(work), 'folder')} of texts; "
        f"left because they want package.: {covered}; left because their first name is nothing that the tool knows: {unknown}; "
        f"left because two libraries want different paths in one file: {torn}; texts or headers that could not be read: {unread}"
    )
    return 1 if (check and lines) or covered or torn or unread else 0


# ------------------------------------------------------------------------------------------------ the tool's own cases

BELOW = """-- use Top.{no}: a comment
{- use Top.{no} {- nested -} -}
use Top.{T}
pub use Top.Deep as D -- use Top.{no}
unfoldable pub use Top.{
  a, -- a comment, with a brace }
  b.{c as d, e},
}
use «Top».{f}
use c.Top.{g}
use store.X.{S}
use store
use Prim.Native.Nat.{ℕ}
use package.store.X.{S2}
use package.Top.{h}
use Plug.{syntax quote {_}, syntax ⟦_⟧ as ⟪_⟫, i}
use Top.{ -_}
mod Kid
pub mod Kid2

pub x : T
x = use
"""
BELOW_AFTER = """-- use Top.{no}: a comment
{- use Top.{no} {- nested -} -}
use c.Top.{T}
pub use c.Top.Deep as D -- use Top.{no}
unfoldable pub use c.Top.{
  a, -- a comment, with a brace }
  b.{c as d, e},
}
use c.«Top».{f}
use c.Top.{g}
use package.store.X.{S}
use store
use Prim.Native.Nat.{ℕ}
use package.store.X.{S2}
use package.c.Top.{h}
use c.Plug.{syntax quote {_}, syntax ⟦_⟧ as ⟪_⟫, i}
use c.Top.{ -_}
mod Kid
pub mod Kid2

pub x : T
x = use
"""
# the same lines without brackets, then lines that give arguments, round the file's own line
FROM = """from Top use T
pub use Top.Deep as D
unfoldable pub from Top use
    a, -- a comment, with a brace }
    b.c as d, b.e,
from «Top» use f
from store.X use S
use store
from package.Top use h
from Plug use syntax quote {_}, syntax ⟦_⟧ as ⟪_⟫, i
unfoldable pub from Top use *
from Top use
mod Kid
mod U {ℓ}
    (A : Type ℓ) where
from Top {x = A}
    (λ (y : A). y) use j
use Top A as N
use (Top A).{k}
use (Top ..) as O
pub mod Kid2

from : T
from = t
"""
FROM_AFTER = re.sub(
    r"(?m)((?:^use|^from|pub use|pub from) \(?(?:package\.)?)(?=«?(?:Top|Plug))",
    r"\1c.",
    FROM.replace("from store", "from package.store"),
)


def cases():
    failed = []

    def expect(what, got, wanted):
        if got != wanted:
            failed.append(f"{what}: got {got!r}, wanted {wanted!r}")

    reach = frozenset(["c", "store"])
    tops = frozenset(["Top", "Plug", "U"])
    go = lambda t, root=False, leave=False: rewritten(t, "c", reach, tops, root, leave)
    new, made, left, whole = go(BELOW)
    expect("a text below a root", new, BELOW_AFTER)
    expect(
        "its changes",
        [(c.line, c.was, c.now, c.cover) for c in made][:2],
        [(3, "Top", "c.Top", None), (4, "Top.Deep", "c.Top.Deep", None)],
    )
    expect("how many", (len(made), left, whole), (8, [], None))
    expect("a second pass changes nothing", go(new)[0], new)
    expect(
        "the names that the leaves bring",
        [u.leaves for u in header(BELOW)[0]][:3],
        [["T"], ["D"], ["a", "d", "e"]],
    )
    expect("the children", header(BELOW)[1], ["Kid", "Kid2"])
    new, made, left, whole = go(FROM)
    expect("lines without brackets", new, FROM_AFTER)
    expect("how many of them", (len(made), left, whole), (13, [], None))
    expect(
        "the names that they bring",
        " ".join(name for u in header(FROM)[0] for name in u.leaves),
        "T D a d e f S store h i * j N k O",
    )
    expect("the file's own line names no child", header(FROM)[1], ["Kid", "Kid2"])
    expect(
        "lines below a 'module' line",
        go("module (A : T)\n    (B : T)\nuse (Top A).{k}\n")[0],
        "module (A : T)\n    (B : T)\nuse (c.Top A).{k}\n",
    )
    expect("a block is no child", header("mod _ (A : T) where\n  x : T\n")[1], [])
    expect(
        "a root's short heads stay",
        go("mod Top\nuse Top.{T}\nuse c.Top.{U}\n", root=True)[0],
        "mod Top\nuse Top.{T}\nuse c.Top.{U}\n",
    )
    expect(
        "behind package. a root's short head is no child",
        go("mod Top\nuse package.Top.{T}\n", root=True)[0],
        "mod Top\nuse package.c.Top.{T}\n",
    )
    for what, text, wanted in (
        (
            "a child",
            "use store.X.{S}\nmod store\n",
            "use package.store.X.{S}\nmod store\n",
        ),
        (
            "a child spelled like the own library",
            "use Top.{T}\nmod c\n",
            "use package.c.Top.{T}\nmod c\n",
        ),
        (
            "another line's leaf",
            "use store.X.{S}\nuse c.M as store\n",
            "use package.store.X.{S}\nuse c.M as store\n",
        ),
        (
            "a leaf of the same group",
            "use store.{X as store, Y}\n",
            "use package.store.{X as store, Y}\n",
        ),
        (
            "a definition",
            "use store.X.{S}\n\nabbrev pub store : T\nstore = t\n",
            "use package.store.X.{S}\n\nabbrev pub store : T\nstore = t\n",
        ),
        (
            "a definition with levels",
            "use store.X.{S}\n\nstore {ℓ} : T\n",
            "use package.store.X.{S}\n\nstore {ℓ} : T\n",
        ),
        (
            "a data type",
            "use store.X.{S}\n\npub data store : Type 0 where\n",
            "use package.store.X.{S}\n\npub data store : Type 0 where\n",
        ),
        (
            "a constructor",
            "use store.X.{S}\n\ndata D : Type 0 where\n  a store : D\n",
            "use package.store.X.{S}\n\ndata D : Type 0 where\n  a store : D\n",
        ),
        (
            "a definition below a quoted text that holds a comment's opener",
            'use store.X.{S}\n\nx : T\nx = "{-"\nstore : T\n',
            'use package.store.X.{S}\n\nx : T\nx = "{-"\nstore : T\n',
        ),
        (
            "a definition in blocks",
            "use store.X.{S}\n\nmodule _ (A : T) where\n  mutual\n    pub store : T\n",
            "use package.store.X.{S}\n\nmodule _ (A : T) where\n  mutual\n    pub store : T\n",
        ),
        (
            "a definition in a block that begins with mod",
            "from store.X use S\n\nmod _ (A : T) where\n  store : T\n",
            "from package.store.X use S\n\nmod _ (A : T) where\n  store : T\n",
        ),
        (
            "a leaf of the same list",
            "from store use X as store, Y\n",
            "from package.store use X as store, Y\n",
        ),
        (
            "a name that an open line brings with no braces",
            "from store.X use S\n\nopen r use\n    a, b.{c as store}\n",
            "from package.store.X use S\n\nopen r use\n    a, b.{c as store}\n",
        ),
        (
            "a constructor on its type's line",
            "use store.X.{S}\n\ndata D : Type 0 where store : D\n",
            "use package.store.X.{S}\n\ndata D : Type 0 where store : D\n",
        ),
        (
            "a mark alone on its line",
            "use store.X.{S}\n\npub\n  store : T\n",
            "use package.store.X.{S}\n\npub\n  store : T\n",
        ),
        (
            "a type's name below its keyword",
            "use store.X.{S}\n\ndata\n  store : Type 0 where\n",
            "use package.store.X.{S}\n\ndata\n  store : Type 0 where\n",
        ),
        (
            "a name whose colon stands below it",
            "use store.X.{S}\n\nstore\n  : T\n",
            "use package.store.X.{S}\n\nstore\n  : T\n",
        ),
        (
            "a ruleset",
            "use store.X.{S}\n\npub ruleset store = lem\n",
            "use package.store.X.{S}\n\npub ruleset store = lem\n",
        ),
        (
            "an axiom",
            "use store.X.{S}\n\naxiom pub store : T\n",
            "use package.store.X.{S}\n\naxiom pub store : T\n",
        ),
        (
            "an unfoldable definition",
            "use store.X.{S}\n\nunfoldable store : T\n",
            "use package.store.X.{S}\n\nunfoldable store : T\n",
        ),
        (
            "a leaf that is named syntax and renamed",
            "use store.X.{S}\nuse c.Plug.{syntax as store}\n",
            "use package.store.X.{S}\nuse c.Plug.{syntax as store}\n",
        ),
        (
            "a leaf below a module named syntax",
            "use store.X.{S}\nuse c.Plug.{syntax.x--y as store}\n",
            "use package.store.X.{S}\nuse c.Plug.{syntax.x--y as store}\n",
        ),
        (
            "a definition below a data type with no constructor",
            "use store.X.{S}\n\ndata E : Type 0 where\n\nstore : T\n",
            "use package.store.X.{S}\n\ndata E : Type 0 where\n\nstore : T\n",
        ),
        (
            "a definition below a record with no field, in a block",
            "use store.X.{S}\n\nmodule _ (A : T) where\n  record R : Type 0 where\n  store : T\n",
            "use package.store.X.{S}\n\nmodule _ (A : T) where\n  record R : Type 0 where\n  store : T\n",
        ),
        (
            "a record",
            "use store.X.{S}\n\npub record store : Type 0 where\n  f : T\n",
            "use package.store.X.{S}\n\npub record store : Type 0 where\n  f : T\n",
        ),
        (
            "a declaration whose name is escaped",
            "use store.X.{S}\n\n«store» : T\n",
            "use package.store.X.{S}\n\n«store» : T\n",
        ),
        (
            "a declaration below a block that has ended",
            "use store.X.{S}\n\nx : T\nx = y\n  where\n    y : T\n    y = t\n\nstore : T\n",
            "use package.store.X.{S}\n\nx : T\nx = y\n  where\n    y : T\n    y = t\n\nstore : T\n",
        ),
        (
            "a name that an open line brings",
            "use store.X.{S}\n\nopen r use {a, store}\n",
            "use package.store.X.{S}\n\nopen r use {a, store}\n",
        ),
        (
            "a name that an open line brings under another name",
            "use store.X.{S}\n\nopen r use {a as store, b}\n",
            "use package.store.X.{S}\n\nopen r use {a as store, b}\n",
        ),
    ):
        expect("covered by " + what, go(text)[0], wanted)
        expect(
            "covered by " + what + ", in a root",
            go(text, root=True)[0],
            wanted if "Top" not in text else text,
        )
        expect(
            "covered by " + what + ", left",
            (go(text, leave=True)[0], len(go(text, leave=True)[2])),
            (text, 1),
        )
    for what, text in (
        ("its own single leaf", "use store\n"),
        ("its own single leaf, renamed", "use store.X as store\n"),
        ("a use of the name in a term", "use store.X.{S}\n\nx : T\nx = store\n"),
        ("a comment", "use store.X.{S}\n\n-- store : T\n{- store : T -}\n"),
        ("a binder", "use store.X.{S}\n\nx : (store : T) → T\n"),
        ("a binder of a clause", "use store.X.{S}\n\nf (store : T) = t\n"),
        ("a reserved word before the colon", "use store.X.{S}\n\nx = store : T\n"),
        (
            "a name that an open line renames",
            "use store.X.{S}\n\nopen r use {store as a}\n",
        ),
        (
            "an open line of a where block",
            "use store.X.{S}\n\nx : T\nx = t\n  where\n    open r use {store}\n",
        ),
        ("a leaf marked syntax", "use store.X.{S}\nuse c.Plug.{syntax store}\n"),
        ("such a leaf of a list", "use store.X.{S}\nfrom c.Plug use syntax store\n"),
        ("the file's own line", "from store.X use S\nmod store (A : T) where\n"),
        (
            "a line that holds a mark alone",
            "use store.X.{S}\n\npub {- why -}\n  x : T\npub\n",
        ),
        (
            "a record's field",
            "use store.X.{S}\n\npub record R : Type 0 where\n  pub store : T\n",
        ),
        (
            "a where function",
            "use store.X.{S}\n\nx : T\nx = store\n  where\n    store : T\n    store = t\n",
        ),
        (
            "a line of a signature that goes on",
            "use store.X.{S}\n\nx : T →\n  store : T\n",
        ),
    ):
        expect("not covered by " + what, go(text)[0], text)
    expect(
        "a library named package",
        rewritten("use Top.{T}\n", "package", frozenset(["package"]), tops, False)[0],
        "use «package».Top.{T}\n",
    )
    expect(
        "its own escaped name is a library's",
        rewritten(
            "use «package».Top.{T}\n", "package", frozenset(["package"]), tops, False
        )[0],
        "use «package».Top.{T}\n",
    )
    new, made, left, whole = go("use Top.{T}\nuse Top.{T\n\nx : T\n")
    expect(
        "a header that is not read to its end",
        (new, whole),
        ("use c.Top.{T}\nuse Top.{T\n\nx : T\n", 2),
    )
    new, made, left, whole = go("use other.K.{Two}\nuse package.other.K.{Two}\n")
    expect(
        "a first name that is nothing",
        (new, made, [(c.line, c.was, c.now) for c in left]),
        (
            "use other.K.{Two}\nuse package.other.K.{Two}\n",
            [],
            [(1, "other.K", None), (2, "package.other.K", None)],
        ),
    )
    # ('in' alone is the reserved word, which antt refuses there; 'in.X' and the escape name the module 'in')
    new, made, left, whole = rewritten(
        "use in.{T}\nuse in.X.{T}\nuse «in».{T}\n", "c", reach, frozenset(["in"]), False
    )
    expect(
        "a reserved word that stands alone",
        (new, [c.was for c in left]),
        ("use in.{T}\nuse c.in.X.{T}\nuse c.«in».{T}\n", ["in"]),
    )
    new, made, left, whole = rewritten(
        "use package.in.{T}\nuse package.in.X.{T}\n",
        "c",
        reach,
        frozenset(["in"]),
        False,
    )
    expect(
        "a reserved word that stands alone behind package.",
        (new, [c.was for c in left]),
        ("use package.in.{T}\nuse package.c.in.X.{T}\n", ["package.in"]),
    )
    deep = "use Top" + ".{a" * 3000 + "}" * 3000 + "\n"
    expect("a group nested too deep to read", go(deep)[0::3], (deep, 1))
    expect("no header", go("x : T\nx = t\n"), ("x : T\nx = t\n", [], [], None))
    expect("an empty text", go(""), ("", [], [], None))

    with tempfile.TemporaryDirectory() as d:
        d = os.path.realpath(d)

        def put(file, text):
            os.makedirs(os.path.dirname(os.path.join(d, file)), exist_ok=True)
            with open(os.path.join(d, file), "w", encoding="utf-8") as f:
                f.write(text)

        def got(file):
            with open(os.path.join(d, file), encoding="utf-8") as f:
                return f.read()

        put(
            "c/antt-project.json",
            '{"name": "c", "mounts": {"store": "../store"}}',
        )
        put(
            "store/antt-project.json",
            '{"name": "store"}',
        )
        put("c/src/Lib.antt", "mod Top\nmod U\nuse Top.{T}\n")
        put("c/src/Top.antt", "pub T : Type 0\n")
        put("c/src/U.antt", "use Top.{T}\nuse store.X.{S}\nmod V\n")
        put("c/src/U/V.antt", "use U.{x}\n")
        put("c/src/U/Kept.antt", "use U.{x}\n")
        put("c/src/U/Core.core.antt", "use Top.{T}\n")
        put("c/spliced/U/x.antt", "use Top.{T}\n")
        put("c/keep.txt", "# why\nsrc/U/Kept.antt # why\n")
        put("store/src/Lib.antt", "pub mod X\nmod Y\n")
        put("store/src/X.antt", "use Y.{y}\nuse c.Top.{T}\n")
        said = []
        call = lambda **more: run(
            [d],
            [],
            [(d + "/c", "c", d + "/c/spliced")],
            [d + "/c/keep.txt"],
            say=said.append,
            **more,
        )
        expect("--check finds them", call(check=True, leave_covered=False), 1)
        expect(
            "--check says where",
            [s.split(": ", 1)[1] for s in said if "U.antt:1" in s],
            ["use Top is to be use c.Top"],
        )
        expect(
            "--check says what it cannot place",
            [s.split(": ", 1)[1] for s in said if "X.antt:2" in s],
            [
                "left: use c.Top: its first name is no library that store reaches and no module at the top of store"
            ],
        )
        expect(
            "--check's count",
            said[-1].split("; ")[0],
            "to change: 4 lines in 4 files of 3 folders of texts",
        )
        expect(
            "--check changes nothing",
            got("c/src/U.antt"),
            "use Top.{T}\nuse store.X.{S}\nmod V\n",
        )
        expect("a run", call(check=False, leave_covered=False), 0)
        expect(
            "a text below the root",
            got("c/src/U.antt"),
            "use c.Top.{T}\nuse store.X.{S}\nmod V\n",
        )
        expect("a text further below", got("c/src/U/V.antt"), "use c.U.{x}\n")
        expect("the root", got("c/src/Lib.antt"), "mod Top\nmod U\nuse Top.{T}\n")
        expect("a kept text", got("c/src/U/Kept.antt"), "use U.{x}\n")
        expect("a core text", got("c/src/U/Core.core.antt"), "use Top.{T}\n")
        expect("a text beside", got("c/spliced/U/x.antt"), "use c.Top.{T}\n")
        # ('c' is no library that 'store' declares)
        expect(
            "a library goes by its own declaration",
            got("store/src/X.antt"),
            "use store.Y.{y}\nuse c.Top.{T}\n",
        )
        expect("--check is then content", call(check=True, leave_covered=False), 0)
        put("c/src/U/V.antt", "use store.X.{S}\nmod store\n")
        expect(
            "--leave-covered leaves it and says so by its status",
            call(check=False, leave_covered=True),
            1,
        )
        expect(
            "and the text stays", got("c/src/U/V.antt"), "use store.X.{S}\nmod store\n"
        )
        # (another tree's library, listed through a link and by '..': it is read for its name and never written)
        put("far/src/Lib.antt", "mod A\nmod B\n")
        put("far/src/A.antt", "use B.{b}\n")
        os.makedirs(d + "/near0")
        os.symlink(d + "/far", d + "/near0/link")
        for n, src in enumerate(("link/src", "../far/src")):
            put(
                f"near{n}/antt-project.json",
                '{"libraries": [{"name": "near", "src": "src", "deps": ["far"]}, {"name": "far", "src": "%s"}]}'
                % src,
            )
            put(f"near{n}/src/Lib.antt", "mod A\nmod B\n")
            put(f"near{n}/src/A.antt", "use B.{b}\nuse far.A.{a}\n")
            del said[:]
            expect(
                "a run over one tree",
                run([f"{d}/near{n}"], [], [], [], False, False, say=said.append),
                0,
            )
            expect(
                "its own text",
                got(f"near{n}/src/A.antt"),
                "use near.B.{b}\nuse far.A.{a}\n",
            )
            expect("the other tree's text", got("far/src/A.antt"), "use B.{b}\n")
            expect(
                "what it says of the other tree",
                [
                    s.split(" (")[0] + s.split(")")[1]
                    for s in said
                    if s.startswith("far ")
                ],
                [
                    "far: not looked at: its texts lie outside the folders that were named"
                ],
            )
            expect(
                "its count",
                said[-1].split("; ")[0],
                "changed: 1 line in 1 file of 1 folder of texts",
            )
        os.symlink(d + "/far/src/A.antt", d + "/near0/src/B.antt")
        expect(
            "a text that is a link out of the tree",
            (
                run([d + "/near0"], [], [], [], False, False, say=said.append),
                got("far/src/A.antt"),
            ),
            (1, "use B.{b}\n"),
        )
        # (one file that is a text of two libraries, through a link)
        put(
            "two/antt-project.json",
            '{"libraries": [{"name": "a", "src": "a", "deps": ["b"]}, {"name": "b", "src": "b"}]}',
        )
        for l in "ab":
            put(f"two/{l}/Lib.antt", "mod Top\nmod S\nmod Same\n")
        put("two/b/S.antt", "use Top.{T}\n")
        put("two/b/Same.antt", "use b.Top.{T}\nmod b\n")
        os.symlink("../b/S.antt", d + "/two/a/S.antt")
        os.symlink("../b/Same.antt", d + "/two/a/Same.antt")
        del said[:]
        expect(
            "two libraries want different paths in one file",
            (
                run([d + "/two"], [], [], [], False, False, say=said.append),
                got("two/b/S.antt"),
            ),
            (1, "use Top.{T}\n"),
        )
        expect(
            "it is named",
            [
                s.split(": left: ")[1][:17]
                for s in said
                if "S.antt" in s and " and " in s
            ],
            ["they are one file"],
        )
        expect(
            "and counted",
            said[-1].split("; ")[-2],
            "left because two libraries want different paths in one file: 1",
        )
        expect(
            "a file of which two libraries want the same is written once",
            (got("two/b/Same.antt"), said[-1].split("; ")[0]),
            (
                "use package.b.Top.{T}\nmod b\n",
                "changed: 1 line in 1 file of 2 folders of texts",
            ),
        )
        put("two/b/S.antt", "use b.Top.{T}\nuse Top.X.{x}\n")
        put(
            "two/antt-project.json",
            '{"libraries": [{"name": "b", "src": "b"}, {"name": "b2", "src": "a", "deps": ["b"]}]}',
        )
        os.remove(d + "/two/a/S.antt")
        put("two/c/antt-project.json", '{"libraries": [{"name": "b", "src": "../b"}]}')
        del said[:]
        expect(
            "one folder of texts under two project files is rewritten once",
            (
                run([d + "/two"], [], [], [], False, False, say=said.append),
                got("two/b/S.antt"),
            ),
            (0, "use b.Top.{T}\nuse b.Top.X.{x}\n"),
        )
        expect(
            "and counted once",
            said[-1].split("; ")[0],
            "changed: 1 line in 1 file of 2 folders of texts",
        )
        # (a text that cannot be read is left, and the others are rewritten)
        put("near1/src/B.antt", "use A.{a}\n")
        with open(d + "/near1/src/A.antt", "wb") as f:
            f.write(b"use B.{b}\n-- \xff\n")
        del said[:]
        expect(
            "a run over a text that is not UTF-8",
            (
                run([d + "/near1"], [], [], [], False, False, say=said.append),
                got("near1/src/B.antt"),
            ),
            (1, "use near.A.{a}\n"),
        )
        expect(
            "what it says of that text",
            [s.split(": ", 1)[1] for s in said if "A.antt" in s],
            ["left: it is not UTF-8"],
        )
        # (a library that no antt-project.json lists, and whose top modules no 'mod' line declares)
        put(
            "made/map.json",
            '{"libraries": [{"name": "R·k", "src": "k/proofs", "deps": ["store"], "top-modules": ["proofs"]}]}',
        )
        put(
            "made/k/proofs/f/Proof.antt",
            "use proofs.f.Statement.{statement}\nuse store.X.{S}\nuse f.Statement\n",
        )
        expect(
            "--project",
            run([], [d + "/made/map.json"], [], [], False, False, say=said.append),
            0,
        )
        expect(
            "the library that it lists",
            got("made/k/proofs/f/Proof.antt"),
            "use R·k.proofs.f.Statement.{statement}\nuse store.X.{S}\nuse f.Statement\n",
        )

        # what a run says by its exit status
        def status(*dirs, projects=(), beside=(), keep=(), check=False):
            del said[:]
            try:
                with contextlib.redirect_stderr(io.StringIO()):
                    return run(
                        [d + "/" + x for x in dirs],
                        list(projects),
                        list(beside),
                        list(keep),
                        check,
                        False,
                        say=said.append,
                    )
            except SystemExit as stop:
                return ("stopped", stop.code)

        expect(
            "a file for --project that is not there",
            status(projects=[d + "/maps/map.json"]),
            ("stopped", 2),
        )
        put("maps/map.json", '{"libraries": [{"name": "c", "src": "../c/src"}]}')
        for check in (False, True):
            expect(
                "a folder that is not there",
                status("nowhere", check=check),
                ("stopped", 2),
            )
            expect(
                "a library's own folder of texts, which holds no project file",
                status("c/src", check=check),
                ("stopped", 2),
            )
            expect(
                "a map whose texts lie elsewhere",
                status(projects=[d + "/maps/map.json"], check=check),
                ("stopped", 2),
            )
        expect(
            "a project file that is no JSON",
            (put("bad/antt-project.json", "{"), status("bad"))[1],
            ("stopped", 2),
        )
        expect(
            "a project file of another form",
            (
                put("bad/antt-project.json", '{"libraries": [{"src": "src"}]}'),
                status("bad"),
            )[1],
            ("stopped", 2),
        )
        expect(
            "a list for --keep that is not there",
            status("c", keep=[d + "/c/none.txt"]),
            ("stopped", 2),
        )
        expect(
            "a library of --beside that is not listed",
            status(beside=[(d + "/c", "none", d + "/c/spliced")]),
            ("stopped", 2),
        )
        put("late/antt-project.json", '{"libraries": [{"name": "late", "src": "src"}]}')
        put("late/src/Lib.antt", "mod A\nmod Z\n")
        put("late/src/A.antt", "use Z.{z}\n")
        os.symlink("nowhere.antt", d + "/late/src/Z.antt")
        expect(
            "a link that leads nowhere stops the run before anything is written",
            (status("late"), got("late/src/A.antt")),
            (("stopped", 2), "use Z.{z}\n"),
        )
        os.remove(d + "/late/src/Z.antt")
        put("late/src/Z.antt", "use A.{a}\nuse A.{\n")
        expect(
            "a header that is not read",
            (
                status("late", check=True),
                [s.split(": ")[0][-12:] for s in said if "cannot be read" in s],
            ),
            (1, ["src/Z.antt:2"]),
        )
        expect(
            "is counted",
            said[-1].split("; ")[-1],
            "texts or headers that could not be read: 1",
        )
        expect(
            "and a run that leaves it says so by its status",
            (status("late"), got("late/src/Z.antt")),
            (1, "use late.A.{a}\nuse A.{\n"),
        )
        put("late/src/Z.antt", "use A.{a}\r\nx : T\r\ny\r: T\n")
        expect(
            "carriage returns stay",
            (
                status("late"),
                open(d + "/late/src/Z.antt", newline="", encoding="utf-8").read(),
            ),
            (0, "use late.A.{a}\r\nx : T\r\ny\r: T\n"),
        )
        expect(
            "nothing is left beside a text that was written",
            sorted(os.listdir(d + "/late/src")),
            ["A.antt", "Lib.antt", "Z.antt"],
        )
        put("late/src/A.antt", "use Z.{z}\n")
        put("elsewhere.txt", "as it was\n")
        os.symlink(d + "/elsewhere.txt", d + "/late/src/A.antt.own-library-paths")
        expect(
            "a link that lies in wait beside a text is not written through",
            (status("late"), got("late/src/A.antt"), got("elsewhere.txt")),
            (0, "use late.Z.{z}\n", "as it was\n"),
        )
        os.chmod(d + "/late/src/A.antt", 0o640)
        put("late/src/A.antt", "use Z.{z}\n")
        expect(
            "a text keeps its mode",
            (status("late"), oct(os.stat(d + "/late/src/A.antt").st_mode & 0o777)),
            (0, "0o640"),
        )
        moves, os.replace = os.replace, lambda *_: (_ for _ in ()).throw(OSError("no"))
        try:
            replace(d + "/late/src/A.antt", "half")
        except OSError:
            pass
        os.replace = moves
        expect(
            "a writing that fails leaves the text, and nothing beside it",
            (got("late/src/A.antt"), len(os.listdir(d + "/late/src"))),
            ("use late.Z.{z}\n", 4),
        )
        put("late/src/Lib.antt", "mod A\nmod Z\nmod «in»\n")
        put("late/src/A.antt", "use in.{T}\n")
        expect(
            "what is said of a reserved word that stands alone",
            (status("late"), [s.split("left: ")[1] for s in said if "A.antt:1" in s]),
            (
                0,
                [
                    "use in: in is a reserved word, which antt refuses where it stands alone. The module is written «in»"
                ],
            ),
        )
        # folders of texts that are not there
        put("gone/antt-project.json", '{"libraries": [{"name": "gone", "src": "scr"}]}')
        put("gone/map.json", '{"libraries": [{"name": "gone", "src": "k/proofs"}]}')
        for check in (False, True):
            expect(
                "a project file whose src is no folder",
                status("gone", check=check),
                ("stopped", 2),
            )
            expect(
                "a map whose src is no folder",
                status(projects=[d + "/gone/map.json"], check=check),
                ("stopped", 2),
            )
            expect(
                "a folder for --beside that is not there",
                status(beside=[(d + "/c", "c", d + "/c/nosuch")], check=check),
                ("stopped", 2),
            )
        put("bad/src/Lib.antt", "")
        put(
            "bad/antt-project.json",
            '{"libraries": [{"name": "bad", "src": "src", "deps": ["store"], "top-modules": ["M"]}]}',
        )
        expect("a project file with all its keys", status("bad"), 0)
        for entry in (
            '"deps": 5',
            '"deps": [{"a": 1}]',
            '"deps": "store"',
            '"top-modules": 5',
            '"top-modules": [5]',
        ):
            put(
                "bad/antt-project.json",
                '{"libraries": [{"name": "bad", "src": "src", %s}]}' % entry,
            )
            expect("a project file with " + entry, status("bad"), ("stopped", 2))
        # which folders count as named
        put(
            "s/a/antt-project.json",
            '{"libraries": [{"name": "a", "src": "src", "deps": ["ab"]}, {"name": "ab", "src": "../ab/src"}]}',
        )
        for l in ("a", "ab"):
            put(f"s/{l}/src/Lib.antt", "mod M\nmod N\n")
            put(f"s/{l}/src/M.antt", "use N.{n}\n")
        expect(
            "a folder whose name begins like the one that was named",
            (status("s/a"), got("s/ab/src/M.antt")),
            (0, "use N.{n}\n"),
        )
        put("s/out/M/x.antt", "use N.{n}\n")
        expect(
            "the folder of --beside counts as named",
            (status(beside=[(d + "/s/a", "a", d + "/s/out")]), got("s/out/M/x.antt")),
            (0, "use a.N.{n}\n"),
        )
        # two project files that disagree
        put(
            "s/c/antt-project.json",
            '{"libraries": [{"name": "other", "src": "../a/src"}]}',
        )
        expect("two names for one folder of texts", status("s"), ("stopped", 2))
        put(
            "s/c/antt-project.json",
            '{"libraries": [{"name": "in", "src": "src", "top-modules": ["Made"]}, {"name": "--b", "src": "b"}, {"name": "inner", "src": "src/Inner"}]}',
        )
        put("s/c/src/Lib.antt", "mod A\nmod «in»\nmod Inner\n")
        put(
            "s/c/src/A.antt",
            "use Made.{m}\nuse in.{T}\nuse in.X.{T}\nuse «in».{T}\nuse A.{a}\n",
        )
        put("s/c/src/Inner/Lib.antt", "mod A\n")
        put("s/c/src/Inner/A.antt", "use A.{a}\n")
        put("s/c/b/Lib.antt", "mod A\nmod B\n")
        put("s/c/b/A.antt", "use B.{b}\n")
        expect("a run", status("s/c"), 0)
        expect(
            "stated top modules beside a root's; a reserved word alone",
            got("s/c/src/A.antt"),
            "use in.Made.{m}\nuse in.{T}\nuse in.X.{T}\nuse «in».{T}\nuse in.A.{a}\n",
        )
        expect(
            "a library's folder inside another's",
            got("s/c/src/Inner/A.antt"),
            "use inner.A.{a}\n",
        )
        expect(
            "a library's name that would begin a comment",
            got("s/c/b/A.antt"),
            "use «--b».B.{b}\n",
        )

    for f in failed:
        print("own-library-paths: a case fails: " + f)
    print(
        f"own-library-paths: {'its cases pass' if not failed else str(len(failed)) + ' cases fail'}"
    )
    return 1 if failed else 0


def main(args):
    if args == ["--cases"]:
        return cases()
    dirs, projects, beside, keep, check, leave_covered = [], [], [], [], False, False
    while args:
        a = args.pop(0)
        if a == "--check":
            check = True
        elif a == "--leave-covered":
            leave_covered = True
        elif a == "--keep" and args:
            keep.append(args.pop(0))
        elif a == "--project" and args:
            projects.append(args.pop(0))
        elif a == "--beside" and len(args) >= 3:
            beside.append((args.pop(0), args.pop(0), args.pop(0)))
        elif a.startswith("-"):
            fail(
                "I do not know the option "
                + a
                + ", or it wants more words behind it.\n\n"
                + __doc__
            )
        else:
            dirs.append(a)
    if not dirs and not projects and not beside:
        fail("name a folder.\n\n" + __doc__)
    return run(dirs, projects, beside, keep, check, leave_covered)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
