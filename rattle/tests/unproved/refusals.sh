#!/bin/bash
# Copyright 2026 Anthropic PBC
# SPDX-License-Identifier: Apache-2.0

# Checks that no step but the verdict writes an executable, unless it is given --unproved.
set -euo pipefail

rattle=$(realpath -s "$RATTLE")
core=$(realpath -s "$(dirname "$0")/../../library/core/src/lib.rt")
mkdir -p "$1"
cd "$1"

# step STEP CRATE ARGUMENT...
step() {
    "$rattle" "$1" --crate-name "$2" --library-crates core --output "$2.$1" "${@:3}"
}

# refuses MESSAGE STEP ARGUMENT...
refuses() {
    ! step "$2" app "${@:3}" 2> errors && grep -qF "$1" errors || { echo "$2 should say: $1"; cat errors; exit 1; }
    [[ ! -e app.$2 ]]
}

# needs_flag STEP ARGUMENT...
needs_flag() {
    refuses 'needs `--unproved`' "$@"
    step "$1" app --unproved "${@:2}"
    [[ -x app.$1 ]]
}

echo 'fn main() -> u8 { 7 }' > app.rt
step interface core "$core"
step codegen-interface core "$core"
step object core --baseline "$core"
step object app --baseline --interface core.interface --codegen-interface core.codegen-interface app.rt

needs_flag build "core=$core" app=app.rt,core
needs_flag link {core,app}.object

# Only the build says which crates are the library's.
echo '#[lang = "prelude"] mod prelude {}' > prelude.rt
refuses 'only a crate in `--library-crates`' interface prelude.rt
rm app.build
for name in core os access heap global alloc std; do
    refuses 'only a crate in `--library-crates`' build --unproved --library-crates other "$name=app.rt" app=app.rt,$name
    refuses 'only a crate in `--library-crates`' interface --library-crates other --crate-name $name app.rt
done

# The flag can't skip a verdict.
refuses 'takes `--unproved`' verdict --unproved

# No verdict rests on what an earlier build left in memory.
refuses 'needs `--unproved`' build --incremental
refuses 'takes `--incremental`' verdict --incremental

# The usage is no error, if it is asked for.
"$rattle" --help 2> errors | grep -q '^usage'
[[ ! -s errors ]]

# `--print` answers a question about the compiler, and runs no step.
says() {
    diff - <("$rattle" --print "$@" 2>&1)
}
says target-list << 'END'
x86_64-linux
x86_64-windows
wasm32-unknown-unknown
END
says compiler-path <<< "$(realpath "$rattle")"
says cfg --crate-name app --feature app/fast --feature other/slow --no-debug-assertions app --tests << 'END'
feature="fast"
panic="abort"
target_abi=""
target_arch="x86_64"
target_endian="little"
target_env=""
target_family="unix"
target_has_atomic="16"
target_has_atomic="32"
target_has_atomic="64"
target_has_atomic="8"
target_has_atomic="ptr"
target_os="linux"
target_pointer_width="64"
target_vendor="unknown"
test
unix
END
"$rattle" --print cfg | grep -qx debug_assertions
says cfg --target x86_64-windows --no-debug-assertions app --crate-name app << 'END'
panic="abort"
target_abi=""
target_arch="x86_64"
target_endian="little"
target_env=""
target_family="windows"
target_has_atomic="16"
target_has_atomic="32"
target_has_atomic="64"
target_has_atomic="8"
target_has_atomic="ptr"
target_os="windows"
target_pointer_width="64"
target_vendor="pc"
windows
END
says cfg --target wasm32-unknown-unknown --no-debug-assertions app --crate-name app << 'END'
panic="abort"
target_abi=""
target_arch="wasm32"
target_endian="little"
target_env=""
target_family="wasm"
target_has_atomic="16"
target_has_atomic="32"
target_has_atomic="64"
target_has_atomic="8"
target_has_atomic="ptr"
target_os="unknown"
target_pointer_width="64"
target_vendor="unknown"
END
says cfg --target windows <<< "error: unknown target \`windows\`"
says sysroot <<< "error: \`--print\` takes \`target-list\`, \`cfg\` or \`compiler-path\`, and not \`sysroot\`"
says target-list --tests <<< "error: this \`--print\` doesn't take \`--tests\`"
says cfg --feature app/fast <<< "error: this option names a crate, so it needs \`--crate-name\`"
for name in $("$rattle" --print target-list); do
    "$rattle" interface --target "$name" --crate-name core --library-crates core --output "$name.interface" "$core"
done

# An option that would do nothing is refused.
for option in --sliced '--axiom Prim.Axiom.lem' '--interface core.interface' '--antt Lib.antt=x'; do
    refuses "doesn't take" build --unproved $option "core=$core" app=app.rt,core
done
for option in '--feature ap/x' '--env ap/X=1' '--no-debug-assertions ap' '--edition ap/2021' \
    '--source-folder ap/x'; do
    refuses "isn't a crate of this build" build --unproved $option "core=$core" app=app.rt,core
done
refuses "expected CRATE/YEAR" build --unproved --edition app/2016 "core=$core" app=app.rt,core
refuses "expected CRATE/FOLDER" build --unproved --source-folder app "core=$core" app=app.rt,core

# A crate's files stay in its root's folder, unless the build gives a wider one that has the root in it.
mkdir -p wide/app wide/other
echo 'pub fn seven() -> u8 { include_str!("seven.txt").len() as u8 }' > wide/other/seven.rs
printf 'letters' > wide/other/seven.txt
printf '#[path = "../other/seven.rs"]\nmod seven;\nfn main() -> u8 { seven::seven() }\n' > wide/app/main.rs
refuses 'leaves the folder' build --unproved "core=$core" app=wide/app/main.rs,core
refuses "isn't in the folder" build --unproved --source-folder app/other "core=$core" app=wide/app/main.rs,core
step build app --unproved --source-folder app/wide "core=$core" app=wide/app/main.rs,core
code=0
./app.build || code=$?
[[ $code == 7 ]]
rm app.build

# Before 2024 the guard outlasts the variable that it borrows.
cat > late.rs << 'END'
struct Guard<'a>(&'a u8);
impl Drop for Guard<'_> {
    fn drop(&mut self) {}
}
fn main() -> u8 {
    let variable = 7;
    *Guard(&variable).0
}
END
refuses "doesn't live long enough" build --unproved --edition app/2021 "core=$core" app=late.rs,core
step build late --unproved --edition late/2024 "core=$core" late=late.rs,core

for name in '' _ 1a self crate super extern; do
    refuses 'crate' build --unproved "core=$core" "$name=app.rt,core" app=app.rt,core
done

# An output that names another file of the step is left alone.
cp core.codegen-interface core.rtc
refuses 'would overwrite' interface --codegen-interface core.rtc --codegen-output core.rtc app.rt
refuses 'would overwrite' logic --logic-hashes core.rtc --output core.rtc
refuses 'both outputs' interface --codegen-output core.rtc --output core.rtc app.rt
refuses 'both outputs' bodies --export-output app.rtg --output app.rtg app.rt
refuses 'would overwrite' bodies --interface app.rtg --export-output app.rtg app.rt
rm app.object
refuses 'would overwrite' object -O3 --profile core.rtc --output core.rtc app.rt
cmp core.rtc core.codegen-interface

# The AnTT and logic inputs count too, even when their paths have no `.antt` to give them away. So does each of them
# under another name, and the file stays as it was.
echo kept > given
ln -s given given-link
ln given given-too
for name in given ./given .//given "$PWD/given" given-link given-too; do
    for option in --spec --antt; do
        refuses "writing $name would overwrite an input" theorem $option app=given --output "$name" app.rt
        refuses 'writing given would overwrite an input' theorem $option "app=$name" --output given app.rt
    done
    refuses "writing $name would overwrite an input" logic --logic-hashes given --output "$name"
    [[ -L given-link && $(cat given) == kept && $(cat given-too) == kept ]]
done
mkdir given-logic
echo kept > given-logic/list
for name in given-logic ./given-logic "$PWD/given-logic"; do
    refuses "writing $name would overwrite an input" logic --logic-hashes hashes --logic app=given-logic --output "$name"
    refuses "writing $name would overwrite an input" theorem --checked-logic given-logic --output "$name" app.rt
    [[ $(cat given-logic/list) == kept ]]
done

# A step reads these with what it is given, though no argument names them.
echo kept > given-logic/libraries
for extension in below records layouts; do
    echo kept > "given.$extension"
done
for name in given-logic/libraries ./given-logic/libraries "$PWD/given-logic/libraries"; do
    refuses "writing $name would overwrite an input" theorem --checked-logic given-logic --output "$name" app.rt
    [[ $(cat given-logic/libraries) == kept ]]
done
for extension in below records layouts; do
    refuses "writing given.$extension would overwrite an input" theorem --contracts given --output "given.$extension" app.rt
    refuses "writing given.$extension would overwrite an input" contracts --antt "app=given.$extension" --output given app.rt
    [[ $(cat "given.$extension") == kept ]]
done
refuses 'writing absent would overwrite an input' theorem --spec app=./absent --output absent app.rt

# The `--axiom` of a verdict is a function's path or a crate, so it may be spelled like the output.
if step verdict app --image app.image --axiom app --output app app.rt 2> errors; then
    echo 'the verdict should have failed, since there is no image'
    exit 1
fi
if grep -F 'would overwrite' errors; then
    echo 'the name of a crate was taken for a file'
    exit 1
fi

# Shims are source too, so the step that writes them replaces only its own earlier file.
cp app.rt module.rt
refuses 'would overwrite an input' shims --interface core.interface --output app.rt app.rt
refuses 'would overwrite a source file' shims --interface core.interface --output module.rt app.rt
cmp app.rt module.rt
for run in first second; do
    step shims app --interface core.interface --output shims.rt app.rt
done
grep -qF 'by `rattle shims`' shims.rt

# The first crate with an error is the one that is reported, on any number of threads.
echo 'pub fn f() -> u8 { in_a_body }' > a.rt
echo 'pub fn g() -> InAnInterface { 2 }' > b.rt
echo 'mod missing;' > c.rt
for threads in 1 4; do
    refuses 'in_a_body' build --unproved --threads $threads "core=$core" a=a.rt,core b=b.rt,core c=c.rt,core app=app.rt,core,a,b,c
    refuses 'InAnInterface' build --unproved --threads $threads "core=$core" b=b.rt,core c=c.rt,core a=a.rt,core app=app.rt,core,a,b,c
done
