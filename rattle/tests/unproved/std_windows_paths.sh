#!/bin/bash
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

# Checks the Windows twins of `std::path` (`path.windows.rt` and `path/*.windows.rt`):
#  * for Linux, std's interface, codegen interface and object are the same as with the twins deleted;
#  * for `--target x86_64-windows`, std with the twins compiles, and the test program (which uses `Prefix`, that only the
#    Windows `std::path` has) compiles against it, while for Linux it does not;
#  * the twins are plain code that calls nothing of Windows, so they run here: std is built a third time, for Linux,
#    with each twin in the place of the Linux file that it replaces (and the working directory of `absolute` a constant), and `std_windows_paths/main.rt` is linked against
#    that and run. It answers every line of `cases.txt` and compares them with `expected.txt` (Rust's own answers on
#    Windows, written down once with Rust 1.94.1), then runs its own checks. The twins are compared with Rust, not with this script.
set -euo pipefail

rattle=$(realpath -s "$RATTLE")
here=$(realpath -s "$(dirname "$0")")
library=$here/../../library
work=$1
mkdir -p "$work"
cd "$work"

crates=(core global os access heap alloc std)
list=$(IFS=,; echo "${crates[*]}")
declare -A below=([core]="" [global]="core" [os]="core" [access]="core os" [heap]="core access os" [alloc]="core global" \
    [std]="core access alloc global heap os")

# step STEP CRATE ROOT OUTPUT [OPTION...]. The interfaces below a crate are in $work/below.
step() {
    local options=() dependency
    for dependency in ${below[$2]}; do
        options+=(--interface "$work/below/$dependency.interface" --codegen-interface "$work/below/$dependency.codegen-interface")
    done
    "$rattle" "$1" --library-crates "$list" --crate-name "$2" --output "$4" "${@:5}" "${options[@]}" "$3"
}

mkdir -p below
for crate in "${crates[@]}"; do
    [[ $crate == std ]] && break
    step interface "$crate" "$library/$crate/src/lib.rt" "below/$crate.interface"
    step codegen-interface "$crate" "$library/$crate/src/lib.rt" "below/$crate.codegen-interface"
    step object "$crate" "$library/$crate/src/lib.rt" "below/$crate.object" --baseline
done

# Three copies of std, in folders of the same name so that each output holds the same paths: as it is (`full`), without
# the twins (`pruned`), and with each twin where its Linux file was (`twin`).
twins=(path.windows.rt path/buffer.windows.rt path/components.windows.rt path/key.windows.rt path/queries.windows.rt)
rm -rf full pruned twin
for copy in full pruned twin; do
    mkdir -p "$copy/std"
    cp -rL "$library/std/src" "$copy/std/src"
done
for twin in "${twins[@]}"; do
    [[ -e full/std/src/$twin ]] || { echo "std has no $twin"; exit 1; }
    rm "pruned/std/src/$twin"
    mv "twin/std/src/$twin" "twin/std/src/${twin%.windows.rt}.rt"
done
# The one change to a twin: `absolute` asks `working_dir` for the working directory, which on Linux is a path that the
# twin does not read as absolute. Here it is the directory in which the answers of expected.txt were taken.
queries=twin/std/src/path/queries.rt
grep -q '^    env::current_dir()$' "$queries" || { echo "queries.windows.rt has no working_dir to replace"; exit 1; }
sed -i 's|^    env::current_dir()$|    Ok(PathBuf::from("C:\\\\work\\\\dir"))|' "$queries"
grep -qF 'C:\\work\\dir' "$queries" || { echo "the working directory was not replaced"; exit 1; }

# std() COPY NAME [OPTION...] builds std from COPY, and writes the files NAME.interface, NAME.codegen-interface and NAME.object.
std() {
    (
        cd "$1"
        for output in interface codegen-interface object; do
            local extra=()
            [[ $output == object ]] && extra=(--baseline)
            step "$output" std std/src/lib.rt "$work/$2.$output" "${extra[@]}" "${@:3}"
        done
    )
}

std full full.linux
std pruned pruned.linux
std full full.windows --target x86_64-windows
std twin twin.linux

for output in interface codegen-interface object; do
    cmp full.linux.$output pruned.linux.$output || { echo "the path twins change std's $output for Linux"; exit 1; }
    if cmp -s full.linux.$output full.windows.$output; then echo "the Windows target read the same files as Linux (std's $output)"; exit 1; fi
    if cmp -s full.linux.$output twin.linux.$output; then echo "the copy with the twins in place has the same $output as Linux"; exit 1; fi
done

deps=()
for crate in "${crates[@]}"; do
    [[ $crate == std ]] || deps+=(--interface "$work/below/$crate.interface" --codegen-interface "$work/below/$crate.codegen-interface")
done
# app NAME ROOT [OPTION...] compiles ROOT (in the folder of this test's program) against the std that std() wrote as NAME.
app() {
    (
        cd "$here/std_windows_paths"
        "$rattle" object --baseline --library-crates "$list" --crate-name app --output "$work/app.$1" "${@:3}" "${deps[@]}" \
            --interface "$work/$1.interface" --codegen-interface "$work/$1.codegen-interface" "$2"
    )
}
app full.windows main.rt --target x86_64-windows
if app full.linux main.rt 2> errors; then
    echo "a Linux program can use the Windows std::path"
    exit 1
fi
grep -q 'Prefix' errors || { echo "the error for a Linux program that uses std::path::Prefix does not name it"; cat errors; exit 1; }

app twin.linux main.rt
objects=()
for crate in "${crates[@]}"; do
    [[ $crate == std ]] && objects+=(twin.linux.object) || objects+=("below/$crate.object")
done
"$rattle" link --unproved --library-crates "$list" --crate-name app --output paths.exe app.twin.linux "${objects[@]}"
chmod +x paths.exe
cp "$here/std_windows_paths/cases.txt" .
status=0
timeout 120 ./paths.exe > got.txt || status=$?
if ! diff got.txt "$here/std_windows_paths/expected.txt" > differences.txt; then
    echo "the twins answer differently from Rust's std::path on Windows (got.txt against expected.txt):"
    head -40 differences.txt
    exit 1
fi
[[ $status == 0 ]] || { echo "paths.exe exits with $status, the number of checks that failed (124 is a loop)"; exit 1; }
# An extension with a separator panics (as Rust's does), so the program exits with something else than 0.
./paths.exe fine || { echo "set_extension with a plain extension fails"; exit 1; }
for mode in slash backslash add_backslash; do
    if bash -c "./paths.exe $mode" > /dev/null 2>&1; then echo "an extension with a separator does not panic ($mode)"; exit 1; fi
done
echo "std::path: Linux is unchanged, Windows compiles, $(grep -c . got.txt) answers equal Rust's, the checks pass"
