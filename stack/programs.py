# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Build programs on the libraries of stack/: the one place where a script of the stack gets a compiler.

A script that needs an example or a tool of its own calls build() here, and neither names a compiler nor lists
the crates below the ones it uses: rattle.sh builds the libraries and the programs, as STACK_PROGRAMS in reach.sh
says, with the Rattle compiler that compiler.sh finds. No other compiler builds the stack, so a program for a system
that Rattle does not build for yet is not built at all: needs() says so and ends the script.
"""

from pathlib import Path
import os
import subprocess

STACK = Path(__file__).resolve().parent
# What Rattle builds programs for. A script for another system stays, and waits for it.
SYSTEMS = ("Linux",)


def needs(system):
    """Ends the script when Rattle does not build programs for `system` yet."""
    if system not in SYSTEMS:
        raise SystemExit(f"stack/programs.py: this needs a program for {system}, and Rattle does not build for {system} yet")


def lines(programs):
    """STACK_PROGRAMS for {name: source} or {name: (source, option, ...)}."""
    rows = []
    for name, wanted in programs.items():
        source, *options = wanted if isinstance(wanted, (tuple, list)) else (wanted,)
        row = [name, str(Path(source).resolve()), *options]
        if any(not part or "\t" in part or "\n" in part for part in row):
            raise ValueError(f"{name}: no part of a program's line may be empty or hold a tab or a line end")
        rows.append("\t".join(row))
    return "\n".join(rows)


def build(out, crates, programs, *, system="Linux"):
    """Build the libraries of `crates` (folders of stack/) and what they use into `out`, and each of `programs` on
    them, for `system`. It gives {name: the program's file}."""
    needs(system)
    env = {**os.environ, "STACK_OUT": str(out), "STACK_BUILD_ONLY": "1", "STACK_PROGRAMS": lines(programs)}
    package = subprocess.run(["bash", str(STACK / "compiler.sh")], check=True, stdout=subprocess.PIPE, text=True).stdout.strip()
    subprocess.run(["bash", str(STACK / "rattle.sh"), package, *crates], check=True, env=env, stdout=subprocess.DEVNULL)
    return {name: Path(out) / "asked" / name for name in programs}
