#!/bin/bash
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

# Checks the directory calls of the Windows part of `std` (`os/windows/dirs.rt`, `os/windows/dirs/*.rt` and
# `fs/working.windows.rt`):
#  * for Linux, std's interface, codegen interface and object are the same as with those files deleted;
#  * `areas.txt` binds the eight calls (and the four intrinsics that repeat them) to `dirs`, the generator's
#    `--check` passes, and it refuses a part whose function has another signature than the call's;
#  * for `--target x86_64-windows`, std compiles with the part;
#  * `dirs/pure.rt` is plain code (the conversion of a directory listing, the spelling of a path
#    for Windows, the errno of each refusal), so it runs here, with the real bytes that Windows gave, as a module of a
#    program. The calls themselves need Windows: `std_windows_dirs/windows/dirs.rt` is run on a Windows machine;
#  * `dirs/dirents.rt` itself runs here too, in `std_windows_dirs/listing/`, over folders of the program's own.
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

# Two copies of std, in folders of the same name: as it is, and without the files of the part.
rm -rf full pruned
for copy in full pruned; do
    mkdir -p "$copy/std"
    cp -rL "$library/std/src" "$copy/std/src"
done
rm -rf pruned/std/src/os/windows/dirs pruned/std/src/os/windows/dirs.rt pruned/std/src/fs/working.windows.rt
for file in os/windows/dirs.rt os/windows/dirs/pure.rt os/windows/dirs/dirents.rt fs/working.windows.rt; do
    [[ -e full/std/src/$file ]] || { echo "std has no $file"; exit 1; }
done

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
for output in interface codegen-interface object; do
    cmp full.linux.$output pruned.linux.$output || { echo "the directory part changes std's $output for Linux"; exit 1; }
    if cmp -s full.linux.$output full.windows.$output; then echo "the Windows target read the same files as Linux (std's $output)"; exit 1; fi
done
grep -aq GetFileInformationByHandleEx full.windows.object || { echo "std for Windows does not import GetFileInformationByHandleEx"; exit 1; }
! grep -aq GetFileInformationByHandleEx full.linux.object || { echo "std for Linux holds a Windows import"; exit 1; }

# The calls are bound, and the twins are what the generator writes.
seam=$here/std_windows/seam
python3 "$seam/gen.py" --check "$library/std/src" || { echo "regenerate the twins: python3 $seam/gen.py $library/std/src"; exit 1; }
twin=$library/std/src/os/linux.windows.rt
for call in getdents64 mkdir mkdirat rmdir unlinkat renameat2 getcwd chdir; do
    grep -q "crate::os::windows::dirs::$call(" "$twin" || { echo "the call $call is not bound to dirs::$call"; exit 1; }
done
for call in getdents64 mkdirat unlinkat renameat2; do
    grep -q "crate::os::windows::dirs::$call(" "$library/std/src/intrinsics.windows.rt" || { echo "the intrinsic $call is not bound to dirs::$call"; exit 1; }
done
# A part with another signature than the call's is refused, and the generator names it.
for change in 's/pub unsafe fn getdents64(file: u32,/pub unsafe fn getdents64(file: u64,/' \
              's/pub unsafe fn chdir(path: \*const u8, size: usize)/pub unsafe fn chdir(path: *const u8, size: u64)/' \
              's/    flags: u32,$/    flags: u64,/'; do
    rm -rf changed
    mkdir -p changed/std
    cp -rL "$library/std/src" changed/std/src
    sed -i "$change" changed/std/src/os/windows/dirs/*.rt
    if cmp -s <(cat "$library"/std/src/os/windows/dirs/*.rt) <(cat changed/std/src/os/windows/dirs/*.rt); then echo "the change $change did not apply"; exit 1; fi
    if python3 "$seam/gen.py" changed/std/src > changed.log 2>&1; then echo "gen.py accepted a changed signature ($change)"; exit 1; fi
    grep -q 'does not have the signature' changed.log || { echo "gen.py refused for another reason"; cat changed.log; exit 1; }
done

# `dirs/pure.rt` is plain code: it runs here, with `consts.rt`, `error.rt` and `wide.rt`, as modules of a program.
deps=()
for crate in "${crates[@]}"; do
    [[ $crate == std ]] || deps+=(--interface "$work/below/$crate.interface" --codegen-interface "$work/below/$crate.codegen-interface")
done
rm -rf pure
cp -r "$here/std_windows_dirs/pure" pure
mkdir -p pure/os/windows/dirs pure/os/windows/paths
cp "$library/std/src/os/windows/consts.rt" "$library/std/src/os/windows/error.rt" "$library/std/src/os/windows/wide.rt" pure/os/windows/
cp "$library/std/src/os/windows/dirs/pure.rt" pure/os/windows/dirs/
cp "$library/std/src/os/windows/paths/pure.rt" pure/os/windows/paths/
(
    cd pure
    "$rattle" object --baseline --library-crates "$list" --crate-name app --output "$work/app.pure" "${deps[@]}" \
        --interface "$work/full.linux.interface" --codegen-interface "$work/full.linux.codegen-interface" main.rt
)
objects=()
for crate in "${crates[@]}"; do
    [[ $crate == std ]] && objects+=(full.linux.object) || objects+=("below/$crate.object")
done
"$rattle" link --unproved --library-crates "$list" --crate-name app --output pure.exe app.pure "${objects[@]}"
chmod +x pure.exe
status=0
./pure.exe > pure.out || status=$?
cat pure.out
[[ $status == 0 ]] || { echo "pure.exe exits with $status: some checks failed"; exit 1; }
grep -qx 'dirs ok' pure.out || { echo "pure.exe did not print dirs ok"; exit 1; }

# `getdents64` runs here over folders of the program's own.
rm -rf listing
cp -r "$here/std_windows_dirs/listing" listing
mkdir -p listing/os/windows/dirs listing/os/windows/paths
for module in consts error wide paths/pure dirs/pure dirs/dirents; do
    cp "$library/std/src/os/windows/$module.rt" "listing/os/windows/$module.rt"
done
(
    cd listing
    "$rattle" object --baseline --library-crates "$list" --crate-name app --output "$work/app.listing" "${deps[@]}" \
        --interface "$work/full.linux.interface" --codegen-interface "$work/full.linux.codegen-interface" main.rt
)
"$rattle" link --unproved --library-crates "$list" --crate-name app --output listing.exe app.listing "${objects[@]}"
chmod +x listing.exe
status=0
./listing.exe > listing.out || status=$?
[[ $status == 0 ]] || { echo "listing.exe exits with $status, the number of the check that failed"; cat listing.out; exit 1; }
grep -qx 'listing: 19 checks passed' listing.out || { echo "listing.exe did not run 19 checks"; cat listing.out; exit 1; }
echo "std: Linux is unchanged, the directory calls are bound, Windows compiles, the plain code runs"
