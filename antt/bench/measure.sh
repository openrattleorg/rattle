#!/usr/bin/env bash
# Copyright 2026 Anthropic PBC
# SPDX-License-Identifier: Apache-2.0

# bench/measure.sh — repeatable timing/memory table for the evaluator's benchmark set.
#
#   bench/measure.sh BIN [RUNS]          # BIN = a release 'antt' binary; RUNS defaults to 5
#   EXTRA="f1.antt f2.antt" ...          # extra files, each measured as 'antt check FILE'
#   PERF=1 ...                           # also perf-record nat-rec n64kR and memo-shared, top 20
#
# Per workload, RUNS runs under /usr/bin/time. Columns: wall-clock time (lower median, with
# min–max), user+sys CPU time (lower median), "admit": the sum of the per-item admission times
# 'antt check --timings' reports — wall-clock too, just without process start-up, parsing and
# printing (lower median) and peak resident set size (max over runs; for a multi-file row, the
# largest single process, not a sum; MB = KiB/1000, as bench/README.md counts). Wall,
# cpu and admit all move with the machine's load, so measure the two binaries being compared
# back to back and quote ranges; peak RSS barely moves.
#
# To compare a change: build base and change into two binaries (separate CARGO_TARGET_DIRs,
# same flags) and run this on each. Paths must not contain spaces or quotes. If the base
# tree comes from `git archive`, touch its sources before building into a target directory that
# has built anything before: archive stamps every file with the commit time, and cargo then takes
# an older build for fresh — the "base" binary silently stays whatever was built there last.
set -euo pipefail
shopt -s inherit_errexit # the $(…) re-runs below fail the script too, not just the timed runs
BIN=$(realpath -e "${1:?usage: bench/measure.sh BIN [RUNS]}")
RUNS=${2:-5}
EXTRA_FILES=()
for f in ${EXTRA:-}; do EXTRA_FILES+=("$(realpath -e "$f")"); done
cd "$(dirname "$0")/.."
TIME=/usr/bin/time
TMP=$(mktemp -d /tmp/measure-XXXX)
trap 'rm -rf "$TMP"' EXIT
label='(set-up)'
trap 'echo "measure.sh: failed at line $LINENO, workload $label" >&2' ERR

workloads=()
workloads+=("nat-rec n64k|nf bench/nat-rec.core.antt n64k")
workloads+=("nat-rec n64kR|nf bench/nat-rec.core.antt n64kR")
workloads+=("memo-shared|check bench/memo-shared.core.antt")
# every accept fixture, one process each, in sequence — the sum is the workload
ACCEPT=$(find fixtures/accept -name '*.antt' | sort | tr '\n' ' ')
workloads+=("fixtures/accept ($(wc -w <<<"$ACCEPT") files)|@each check $ACCEPT")
if [[ -d bench/workload ]]; then
  for f in $(find bench/workload -name '*.antt' | sort); do workloads+=("$f|check $f"); done
fi
for f in "${EXTRA_FILES[@]}"; do workloads+=("$(basename "$f")|check $f"); done

echo "binary: $BIN (built $(stat -c %y "$BIN" | cut -d. -f1)); runs: $RUNS; host $(hostname), $(nproc) cpus, loadavg $(cut -d' ' -f1-3 /proc/loadavg)"
echo
echo "| workload | wall s | cpu s | admit ms (wall) | peak RSS MB |"
echo "|---|---|---|---|---|"
STATS=$(cat <<'PY'
import sys, statistics as st
label, admit = sys.argv[1:3]
rows = [list(map(float, l.split())) for l in sys.stdin if l.strip()]
wall = [r[0] for r in rows]; cpu = [r[1] + r[2] for r in rows]; rss = [r[3] for r in rows]
print(f"| {label} | {st.median_low(wall):.2f} [{min(wall):.2f}–{max(wall):.2f}] | {st.median_low(cpu):.2f} | {admit} | {max(rss)/1000:.1f} |")
PY
)
lower_median() { sort -n | awk '{ a[NR] = $1 } END { if (NR) print a[int((NR + 1) / 2)]; else print "-" }'; }
for w in "${workloads[@]}"; do
  label=${w%%|*}; cmd=${w#*|}
  if [[ $cmd == @each* ]]; then
    sub=${cmd#@each }; verb=${sub%% *}
    # a failing file fails the row (set -e inside the loop script)
    script="set -e; for f in ${sub#* }; do '$BIN' $verb \"\$f\" >/dev/null; done"
  else
    verb=${cmd%% *}
    script="exec '$BIN' $cmd >/dev/null"
  fi
  : >"$TMP/samples"
  for ((i = 0; i < RUNS; i++)); do
    # time's report goes to its own file; the workload's stderr stays visible
    if ! $TIME -o "$TMP/time" -f '%e %U %S %M' bash -c "$script"; then
      echo "measure.sh: workload '$label' FAILED (command: $cmd)" >&2
      exit 1
    fi
    tail -1 "$TMP/time" >>"$TMP/samples"
  done
  admit=-
  if [[ $verb == check ]]; then
    tscript=${script// check / check --timings }
    admit=$(for ((i = 0; i < RUNS; i++)); do bash -c "${tscript//>\/dev\/null/}" 2>/dev/null \
        | awk -F'\t' '$3 ~ /^[0-9]+$/ { s += $3 } END { print s / 1000 }'; done | lower_median)
  fi
  python3 -c "$STATS" "$label" "$admit" <"$TMP/samples"
done

if [[ -n ${PERF:-} ]]; then
  for w in "nat-rec-n64kR|nf bench/nat-rec.core.antt n64kR" "memo-shared|check bench/memo-shared.core.antt"; do
    label=${w%%|*}; read -r -a perf_args <<< "${w#*|}"
    perf record -q -o "$TMP/perf.data" -F 2000 -g -- "$BIN" "${perf_args[@]}" >/dev/null 2>&1 || true
    echo; echo "== perf top 20 by self time, $label =="
    perf report -i "$TMP/perf.data" --no-children --stdio 2>/dev/null | grep -E '^ +[0-9.]+%' | head -20 || true
  done
fi
