#!/usr/bin/env python3
# Copyright 2026 Anthropic PBC
# SPDX-License-Identifier: Apache-2.0

"""reach.py OUT FOLDER...: deletes OUT/src and writes there the modules of this library that the .antt and .rt files in those folders import, directly or not.

OUT/antt-project.json has to be a link to this library's."""

import re
import shutil
import sys
from functools import cache
from pathlib import Path

SRC = Path(__file__).resolve().parent.parent / "src"
CHILD = re.compile(r"^pub mod (\S+)\n", re.M)
COMMENT = re.compile(r"--(?<!\S--) .*")
PATH = re.compile(r"mathlib\.(?<![\w.'-]mathlib\.)([^\s(){}\[\]⦃⦄,;]+)")
WORD = re.compile(r"[^\s(){}\[\]⦃⦄,;]+")


@cache
def file_of(path):
    """The file of the longest beginning of the dotted path that is a module, or None."""
    head = path.rpartition(".")[0]
    file = SRC / (path.replace(".", "/") + ".antt")
    return file if file.is_file() else file_of(head) if head else None


@cache
def is_folder(path):
    return (SRC / path.replace(".", "/")).is_dir()


def named(file):
    """The library's files that this one names, by a whole path or by a path from a folder."""
    text = CHILD.sub("", COMMENT.sub("", file.read_text("utf-8", "replace")))
    text = text.replace("package.mathlib.", "mathlib.")
    paths = set(PATH.findall(text))
    own = (
        ".".join(file.relative_to(SRC).with_suffix("").parts)
        if SRC in file.parents
        else ""
    )
    folders = {it for it in paths | {own} if it and is_folder(it)}
    # In Order.antt, and after `from mathlib.Order use`, `Basic` means Order/Basic.antt.
    opened = folders & {own, *re.findall(r"from\s+mathlib\.(\S+)", text)}
    short = {(it.rpartition(".")[2], it) for it in folders}
    short |= {
        (b, a)
        for a, b in re.findall(r"mathlib\.(\S+)\s+as\s+(\S+)", text)
        if a in folders
    }
    heads = () if own else re.findall(r"from\s+(\S+)\s+use", text)
    opened |= {a for b, a in short if b in heads}
    for word in set(WORD.findall(text)) if folders else ():
        head, _, rest = word.partition(".")
        paths |= {
            f"{it}.{word}" for it in opened if file_of(f"{it}.{head}") != file_of(it)
        }
        paths |= {f"{a}.{rest}" for b, a in short if b == head and rest}
    return {file_of(it) for it in paths} - {None}


def main(out, *folders):
    project = (Path(out) / "antt-project.json").resolve()
    if project != SRC.parent / "antt-project.json" or Path(out).resolve() == SRC.parent:
        sys.exit(
            f"reach.py: {out}/antt-project.json has to be a link to this library's antt-project.json, in another folder"
        )
    out = Path(out) / "src"
    todo = [
        f
        for d in folders
        for f in Path(d).rglob("*")
        if f.suffix in (".antt", ".rt") and f.is_file()
    ]
    kept = {SRC / "Lib.antt"}
    while todo:
        for file in named(todo.pop()) - kept:
            # The file beside a folder lists the folder's modules.
            above = (
                d.with_name(d.name + ".antt") for d in file.parents if SRC in d.parents
            )
            new = {file, *above} - kept
            todo += new
            kept |= new
    if len(kept) == 1:
        sys.exit(
            "reach.py: no .antt or .rt file in those folders imports mathlib, so nothing was changed"
        )
    if not out.is_symlink() and any(
        not (SRC / f.relative_to(out)).exists() for f in out.rglob("*")
    ):
        sys.exit(
            f"reach.py: {out} has files that aren't in this library. Remove it yourself, then run this again."
        )
    if out.is_symlink():
        out.unlink()
    # (a removal that fails stops the program: a link that is left in the old tree would be written through)
    if out.exists():
        shutil.rmtree(out)
    for file in kept:
        folder = SRC if file == SRC / "Lib.antt" else file.with_suffix("")
        text = file.read_text("utf-8")
        text = CHILD.sub(
            lambda it, d=folder: it[0] * (d / f"{it[1]}.antt" in kept), text
        )
        target = out / file.relative_to(SRC)
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(text, "utf-8")
    print(f"{len(kept)} modules in {out}")


if len(sys.argv) < 3 or not all(Path(it).is_dir() for it in sys.argv[2:]):
    sys.exit(__doc__)
main(*sys.argv[1:])
