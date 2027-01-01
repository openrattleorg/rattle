#!/bin/bash
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

# Checks `emit_ptx` on this machine's NVIDIA GPU: gpu_check.sh RATTLE EMIT_PTX WORK [CRATES]
#
# WORK is a folder for what this writes, and CRATES says how many crates of random kernels to try (8). The compiled
# library stays in WORK from one run to the next, until RATTLE or the library changes. README.md says more.
set -euo pipefail

if [[ $# -lt 3 ]]; then
    sed -n '5,8s/^# \?//p' "$0" >&2
    exit 2
fi
rattle=$(realpath "$1")
emit_ptx=$(realpath "$2")
mkdir -p "$3"
work=$(realpath "$3")
crates=${4:-8}
here=$(realpath "$(dirname "$0")")
library=$here/../../library
names=(core os access heap global alloc std)

# WSL keeps the driver in a folder of its own.
[[ ! -d /usr/lib/wsl/lib ]] || export LD_LIBRARY_PATH=/usr/lib/wsl/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}

# step STEP CRATE ROOT OPTION...: with the options in `below`, which name the crates that this one uses.
step() {
    local step=$1 crate=$2 root=$3
    shift 3
    "$rattle" "$step" "$@" --library-crates core,os,access,heap,global,alloc,std "${below[@]}" --crate-name "$crate" \
        --output "$crate.$step" "$root"
}

compile() {
    local pids=()
    step interface "$@" & pids+=($!)
    step codegen-interface "$@" & pids+=($!)
    step object "$@" --baseline & pids+=($!)
    for pid in "${pids[@]}"; do wait "$pid"; done
}

use() {
    below+=(--interface "$PWD/$1.interface" --codegen-interface "$PWD/$1.codegen-interface")
}

mkdir -p "$work/library"
cd "$work/library"
made_by=$(sha256sum "$rattle" $(find "$library" -name '*.rt' | sort) | sha256sum)
below=()
if [[ $(cat made-by 2>/dev/null) != "$made_by" ]]; then
    echo "compiling the library"
    rm -f made-by
    step bodies core "$library/core/src/lib.rt"
    for crate in "${names[@]}"; do
        compile "$crate" "$library/$crate/src/lib.rt"
        use "$crate"
    done
    echo "$made_by" > made-by
else
    for crate in "${names[@]}"; do use "$crate"; done
fi

objects=("${names[@]/#/$work/library/}")
objects=("${objects[@]/%/.object}")

mkdir -p "$work/cpu"
cd "$work/cpu"
compile operations "$here/operations/lib.rt"
use operations
step object cpu "$here/cpu/main.rt" --baseline
"$rattle" link --unproved --library-crates core,os,access,heap,global,alloc,std --crate-name cpu --output cpu \
    cpu.object operations.object "${objects[@]}"
chmod +x cpu

RATTLE=$rattle bash "$here/build_check.sh" "$work/build" "$emit_ptx"

# Each of them runs only if the one before it passed: after a launch that failed, more of them could freeze the machine.
python3 "$here/run.py" "$work/build/kernels.ptx" "$work/cpu/cpu"
python3 "$here/programs.py" "$work/build/programs.ptx"
python3 "$here/driver_faults.py" "$work/build/driver.ptx"
random=("$here/random_kernels.py" "$rattle" "$emit_ptx" "$work/library" "$work/random")
python3 "${random[@]}" --crates "$crates"
python3 "${random[@]}" --controls
echo "every check passed"
