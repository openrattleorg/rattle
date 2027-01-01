#!/bin/bash
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

# bench.sh BINARY [RUNS] [SIZE] [COUNT] times two free loops that do the same work in different pages: one in a
# heap's own pages, the other in the pages of a thread that ended. It prints the median of each, their ratio, and
# the machine, the commit and the command that gave them.
# Build BINARY first: bazel build //library/heap/tests/left:left
binary=$1
runs=${2:-15}
size=${3:-448}
count=${4:-2000}
seed=7
# An odd count has one middle time.
[[ $runs =~ ^[0-9]*[13579]$ ]] || {
  echo "runs has to be an odd number, not '$runs'" >&2
  exit 1
}
times=$(mktemp); trap 'rm -f $times' EXIT

# The nanoseconds that the frees of one phase took.
timed() {
  local phase=$1 out line
  out=$(printf '%s %s %s %s 1\n' "$phase" "$size" "$count" "$seed" | "$binary") || {
    echo "phase $phase failed: $out" >&2
    return 1
  }
  line=$(head -n 1 <<< "$out")
  # Arithmetic can run a command, so it gets only digits.
  [[ $line =~ ^A[[:blank:]]*[0-9]+$ ]] || {
    echo "phase $phase printed no time: $out" >&2
    return 1
  }
  echo "${line//[!0-9]/}"
}

# The middle of the times that a phase took, or nothing if it broke.
median() {
  local phase=$1 run value
  : > "$times"
  run=0
  while [ "$run" -lt "$runs" ]; do
    value=$(timed "$phase") || return 1
    echo "$value" >> "$times"
    run=$((run + 1))
  done
  sort -n "$times" | sed -n "$(((runs + 1) / 2))p"
}

own=$(median 0) || exit 1
ended=$(median 1) || exit 1
# Arithmetic can run a command, so it gets only digits, and the ratio needs the first of them not to be 0.
[[ $own =~ ^[0-9]+$ && $ended =~ ^[0-9]+$ && $own -gt 0 ]] || {
  echo "the times are not numbers: own '$own', ended '$ended'" >&2
  exit 1
}
hundredths=$((ended * 100 / own))
here=$(cd "$(dirname "$0")" && pwd)
{
  echo "date: $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  echo "machine: $(uname -srmo)"
  echo "script's commit: $(git -C "$here" rev-parse HEAD 2>/dev/null || echo 'not a git checkout')"
  echo "changed files: $(git -C "$here" status --porcelain | wc -l)"
  echo "command: $0 $*"
  echo "binary: $binary"
  echo "runs: $runs, size: $size bytes, count: $count blocks, seed: $seed"
  echo "own pages: $own ns"
  echo "ended thread's pages: $ended ns"
  echo "ratio: $((hundredths / 100)).$(printf '%02d' $((hundredths % 100)))"
}
