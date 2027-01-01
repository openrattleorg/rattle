#!/bin/bash
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

# Checks `rattle build -g`. At each level, the program is built with and without the tables, and:
#  * every loaded segment, and so every byte that the program sees, is the same in both: the whole
#    pages it maps, as the x86 model reads them;
#  * the new sections, .debug_abbrev, .debug_info, .debug_line and .debug_frame, are in no loaded segment;
#  * both programs run, and end the same;
#  * where nothing is inlined, each function's address maps to the line and the column of its name, and
#    `main`'s does at every level. The thunk of a generic function maps to that function;
#  * there too, a function's entry has the types of its parameters and its result, and those types have
#    the fields that the source gives them;
#  * without a level, -g builds with the baseline generator and says so;
#  * `.debug_frame` has an entry for a function that the baseline generator wrote, and none for one of an
#    inlining dev build or an -O3 build, which don't write its prologue. Then the build says that a
#    backtrace may stop early;
#  * a backtrace of a -g program names the file and line of each function, and one of a plain program doesn't.
# `lines.py` reads the tables, so no binutils are needed. If `addr2line` is there, it has to agree.
# Steps and options that can't give line tables refuse `-g`. It runs the programs, so it needs a sandbox.
set -euo pipefail

rattle=$(realpath -s "$RATTLE")
# library NAME: where that crate's interface and code are, without the ending.
library() {
    if [[ -n ${RATTLE_STD:-} ]]; then
        echo "$(realpath -s "$RATTLE_STD")/$1"
    else
        echo "$(realpath -s "$(dirname "$0")/../../library")/$1/$1"
    fi
}
core=$(library core)
os=$(library os)
access=$(library access)
heap=$(library heap)
global=$(library global)
alloc=$(library alloc)
std=$(library std)
here=$(realpath -s "$(dirname "$0")")
mkdir -p "$1"
cd "$1"
cp "$here/app.rt" app.rt

# at NAME: the line and the column of the first `fn NAME`, as `app.rt:LINE:COLUMN`.
at() {
    awk -v word="fn $1" '{ column = index($0, word) } column { print "app.rt:" NR ":" column + 3; exit }' app.rt
}

# maps PROGRAM SYMBOL FUNCTION: the address of SYMBOL is on the line of FUNCTION's name.
maps() {
    local found
    found=$(python3 -B "$here/lines.py" line "$1" "$2")
    [[ $found == "$(at "$3")" ]] || { echo "$1: $2 is at $found, not at $(at "$3")"; exit 1; }
    if command -v addr2line > /dev/null; then
        local address
        address=$(python3 -B "$here/lines.py" symbols "$1" | awk -v name="$2" '$2 == name { print $1; exit }')
        found=$(addr2line --exe "$1" "$address")
        [[ $found == */"$(at "$3" | cut -d: -f1,2)" ]] || { echo "$1: addr2line puts $2 at $found"; exit 1; }
    fi
}

# says COMMAND PROGRAM NAME TEXT: what `lines.py` reads about a function or a type.
says() {
    local found
    found=$(python3 -B "$here/lines.py" "$1" "$2" "$3")
    [[ $found == "$4" ]] || { echo "$2: $1 $3 is $found, not $4"; exit 1; }
}

# same PLAIN WITH: both run and end the same, and load the same bytes.
same() {
    local plain with
    "./$1" && plain=0 || plain=$?
    "./$2" && with=0 || with=$?
    [[ $plain == 0 && $with == 0 ]] || { echo "$1 ends with $plain, $2 with $with"; exit 1; }
    python3 -B "$here/lines.py" loaded "$1" > "$1.loaded"
    python3 -B "$here/lines.py" loaded "$2" > "$2.loaded"
    [[ -s $1.loaded ]] || { echo "$1 loads nothing"; exit 1; }
    cmp -s "$1.loaded" "$2.loaded" || { echo "$2 loads other bytes than $1:"; diff "$1.loaded" "$2.loaded"; exit 1; }
    # No segment shows a byte from the section headers on, and the bytes before them are the same.
    local prefix
    prefix=$(python3 -B "$here/lines.py" prefix "$1")
    [[ $(python3 -B "$here/lines.py" prefix "$2") == "$prefix" ]] ||
        { echo "$2 has its section headers elsewhere"; exit 1; }
    cmp -n "$prefix" "$1" "$2" || { echo "$2 differs from $1 before the section headers"; exit 1; }
    python3 -B "$here/lines.py" unloaded "$2" > /dev/null
    if python3 -B "$here/lines.py" unloaded "$1" 2> /dev/null; then
        echo "$1 has line tables without -g"
        exit 1
    fi
}

# Without a level, -g picks the baseline generator and says so. Its program loads what a plain
# --baseline build loads.
"$rattle" build --unproved -g --crate-name app --output app.picked "core=$core.rti" app=app.rt,core 2> picked.note
grep -q 'note: -g builds with the baseline generator' picked.note || { echo "-g says nothing about the generator"; exit 1; }
"$rattle" build --unproved --baseline --crate-name app --output app.plain "core=$core.rti" app=app.rt,core
same app.plain app.picked
maps app.picked app::main main

for level in --baseline -O3 "--fuel 0"; do
    name=app${level// /}
    read -ra options <<< "$level"
    "$rattle" build --unproved "${options[@]}" --crate-name app --output "$name" "core=$core.rti" app=app.rt,core
    "$rattle" build --unproved -g "${options[@]}" --crate-name app --output "$name.g" "core=$core.rti" \
        app=app.rt,core
    same "$name" "$name.g"
    maps "$name.g" app::main main
done

# framed PROGRAM SYMBOL ANSWER: whether the function has an entry to unwind by.
framed() {
    local found
    found=$(python3 -B "$here/lines.py" framed "$1" "$2")
    [[ $found == "$3" ]] || { echo "$1: an unwind entry for $2: $found, expected $3"; exit 1; }
}
framed app.picked app::main yes
framed app.picked app::square yes
framed app--baseline.g app::square yes
framed app-O3.g app::main no
for options in -O3 "--fuel 1"; do
    read -ra words <<< "$options"
    "$rattle" build --unproved -g "${words[@]}" --crate-name app --output app.noted "core=$core.rti" \
        app=app.rt,core 2> frames.note
    grep -q 'note: at this level some code has no unwind tables' frames.note ||
        { echo "-g $options says nothing about unwinding"; exit 1; }
    framed app.noted app::main no
done

for program in app--baseline.g app--fuel0.g; do
    maps "$program" app::square square
    maps "$program" app::impl-Counter::bump bump
    maps "$program" app::inner::first first
    maps "$program" app::inner::first.thunk first

    says function "$program" app::square "app::square(u64) -> u64"
    says function "$program" app::impl-Counter::bump "app::impl-Counter::bump(&mut app::Counter, u64)"
    says function "$program" app::describe \
        "app::describe(&app::Counter, app::Figure, app::Level, (u8, [u16; 3])) -> core::option::Option<u64>"
    says function "$program" app::look "app::look(&(u32, u8), &app::Held<app::Steps>) -> u64"
    says function "$program" app::inner::first "app::inner::first()"
    says type "$program" app::Counter "8 {total: u64 @0}"
    says type "$program" app::Level "1, u8: 0 Low, 1 High"
    says type "$program" app::Sign "1, i8: -1 Minus, 1 Plus"
    says type "$program" app::Late "4 {count: u32 @0}"
    says type "$program" "(u32, u8)" "8 {__0: u32 @0, __1: u8 @4}"
    says type "$program" "app::Held<app::Steps>" "8 {item: char @0, count: u32 @4}"
    says type "$program" app::Figure \
        "16, u8 @0: 0 Dot {}, 1 Square {__0: u32 @4}, 2 Named {side: u64 @8, is_big: bool @1}"
done

# refuses MESSAGE STEP OPTION...: the step fails with that message.
refuses() {
    if "$rattle" "${@:2}" 2> errors; then
        echo "rattle ${*:2} doesn't fail"
        exit 1
    fi
    grep -q -- "$1" errors || { echo "rattle $2 fails with another message:"; cat errors; exit 1; }
}
"$rattle" object --baseline --crate-name app --interface "$core.rti" --codegen-interface "$core.rtc" \
    --output app.rto app.rt
refuses "only \`build\` takes \`-g\`" link --unproved -g --crate-name app --output linked "$core.rto" app.rto
refuses "doesn't go with" build --unproved -g --incremental --crate-name app --output kept "core=$core.rti" \
    app=app.rt,core
for target in arm64-macos aarch64-linux; do
    refuses "the ARM64 backend writes no line tables" build --unproved -g --target "$target" --crate-name app \
        --output "app.$target" "core=$core.rti" app=app.rt,core
    [[ ! -e app.$target ]] || { echo "rattle wrote app.$target after refusing it"; exit 1; }
done

# Backtraces report the declaration line for each source function when built with -g.
# The prebuilt std and the startup frame supply no source locations.
# rattle-programs.yml builds only `core` for this script. Bazel builds them all, so there it fails without `std`.
if [[ -n ${RATTLE_STD:-} && ! -e $std.rti ]]; then
    echo "The lines of a backtrace aren't checked here: $RATTLE_STD has no std."
    exit 0
fi
cp "$here/backtrace.rt" backtrace.rt
crates=(
    "core=$core.rti"
    "os=$os.rti,core"
    "access=$access.rti,core,os"
    "heap=$heap.rti,core,access,os"
    "global=$global.rti,core"
    "alloc=$alloc.rti,core,global"
    "std=$std.rti,core,access,alloc,global,heap,os"
    backtrace=backtrace.rt,core,std
)
for debug in plain debug; do
    options=()
    if [[ $debug == debug ]]; then
        options=(-g)
    fi
    "$rattle" build --unproved --baseline "${options[@]}" --crate-name backtrace --output "trace.$debug" "${crates[@]}"
    "./trace.$debug" > "output.$debug"
done

for function in take_trace main; do
    symbol="backtrace::$function"
    line=$(awk -v name="$function" '$0 ~ "^fn " name "\\(" { print NR; exit }' backtrace.rt)
    test -n "$line"
    file="$(pwd -P)/backtrace.rt"
    awk -v frame=": $symbol" -v location="             at $file:$line" '
        /^[[:space:]]*[0-9]+: / && substr($0, index($0, ": ")) == frame {
            if (getline > 0 && $0 == location) found = 1
        }
        END { exit !found }
    ' output.debug
    grep -Fq -- "{ fn: \"$symbol\", file: \"$file\", line: $line }" output.debug
    grep -Eq -- "^[[:space:]]*[0-9]+: $symbol$" output.plain
    grep -Fq -- "{ fn: \"$symbol\" }" output.plain
done
if grep -Eq '^             at |, file: ' output.plain; then
    cat output.plain
    exit 1
fi
