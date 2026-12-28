#!/bin/bash
# Copyright 2026 Anthropic PBC
# SPDX-License-Identifier: Apache-2.0

# generate.sh [--check]: writes the crates' types and constants from the compiler's source, or only checks them.

set -euo pipefail
shopt -s inherit_errexit
cd "$(dirname "$0")"
mode=${1:-} limits=../../compiler/limits/src syntax=../../compiler/syntax/src
instruction=../../compiler/backend/x86/assembler/src/instruction.rt

# module FILE COMMAND...: the file has what the command prints, after any license header.
module() {
  local text
  text=$(printf -- '-- Written by generate.sh.\n\n'; "${@:2}")
  if [ "$mode" = --check ]; then
    diff <(sed -n '/^-- Written by/,$p' "$1") - <<< "$text" >&2 ||
      { echo "Run reference/mounts/generate.sh." >&2; exit 1; }
  else
    echo "$text" > "$1"
  fi
}

# constants FILE PREFIX NAME...
constants() {
  local name value
  echo 'from Prim.Native.Nat use ℕ'
  for name in "${@:3}"; do
    value=$(sed -En "s/u32::MAX/(1 << 32) - 1/; s/^pub.* const $name: [a-z0-9]+ = ([0-9<* ()-]+);$/\1/p" "$1" | grep .)
    printf '\nabbrev pub %s : ℕ\n%s = %d\n' "$2$name" "$2$name" $((value))
  done
}

# types FILE PREFIX NAMES: the enums and structs whose names match. Their fields are integers, or each other.
types() {
  awk -v prefix="$2" -v names="^($3)$" '
    function type_of(it) { return it ~ /^u([0-9]|size)/ ? "ℕ" : it ~ /^i[0-9]/ ? "ℤ" : prefix it }
    /^}/ { name = "" }
    { sub(/^pub(\(crate\))? /, "") }
    /^(enum|struct) / && $2 ~ names {
      name = prefix $2
      print "\npub", ($1 == "enum" ? "data" : "record"), name, ": Type 0 where"
      next
    }
    !name || /^ *(\/\/|#|$)/ { next }
    { gsub(/[(),:]|= [0-9]+/, " ") }
    $1 == "pub" { print "  pub", $2, ":", type_of($3); next }
    { line = "  " $1 " :"; for (i = 2; i <= NF; i++) line = line " " type_of($i) " →"; print line, name }
  ' "$1"
}

syntax_types() {
  echo 'from Prim.Native.Nat use ℕ'
  types $syntax/antt_text.rt antt_text- Mode
  types $syntax/parser/item_text.rt parser-item_text- Part
  types $syntax/token.rt token- TokenKind
}

assembler_types() {
  printf 'from Prim.Native.Nat use ℕ\nfrom RattleIntegers.Integer use ℤ\n'
  types $instruction instruction- '.*'
}

module assembler_types/src/Lib.antt assembler_types
module syntax_types/src/Lib.antt syntax_types
module syntax/src/TheConstants.antt constants $syntax/operator.rt operator- ASSIGNMENT RANGE COMPARISON CAST PREFIX
module limits/src/TheConstants.antt constants $limits/lib.rt '' \
  MAX_{FILE_BYTES,IDS} TUPLE_WIDTH DEFAULT_{TYPE_DEPTH,SEARCH_DEPTH,MACRO_DEPTH}
