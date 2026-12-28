#!/usr/bin/env bash
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

# Take the generated sources too, and follow links before copying to Windows.
set -euo pipefail
[ $# = 1 ] || { echo "usage: bash prepare.sh NEW-FOLDER" >&2; exit 2; }
mkdir -- "$1"
out=$(realpath "$1")
cd "$(dirname "$0")/../../.."
source bootstrap/steps.sh
export TARGET=x86_64-windows
crates compiler/cli/rattle > "$out/labels"
while read -r label; do
  crate=$(name "$label")
  file=$(root "$label")
  [ -f "$file" ] || { echo "missing or ambiguous root for $label: $file" >&2; exit 1; }
  mkdir "$out/$crate"
  cp -RL "$(dirname "$file")" "$out/$crate/src"
  printf '%s %s' "$crate" "$crate/src/$(basename "$file")"
  for dep in $(dependencies "$label"); do printf ' %s' "$(name "$dep")"; done
  printf '\n'
done < "$out/labels" > "$out/plan"
