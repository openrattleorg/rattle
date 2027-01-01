#!/usr/bin/env bash
# Copyright 2026 Anthropic PBC
# SPDX-License-Identifier: Apache-2.0

# Makes the fixtures' dumps again: all of them, or those of the fixtures named.
# Needs Agda 2.8.0 and cubical-0.9 (tools/agda2antt/README.md).
#   tools/agda2antt/fixtures/redump.sh [WORKDIR [FIXTURE...]]
# All the dumps together are too large a diff for one reviewed change: re-make what the change needs.
# The roots of a fixture are the dumps it already has: to add one, create an empty dumps/ROOT.dump.
# Then bless the expected texts: AGDA2ANTT_BLESS_FIXTURES=1 cargo test -p agda2antt
set -euo pipefail
# Resolve the work directory relative to the caller before changing directories.
WORK=${1:-${XDG_CACHE_HOME:-$HOME/.cache}/agda2antt-redump}
if [[ $OSTYPE == darwin* ]]; then
  WORK=$(python3 -I -c 'import os, sys; print(os.path.realpath(sys.argv[1]))' "$WORK")
else
  WORK=$(realpath -m "$WORK")
fi
ONLY=" ${*:2} "
wanted() { [[ "$ONLY" == "  " || "$ONLY" == *" $1 "* ]]; }
cd "$(dirname "$0")/../../.."
FIX=tools/agda2antt/fixtures
tools/workspace/run cargo build --release -q -p agda2antt
BIN=${CARGO_TARGET_DIR:-target}/release/agda2antt
# Agda writes interface files beside a library, and an installed library may be read-only
# shellcheck disable=SC2012 # Nix store names hold no spaces or newlines
CUB=${CUBICAL_AGDA_LIB:-$(ls -d /nix/store/*-cubical-0.9/cubical.agda-lib | head -1)}
LIB="$WORK/cubical"
if [[ ! -d "$LIB" ]]; then
  mkdir -p "$LIB.partial"
  cp -r "$(dirname "$CUB")/Cubical" "$CUB" "$LIB.partial/"
  chmod -R u+w "$LIB.partial"
  mv "$LIB.partial" "$LIB"
fi

# redump NAME DUMPS-DIR LIBRARY-FILE [dump's other arguments...]
redump() {
  local name=$1 dumps=$2 lib=$3
  shift 3
  local src="$WORK/$name/agda" roots=()
  rm -rf "${WORK:?}/$name"
  mkdir -p "$src"
  cp -r "$(dirname "$lib")/." "$src/"
  for d in "$dumps"/*.dump; do roots+=("$(basename "$d" .dump)"); done
  "$BIN" dump --library "$src/$(basename "$lib")" --work "$WORK/$name/work" "$@" "${roots[@]}" 2>"$WORK/$name/log"
  # Agda's progress lines hold this machine's paths
  for r in "${roots[@]}"; do
    grep -E '^\((seeds|begin\)|entry |end )' "$WORK/$name/work/dumps/$r.dump" >"$dumps/$r.dump"
  done
  echo "redump: $name: ${#roots[@]} dump(s)"
}

for name in cannot-tell copies modules own-ctor-field ownership passed slips uncurry-left-alone with-named-type; do
  wanted "$name" || continue
  redump "$name" "$FIX/$name/dumps" "$FIX/$name"/agda/*.agda-lib --agda-flags "--without-K"
done
for name in cubical-slips glue-impostor; do
  wanted "$name" || continue
  redump "$name" "$FIX/$name/dumps" "$FIX/$name"/agda/*.agda-lib --library "$LIB/cubical.agda-lib"
done
if wanted left-out; then
  redump left-out "$FIX/left-out/dumps" "$FIX/left-out/agda/left-out.agda-lib" --agda-flags "--erasure"
  redump left-out-cubical "$FIX/left-out-cubical/dumps" "$FIX/left-out-cubical/agda/left-out-cubical.agda-lib" \
    --agda-flags "--cubical --erasure"
fi
if wanted uncurry-with-k; then
  redump uncurry-with-k "$FIX/uncurry-with-k" "$FIX/uncurry-with-k/with-k.agda-lib" --agda-flags "--with-K"
fi
wanted cycle-order || exit 0
# made by need: CycleOrder leads the walk to Base, whose dump holds only what CycleOrder uses. Given
# as a second root, Base would be dumped whole.
rm -rf "$WORK/cycle-order"
mkdir -p "$WORK/cycle-order"
cp -r "$FIX/cycle-order/agda" "$WORK/cycle-order/agda"
"$BIN" dump --own --closure --agda-flags "--without-K" --library "$WORK"/cycle-order/agda/*.agda-lib \
  --work "$WORK/cycle-order/work" CycleOrder 2>"$WORK/cycle-order/log"
for r in Base CycleOrder; do
  grep -E '^\((seeds|begin\)|entry |end )' "$WORK/cycle-order/work/dumps/$r.dump" >"$FIX/cycle-order/dumps/$r.dump"
done
echo "redump: cycle-order: 2 dump(s)"
