#!/bin/bash
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

# Drives gdb in batch mode over a program that `rattle build --unproved -g` wrote, and checks
# what a person sees: a breakpoint on a function or on the line of its `fn` stops there, a backtrace
# names the functions of the program with their files and lines and ends at `_start`, also from each
# of the first instructions of a function, `finish` comes back to the caller, and `info line` knows
# the line. It also says what doesn't work yet, so that a change which makes it work has to change
# this test: a line inside a body has no row, and nothing names locals.
#
# Needs gdb on the PATH, and fails without it. Not run by `...` (the tests are `manual`):
#   RATTLE=path/to/rattle bash gdb.sh WORKDIR          with //library/core built, as lines.sh
#   RATTLE=... RATTLE_STD=/opt/rattle/std bash gdb.sh WORKDIR   with the standard library of a package
set -euo pipefail

command -v gdb > /dev/null || { echo "gdb.sh needs gdb"; exit 1; }
rattle=$(realpath -s "${RATTLE:?set RATTLE to the compiler path}")
here=$(realpath -s "$(dirname "$0")")
if [[ -n ${RATTLE_STD:-} ]]; then
    core=$(realpath -s "$RATTLE_STD")/core
else
    core=$(realpath -s "$here/../../library/core/core")
fi
mkdir -p "$1"
cd "$1"
cp "$here/app.rt" app.rt

"$rattle" build --unproved -g --crate-name app --output app "core=$core.rti" app=app.rt,core

# The planted bug of gdb_planted.sh: the frame table is there but under a name that no tool reads,
# which is what a linker that drops it looks like to gdb.
if [[ -n ${PLANT_NO_FRAME:-} ]]; then
    python3 -B - app << 'PYTHON'
import sys
data = open(sys.argv[1], "rb").read()
assert data.count(b".debug_frame\0") == 1
open(sys.argv[1], "wb").write(data.replace(b".debug_frame\0", b".debug_frxme\0"))
PYTHON
fi

# line NAME: the line of the first `fn NAME`.
line() { awk -v word="fn $1" 'index($0, word) { print NR; exit }' app.rt; }
square=$(line square)
bump=$(line bump)
main=$(line main)

# gdb COMMAND...: the batch session, with each command as one -ex.
session() {
    local arguments=()
    for command in "$@"; do arguments+=(-ex "$command"); done
    gdb -q -batch -nx "${arguments[@]}" ./app 2>&1
}
# expect OUTPUT PATTERN: the session shows PATTERN.
expect() { grep -q -- "$2" <<< "$1" || { echo "missing: $2"; echo "$1"; exit 1; }; }

# Check the full chain from square, including its caller's caller.
callers() {
    expect "$1" "#1 .* app::impl-Counter::bump () at .*app.rt:$bump$"
    expect "$1" "#2 .* app::main () at .*app.rt:$main$"
    expect "$1" "#3 .* _start ()"
}

call=$(grep -n 'counter.bump' app.rt | head -1 | cut -d: -f1)

# What a person sees, for the log and for rattle/docs/DEBUGGING.md.
session "break app::square" run bt finish finish "info line app.rt:$call" "break app.rt:$call"

out=$(session "break app.rt:$square" run bt)
expect "$out" "Breakpoint 1 at .*: file .*app.rt, line $square"
expect "$out" "#0 .*app::square () at .*app.rt:$square$"
callers "$out"

# The same from each of the next instructions, which are the steps of the prologue and the body.
for steps in 1 2 3 4 5 6 8 12; do
    out=$(session "break app::square" run "stepi $steps" bt)
    callers "$out"
    if grep -q '??\|_table_' <<< "$out"; then echo "a frame has no name after $steps steps"; echo "$out"; exit 1; fi
done

out=$(session "break app::square" run finish finish)
expect "$out" "app::impl-Counter::bump () at .*app.rt:$bump$"
expect "$out" "app::main () at .*app.rt:$main$"

out=$(session "info line app.rt:$main")
expect "$out" "Line $main of \".*app.rt\" starts at address .* <app::main>"

# What is still missing: a line inside a body has no row, so `break` on it goes to another line,
# and nothing names locals.
out=$(session "info line app.rt:$call")
if grep -q "Line $call of .* starts at address" <<< "$out"; then
    echo "a line inside a body has a row now: change this test"; echo "$out"; exit 1
fi
out=$(session "break app::square" run "info locals")
expect "$out" "No locals\|No symbol table info"
echo "gdb.sh ok"
