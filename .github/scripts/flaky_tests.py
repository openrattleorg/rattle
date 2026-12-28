#!/usr/bin/env python3
"""Refuse two ways a test of stack/ passes alone and fails on a busy machine.

1. A tight clock: an assert that something took less than a few seconds. On a
   runner with four busy cores a thread can wait for seconds before it runs, so
   the assert fails with nothing wrong (MISTAKES.yaml wall-clock-upper-bound).
   Make the wrong behavior take at least twice the bound, set the bound to at
   least 3 s, or assert an order or a count and read no clock.

2. A shared folder: a helper of the tests that names its temporary path by the
   process id alone. All tests of a crate run in one process, side by side, so
   two tests that call the helper write, and delete, each other's files
   (MISTAKES.yaml temp-path-shared-by-tests). Add a counter or the caller's name.

antt/ is not read: its tests are upstream's, and each writes a path of its own.

Usage: python3 -B .github/scripts/flaky_tests.py [FILE...]  (default: tracked stack/**/*.rs and *.rt)
"""
from __future__ import annotations

import re
import sys

import subjects
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
# What is read when no file is named.
SOURCES = ("stack/*.rs", "stack/*.rt")

FLOOR_MS = 3000
DURATION = r"(?:std::time::|time::)?Duration::from_(millis|secs)\((\d[\d_]*)\)"
# `assert!(x.elapsed() < Duration::from_secs(1)`, or `took < …` where `let took = x.elapsed()`.
BOUND = re.compile(r"\b(\w+)(\.elapsed\(\))?\s*<=?\s*" + DURATION)
ASSERT = re.compile(r"\bassert!\([^;]*;")
PID_ONLY = re.compile(r'temp_dir\(\)\s*\.join\(\s*&?format!\(\s*"([^"]*)"\s*,\s*(?:std::)?process::id\(\)\s*,?\s*\)')
FUNCTION = re.compile(r"^([ \t]*)(?:pub(?:\([^)]*\))?\s+)?(?:const |async |unsafe )*fn \w+", re.M)


def tight_clocks(text: str) -> list[int]:
    found = []
    for check in ASSERT.finditer(text):
        for bound in BOUND.finditer(check[0]):
            name, elapsed, unit, number = bound.groups()
            if not elapsed and not re.search(rf"let {name}(?:: \w+)? = [^;]*\.elapsed\(\);", text):
                continue
            if int(number.replace("_", "")) * (1000 if unit == "secs" else 1) < FLOOR_MS:
                found.append(text.count("\n", 0, check.start() + bound.start()) + 1)
    return found


def is_a_test(text: str, start: int) -> bool:
    """Whether the function at START has `#[test]` among the attributes and comments above it."""
    for line in reversed(text[:start].splitlines()):
        line = line.strip()
        if line == "#[test]":
            return True
        if not line.startswith(("#[", "//")):
            return False
    return False


def shared_folders(text: str) -> list[int]:
    found = []
    for match in PID_ONLY.finditer(text):
        if match[1].count("{") != 1:
            continue
        line = text.rfind("\n", 0, match.start()) + 1
        indent = re.match(r"[ \t]*", text[line:])[0]
        around = [f for f in FUNCTION.finditer(text, 0, line) if len(f[1]) < len(indent)]
        if around and not is_a_test(text, around[-1].start()):
            found.append(text.count("\n", 0, match.start()) + 1)
    return found


def problems(path: str, text: str) -> list[str]:
    return ([f"{path}:{n}: an assert that fails when the machine is busy for under {FLOOR_MS // 1000} s; widen it or "
             f"assert an order (MISTAKES.yaml wall-clock-upper-bound)" for n in tight_clocks(text)]
            + [f"{path}:{n}: a helper whose temporary path is the same for every test of the process; add a counter "
               f"(MISTAKES.yaml temp-path-shared-by-tests)" for n in shared_folders(text)])


def main(argv: list[str]) -> int:
    # (run from any folder: a relative one would list nothing and pass)
    paths = argv or [str(ROOT / p) for p in subjects.some(
        "flaky-tests", "tracked source files of stack/ (.rs or .rt)", subjects.tracked(ROOT, *SOURCES))]
    found = []
    for path in filter(None, paths):
        try:
            with open(path, encoding="utf-8", errors="replace") as source:
                found += problems(path, source.read())
        except FileNotFoundError:
            continue
    for line in found:
        print(line)
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
