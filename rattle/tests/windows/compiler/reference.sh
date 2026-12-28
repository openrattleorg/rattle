#!/usr/bin/env bash
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

# reference.sh OUT: on Linux, after bootstrap.sh, writes what compiler_check.ps1 compares rattle.exe with: the sources of the seven
# library crates, the sha256 of the 21 files that the Linux compiler makes of them, the eight first programs with their expected
# output, the proving chain's sources with the logic it needs, and the sha256 of the verdict that the Linux compiler writes for it.
# Environment: RATTLE, the compiler (default build/rattle), which has the prover (`logic`, `theorem`, `verdict`). The files of the
# library carry the compiler's source hash, so they are only equal to a Windows build of the same tree. PROVER (default RATTLE) is
# another compiler for the chain alone: for a test of this script with a compiler that has no prover.
set -euo pipefail
[ $# = 1 ] || { echo "usage: reference.sh OUT" >&2; exit 2; }
here=$(realpath "$(dirname "$0")")
cd "$here/../../.."
source bootstrap/steps.sh
compiler=$(realpath "${RATTLE:-build/rattle}")
[ -x "$compiler" ] || { echo "reference.sh: no compiler at $compiler (run ./bootstrap.sh, or set RATTLE)" >&2; exit 1; }
root=$PWD
prover=$(realpath "${PROVER:-$compiler}")
rm -rf "$1"
mkdir -p "$1"
out=$(realpath "$1")

mkdir -p "$out/lib" "$out/progs" "$out/linux"
libraries=core,os,access,heap,global,alloc,std
declare -A below=([core]="" [global]="core" [os]="core" [access]="core os" [heap]="core access os" [alloc]="core global" [std]="core access alloc global heap os")
for c in core global os access heap alloc std; do
  mkdir -p "$out/lib/$c"
  cp -rL "library/$c/src" "$out/lib/$c/src"
  options=()
  for d in ${below[$c]}; do options+=(--interface "$out/linux/$d.interface" --codegen-interface "$out/linux/$d.codegen-interface"); done
  for kind in interface codegen-interface object; do
    extra=(); [ $kind = object ] && extra=(--baseline)
    "$compiler" $kind --library-crates $libraries --crate-name $c --output "$out/linux/$c.$kind" "${extra[@]}" "${options[@]}" "$out/lib/$c/src/lib.rt"
  done
done
(cd "$out/linux" && sha256sum -- * > ../library.sha256)
[ "$(wc -l < "$out/library.sha256")" = 21 ] || { echo "reference.sh: expected 21 library files" >&2; exit 1; }

for p in grades game_of_life bank rpn word_frequency fraction_arithmetic sequences life; do
  mkdir -p "$out/progs/$p"
  cp "tests/first_programs/$p/src/main.rt" "tests/first_programs/$p/expected.txt" "$out/progs/$p/"
done

# The proving chain. Its logic is the libraries of `linux_logic` in bazel/BUILD.bazel (what a program's proofs can import, and its verdict).
chain=$out/chain
mkdir -p "$chain"
cp -r "$here/chain/." "$chain/"
: > "$chain/args.rel"
: > "$chain/hashes"
pairs=$(sed -En '/name = "(compiler_logic|stated_logic|logic)"/,/^\)/ s|.*"//(.*)": "(.*)",|\1 \2|p' bazel/BUILD.bazel | grep .)
pairs+=$'\nlogic/linux/host RattleLinuxHost'
write_call_table build/call-table/src
echo "$pairs" | sed 's|^antt:std|antt/lib|; s|^antt:native-text|antt/lib/native-text|; s|^antt:native|antt/lib/native|; s|^antt:reals|antt/lib/reals|; s|^antt:text|antt/lib/native-text|; s|^antt:|antt/port/|; s|^logic/linux/table|build/call-table|' |
  while read -r folder library; do
    case $folder in
      antt/*) src=$root/../$folder/src; dst=seed/$folder/src ;;
      *) src=$root/$folder/src; dst=seed/rattle/$folder/src ;;
    esac
    mkdir -p "$chain/$dst"
    cp -rL "$src/." "$chain/$dst/"
    find "$chain/$dst" -type f ! -name '*.antt' -delete
    echo "$library=$dst" >> "$chain/args.rel"
    files=$(find -L "$src" -name '*.antt' -printf '%P\n' | sort)
    bash bazel/hash_library.sh "$library" "$src" $files >> "$chain/hashes"
  done
cd "$chain"
export ANTT_CACHE_DIR=$out/anttcache
logic=(--logic-hashes hashes)
while read -r l; do logic+=(--logic "$l"); done < args.rel
mkdir -p out
run() { local step=$1 crate=$2; shift 2; "$prover" "$step" --crate-name "$crate" --library-crates low --threads 8 --output "out/$crate.$step" "$@"; }
proving() { run "$@" "${logic[@]}" --checked-logic low.logic; }
"$prover" logic --crate-name low --library-crates low --threads 8 --output low.logic "${logic[@]}" low.rt
run interface low low.rt
proving contracts low low.rt
proving theorem low low.rt --antt Lib.antt=Lib.antt --contracts out/low.contracts
run interface dep --interface out/low.interface dep/lib.rt
proving contracts dep --interface out/low.interface --contracts out/low.contracts dep/lib.rt
proving theorem dep dep/lib.rt --antt Lib.antt=Lib.antt --interface out/low.interface --contracts out/low.contracts --contracts out/dep.contracts
proving theorem app app.rt --antt Lib.antt=Lib.antt --interface out/low.interface --contracts out/low.contracts --interface out/dep.interface --contracts out/dep.contracts
run verdict app out/low.theorem out/dep.theorem out/app.theorem "${logic[@]}" --checked-logic low.logic
sha256sum out/app.verdict | sed 's| .*||' > "$out/verdict.sha256"
rm -rf low.logic out "$out/anttcache"
echo "reference: $(cat "$out/verdict.sha256"), $(wc -l < "$out/library.sha256") library files, 8 programs"
