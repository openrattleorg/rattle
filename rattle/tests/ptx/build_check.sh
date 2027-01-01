#!/bin/bash
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

# Compiles the kernels of kernels/, programs/ and driver/ to PTX with `emit_ptx` (the last argument), and checks that
# it refuses the crates of refused/. CI has no GPU, so it doesn't run them: see gpu_check.sh, which does.
set -euo pipefail

rattle=$(realpath -s "$RATTLE")
here=$(realpath -s "$(dirname "$0")")
library=$here/../../library
emit_ptx=$(realpath -s "${@: -1}")
work=$1
mkdir -p "$work"
cd "$work"

options=(--library-crates core)
"$rattle" interface "${options[@]}" --crate-name core --output core.interface "$library/core/src/lib.rt"
"$rattle" codegen-interface "${options[@]}" --crate-name core --output core.codegen-interface "$library/core/src/lib.rt"
"$rattle" bodies "${options[@]}" --crate-name core --output core.bodies "$library/core/src/lib.rt"
options+=(--interface core.interface --codegen-interface core.codegen-interface)

"$rattle" interface "${options[@]}" --crate-name operations --output operations.interface "$here/operations/lib.rt"
"$rattle" codegen-interface "${options[@]}" --crate-name operations --output operations.codegen-interface \
    "$here/operations/lib.rt"
"$rattle" bodies "${options[@]}" --crate-name operations --output operations.bodies "$here/operations/lib.rt"
"$rattle" bodies "${options[@]}" --interface operations.interface --codegen-interface operations.codegen-interface \
    --crate-name kernels --lossy-casts kernels --output kernels.bodies "$here/kernels/lib.rt"

"$emit_ptx" --crate-name kernels --output kernels.ptx kernels.bodies operations.bodies core.bodies 2>default.err
test ! -s default.err || { cat default.err >&2; exit 1; }
"$emit_ptx" --crate-name kernels --output again.ptx kernels.bodies operations.bodies core.bodies
cmp kernels.ptx again.ptx

# A debug build uses the source positions of this very compilation. The instructions stay the same.
"$emit_ptx" --crate-name kernels --output lines.ptx operations.bodies core.bodies --from-source \
    "${options[@]}" --interface operations.interface --codegen-interface operations.codegen-interface \
    --lossy-casts kernels "$here/kernels/lib.rt" 2>lines.err || { cat lines.err >&2; exit 1; }
# Macro-generated exports have no function position. Name them only if the caller asked for lines.
grep -Fxq 'warning: no source position for kernel of_u8' lines.err || {
    echo "expected a warning for of_u8" >&2
    cat lines.err >&2
    exit 1
}
sed -E '/^[[:space:]]*\.(file|loc) /d' lines.ptx | cmp kernels.ptx -
check_kernel_line() {
    local name=$1 line
    line=$(grep -n "fn $name(" "$here/kernels/lib.rt" | cut -d: -f1)
    PTX_FILE="$here/kernels/lib.rt" awk -v symbol="$name(" -v line="$line" '
        $1 == ".file" && $0 == (".file " $2 " \"" ENVIRON["PTX_FILE"] "\"") { files[$2] = 1 }
        $1 == ".visible" { inside = ($3 == symbol); active = 0 }
        inside && $1 == ".loc" { active = (files[$2] && $3 == line) }
        # Declarations start with a dot. Stop at the first instruction, including a predicated one.
        inside && $1 ~ /^[[:alpha:]@]/ && /;/ { found = active; exit }
        END { exit !found }
    ' lines.ptx || { echo "wrong or missing source position at entry to $name"; exit 1; }
}
check_kernel_line vector_add
check_kernel_line stops

# ptxas does not interpret C escapes in .file strings on Linux.
if [[ $(uname -s) == Linux ]]; then
    for file in 'a"b.rt' 'a\b.rt'; do
        cp "$here/driver/lib.rt" "$file"
        if "$emit_ptx" --crate-name driver --output bad.ptx core.bodies --from-source "${options[@]}" "$file" 2>bad.err; then
            echo "accepted an unrepresentable source path: $file" >&2
            exit 1
        fi
        grep -Fq 'cannot represent the source path in PTX' bad.err || { cat bad.err >&2; exit 1; }
    done
fi

for kernel in vector_add parameters copies lossy_casts of_u8 of_i8 of_u16 of_i16 of_u32 of_i32 of_u64 of_i64 of_f32 \
    of_f64 of_control of_calls of_arrays fields block_sums sum_u32 least_u32 greatest_u32 least_i32 greatest_i32 \
    sum_f32 least_f32 greatest_f32 atomics_u32 atomics_i32 atomics_u64 atomics_i64 \
    atomics_f32 atomics_f64 exchanges_u32 exchanges_i32 exchanges_u64 exchanges_i64 stops; do
    grep -q "^\.visible \.entry $kernel(" kernels.ptx || { echo "no kernel $kernel"; exit 1; }
done
for crate in programs driver; do
    "$rattle" bodies "${options[@]}" --crate-name "$crate" --output "$crate.bodies" "$here/$crate/lib.rt"
    "$emit_ptx" --crate-name "$crate" --output "$crate.ptx" "$crate.bodies" core.bodies
done
for kernel in sha256 life sort_step sum_blocks add_totals matmul; do
    grep -q "^\.visible \.entry $kernel(" programs.ptx || { echo "no kernel $kernel"; exit 1; }
done
grep -q "add\.rn\.f32" kernels.ptx
grep -q "bar\.sync 0;" kernels.ptx
grep -q "^\.extern \.shared \.align 16 \.b8 rattle_shared\[\];" kernels.ptx

refused() {
    local name=$1 reason=$2
    "$rattle" bodies "${options[@]}" --crate-name "$name" --output "$name.bodies" "$here/refused/$name.rt"
    if "$emit_ptx" --crate-name "$name" --output "$name.ptx" "$name.bodies" core.bodies 2>"$name.err"; then
        echo "$name: emit_ptx accepted it"
        exit 1
    fi
    grep -q "$reason" "$name.err" || { echo "$name:"; cat "$name.err"; exit 1; }
    [[ ! -e $name.ptx ]]
}

refused result "returns a value"
refused recursion "calls itself"
refused foreign "has no body for a GPU"
refused wide "128-bit"
refused nothing "has no kernel"
refused builtin "with types other than its own"
refused win64 "extern \"win64\""
refused twice "two kernels have this name"
refused half "with types other than its own"
refused half_arity "with types other than its own"

# A module with BF16 must opt into Ampere. Refusing it must leave no old PTX behind.
"$rattle" bodies "${options[@]}" --crate-name narrow --output narrow.bodies "$here/kernels/narrow.rt"
narrow=(--crate-name narrow --output narrow.ptx narrow.bodies core.bodies)
cp kernels.ptx narrow.ptx
if "$emit_ptx" "${narrow[@]}" 2>narrow.err; then
    echo "emit_ptx accepted BF16 for sm_70"
    exit 1
fi
grep -q "BF16 requires sm_80" narrow.err
[[ ! -e narrow.ptx ]]
cp kernels.ptx narrow.ptx
if "$emit_ptx" --target sm_60 "${narrow[@]}" 2>target.err; then
    echo "emit_ptx accepted sm_60"
    exit 1
fi
grep -q 'unsupported PTX target' target.err
[[ ! -e narrow.ptx ]]
"$emit_ptx" --target sm_80 "${narrow[@]}"
grep -q '^\.target sm_70$' kernels.ptx
grep -q '^\.target sm_80$' narrow.ptx
grep -Fq "cvt.rn.f16.f32" narrow.ptx
grep -Fq "cvt.f32.f16" narrow.ptx
grep -Fq "cvt.rn.bf16.f32" narrow.ptx

"$emit_ptx" --target sm_90 --crate-name narrow --output hopper.ptx narrow.bodies core.bodies
grep -q '^\.target sm_90$' hopper.ptx
for op in add sub mul fma; do
    grep -Fq "$op.rn.f16 " narrow.ptx
    grep -Fq "$op.rn.bf16 " hopper.ptx
done
# On Ampere, add, sub and mul each use one BF16 fma as well.
[[ $(grep -Fc 'fma.rn.bf16 ' narrow.ptx) == 4 ]]
for module in narrow.ptx hopper.ptx; do
    if sed -n '/^\.visible \.entry native_/,/^}/p' "$module" | grep -F '.f32'; then
        echo "native half arithmetic used f32 in $module"
        exit 1
    fi
done
