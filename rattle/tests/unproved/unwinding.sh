#!/bin/bash
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

# Checks `--panic unwind`: `cfg(panic = "..")` says what the build was given, a file of a crate that was built with the
# other choice is refused by each step that reads it, and so is the option by each step that makes or checks a proof.
# It runs the programs, so it needs a sandbox.
set -euo pipefail

rattle=$(realpath -s "$RATTLE")
core=$(realpath -s "$(dirname "$0")/../../library/core/src/lib.rt")
mkdir -p "$1"
cd "$1"

cat > low.rs << 'END'
pub const MODE: u8 = if cfg!(panic = "unwind") { 1 } else { 2 };

#[cfg(panic = "abort")]
pub fn aborts() -> bool {
    true
}

#[cfg(not(panic = "abort"))]
pub fn aborts() -> bool {
    false
}
END
cat > app.rt << 'END'
fn main() -> u8 {
    if low::aborts() { low::MODE + 10 } else { low::MODE }
}
END

# gives STATUS PROGRAM: it exits with that status.
gives() {
    "./$2" && status=0 || status=$?
    [[ $status == "$1" ]] || { echo "$2 gives $status and not $1"; exit 1; }
}

# refuses MESSAGE STEP OPTION...: the step fails with that message.
refuses() {
    if "$rattle" "${@:2}" 2> errors; then
        echo "rattle ${*:2} doesn't fail"
        exit 1
    fi
    grep -q -- "$1" errors || { echo "rattle $2 fails with another message:"; cat errors; exit 1; }
}

program=(--library-crates core --crate-name app "core=$core" "low=low.rs,core" "app=app.rt,core,low")
for level in "" --baseline; do
    "$rattle" build --unproved $level --output "default$level" "${program[@]}"
    gives 12 "default$level"
    "$rattle" build --unproved $level --panic abort --output "abort$level" "${program[@]}"
    gives 12 "abort$level"
    "$rattle" build --unproved $level --panic unwind --output "unwind$level" "${program[@]}"
    gives 1 "unwind$level"
done
# A session that is kept for the next build makes its crates' sessions in its own way.
echo | "$rattle" build --unproved --incremental --panic unwind --output kept "${program[@]}" > /dev/null
gives 1 kept

# Each crate's files, built with both choices.
for panic in abort unwind; do
    mkdir "files-$panic"
    (
        cd "files-$panic"
        options=(--panic "$panic" --library-crates core --crate-name core)
        "$rattle" interface "${options[@]}" --output core.rti --codegen-output core.rtc "$core"
        "$rattle" bodies "${options[@]}" --output core.rtb --export-output core.rtg "$core"
        "$rattle" object --baseline "${options[@]}" --output core.rto "$core"
        "$rattle" object "${options[@]}" --output core.rts core.rtb

        options=(--panic "$panic" --crate-name low --interface core.rti --codegen-interface core.rtc)
        "$rattle" interface "${options[@]}" --output low.rti --codegen-output low.rtc ../low.rs
        "$rattle" bodies "${options[@]}" --output low.rtb --export-output low.rtg ../low.rs
        "$rattle" object --baseline "${options[@]}" --output low.rto ../low.rs
        "$rattle" object --panic "$panic" --crate-name low --output low.rts low.rtb core.rtg

        options=(--panic "$panic" --crate-name app)
        for it in core low; do
            options+=(--interface "$it.rti" --codegen-interface "$it.rtc")
        done
        "$rattle" bodies "${options[@]}" --output app.rtb ../app.rt
        "$rattle" object --baseline "${options[@]}" --output app.rto ../app.rt
        "$rattle" object --panic "$panic" --crate-name app --output app.rts app.rtb low.rtg core.rtg
        for kind in rto rts; do
            "$rattle" link --unproved --panic "$panic" --crate-name app --output "$kind" "core.$kind" "low.$kind" \
                "app.$kind"
        done
    )
done
for kind in rto rts; do
    gives 12 "files-abort/$kind"
    gives 1 "files-unwind/$kind"
done

# PANIC has to be the choice with which the files in files-OTHER were built.
other=unwind
for panic in abort unwind; do
    files=files-$other message="was built with \`--panic $other\`, and this step with \`--panic $panic\`"
    given=(--panic "$panic")
    refuses "$message" bodies "${given[@]}" --crate-name low --interface "$files/core.rti" \
        --codegen-interface "$files/core.rtc" --output x low.rs
    refuses "$message" object "${given[@]}" --crate-name low --output x "$files/low.rtb" "$files/core.rtg"
    refuses "$message" object "${given[@]}" --crate-name low --output x "files-$panic/low.rtb" "$files/core.rtg"
    refuses "$message" object -O3 "${given[@]}" --crate-name low --output x "files-$panic/low.rtb" \
        "$files/core.rtb"
    for kind in rto rts; do
        refuses "$message" link --unproved "${given[@]}" --crate-name app --output x "files-$panic/core.$kind" \
            "$files/low.$kind" "files-$panic/app.$kind"
    done
    refuses "$message" build --unproved "${given[@]}" --crate-name app --output x "core=$files/core.rti" \
        low=low.rs,core app=app.rt,core,low
    other=abort
done

for step in logic contracts theorem typing verdict mir interpret; do
    refuses "takes no \`--panic unwind\`" $step --panic unwind --crate-name app --output x app.rt
done
refuses "takes \`abort\` or \`unwind\`, and not \`loud\`" build --unproved --panic loud --output x "${program[@]}"

"$rattle" --print cfg | grep -qx 'panic="abort"'
"$rattle" --print cfg --panic unwind | grep -qx 'panic="unwind"'
