#!/usr/bin/env bash
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

# build.sh COMPILER LIBDIR OUT LINKER CHECK_RED_ZONE: links each program of src/ for Windows into OUT/NAME.exe, and reads each file back with check_mapped.py and check_red_zone.
# COMPILER is a `rattle` (or `bootstrap`) that makes the objects, LINKER is the program `link_windows` (`bazel build //compiler/cli/link_windows`,
# or with the bootstrap's `compile` and `link` steps on compiler/cli/link_windows), CHECK_RED_ZONE is the program `check_red_zone`, and LIBDIR holds the standard library that it built (core, os, access,
# heap, global, alloc and std, each with .object, .interface and .codegen-interface). Run the files on Windows with run.cmd.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
compiler=$(realpath "$1"); lib=$(realpath "$2"); out=$(realpath -m "$3"); linker=$(realpath "$4"); check_red_zone=$(realpath -s "$5")
libs=core,os,access,heap,global,alloc,std
options=(); for name in ${libs//,/ }; do options+=(--interface "$lib/$name.interface" --codegen-interface "$lib/$name.codegen-interface"); done
# The runtime's own 14 functions are in every program (`check_mapped.py` names them). `--uses` is the rest, what the
# code of the program reaches in `std`'s Windows layer, in any order: `println!` and the panic message use the
# console, a file, a pipe or a socket (so `ws2_32.dll` as well), `process::exit` uses `ExitProcess`, and the clock and
# the timers of `sleep` and `park_timeout` use the rest. `exit_code` prints nothing and imports no more than the runtime.
k=kernel32.dll!; w=ws2_32.dll!
printing=${k}GetConsoleMode,${k}WriteConsoleW,${k}GetFileType,${w}WSAGetLastError,${w}send,${w}sendto,${w}getsockopt
timing=${k}Sleep,${k}WaitForSingleObject,${k}QueryPerformanceCounter,${k}QueryPerformanceFrequency
timing=$timing,${k}GetSystemTimePreciseAsFileTime,${k}CreateWaitableTimerExW,${k}SetWaitableTimerEx
entry=4883e4f0
mkdir -p "$out"
for source in "$here"/src/*.rt; do
  name=$(basename "$source" .rt)
  "$compiler" object --library-crates $libs --crate-name app --output "$out/$name.object" --baseline "${options[@]}" "$source"
  # `stack_size` needs more stack than the default.
  stack=$((8 << 20)); extra=()
  if [ "$name" = stack_size ]; then stack=$((64 << 20)); extra=(--stack-size $stack); fi
  "$linker" link --unproved --target x86_64-windows "${extra[@]}" --library-crates $libs --crate-name app --output "$out/$name.exe" "$out/$name.object" "$lib"/*.object
  case $name in
    exit_code|main_threads) uses="";;
    exit_threads|memory|pingpong|threads) uses=$printing,${k}ExitProcess;;
    park_timeout) uses=$printing,$timing;;
    *) uses=$printing;;
  esac
  python3 -B "$here/check_mapped.py" "$out/$name.exe" --uses "$uses" --entry "$entry" --stack $stack
  "$check_red_zone" "$out/$name.exe"
  if [ "$name" = threads ]; then python3 -B "$here/check_shim.py" "$out/$name.exe"; fi
done

# A size is rounded up to a page, and to the smallest that a thread gets.
for sizes in "1 262144" "2000001 2002944"; do
  read -r asked stack <<< "$sizes"
  "$linker" link --unproved --target x86_64-windows --stack-size "$asked" --library-crates $libs --crate-name app --output "$out/small_stack.exe" "$out/hello.object" "$lib"/*.object
  python3 -B "$here/check_mapped.py" "$out/small_stack.exe" --stack "$stack"
done

# A section whose size is an exact multiple of 4,096 bytes gets a page of padding in the file and in memory, and the next section starts
# after that page, so its virtual size has to include it (Windows refuses a file with a hole between two sections). The size of `.rdata`
# grows by one byte for each byte of PAD, so the length at which its size in the file grows by a page is the one that makes it exact.
exact="$out/exact"; mkdir -p "$exact"
probe() {
  sed "s/@N@/$1/g" "$here/exact/main.rt.in" > "$exact/main.rt"
  "$compiler" object --library-crates $libs --crate-name app --output "$exact/main.object" --baseline "${options[@]}" "$exact/main.rt"
  "$linker" link --unproved --target x86_64-windows --library-crates $libs --crate-name app --output "$exact/main.exe" "$exact/main.object" "$lib"/*.object
  python3 -B "$here/check_mapped.py" --size .rdata "$exact/main.exe"
}
low=0 high=4096 base=$(probe 0)
[ "$(probe $high)" -gt "$base" ] || { echo "FAIL: 4,096 more bytes of constants did not add a page to .rdata"; exit 1; }
while [ $((high - low)) -gt 1 ]; do
  middle=$(((low + high) / 2))
  if [ "$(probe $middle)" -gt "$base" ]; then high=$middle; else low=$middle; fi
done
# At `high` the section has just grown by a page, so its size is a multiple of 4,096; one byte less is not.
[ "$(probe $low)" = "$base" ] && [ "$(probe $high)" = "$((base + 4096))" ] && [ "$(probe $((high + 1)))" = "$((base + 4096))" ] ||
  { echo "FAIL: no length of PAD makes .rdata exactly full"; exit 1; }
probe $high > /dev/null
cp "$exact/main.exe" "$out/exact.exe"
python3 -B "$here/check_mapped.py" "$out/exact.exe" --uses "$printing" --entry "$entry"
echo "OK   exact.exe: the constants are $base bytes, $((base / 4096)) pages exactly (PAD is $high bytes)"

# An `--image` has to be a DLL for x86-64 (`image/` links against one), so a program is refused. So is any other target, a link with no
# `--unproved`, and a step that is not a link. And the compiler's own `link` refuses the Windows target and names `link_windows`, which is the only program that does it.
refused() {
  local program=$1 message=$2; shift 2
  if "$program" "$@" 2> "$out/refused.stderr"; then
    echo "FAIL: should have been refused: $*"; exit 1
  fi
  grep -qF -- "$message" "$out/refused.stderr" || { echo "FAIL: wrong message for $*:"; cat "$out/refused.stderr"; exit 1; }
  echo "OK   refused: $*"
}
link_args=(link --library-crates $libs --crate-name app --output "$out/refused.exe")
refused "$linker" "is a PE file but not a DLL" "${link_args[@]}" --unproved --target x86_64-windows --image "$out/hello.exe" "$out/hello.object" "$lib"/*.object
refused "$linker" "unknown target \`x86_64-macos\`" "${link_args[@]}" --unproved --target x86_64-macos "$out/hello.object" "$lib"/*.object
refused "$linker" "needs \`--unproved\`" "${link_args[@]}" --target x86_64-windows "$out/hello.object" "$lib"/*.object
refused "$linker" "does one step" object --library-crates $libs --crate-name app --output "$out/refused.object" --baseline --target x86_64-windows "$here/src/hello.rt"
refused "$linker" "does one step" "${link_args[@]}" --unproved "$out/hello.object" "$lib"/*.object
refused "$compiler" "is done by the program \`link_windows\`" "${link_args[@]}" --unproved --target x86_64-windows "$out/hello.object" "$lib"/*.object

# The Windows loader refuses an image of 2 GiB or more (`MAX_IMAGE_BYTES` in `backend/windows/src/image.rt`), and says only "is not a
# valid Win32 application". So the linker refuses it, and says why. A static of zeros is nearly free in the file and counts in full in memory,
# which makes both programs small to write. The image also holds the program's tables (256 MiB with the default `--table-space`, measured:
# a program of 64 MiB of statics has an image of 320 MiB): `under` is 1500 MiB of statics and links, `over` is 2048 MiB and does not.
limit="$out/limit"; mkdir -p "$limit"
for name in under over; do
  "$compiler" object --library-crates $libs --crate-name app --output "$limit/$name.object" --baseline "${options[@]}" "$here/limit/$name.rt"
done
"$linker" link --unproved --target x86_64-windows --library-crates $libs --crate-name app --output "$limit/under.exe" "$limit/under.object" "$lib"/*.object
python3 -B "$here/check_mapped.py" "$limit/under.exe" --uses "$printing" --entry "$entry"
echo "OK   under.exe: 1500 MiB of statics link"
rm -f "$limit/over.exe"
refused "$linker" "takes 2 GiB or more of memory" link --unproved --target x86_64-windows --library-crates $libs --crate-name app --output "$limit/over.exe" "$limit/over.object" "$lib"/*.object
[ ! -e "$limit/over.exe" ] || { echo "FAIL: the refused link left a file"; exit 1; }
