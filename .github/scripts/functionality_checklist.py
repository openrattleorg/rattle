#!/usr/bin/env python3
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Check FUNCTIONALITY-CHECKLIST.yaml, so it stays honest.

  --check        fail on any bad row, a stored total, or a row deleted since BASE
  --fix          remove totals stored in meta (the file holds none)
  --count        print the totals, counted from the rows
  --base REF     the git commit to compare with for deleted rows
                 (default: origin/main when it exists)

What it refuses:
  - a state not in meta.allowed_states, or a field it does not know
  - a repeated id, or an area not in meta.areas
  - a "No" row without an issue number
  - a "Yes" row without origin; an upstream one without evidence; a fork one
    without test_file, test_name and achieved_at
  - an evidence path or test_file that git does not track, or a test_file
    that does not contain test_name
  - an owner state without owner_decision, or "Others" without a reason
  - done_steps without open_steps or the other way round, an empty or repeated
    step, or steps on a row that is not "No"
  - a web_test or macos_test (path::name) that is not there, or on an open row
  - totals stored in the file (meta.row_count, meta.openrattle_state_counts).
    Every pull request that added a row or changed a state rewrote the same
    few lines, so any two of them conflicted there; --count prints the totals
    from the rows instead, and nothing has to be kept equal
  - an id that BASE had and HEAD lacks (the file is append-only; a row that
    names the old id in renamed_from keeps it)

The file is read with a small parser for the one shape it uses (block rows of
`key: value`, flow lists of paths), so it needs nothing outside Python.
"""

from __future__ import annotations

import sys
if __name__ == "__main__":  # no file beside this one can stand in for a standard module, with python3 -I or without
    HERE = __file__.rpartition("/")[0] or "."
    sys.path = [p for p in sys.path if p != HERE] + [HERE]
import argparse
import re
import subprocess
import sys
from datetime import date
from pathlib import Path

import subjects

ROOT = Path(__file__).resolve().parents[2]
NAME = "FUNCTIONALITY-CHECKLIST.yaml"
FIELDS = {
    "id", "area", "feature", "rust", "openrattle", "origin", "evidence",
    "test_file", "test_name", "issue", "reason", "owner_decision", "achieved_at", "renamed_from",
    "done_steps", "open_steps", "web_test", "macos_test",
}
STEPS = ("done_steps", "open_steps")
OWNER_STATES = {"Owner don't need it", "Owner added function", "Owner override"}
TOTALS = ("row_count", "openrattle_state_counts")
DATE = re.compile(r"^\d{4}-\d{2}-\d{2}$")


def scalar(text: str):
    text = text.strip()
    if text.startswith('"'):
        if not text.endswith('"') or len(text) < 2:
            raise ValueError(f"unterminated string: {text}")
        return text[1:-1].replace('\\"', '"')
    if text.startswith("["):
        if not text.endswith("]"):
            raise ValueError(f"unterminated list: {text}")
        return [p.strip() for p in text[1:-1].split(",") if p.strip()]
    if re.fullmatch(r"\d+", text):
        return int(text)
    return text


def parse(text: str) -> tuple[dict, list[dict]]:
    """Return (meta, rows). meta holds allowed_states, areas and stored_totals
    (the names of total fields found in the file, which should hold none)."""
    meta: dict = {"allowed_states": [], "areas": [], "stored_totals": []}
    rows: list[dict] = []
    section = None
    sub = None
    for number, line in enumerate(text.splitlines(), 1):
        if not line.strip() or line.lstrip().startswith("#"):
            continue
        if not line.startswith(" "):
            section = line.split(":", 1)[0]
            sub = None
            continue
        try:
            if section == "meta":
                if line.startswith("  ") and not line.startswith("   "):
                    key, _, value = line.strip().partition(":")
                    sub = key
                    if key in TOTALS:
                        meta["stored_totals"].append(key)
                    elif key == "areas":
                        meta["areas"] = scalar(value)
                elif sub == "allowed_states":
                    meta["allowed_states"].append(scalar(line.strip()[2:]))
            elif section == "rows":
                stripped = line.rstrip()
                if stripped.startswith("  - "):
                    rows.append({"_line": number})
                    stripped = "    " + stripped[4:]
                if not stripped.startswith("    ") or not rows:
                    raise ValueError("expected a row field")
                key, sep, value = stripped.strip().partition(":")
                if not sep:
                    raise ValueError("expected key: value")
                if key in rows[-1]:
                    raise ValueError(f"field {key} twice")
                rows[-1][key] = scalar(value)
        except ValueError as e:
            raise ValueError(f"{NAME}:{number}: {e}") from None
    return meta, rows


def tracked() -> set[str]:
    out = subprocess.run(
        ["git", "ls-files", "-z"], cwd=ROOT, capture_output=True, check=True
    ).stdout.decode()
    return {p for p in out.split("\0") if p}


def beside(path: str, files: set[str]) -> bool:
    """Whether the path is one of openrattleorg/stack and that repository is not here. Its own CI runs this check
    with its files in the folder stack/, so there each of these paths has to be a file."""
    return path.startswith("stack/") and not any(f.startswith("stack/") for f in files)


def is_tracked(path: str, files: set[str]) -> bool:
    path = path.rstrip("/")
    return path in files or any(f.startswith(path + "/") for f in files)


def is_calendar_date(value: object) -> bool:
    if not isinstance(value, str) or not DATE.fullmatch(value):
        return False
    try:
        date.fromisoformat(value)
    except ValueError:
        return False
    return True


def contains_test(path: Path, test_name: object) -> bool:
    # Source files can name a function. Other evidence uses a bounded text marker.
    name = str(test_name) if test_name is not None else ""
    if not name:
        return False
    escaped = re.escape(name)
    if path.suffix == ".rs" or path.suffix == ".rt" and "#[test]" in path.read_text(encoding="utf-8"):
        decoration = (
            r"(?:\s|//[^\n]*|/\*(?:[^*]|\*(?!/))*\*/"
            r"|#\s*\[[^\]]*\])*"
        )
        pattern = rf"^[ \t]*#\s*\[\s*test\s*\]{decoration}fn\s+{escaped}\s*\("
    elif path.suffix in (".js", ".mjs", ".cjs"):
        pattern = rf"^[ \t]*(?:export\s+(?:default\s+)?)?(?:async\s+)?function\s+{escaped}\s*\("
    elif path.suffix == ".py" and name.isidentifier():
        pattern = rf"^[ \t]*(?:async\s+)?def\s+{escaped}\s*\("
    else:
        boundary = r"\w.-" if path.suffix in (".yml", ".yaml") else r"\w"
        pattern = rf"(?<![{boundary}]){escaped}(?![{boundary}])"
    return re.search(pattern, path.read_text(encoding="utf-8"), re.MULTILINE) is not None


def problems(meta: dict, rows: list[dict], files: set[str]) -> list[str]:
    out: list[str] = []
    allowed = meta["allowed_states"]
    seen: set[str] = set()
    for row in rows:
        rid = row.get("id", f"row at line {row['_line']}")
        where = f"{rid}:"
        for key in row:
            if key != "_line" and key not in FIELDS:
                out.append(f"{where} unknown field {key}")
        for key in ("id", "area", "feature", "rust", "openrattle"):
            if not row.get(key):
                out.append(f"{where} missing {key}")
        if rid in seen:
            out.append(f"{where} repeated id")
        seen.add(rid)
        if row.get("area") and row["area"] not in meta["areas"]:
            out.append(f"{where} area {row['area']} is not in meta.areas")
        state = row.get("openrattle")
        if state not in allowed:
            out.append(f"{where} state {state!r} is not an allowed state")
            continue
        if state == "No" and not (isinstance(row.get("issue"), int) and row["issue"] > 0):
            out.append(f"{where} a No row needs the issue that tracks it")
        if state == "Others" and not row.get("reason"):
            out.append(f"{where} Others needs a reason")
        if state in OWNER_STATES and not row.get("owner_decision"):
            out.append(f"{where} {state} needs the owner's ruling in owner_decision")
        done = state in ("Yes", "Owner added function", "Owner override")
        if done:
            origin = row.get("origin")
            if origin not in ("upstream", "fork"):
                out.append(f"{where} a finished row needs origin: upstream or fork")
            if not row.get("evidence"):
                out.append(f"{where} a finished row needs evidence paths")
            if origin == "fork":
                for key in ("test_file", "test_name", "achieved_at"):
                    if not row.get(key):
                        out.append(f"{where} a fork row needs {key}")
        if "achieved_at" in row and not is_calendar_date(row["achieved_at"]):
            out.append(f"{where} achieved_at must be a valid YYYY-MM-DD date")
        for path in row.get("evidence") or []:
            if not beside(path, files) and not is_tracked(path, files):
                out.append(f"{where} evidence {path} is not a tracked file or folder")
        test_file = row.get("test_file")
        if test_file and not beside(test_file, files):
            if test_file not in files:
                out.append(f"{where} test_file {test_file} is not tracked")
            elif not contains_test(ROOT / test_file, row.get("test_name")):
                out.append(f"{where} {test_file} does not contain {row.get('test_name')!r}")
        if any(key in row for key in STEPS):
            steps = [row.get(key) for key in STEPS]
            if state != "No":
                out.append(f"{where} only a No row has steps left; remove done_steps and open_steps")
            elif not all(isinstance(s, list) and s for s in steps):
                out.append(f"{where} a part-done row needs both done_steps and open_steps, each with a step")
            elif len(set(steps[0] + steps[1])) != len(steps[0] + steps[1]):
                out.append(f"{where} a step is listed twice")
        for key in ("web_test", "macos_test"):
            if key in row:
                path, _, name = str(row[key]).partition("::")
                if not done:
                    out.append(f"{where} {key} belongs on a finished row")
                elif not beside(path, files) and (path not in files or not contains_test(ROOT / path, name)):
                    out.append(f"{where} {key} {row[key]} names no test that is there")
    for key in meta.get("stored_totals", []):
        out.append(
            f"meta.{key} stores a total: two pull requests that each change a row then conflict on it; "
            "remove it (run --fix), --count prints the totals"
        )
    return out


def totals(rows: list[dict], allowed: list[str]) -> dict:
    counts = {s: 0 for s in allowed}
    for row in rows:
        if row.get("openrattle") in counts:
            counts[row["openrattle"]] += 1
    return counts


def deleted(rows: list[dict], base: str | None) -> list[str]:
    if base is None:
        probe = subprocess.run(
            ["git", "rev-parse", "--verify", "-q", "origin/main"], cwd=ROOT, capture_output=True
        )
        if probe.returncode:
            return []
        base = "origin/main"
    old = subprocess.run(
        ["git", "show", f"{base}:{NAME}"], cwd=ROOT, capture_output=True, text=True
    )
    if old.returncode:
        return []  # the file is new at BASE
    _, old_rows = parse(old.stdout)
    return missing(old_rows, rows, base)


def missing(old_rows: list[dict], rows: list[dict], base: str) -> list[str]:
    """Old ids that no row keeps, as its id or as the renamed_from of a renamed row."""
    now = {r.get("id") for r in rows} | {r.get("renamed_from") for r in rows if r.get("renamed_from")}
    return [f"{r.get('id')}: deleted since {base}; rows are append-only" for r in old_rows if r.get("id") not in now]


def fix(text: str) -> str:
    """The text without the totals an older version of this file stored in meta."""
    out, skipping = [], False
    for line in text.splitlines(keepends=True):
        if skipping and line.startswith("    "):
            continue
        skipping = False
        key = line.strip().partition(":")[0]
        if line.startswith("  ") and not line.startswith("   ") and key in TOTALS:
            skipping = True
            continue
        out.append(line)
    return "".join(out)


def main(argv: list[str]) -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    mode = ap.add_mutually_exclusive_group(required=True)
    mode.add_argument("--check", action="store_true")
    mode.add_argument("--fix", action="store_true")
    mode.add_argument("--count", action="store_true")
    ap.add_argument("--base")
    args = ap.parse_args(argv)
    path = ROOT / NAME
    text = path.read_text()
    try:
        meta, rows = parse(text)
    except ValueError as e:
        print(e, file=sys.stderr)
        return 1
    if args.fix:
        path.write_text(fix(text))
        text = path.read_text()
        meta, rows = parse(text)
    if args.count:
        print(f"rows: {len(rows)}")
        for state, n in totals(rows, meta["allowed_states"]).items():
            print(f"{state}: {n}")
        return 0
    subjects.some(NAME, "rows", rows)
    found = problems(meta, rows, tracked()) + deleted(rows, args.base)
    for p in found:
        print(f"{NAME}: {p}", file=sys.stderr)
    if found:
        return 1
    print(f"{NAME}: {len(rows)} rows OK")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
