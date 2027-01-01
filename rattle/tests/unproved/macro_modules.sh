#!/bin/bash
# Copyright 2026 Anthropic PBC
# SPDX-License-Identifier: Apache-2.0

# Checks that an incremental build sees an edit to a module that a macro declares. It runs the programs,
# so it needs a sandbox.
set -euo pipefail

rattle=$(realpath -s "$RATTLE")
core=$(realpath -s "$(dirname "$0")/../../library/core/core")
mkdir -p "$1"
cd "$1"

echo '#[macro_export] macro_rules! first { ({ $($kept:item)* } $($rest:tt)*) => { $($kept)* }; }' > low.rt
echo 'mod top; fn main() -> u8 { top::get() }' > app.rt
echo 'low::first!({ mod a; } mod b;); pub fn get() -> u8 { a::get() }' > top.rs
mkdir top

coproc "$rattle" build --unproved --incremental --crate-name app --output app \
    "core=$core.rti" low=low.rt,core app=app.rt,core,low 2> errors

# Takes the program's status, or `none` if the build should fail.
expect() {
    read -r answer <&"${COPROC[0]}"
    found=none
    [[ $answer != ok ]] || { ./app && found=0 || found=$?; }
    [[ $found == "$1" ]] || { echo "expected $1, and found $found"; cat errors; exit 1; }
}

# save FILE TEXT STATUS
save() {
    echo "$2" > "$1"
    echo >&"${COPROC[1]}"
    expect "$3"
}

# In one step, so that no look finds the file empty.
replace() {
    echo "$2" > new
    mv new "$1"
}

expect none
save top/a.rs 'pub fn get() -> u8 { 1 }' 1
save top/a.rs 'pub fn get() -> u8 { 2 }' 2
save top/b.rs 'fn (' 2
save low.rt '#[macro_export] macro_rules! first { ({ $($kept:item)* } $($rest:tt)*) => { $($kept)* $($rest)* }; }' none
save top/b.rs 'pub fn get() -> u8 { 3 }' 2
save top.rs 'low::first!({ mod a; } mod b;); pub fn get() -> u8 { b::get() }' 3
save top/b.rs 'pub fn get() -> u8 { 4 }' 4
rm top/b.rs
save top/a.rs 'pub fn get() -> u8 { 5 }' none

# The call names the file by an argument, or by a `#[path]`.
save low.rt '#[macro_export] macro_rules! first { ($name:ident) => { mod $name; }; ({ $($kept:item)* }) => { $($kept)* }; }' none
save top.rs 'low::first!(c); pub fn get() -> u8 { c::get() }' none
save top/c.rs 'pub fn get() -> u8 { 7 }' 7
save top/c.rs 'pub fn get() -> u8 { 8 }' 8
save top.rs 'low::first!({ #[path = "top/a.rs"] mod c; }); pub fn get() -> u8 { c::get() }' 5
save top/a.rs 'pub fn get() -> u8 { 9 }' 9
save top.rs 'low::first!({ #[path = concat!("top/", "a.rs")] mod c; }); pub fn get() -> u8 { c::get() }' none
echo 'pub fn get() -> u8 { 5 }' > top/a.rs

# With --watch, a file that a macro's text names and that isn't there causes no build until it comes.
input=${COPROC[1]} builder=$COPROC_PID
exec {input}>&-
wait "$builder" || true
echo 'low::first!({ mod a; }); macro_rules! unused { () => { mod b; }; } pub fn get() -> u8 { a::get() }' > top.rs
coproc "$rattle" build --unproved --watch --crate-name app --output app \
    "core=$core.rti" low=low.rt,core app=app.rt,core,low 2> errors
trap "kill $COPROC_PID" EXIT
expect 5
! read -r -t 2 answer <&"${COPROC[0]}" || { echo "it built again with no edit"; exit 1; }
replace top/a.rs 'pub fn get() -> u8 { 6 }'
expect 6
rm top/a.rs
expect none
! read -r -t 2 answer <&"${COPROC[0]}" || { echo "it built again with no edit"; exit 1; }
replace top/a.rs 'pub fn get() -> u8 { 7 }'
expect 7
replace top.rs 'low::first!(d); pub fn get() -> u8 { d::get() }'
expect none
! read -r -t 2 answer <&"${COPROC[0]}" || { echo "it built again with no edit"; exit 1; }
replace top/d.rs 'pub fn get() -> u8 { 8 }'
expect 8
! read -r -t 2 answer <&"${COPROC[0]}" || { echo "it built again with no edit"; exit 1; }

# A report for a tool names the file and the bytes of an error, also through a macro, and the text still goes to
# standard error. It is one line of JSON.
# report STATUS EXPECTED: builds one.rt alone. EXPECTED is what the report says, without the messages.
# The variables `source` and `options` say from what file, and with what other options.
source=one.rt options=()
report() {
    status=0
    "$rattle" build --unproved --diagnostic-format json "${options[@]}" --crate-name app --output one \
        "core=$core.rti" "app=$source,core" > report 2> one.errors || status=$?
    found=$(python3 -B - << 'PYTHON'
import json
text = open("report").read()
assert text.endswith("\n") and text.count("\n") == 1, text
report = json.loads(text)
def place(at):
    return at and [at["file"], open(at["file"], "rb").read()[at["start_byte"]:at["end_byte"]].decode()]
found = [[it["severity"], it["kind"], it["code"], place(it["location"]), [place(at) for at in it["macro_expansion"]]]
         for it in report["diagnostics"]]
assert all(it["message"] for it in report["diagnostics"])
print(json.dumps([report["version"], report["error_count"], found]))
PYTHON
    )
    [[ $status == "$1" && $found == "$2" ]] || {
        echo "expected $1 $2, and found $status $found"; cat report one.errors; exit 1
    }
    [[ $status == 0 || -s one.errors ]] || { echo "the text of the error is missing"; exit 1; }
}

echo 'fn main() -> u8 { 3 }' > one.rt
report 0 '[1, 0, []]'
# (the bytes are counted in UTF-8)
echo '// é "\' > one.rt
echo 'fn main() -> u8 { for 1 in 0..3 {} 0 }' >> one.rt
report 1 '[1, 1, [["error", "elaboration", "refutable-pattern", ["one.rt", "1"], []]]]'
echo 'macro_rules! count { () => { for 1 in 0..3 {} }; } fn main() -> u8 { count!(); 0 }' > one.rt
report 1 '[1, 1, [["error", "elaboration", "refutable-pattern", ["one.rt", "count!()"], [["one.rt", "1"]]]]]'
# The places are those of the file, also behind a byte order mark, a `#!` line and an attribute that conditions make two of.
printf '\xef\xbb\xbffn main() -> u8 { for 1 in 0..3 {} 0 }' > one.rt
report 1 '[1, 1, [["error", "elaboration", "refutable-pattern", ["one.rt", "1"], []]]]'
source=one.rs
printf '#!/usr/bin/env run\nfn main() -> u8 { for 1 in 0..3 {} 0 }\n' > one.rs
report 1 '[1, 1, [["error", "elaboration", "refutable-pattern", ["one.rs", "1"], []]]]'
echo '#[cfg_attr(all(), inline, cold)] fn zero() {} fn main() -> u8 { for 1 in 0..3 {} 0 }' > one.rs
report 1 '[1, 1, [["error", "elaboration", "refutable-pattern", ["one.rs", "1"], []]]]'
source=one.rt

# A report that can't be written doesn't hide the errors.
"$rattle" build --unproved --diagnostic-format json --crate-name app --output one \
    "core=$core.rti" app=one.rt,core > /dev/full 2> one.errors && { echo "it built"; exit 1; }
grep -q refutable-pattern one.errors && grep -q "can't print the diagnostic report" one.errors || {
    cat one.errors; exit 1
}
rm one.rt
report 1 '[1, 1, [["error", "build", null, null, []]]]'

# A build that needs no program, or can't tell, has a report too.
options=(--if-io-tests missing.rti)
report 1 '[1, 1, [["error", "build", null, null, []]]]'
options=(--if-io-tests "$core.rti")
report 0 '[1, 0, []]'
