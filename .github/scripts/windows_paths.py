#!/usr/bin/env python3
"""Refuse tracked paths that Git for Windows cannot check out.

Windows refuses reserved device names (CON, PRN, AUX, NUL, COM0-9, LPT0-9 and COM/LPT followed by ¹, ² or ³,
with or without an extension), the characters < > : " \\ | ? * and control
characters, names that end in a dot or a space, and paths that collide when compared
without regard to case (including a file needed as a directory). One such path makes the whole checkout fail, so every Windows
lane dies before it builds anything.

KNOWN is empty: #33 renamed the last bad paths. The check fails on any new
bad path. Never add a path to KNOWN to make a PR pass: rename the new file
instead (agda2antt escapes such characters in override file names).
"""
from __future__ import annotations

import re
import subprocess
import sys

KNOWN: set[str] = set()
RESERVED = {"CON", "PRN", "AUX", "NUL"} | {f"{d}{i}" for d in ("COM", "LPT") for i in "0123456789¹²³"}
BAD_CHAR = re.compile(r'[<>:"\\|?*\x00-\x1f]')


def why_bad(part: str) -> str | None:
    if part.split(".")[0].upper() in RESERVED:
        return "reserved device name"
    if BAD_CHAR.search(part):
        return "character Windows refuses"
    if part.endswith((".", " ")):
        return "ends in a dot or a space"
    return None


def main() -> int:
    out = subprocess.run(["git", "ls-files", "-z"], check=True, capture_output=True).stdout
    paths = [p for p in out.decode("utf-8", "surrogateescape").split("\0") if p]
    if not paths:
        print("windows-paths: git ls-files listed nothing", file=sys.stderr)
        return 1
    found: dict[str, str] = {}
    by_case: dict[str, list[str]] = {}
    for p in paths:
        for part in p.split("/"):
            reason = why_bad(part)
            if reason:
                found[p] = reason
                break
        by_case.setdefault(p.lower(), []).append(p)
    for group in by_case.values():
        if len(group) > 1:
            for p in group:
                found.setdefault(p, "differs from another path only in case")
    for key, group in by_case.items():
        parent = key.rpartition("/")[0]
        while parent:
            if parent in by_case:
                reason = "a file is also needed as a directory (ignoring case)"
                for p in by_case[parent]:
                    found.setdefault(p, reason)
                for p in group:
                    found.setdefault(p, reason)
            parent = parent.rpartition("/")[0]
    status = 0
    for p, reason in sorted(found.items()):
        if p not in KNOWN:
            print(f"::error file={p}::{reason}: Windows cannot check this path out (see #33)")
            status = 1
    for p in sorted(KNOWN - found.keys()):
        print(f"::error::{p} is fixed or gone: remove it from KNOWN in {__file__}")
        status = 1
    print(f"windows-paths: {len(paths)} paths, {len(found)} bad, {len(KNOWN)} known")
    return status


if __name__ == "__main__":
    sys.exit(main())
