#!/bin/bash
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

# run.sh COMPILER OUT: runs the tests of builds without proofs that need nothing but the compiler and
# `core`, with no Bazel. It builds `core` with COMPILER into OUT, in the place where each script looks
# for it, and runs the script on a folder of its own. Exits 1 if one of them fails, and says which.
# The scripts run the programs that they build. BUILD.bazel has the same tests.
# libc.sh, num_bigint.sh and serde_json.sh build the whole standard library, so they run where the sources are.
set -euo pipefail

RATTLE=$(realpath -s "$1")
export RATTLE
here=$(realpath "$(dirname "$0")")
root=$here/../../library/core/src/lib.rt
mkdir -p "$2"
out=$(realpath "$2")
mkdir -p "$out/library/core" "$out/tests/unproved" "$out/scratch"
core=$out/library/core/core
# Some of them build `core` or the whole library themselves.
for it in core os access heap global alloc std; do
    mkdir -p "$out/library/$it"
    ln -sfn "$here/../../library/$it/src" "$out/library/$it/src"
done

options=(--library-crates core --crate-name core)
"$RATTLE" interface "${options[@]}" --output "$core.rti" --codegen-output "$core.rtc" "$root"
"$RATTLE" bodies "${options[@]}" --output "$core.rtb" --export-output "$core.rtg" "$root"
"$RATTLE" object --baseline "${options[@]}" --output "$core.rto" "$root"
"$RATTLE" object "${options[@]}" --output "$core.rts" "$core.rtb"

passed=0 failed=()
# test NAME [--baseline]
test_script() {
    local name=$1${2:-}
    local script=$here/$1.sh
    if [[ $1 != @(libc|num_bigint|serde_json) ]]; then
        cp "$script" "$out/tests/unproved/"
        script=$out/tests/unproved/$1.sh
    fi
    rm -rf "${out:?}/scratch/$name"
    if bash "$script" "$out/scratch/$name" "${@:2}" > "$out/$name.log" 2>&1; then
        echo "ok   $name"
        passed=$((passed + 1))
    else
        echo "FAIL $name"
        tail -n 40 "$out/$name.log"
        failed+=("$name")
    fi
}

for script in incremental sessions entries; do
    test_script "$script"
    test_script "$script" --baseline
done
for script in analysis by_item few_files joined_objects kernel_calls libc macro_modules num_bigint pointers return_slot serde_json unwinding unwinding_paths unwinding_size unwinding_std unwinding_turns; do
    test_script "$script"
done
echo "$passed of $((passed + ${#failed[@]})) scripts passed"
[[ ${#failed[@]} == 0 ]]
