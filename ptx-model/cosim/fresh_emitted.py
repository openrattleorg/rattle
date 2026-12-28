# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

"""Compile Rattle fixtures to PTX and check their launches using ptx-cosim."""

import argparse
import json
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory


COSIM = Path(__file__).resolve().parent
MODEL = COSIM.parent
CORE = MODEL.parent / "rattle/library/core/src/lib.rt"
ENTRY = "vector_add"
LEFT = ["3f800000", "40000000", "40400000"]
RIGHT = ["41200000", "41a00000", "41f00000"]
SENTINEL = "bf800000"
EXPECTED = [LEFT, RIGHT, ["41300000", "41b00000", "42040000", SENTINEL]]
RACE = "race at address 768: thread (0,0) write and thread (1,0) write"


def compile_core(rattle, core, work):
    for stage in ("interface", "codegen-interface", "bodies"):
        subprocess.run(
            [rattle, stage, "--library-crates", "core", "--crate-name", "core",
             "--output", f"core.{stage}", core],
            cwd=work, check=True, timeout=300,
        )


def simulate(case, args, work):
    source = COSIM / "fresh" / f"{case}.rt"
    subprocess.run(
        [args.rattle, "bodies", "--library-crates", "core", "--interface", "core.interface",
         "--codegen-interface", "core.codegen-interface", "--crate-name", case,
         "--output", f"{case}.bodies", source],
        cwd=work, check=True, timeout=300,
    )
    subprocess.run(
        [args.emit_ptx, "--crate-name", case, "--output", f"{case}.ptx", f"{case}.bodies", "core.bodies"],
        cwd=work, check=True, timeout=120,
    )
    result = subprocess.run(
        [args.model, "--emitted", f"{case}.ptx", ENTRY, "2", "2", "512", "u64:256,u64:512,u64:768,u32:3",
         "256:" + ",".join(LEFT), "512:" + ",".join(RIGHT), "768:" + ",".join([SENTINEL] * 4)],
        cwd=work, capture_output=True, text=True, timeout=30,
    )
    print(f"{case}: {result.stdout.strip()}", flush=True)
    if result.stderr:
        print(result.stderr, end="", file=sys.stderr, flush=True)
    return result


def expected_result(case, result):
    try:
        response = json.loads(result.stdout)
    except json.JSONDecodeError:
        return False
    if not isinstance(response, dict):
        return False
    if case == "clean":
        return (result.returncode == 0 and response.get("ok") is True
                and response.get("events") == 9 and response.get("buffers") == EXPECTED)
    return result.returncode == 1 and response.get("ok") is False and response.get("error") == RACE


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("case", choices=("check", "clean", "race"), nargs="?", default="check")
    parser.add_argument("--rattle", type=Path, required=True)
    parser.add_argument("--emit-ptx", type=Path, required=True)
    parser.add_argument("--core", type=Path, default=CORE)
    parser.add_argument("--model", type=Path, default=MODEL / ".lake/build/bin/ptx-cosim")
    args = parser.parse_args()
    for name in ("rattle", "emit_ptx", "core", "model"):
        setattr(args, name, getattr(args, name).resolve())

    try:
        with TemporaryDirectory(prefix="rattle-fresh-ptx-") as work:
            compile_core(args.rattle, args.core, work)
            if args.case != "check":
                return simulate(args.case, args, work).returncode
            for case in ("clean", "race"):
                if not expected_result(case, simulate(case, args, work)):
                    print(f"{case}: unexpected verdict", file=sys.stderr)
                    return 1
    except (OSError, subprocess.SubprocessError) as error:
        print(error, file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
