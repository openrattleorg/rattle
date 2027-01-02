#!/usr/bin/env bash
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
# usage: tools/check_loop.sh, with ANTT set to the antt binary
# Prints the MIR and the clause that this folder checks, as the kernel holds them, and compares them with the terms
# that the compiler wrote for `max2` (data/t1.kernel.txt, from `antt print` of the theorem and contracts modules).
set -euo pipefail
ANTT=${ANTT:-antt}
cd "$(dirname "$0")/.."
cache=$(mktemp -d)
cache=$(CDPATH= cd "$cache" && pwd -P)
export ANTT_CACHE_DIR=$cache
probe=src/CheckParse.antt
[ ! -e "$probe" ] || { echo "$probe is in the way: remove it" >&2; exit 1; }
cp src/Lib.antt "$cache/Lib.antt"
trap 'cp "$cache/Lib.antt" src/Lib.antt; rm -rf "$probe" "$cache"' EXIT
$ANTT check src > /dev/null
$ANTT print "$cache/RattleValidate.Max2Mir.oantt" > "$cache/mine.txt"
bazel run //reference/validate/tools:compare_terms -- "$PWD/data/t1.kernel.txt" "Rattle-t1-crate-src.max2" "$cache/mine.txt" "RattleValidate.Max2Mir.max2_mir"
# The parse: the tree in Max2Ast is what the grammar makes of the text (run, not proved: the kernel's step limit stops
# the proof of that equation).
cat > "$probe" <<'AN'
from Rattle.syntax.specs.Ast use Ast, Sort
from Rattle.syntax.specs.Grammar use file
from RattleValidate.Max2Ast use max2_ast
from RattleValidate.Max2Text use max2_text
from std.Option use Option, some
abbrev pub parsed : Option (Ast (Sort.many Sort.item))
parsed = file max2_text
abbrev pub literal : Option (Ast (Sort.many Sort.item))
literal = some max2_ast
AN
echo "pub mod CheckParse" >> src/Lib.antt
$ANTT nf "$probe" parsed 2>&1 | tail -n +2 > "$cache/p1.txt"
$ANTT nf "$probe" literal 2>&1 | tail -n +2 > "$cache/p2.txt"
[ -s "$cache/p1.txt" ] || { echo "antt nf printed nothing" >&2; exit 1; }
cmp "$cache/p1.txt" "$cache/p2.txt"
echo "PARSE SAME"
