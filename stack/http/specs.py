#!/usr/bin/env python3
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Keeps specs/ equal to the grammar of rattle/examples/http.

A package takes only the folders of its crates, so the crate `head` holds its own copy of the grammar files that its
proofs use. Each copy is the original with the module prefix `RattleHttp.` written as `Rattle.head.specs.`.

    python3 stack/http/specs.py          # check, exit 1 on a difference
    python3 stack/http/specs.py --write  # rewrite the copies from the grammar
"""
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
GRAMMAR = HERE.parent.parent / "rattle/examples/http/grammar/src"
COPIES = HERE / "specs"
FILES = ["Grammar", "Reading", "Host", "Requests", "Heads", "Lines", "Runs"]


def main() -> int:
    write = "--write" in sys.argv
    bad = 0
    for name in FILES:
        want = (GRAMMAR / f"{name}.antt").read_text(encoding="utf8").replace("RattleHttp.", "Rattle.head.specs.")
        copy = COPIES / f"{name}.antt"
        if write:
            copy.write_text(want, encoding="utf8", newline="\n")
        elif not copy.exists() or copy.read_text(encoding="utf8") != want:
            print(f"{copy.relative_to(HERE.parent.parent)} differs from the grammar in rattle/examples/http")
            bad = 1
    return bad


sys.exit(main())
