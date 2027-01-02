#!/usr/bin/env python3
# Copyright 2026 Anthropic PBC
# SPDX-License-Identifier: Apache-2.0
"""Native macOS pure-Python equivalent of `generate_sources` in bootstrap/steps.sh.

Generates the three computed Rattle compiler crates without GNU coreutils or Bash 4+:
  1. build/compiler/backend/abi/tables/listings/src/lib.rt
  2. build/compiler/proving/logic-hashes/src/lib.rt
  3. build/compiler/cli/source-hash/src/lib.rt
"""

import hashlib
import os
import re
import struct
import subprocess
import sys
from pathlib import Path

MACOS_DIR = Path(__file__).resolve().parent
RATTLE_DIR = MACOS_DIR.parents[1]
REPO_DIR = RATTLE_DIR.parent
DEFAULT_ANTT = REPO_DIR / "antt" / "target" / "release" / "antt"


def deps_of(crate: str) -> list[str]:
    bazel = RATTLE_DIR / crate.split(":")[0] / "BUILD.bazel"
    out = []
    if crate != "library/core":
        out.append("library/core")
    for line in bazel.read_text(encoding="utf-8").splitlines():
        m = re.match(r'^ *(?:deps = \[)?"//([^"]*)', line)
        if m:
            out.append(m.group(1))
    return out


def all_crates(root: str) -> list[str]:
    seen: set[str] = set()
    order: list[str] = []

    def visit(c: str) -> None:
        seen.add(c)
        for d in deps_of(c):
            if d not in seen:
                visit(d)
        order.append(c)

    visit(root)
    return order


def crate_root(crate: str) -> Path:
    base = crate.split(":")[0]
    for cand in (
        RATTLE_DIR / base / "src" / "lib.rt",
        RATTLE_DIR / base / "src" / "main.rt",
        RATTLE_DIR / "build" / base / "src" / "lib.rt",
    ):
        if cand.exists():
            return cand
    raise FileNotFoundError(f"Cannot find root .rt for crate {crate}")


def generate_table_listings(antt_bin: Path) -> None:
    out_file = RATTLE_DIR / "build/compiler/backend/abi/tables/listings/src/lib.rt"
    out_file.parent.mkdir(parents=True, exist_ok=True)
    header = (RATTLE_DIR / "compiler/backend/abi/tables/listings/line.rt").read_text(encoding="utf-8")
    env = os.environ.copy()
    env["LC_ALL"] = "C"
    res = subprocess.run(
        [str(antt_bin), "nf", "--whole", "--no-cache", "compiler/backend/abi/tables/assembly/src/Print.antt", "text"],
        cwd=RATTLE_DIR,
        env=env,
        capture_output=True,
        text=True,
        check=True,
    )
    body = res.stdout.replace('"', "")
    out_file.write_text(header + body, encoding="utf-8")
    print(f"[gen] wrote {out_file} ({out_file.stat().st_size} bytes)", file=sys.stderr)


def hash_library(library: str, src_dir: Path) -> str:
    rel_files: list[str] = []
    for dp, _, fns in os.walk(src_dir, followlinks=True):
        for fn in fns:
            if fn.endswith(".antt"):
                rel = os.path.relpath(os.path.join(dp, fn), src_dir)
                rel_files.append(rel.replace(os.sep, "/"))
    # LC_ALL=C sort (byte order)
    rel_files.sort(key=lambda s: s.encode("utf-8"))

    chunks: list[bytes] = []
    total = 0
    for rel in rel_files:
        data = (src_dir / rel).read_bytes()
        chunks.append(data)
        chunks.append(b"\0")
        total += len(data) + 1

    h = hashlib.sha256()
    h.update(struct.pack("<Q", total))
    for c in chunks:
        h.update(c)
    return f"{library} {h.hexdigest()} {' '.join(rel_files)}\n"


def generate_logic_hashes() -> None:
    # Ensure build/call-table exists via generate_mounts.py
    if not (RATTLE_DIR / "build/call-table/src/Lib.antt").exists():
        subprocess.run([sys.executable, str(MACOS_DIR / "generate_mounts.py")], check=True)

    bazel_text = (RATTLE_DIR / "bazel/BUILD.bazel").read_text(encoding="utf-8")
    in_block = False
    entries: list[tuple[str, str]] = []
    for line in bazel_text.splitlines():
        if re.search(r'name = "(compiler|stated)_logic"', line):
            in_block = True
            continue
        if in_block:
            if line.strip() == ")":
                in_block = False
                continue
            m = re.search(r'"//([^"]+)":\s*"([^"]+)"', line)
            if m:
                entries.append((m.group(1), m.group(2)))

    if not entries:
        raise RuntimeError("Found no libraries in compiler_logic / stated_logic")

    lines: list[str] = []
    for folder, library in entries:
        if folder == "antt:std":
            mapped = "antt/lib"
        elif folder == "antt:native":
            mapped = "antt/lib/native"
        elif folder == "antt:reals":
            mapped = "antt/lib/reals"
        elif folder.startswith("antt:"):
            mapped = "antt/port/" + folder[len("antt:") :]
        elif folder == "logic/linux/table":
            mapped = "build/call-table"
        else:
            mapped = folder
        lines.append(hash_library(library, RATTLE_DIR / mapped / "src"))

    out_file = RATTLE_DIR / "build/compiler/proving/logic-hashes/src/lib.rt"
    out_file.parent.mkdir(parents=True, exist_ok=True)
    content = '#![dialect(Rust)]\npub const HASHES: &str = "' + "".join(lines) + '";\n'
    out_file.write_text(content, encoding="utf-8")
    print(f"[gen] wrote {out_file} ({len(lines)} logic libraries)", file=sys.stderr)


def generate_source_hash() -> None:
    crates = [c for c in all_crates("compiler/cli/rattle") if "cli/source-hash" not in c]
    rt_files: list[str] = []
    seen_dirs: set[Path] = set()
    for c in crates:
        d = crate_root(c).parent
        if d in seen_dirs:
            continue
        seen_dirs.add(d)
        for dp, _, fns in os.walk(d):
            for fn in fns:
                if fn.endswith(".rt"):
                    rel = os.path.relpath(os.path.join(dp, fn), RATTLE_DIR).replace(os.sep, "/")
                    rt_files.append(rel)

    sum_lines: list[str] = []
    for rel in rt_files:
        digest = hashlib.sha256((RATTLE_DIR / rel).read_bytes()).hexdigest()
        norm = re.sub(r"^(?:bazel-out/[^/]+/bin/|build/)?(?:external/[^/]+/)?", "", rel)
        sum_lines.append(f"{digest}  {norm}\n")
    sum_lines.sort(key=lambda s: s.encode("utf-8"))
    final_hash = hashlib.sha256("".join(sum_lines).encode("utf-8")).hexdigest()[:16]

    out_file = RATTLE_DIR / "build/compiler/cli/source-hash/src/lib.rt"
    out_file.parent.mkdir(parents=True, exist_ok=True)
    out_file.write_text(f'#! [dialect(Rust)]\npub const HASH: &[u8] = b"{final_hash}";\n'.replace("#! [", "#!["), encoding="utf-8")
    print(f"[gen] wrote {out_file} (hash={final_hash}, {len(rt_files)} .rt files)", file=sys.stderr)


def main() -> None:
    antt_bin = Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else DEFAULT_ANTT
    generate_table_listings(antt_bin)
    generate_logic_hashes()
    generate_source_hash()


if __name__ == "__main__":
    main()
