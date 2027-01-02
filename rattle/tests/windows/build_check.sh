#!/bin/bash
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

# Builds `std` for Windows, with the compiler under test, and runs build.sh, imports/build.sh, callbacks/build.sh, gaps/build.sh, signal/build.sh and image/build.sh: they link
# each program of src/, imports/src/ and image/src/ for Windows with the program `link_windows` (the fourth-to-last argument,
# followed by `checker`, `imports_of` and `check_red_zone`), read each file back and check the refusals, the closed list of the functions that a program may import, and the DLL that
# `--image` takes (image/build.sh makes it with mkdll.py). Running the files needs Windows: see run.cmd.
set -euo pipefail

rattle=$(realpath -s "$RATTLE")
here=$(realpath -s "$(dirname "$0")")
library=$here/../../library
link_windows=$(realpath -s "${@: -4:1}")
checker=$(realpath -s "${@: -3:1}")
imports_of=$(realpath -s "${@: -2:1}")
check_red_zone=$(realpath -s "${@: -1}")
work=$1
mkdir -p "$work"
cd "$work"

crates=(core global os access heap alloc std)
list=$(IFS=,; echo "${crates[*]}")
declare -A below=([core]="" [global]="core" [os]="core" [access]="core os" [heap]="core access os" [alloc]="core global" \
    [std]="core access alloc global heap os")

mkdir -p std
for crate in "${crates[@]}"; do
    options=()
    for dependency in ${below[$crate]}; do
        options+=(--interface "$work/std/$dependency.interface" --codegen-interface "$work/std/$dependency.codegen-interface")
    done
    # `std` is built for Windows, which declares the Windows functions that a program imports; the crates below it are
    # the same.
    target=(); [[ $crate == std ]] && target=(--target x86_64-windows)
    for step in interface codegen-interface; do
        "$rattle" "$step" --library-crates "$list" --crate-name "$crate" --output "std/$crate.$step" "${target[@]}" "${options[@]}" "$library/$crate/src/lib.rt"
    done
    "$rattle" object --library-crates "$list" --crate-name "$crate" --output "std/$crate.object" --baseline "${target[@]}" "${options[@]}" "$library/$crate/src/lib.rt"
done

bash "$here/build.sh" "$rattle" std win "$link_windows" "$check_red_zone"
bash "$here/imports/build.sh" "$rattle" std imports "$link_windows" "$checker"
bash "$here/callbacks/build.sh" "$rattle" std callbacks "$link_windows"
bash "$here/gaps/build.sh" "$rattle" std gaps "$link_windows"
bash "$here/signal/build.sh" "$rattle" std signal "$link_windows"
bash "$here/image/build.sh" "$rattle" std image "$link_windows" "$imports_of"
