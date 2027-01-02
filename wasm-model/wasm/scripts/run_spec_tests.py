#!/usr/bin/env python3
# Copyright 2026 Open Rattle Contributors
# SPDX-License-Identifier: Apache-2.0
"""Run the official WebAssembly/testsuite against wasm-model/wasm/lean's wasm-run.

Converts each root `.wast` file with `wasm-tools json-from-wast` into a
temporary directory and runs `.lake/build/bin/wasm-run` on the resulting JSON.
Out-of-scope proposal files or commands are counted as skipped, never passed.
Exits non-zero if any in-scope conversion or test fails.
"""
import argparse
import os
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DEFAULT_WASM_RUN = ROOT / "lean" / ".lake" / "build" / "bin" / "wasm-run"

# Root .wast files whose entire scope is a proposal outside this first cut.
# Listed explicitly with reasons (mirrored in docs/COVERAGE.md).
SKIP_FILES = {
    "simd_": "SIMD proposal (v128)",
    "relaxed_": "Relaxed SIMD proposal",
    "f32.wast": "IEEE-754 floating-point arithmetic (f32)",
    "f32_bitwise.wast": None,  # bit-exact f32 ops ARE in scope!
    "f32_cmp.wast": "IEEE-754 floating-point comparisons (f32)",
    "f64.wast": "IEEE-754 floating-point arithmetic (f64)",
    "f64_bitwise.wast": None,  # bit-exact f64 ops ARE in scope!
    "f64_cmp.wast": "IEEE-754 floating-point comparisons (f64)",
    "float_exprs.wast": "IEEE-754 floating-point arithmetic",
    "float_literals.wast": "IEEE-754 floating-point literals/arithmetic",
    "float_memory.wast": "IEEE-754 floating-point memory/arithmetic",
    "float_misc.wast": "IEEE-754 floating-point arithmetic",
    "conversions.wast": "IEEE-754 floating-point conversions",
    "ref_": "Reference types / GC proposal",
    "table_": "Bulk memory / reference types table operations",
    "memory_copy.wast": "Bulk memory proposal (memory.copy)",
    "memory_fill.wast": "Bulk memory proposal (memory.fill)",
    "memory_init.wast": "Bulk memory proposal (memory.init)",
    "memory_multi.wast": "Multi-memory proposal",
    "load0.wast": "Multi-memory proposal",
    "load1.wast": "Multi-memory proposal",
    "load2.wast": "Multi-memory proposal",
    "store0.wast": "Multi-memory proposal",
    "store1.wast": "Multi-memory proposal",
    "store2.wast": "Multi-memory proposal",
    "binary0.wast": "Multi-memory proposal",
    "exports0.wast": "Multi-memory proposal",
    "imports0.wast": "Multi-memory proposal",
    "imports1.wast": "Multi-memory proposal",
    "imports2.wast": "Multi-memory proposal",
    "imports3.wast": "Multi-memory proposal",
    "imports4.wast": "Multi-memory proposal",
    "linking0.wast": "Multi-memory proposal",
    "linking1.wast": "Multi-memory proposal",
    "linking2.wast": "Multi-memory proposal",
    "linking3.wast": "Multi-memory proposal",
    "memory_size0.wast": "Multi-memory proposal",
    "memory_size1.wast": "Multi-memory proposal",
    "memory_size2.wast": "Multi-memory proposal",
    "memory_size3.wast": "Multi-memory proposal",
    "memory_size_import.wast": "Multi-memory proposal",
    "memory_trap0.wast": "Multi-memory proposal",
    "memory_trap1.wast": "Multi-memory proposal",
    "bulk.wast": "Bulk memory proposal",
    "return_call": "Tail-call proposal",
    "throw": "Exception handling proposal",
    "try_table.wast": "Exception handling proposal",
    "tag.wast": "Exception handling proposal",
    "gc_": "GC proposal",
    "array": "GC proposal (arrays)",
    "struct": "GC proposal (structs)",
    "i31.wast": "GC proposal (i31ref)",
    "extern.wast": "GC/reference types proposal (externref)",
    "br_on_": "GC/typed-function-references proposal",
    "call_ref.wast": "Typed function references proposal",
    "type-equivalence.wast": "GC/subtyping proposal",
    "type-rec.wast": "GC/recursive types proposal",
    "type-subtyping.wast": "GC/subtyping proposal",
    "type-canon.wast": "GC/canonical types proposal",
    "subtyping.wast": "GC/subtyping proposal",
    "instance.wast": "Wasm 3.0 module instantiation script syntax",
    "memory64": "Memory64 proposal",
    "table64": "Memory64 proposal",
    "comments.wast": "WAT text lexer/comment syntax",
    "tokens.wast": "WAT text lexer syntax",
    "names.wast": None,
}

# The last line of the output, whole: a diagnostic above it can quote any text of the script.
SUMMARY_RE = re.compile(r"(?:^|\n)SUMMARY passed=(\d+) failed=(\d+) skipped=(\d+)(?: invalid_at_decode=(\d+))?\s*\Z")


def skip_reason_for(name: str):
    if name in SKIP_FILES:
        return SKIP_FILES[name]
    for prefix, reason in SKIP_FILES.items():
        if reason is not None and not prefix.endswith(".wast") and name.startswith(prefix):
            return reason
    return None


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("testsuite", type=Path, help="Path to WebAssembly/testsuite checkout")
    ap.add_argument("--wasm-run", type=Path, default=DEFAULT_WASM_RUN)
    ap.add_argument("--wasm-tools", default=shutil.which("wasm-tools") or str(Path.home() / ".local/bin/wasm-tools"))
    ap.add_argument("--filter", default="", help="Run only .wast files whose name contains this substring")
    ap.add_argument("--verbose", action="store_true", help="Print failure details")
    args = ap.parse_args()

    if not args.wasm_run.is_file():
        print(f"error: wasm-run binary not found at {args.wasm_run}; run `lake build` first", file=sys.stderr)
        return 2
    if not Path(args.wasm_tools).is_file():
        print(f"error: wasm-tools not found at {args.wasm_tools}", file=sys.stderr)
        return 2

    wast_files = sorted(args.testsuite.glob("*.wast"))
    if args.filter:
        wast_files = [p for p in wast_files if args.filter in p.name]
    if not wast_files:
        print(f"error: no .wast file to run in {args.testsuite}"
              + (f" with {args.filter!r} in its name" if args.filter else ""), file=sys.stderr)
        return 2

    total_passed = 0
    total_failed = 0
    total_skipped = 0
    total_invalid_at_decode = 0
    files_run = 0
    files_skipped = 0
    files_conv_failed = 0
    failed_files = []

    with tempfile.TemporaryDirectory(prefix="wasm-spec-") as tmp:
        tmp_path = Path(tmp)
        for wast in wast_files:
            reason = skip_reason_for(wast.name)
            if reason is not None:
                files_skipped += 1
                continue

            sub = tmp_path / wast.stem
            sub.mkdir(parents=True, exist_ok=True)
            json_out = sub / f"{wast.stem}.json"

            conv = subprocess.run(
                [args.wasm_tools, "json-from-wast", str(wast), "-o", str(json_out), "--wasm-dir", str(sub)],
                capture_output=True,
                text=True,
            )
            if conv.returncode != 0:
                files_conv_failed += 1
                detail = conv.stderr.strip().splitlines()[-1] if conv.stderr.strip() else "unknown"
                print(f"CONV_FAIL {wast.name}: {detail}")
                continue

            run = subprocess.run(
                [str(args.wasm_run), str(json_out), "--base-dir", str(sub)],
                capture_output=True,
                text=True,
            )
            m = SUMMARY_RE.search(run.stdout)
            if not m:
                total_failed += 1
                failed_files.append((wast.name, 0, 1, 0, run.stderr or run.stdout))
                print(f"ERROR {wast.name}: no SUMMARY line (rc={run.returncode})")
                continue

            p, f, s = int(m.group(1)), int(m.group(2)), int(m.group(3))
            invalid_at_decode = int(m.group(4) or 0)
            files_run += 1
            total_passed += p
            total_failed += f
            total_skipped += s
            total_invalid_at_decode += invalid_at_decode
            status = "PASS" if f == 0 else "FAIL"
            print(f"{status:4s} {wast.name:30s} passed={p:4d} failed={f:4d} skipped={s:4d}")
            if f > 0:
                failed_files.append((wast.name, p, f, s, run.stdout))
                if args.verbose:
                    for line in run.stdout.splitlines():
                        if line.startswith("FAIL "):
                            print(f"     {line}")

    print("-" * 72)
    print(f"TOTAL files_run={files_run} files_skipped={files_skipped} "
          f"files_conv_failed={files_conv_failed} passed={total_passed} "
          f"failed={total_failed} skipped={total_skipped} "
          f"invalid_at_decode={total_invalid_at_decode}")
    return 1 if total_failed > 0 or files_conv_failed > 0 else 0


if __name__ == "__main__":
    sys.exit(main())
