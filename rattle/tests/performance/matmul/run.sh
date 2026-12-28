#!/bin/bash
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

# Times the matrix product of issue #108. Each argument is LABEL=PROGRAM VARIANT, such as
# 'rattle=bazel-bin/tests/performance/matmul/matmul checked'. Each program runs PROCESSES times
# (default 3) at each size, and each run prints the best of REPEATS (default 5) after a warm-up.
# The table gives the median of those bests in milliseconds, and the checksum, which has to be the
# same in every row of a size.
set -euo pipefail
processes=${PROCESSES:-3}
repeats=${REPEATS:-5}
sizes=${SIZES:-256 512 1024}

echo "load before: $(cut -d' ' -f1-3 /proc/loadavg)"
printf '%-24s %6s %12s %22s\n' program n median_ms checksum
for size in $sizes; do
  for named in "$@"; do
    label=${named%%=*}
    read -r program variant <<< "${named#*=}"
    bests=()
    checksum=
    for _ in $(seq "$processes"); do
      line=$("$program" "$variant" "$size" "$repeats")
      bests+=("$(sed -n 's/.*best_us=\([0-9]*\).*/\1/p' <<< "$line")")
      checksum=$(sed -n 's/.*checksum=\([0-9]*\).*/\1/p' <<< "$line")
    done
    median=$(printf '%s\n' "${bests[@]}" | sort -n | sed -n "$(((processes + 1) / 2))p")
    printf '%-24s %6s %12s %22s\n' "$label" "$size" "$(awk "BEGIN { printf \"%.2f\", $median / 1000 }")" "$checksum"
  done
done
echo "load after: $(cut -d' ' -f1-3 /proc/loadavg)"
