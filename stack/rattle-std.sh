#!/bin/bash
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
#
# rattle-std.sh COMPILER RATTLE PACKAGE: makes the folder PACKAGE that rattle.sh takes: the compiler, and the standard
# library that it builds. COMPILER is a Rattle compiler, and RATTLE the rattle/ folder of the commit that it was built
# from: a compiler refuses the library of another commit when the two disagree.
#
# The library is built twice, since all crates of a program have to agree on what a panic does: std/ is for programs
# that a panic aborts, the compiler's default, and std-unwind/ for those built with --panic unwind (rfcs/2080-unwinding.md).
#
# For each of the seven crates it writes what rattle/bazel/rules.bzl ships: .rti (interface), .rtc (layouts and
# inline functions), .rtg (generic and inline bodies) and .rts (the code, at O3). Nothing is proved.
set -euo pipefail

if [ $# -ne 3 ] || [ ! -x "$1" ] || [ ! -f "$2/library/std/src/lib.rt" ]; then
  echo "usage: rattle-std.sh COMPILER RATTLE PACKAGE   (RATTLE is the rattle/ folder that COMPILER was built from)" >&2
  exit 2
fi
compiler=$1 sources=$2/library package=$3
libraries=(core os access heap global alloc std)
words=$(IFS=,; echo "${libraries[*]}")

# The crates directly below one, from its Bazel file. Every crate but core is above core.
dependencies() {
  [ "$1" = core ] || echo core
  sed -En 's|^ *(deps = \[)?"//library/([a-z]+)".*|\2|p' "$sources/$1/BUILD.bazel"
}

# All the crates below one, each once. The list above is in build order.
below() {
  local seen=" " crate
  walk() { local crate; for crate in $(dependencies "$1"); do seen+="$crate "; walk "$crate"; done; }
  walk "$1"
  for crate in "${libraries[@]}"; do [[ $seen != *" $crate "* ]] || echo "$crate"; done
}

# build PANIC STD: the library whose programs do PANIC (abort or unwind) at a panic, in the folder STD
build() {
  local panic=$1 std=$2 crate dep root common options bodies
  mkdir -p "$std"
  for crate in "${libraries[@]}"; do
    common=(--library-crates "$words" --crate-name "$crate" --panic "$panic")
    options=() bodies=()
    for dep in $(dependencies "$crate"); do options+=(--interface "$std/$dep.rti" --codegen-interface "$std/$dep.rtc"); done
    for dep in $(below "$crate"); do bodies+=("$std/$dep.rtb"); done
    root=$sources/$crate/src/lib.rt
    # The ${a[@]+..} is for an empty list under set -u in an old bash.
    "$compiler" interface "${common[@]}" --output "$std/$crate.rti" --codegen-output "$std/$crate.rtc" ${options[@]+"${options[@]}"} "$root"
    "$compiler" bodies "${common[@]}" --output "$std/$crate.rtb" --export-output "$std/$crate.rtg" ${options[@]+"${options[@]}"} "$root"
    "$compiler" object "${common[@]}" -O3 --output "$std/$crate.rts" "$std/$crate.rtb" ${bodies[@]+"${bodies[@]}"}
    echo "  $crate ($panic)"
  done
}

# Side by side: neither reads the other's files.
build abort "$package/std" & aborting=$!
build unwind "$package/std-unwind" & unwinding=$!
failed=
wait "$aborting" || failed=$?
wait "$unwinding" || failed=$?
[ -z "$failed" ] || exit "$failed"
install -m 755 "$compiler" "$package/rattle"
echo "rattle-std.sh: $package holds the compiler and its standard library, for each kind of panic"
