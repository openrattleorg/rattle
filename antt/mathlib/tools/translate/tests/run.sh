#!/usr/bin/env bash
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

# Takes the theorems of cases.tsv through the steps of ../../run.sh, and compares the verdicts. They need Lean 4.35.0, but not Mathlib.
#   run.sh WORK
# WORK is a new folder for the output. antt and antt-core come from antt's target/release, else from PATH. JOBS is the number of threads.
set -euo pipefail
[ $# -eq 1 ] && [ ! -e "$1" ] || { sed -n '/^# Takes/,/^# WORK/s/^# //p' "$0" >&2; exit 2; }
here=$(cd "$(dirname "$0")" && pwd); tr=$(dirname "$here"); top=$(cd "$tr/../.." && pwd); antt=$(cd "${ANTT:-$top/..}" && pwd)
mkdir -p "$1/lean"; work=$(cd "$1" && pwd); PATH=$antt/target/release:$PATH; ulimit -s hard
[[ $(lean --version) == *"version 4.35.0,"* ]] || { echo "this needs Lean 4.35.0, and PATH has: $(lean --version)" >&2; exit 2; }
LEAN_SYSROOT=$(lean --print-prefix); lean=$LEAN_SYSROOT/bin/lean; dump=$work/lean/dump
export LEAN_SYSROOT PATH LEAN_PATH=$work/lean LEAN_STACK_SIZE_KB=2000000 TR_THREADS=${JOBS:-$(nproc)}
(cd "$tr/lean" && "$lean" -c "$work/lean/Dump.c" Dump.lean && "${lean}c" -O2 -o "$dump" "$work/lean/Dump.c" dump.c)
cargo build --release --offline --quiet --manifest-path "$tr/Cargo.toml" --target-dir "$work/target"
cp -rL "$tr/base" "$work/base"; (cd "$work/base" && "$lean" -o "$work/lean/TrOv.olean" TrOv.lean)
"$dump" "$work/overrides.dump" -a TrOv
wrong=0
while IFS=$'\t' read -r file theorem wanted <&3; do
  at=$work/$theorem; mkdir -p "$at/out"; cp -r "$work/base" "$at/base"; code=0
  {
    for m in Unchecked "$file"; do [ -e "$work/lean/$m.olean" ] || (cd "$here" && "$lean" -o "$work/lean/$m.olean" "$m.lean") || code=9; done
    [ $code -ne 0 ] || "$dump" "$at/lean.dump" -i "$file" -r "$theorem" || code=9
    [ $code -ne 0 ] || TR_OV=$work/overrides.dump "$work/target/release/tr" run "$at/lean.dump" "$at/out" "$at/base" "$theorem" || code=9
  } > "$at/log" 2>&1
  [ $code -ne 0 ] || python3 "$top/tools/check.py" "$at" "$antt" "$theorem" >> "$at/log" 2>&1 || code=$?
  case $code in 0) got=passes ;; 1) got=refused ;; *) got="no verdict ($code)" ;; esac
  if [ "$got" = "$wanted" ]; then echo "ok     $file: $theorem $got"; else echo "WRONG  $file: $theorem: $got, not $wanted; see $at/log"; wrong=1; fi
done 3< <(tail -n +2 "$here/cases.tsv")
exit $wrong
