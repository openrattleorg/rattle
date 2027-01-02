#!/usr/bin/env python3
# Copyright 2026 Anthropic PBC
# SPDX-License-Identifier: Apache-2.0
"""Native macOS formal verification driver for Rattle (without Bazel).

Uses `build/rattle` + `build/libantt_facade.dylib` to:
  1. Check and cache the full Rattle AnTT logic (`rattle logic`) once.
  2. Prove standalone Rattle programs (`rattle theorem` + `rattle verdict`)
     and write an executable. A proof covers the program's MIR; no theorem covers ARM64 code.
"""

from __future__ import annotations

import argparse
import re
import subprocess
import sys
import time
from pathlib import Path

MACOS_DIR = Path(__file__).resolve().parent
RATTLE_DIR = MACOS_DIR.parents[1]
REPO_DIR = RATTLE_DIR.parent
sys.path.insert(0, str(MACOS_DIR))
import generate_sources as gs  # noqa: E402


def collect_logic_libraries() -> list[tuple[str, Path]]:
    """Return all 42 `(library_name, src_dir)` pairs for `linux_logic` in dependency order."""
    if not (RATTLE_DIR / "build/call-table/src/Lib.antt").exists():
        subprocess.run([sys.executable, str(MACOS_DIR / "generate_mounts.py")], check=True)

    bazel_text = (RATTLE_DIR / "bazel/BUILD.bazel").read_text(encoding="utf-8")
    in_block = False
    entries: list[tuple[str, str]] = []
    for line in bazel_text.splitlines():
        if re.search(r'name = "(compiler_logic|stated_logic|logic|linux_logic)"', line):
            in_block = True
            continue
        if in_block:
            if line.strip() == ")":
                in_block = False
                continue
            m = re.search(r'"//([^"]+)":\s*"([^"]+)"', line)
            if m:
                entries.append((m.group(1), m.group(2)))

    result: list[tuple[str, Path]] = []
    for folder, library in entries:
        if folder == "antt:std":
            mapped = "antt/lib"
        elif folder == "antt:native":
            mapped = "antt/lib/native"
        elif folder == "antt:text":
            mapped = "antt/lib/native-text"
        elif folder == "antt:reals":
            mapped = "antt/lib/reals"
        elif folder == "antt:reals_classical":
            mapped = "antt/lib/reals-classical"
        elif folder.startswith("antt:"):
            mapped = "antt/port/" + folder[len("antt:") :]
        elif folder == "logic/linux/table":
            mapped = "build/call-table"
        else:
            mapped = folder
        result.append((library, RATTLE_DIR / mapped / "src"))
    return result


def ensure_checked_logic(rattle: Path, cache_dir: Path, threads: int) -> tuple[Path, Path, list[tuple[str, Path]]]:
    libs = collect_logic_libraries()
    cache_dir.mkdir(parents=True, exist_ok=True)
    hashes_file = cache_dir / "linux_logic.hashes"
    checked_dir = cache_dir / "checked_linux_logic"
    marker = cache_dir / ".logic_checked_ok"

    lines = [gs.hash_library(name, src_dir) for name, src_dir in libs]
    new_hashes = "".join(lines)
    st = rattle.stat()
    marker_val = f"{st.st_size}:{st.st_mtime_ns}\n"
    if (
        not hashes_file.exists()
        or hashes_file.read_text(encoding="utf-8") != new_hashes
        or not marker.exists()
        or marker.read_text(encoding="utf-8") != marker_val
    ):
        hashes_file.write_text(new_hashes, encoding="utf-8")
        if marker.exists():
            marker.unlink()

    if not marker.exists():
        checked_dir.mkdir(parents=True, exist_ok=True)
        cmd = [
            str(rattle),
            "logic",
            "--crate-name",
            "checked_linux_logic",
            "--output",
            str(checked_dir),
            "--threads",
            str(threads),
            "--logic-hashes",
            str(hashes_file),
        ]
        for name, src_dir in libs:
            cmd += ["--logic", f"{name}={src_dir}"]
        print(f"[prove] checking {len(libs)} AnTT logic libraries with {rattle.name} ...", flush=True)
        t0 = time.monotonic()
        res = subprocess.run(cmd, cwd=RATTLE_DIR)
        if res.returncode != 0:
            raise RuntimeError(f"rattle logic failed with exit code {res.returncode}")
        marker.write_text(marker_val, encoding="utf-8")
        print(f"[prove] checked all {len(libs)} logic libraries in {time.monotonic() - t0:.1f}s", flush=True)

    return hashes_file, checked_dir, libs


def prove_standalone(
    rattle: Path,
    source: Path,
    crate_name: str,
    out_bin: Path,
    work_dir: Path,
    logic_cache: Path,
    threads: int,
    target: str,
    proof_files: list[str] | None = None,
    cpu: str | None = None,
    image: str | None = None,
    axioms: list[str] | None = None,
    dynamic_linker: str | None = None,
) -> None:
    hashes_file, checked_dir, libs = ensure_checked_logic(rattle, logic_cache, threads)
    work_dir.mkdir(parents=True, exist_ok=True)
    out_bin.parent.mkdir(parents=True, exist_ok=True)

    logic_args = [
        "--checked-logic",
        str(checked_dir),
        "--logic-hashes",
        str(hashes_file),
        "--threads",
        str(threads),
    ]
    for name, src_dir in libs:
        logic_args += ["--logic", f"{name}={src_dir}"]

    proof_args: list[str] = []
    for pf in proof_files or []:
        if "=" in pf:
            rel, raw_path = pf.split("=", 1)
            proof_args += ["--antt", f"{rel}={Path(raw_path).resolve()}"]
        else:
            p = Path(pf).resolve()
            proof_args += ["--antt", f"{p.name}={p}"]

    theorem_file = work_dir / f"{crate_name}.theorem"
    t0 = time.monotonic()
    cmd_thm = [
        str(rattle),
        "theorem",
        "--crate-name",
        crate_name,
        "--output",
        str(theorem_file),
        *logic_args,
        *proof_args,
        "--untracked",
        str(source),
    ]
    print(f"[prove] proving theorem for `{crate_name}` ({source.name}) ...", flush=True)
    res = subprocess.run(cmd_thm, cwd=RATTLE_DIR)
    if res.returncode != 0:
        raise RuntimeError(f"rattle theorem failed with exit code {res.returncode}")
    print(f"[prove] theorem PROVED in {time.monotonic() - t0:.1f}s ({theorem_file.stat().st_size:,} bytes)", flush=True)

    t1 = time.monotonic()
    cmd_verdict = [
        str(rattle),
        "verdict",
        "--crate-name",
        crate_name,
        "--target",
        target,
        "--output",
        str(out_bin),
        *logic_args,
    ]
    if cpu:
        cmd_verdict += ["--cpu", cpu]
    if image:
        cmd_verdict += ["--image", image]
    if dynamic_linker:
        cmd_verdict += ["--dynamic-linker", dynamic_linker]
    for ax in axioms or []:
        cmd_verdict += ["--axiom", ax]
    cmd_verdict.append(str(theorem_file))
    print(f"[prove] running verdict -> {out_bin} (target={target}) ...", flush=True)
    res = subprocess.run(cmd_verdict, cwd=RATTLE_DIR)
    if res.returncode != 0:
        raise RuntimeError(f"rattle verdict failed with exit code {res.returncode}")
    print(
        f"[prove] VERDICT PASSED & binary emitted in {time.monotonic() - t1:.1f}s "
        f"({out_bin.stat().st_size:,} bytes)",
        flush=True,
    )


def main() -> None:
    ap = argparse.ArgumentParser(description="Native macOS formal prover & verdict driver for Rattle")
    ap.add_argument("--rattle", type=Path, default=REPO_DIR / "build" / "rattle")
    ap.add_argument("--logic-cache", type=Path, default=REPO_DIR / "build" / "logic-cache")
    ap.add_argument("--work", type=Path, default=REPO_DIR / "build" / "verify" / "proofs")
    ap.add_argument("--crate-name", default=None)
    ap.add_argument("--target", default="arm64-macos", choices=["arm64-macos", "aarch64-linux", "arm64-linux", "x86_64-linux"])
    ap.add_argument("--cpu", default=None, choices=["armv8.0-a", "armv8.1-lse"])
    ap.add_argument("-j", "--threads", type=int, default=8)
    ap.add_argument("--proof", action="append", default=[], help="AnTT proof file (path or relname=path)")
    ap.add_argument("--image", default=None, help="Foreign shared library for conditional verdicts")
    ap.add_argument("--dynamic-linker", default=None, help="ELF PT_INTERP dynamic linker path on aarch64-linux")
    ap.add_argument("--axiom", action="append", default=[], help="Foreign axiom path (e.g. crate::*)")
    ap.add_argument("source", type=Path, help="Standalone .rt file to formally prove and compile")
    ap.add_argument("output", type=Path, help="Output executable path")
    args = ap.parse_args()

    cname = args.crate_name or args.source.stem
    prove_standalone(
        args.rattle.resolve(),
        args.source.resolve(),
        cname,
        args.output.resolve(),
        args.work.resolve(),
        args.logic_cache.resolve(),
        args.threads,
        args.target,
        proof_files=args.proof,
        cpu=args.cpu,
        image=args.image,
        axioms=args.axiom,
        dynamic_linker=args.dynamic_linker,
    )


if __name__ == "__main__":
    main()
