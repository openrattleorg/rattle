"""Check that antt/docs/first-proof.md still tells the truth.

The tutorial shows a file, the command to check it, and what the checker
prints for it and for three deliberate mistakes. This script checks that
the file shown is the file in antt/docs/first-proof/src, then makes each
mistake in a copy of the project, runs the real `antt`, and fails if a
line the tutorial shows is not in what antt printed.

Each run gets an empty cache, as a reader's first run would. Lines are
compared whole, except that a timing ("in 0.02 s") matches any
time, and a line holding "…" only has to match up to the "…".

Usage: first_proof.py ANTT_BINARY
"""
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DOC = ROOT / "antt/docs/first-proof.md"
PROJECT = ROOT / "antt/docs/first-proof"
LIB = "src/Lib.antt"

# (section heading, (old, new) edit to make in src/Lib.antt or None, antt arguments, exit status)
CASES = [
    ("## 3.", None, ["check", "src"], 0),
    ("### A universe needs a level", ("data Nat : Type 0 where", "data Nat : Type where"), ["check", LIB], 1),
    ("### Leave a hole and ask for the goal",
     ("plus_zero (suc n) = ap suc (plus_zero n)", "plus_zero (suc n) = ?"), ["check", "--allow-holes", LIB], 0),
    ("### A proof of the wrong thing",
     ("plus_zero (suc n) = ap suc (plus_zero n)", "plus_zero (suc n) = plus_zero n"), ["check", LIB], 1),
]


def blocks(text, heading):
    """The fenced code blocks of the section that starts with `heading`."""
    start = next(i for i, l in enumerate(text.splitlines()) if l.startswith(heading))
    out, cur = [], None
    for line in text.splitlines()[start + 1:]:
        if cur is None and line.startswith("#"):
            break
        if line.startswith("```"):
            if cur is None:
                cur = []
            else:
                out.append(cur)
                cur = None
        elif cur is not None:
            cur.append(line)
    return out


def shown_output(text, heading):
    """The lines the tutorial says antt prints, for that section."""
    for block in blocks(text, heading):
        lines = [l for l in block if not l.startswith("$ ")]
        if any(l.startswith((LIB, "src/", "antt-project.json")) for l in lines):
            return lines
    raise SystemExit(f"first-proof.md: no output block under {heading!r}")


def norm(line):
    return re.sub(r" in [0-9.]+ s\b", " in N s", line.rstrip())


def missing(shown, printed):
    got = [norm(l) for l in printed.splitlines()]
    out = []
    for line in shown:
        want = norm(line)
        if "…" in want:
            want = want.split("…", 1)[0]
            if not any(g.startswith(want) for g in got):
                out.append(line)
        elif want not in got:
            out.append(line)
    return out


def mount_library(project, library):
    config = json.loads(project.read_text(encoding="utf-8"))
    config["mounts"]["std"] = str(library)
    project.write_text(json.dumps(config), encoding="utf-8")


def problems(antt):
    text = DOC.read_text(encoding="utf-8")
    shown_file = blocks(text, "## 2.")[0]
    real_file = (PROJECT / LIB).read_text(encoding="utf-8").splitlines()
    out = []
    if shown_file != real_file:
        out.append(f"the file shown in section 2 is not {LIB}")
    for heading, edit, args, status in CASES:
        with tempfile.TemporaryDirectory() as tmp:
            work = Path(tmp) / "first-proof"
            shutil.copytree(PROJECT, work)
            # The project mounts ../../lib; point it at the real library.
            mount_library(work / "antt-project.json", ROOT / "antt/lib")
            if edit:
                src = (work / LIB).read_text(encoding="utf-8")
                if src.count(edit[0]) != 1:
                    out.append(f"{heading}: can't make the edit, {edit[0]!r} is not in {LIB} once")
                    continue
                (work / LIB).write_text(src.replace(edit[0], edit[1]), encoding="utf-8")
            # A fresh cache each time: the tutorial shows a first run.
            env = dict(os.environ, ANTT_CACHE_DIR=str(Path(tmp) / "cache"))
            run = subprocess.run([antt, *args], cwd=work, env=env, capture_output=True, text=True, timeout=600)
            printed = run.stdout + run.stderr
            if run.returncode != status:
                out.append(f"{heading}: antt exited {run.returncode}, the tutorial implies {status}\n{printed}")
            for line in missing(shown_output(text, heading), printed):
                out.append(f"{heading}: the tutorial shows a line antt did not print: {line}\n--- antt printed:\n{printed}")
    return out


def main(argv):
    if len(argv) != 1:
        print(__doc__, file=sys.stderr)
        return 2
    bad = problems(str(Path(argv[0]).resolve()))
    for msg in bad:
        print(f"::error file=antt/docs/first-proof.md::{msg.splitlines()[0]}")
        print(msg)
    print(f"first-proof: {len(CASES)} runs, {len(bad)} problems")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
