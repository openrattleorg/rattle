#!/usr/bin/env bash
# Copyright 2026 Anthropic PBC
# SPDX-License-Identifier: Apache-2.0

# over.sh TOP WORK [LEAN_NAME...]: writes drafts over the library in TOP/src to WORK/out. run.sh sets the environment and builds WORK/lean/dump.
# With names: what these need and the library lacks. With none: drafts that compare the library with Lean, and their count in WORK/held.txt.
set -euo pipefail
top=$1; cd "$2"; [ -e .mathlib-antt ] || { echo "run.sh calls this, with its WORK" >&2; exit 2; }
shift 2; here=$top/tools/port; tr=target-port/release/tr
for v in ${!TR_@}; do [ $v = TR_THREADS ] || unset $v; done
cargo build --release --offline --quiet --manifest-path "$here/Cargo.toml" --target-dir target-port
echo "== tables"
bash "$here/tables.sh" "$top"
set -a; source tables/env; set +a
rm -rf out seal held.txt unheld.txt; mkdir out
casts=$(cat tables/seal/list)
run() { TR_EXACT=1 $tr run "$1" out tables/base "${@:2}"; }
if [ $# -eq 0 ]; then
  echo "== translate"
  TR_HELD=1 TR_SEAL=$casts run tables/library.dump
  python3 "$here/link.py" held "$top" out > held.txt
else
  echo "== dump"
  # (one '-r NAME' for each name, whatever the name holds)
  given=(); for n; do given+=(-r "$n"); done
  lean/dump lean.dump -i Mathlib -i Batteries -i Final -f tables/roots.txt "${given[@]}"
  echo "== translate"
  roots=$(IFS=,; echo "$*")
  # first which of the new definitions can unfold everywhere, then their casts
  TR_OWN_OUT=own.open TR_SEAL=$casts run lean.dump -r "$roots"
  bash "$here/seal.sh" $tr lean.dump tables/base seal $casts:own.open > seal.log 2>&1 || { echo "finding the casts failed; see $PWD/seal.log" >&2; exit 1; }
  TR_SEAL=$(cat seal/list) run lean.dump -r "$roots"
fi
python3 "$here/link.py" drafts "$top" out
