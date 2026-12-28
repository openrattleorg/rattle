#!/usr/bin/env bash
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

# build.sh COMPILER LIBDIR OUT LINKER: links each program of src/ for Windows into OUT/NAME.exe, reads each file back with
# check_mapped.py, and requires that each program of errors/ is refused with its message. These programs give Windows a
# function of their own to call (an `extern "win64"` function: a thread's start routine, the callback of an `Enum...`
# function), which needs the runtime's `_enter` and the three thread-slot functions that it calls (`TlsAlloc`,
# `TlsGetValue`, `TlsSetValue`). Run the files on Windows with run.cmd.
#
# COMPILER is a `rattle` (or `bootstrap`) that makes the objects, LINKER is the program `link_windows`. LIBDIR holds the standard
# library built for Windows (see `../imports/build.sh`).
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
compiler=$(realpath "$1"); lib=$(realpath "$2"); out=$(realpath -m "$3"); linker=$(realpath "$4")
checker=$here/../check_mapped.py
libs=core,os,access,heap,global,alloc,std
options=(); for name in ${libs//,/ }; do options+=(--interface "$lib/$name.interface" --codegen-interface "$lib/$name.codegen-interface"); done
mkdir -p "$out"

# The table: the runtime's 13 functions, then what the program calls in the order of the closed list (`check_mapped.py --uses`).
# The runtime adds `TlsAlloc`, `TlsGetValue` and `TlsSetValue` to a program that has callbacks, and to no other.
k=kernel32.dll!
printing=${k}GetConsoleMode,${k}WriteConsoleW,${k}GetFileType,ws2_32.dll!WSAGetLastError,ws2_32.dll!send,ws2_32.dll!sendto,ws2_32.dll!getsockopt
tls=${k}TlsAlloc,${k}TlsGetValue,${k}TlsSetValue
entry=4883e4f0
declare -A table=(
  [thread]="$printing,$tls,${k}ExitProcess,${k}WaitForSingleObject,${k}GetExitCodeThread,${k}EnumSystemLocalesEx"
  [nested]="$printing,$tls,${k}EnumSystemLocalesEx"
  [self_call]="$printing,$tls"
  [system]="$printing,$tls,${k}WaitForSingleObject,${k}GetExitCodeThread,${k}EnumSystemLocalesEx"
  [pointer]="$printing,$tls"
  [ctrl]="$tls,${k}Sleep,${k}WaitForSingleObject,${k}QueryPerformanceCounter,${k}QueryPerformanceFrequency,${k}CreateWaitableTimerExW,${k}SetWaitableTimerEx,${k}SetConsoleCtrlHandler,${k}GenerateConsoleCtrlEvent"
  [panic]="$printing,$tls,${k}WaitForSingleObject"
  [overflow]="$printing,$tls,${k}WaitForSingleObject"
  [overflow_small]="$printing,$tls,${k}WaitForSingleObject"
)

for source in "$here"/src/*.rt; do
  name=$(basename "$source" .rt)
  [ -n "${table[$name]+set}" ] || { echo "FAIL: build.sh has no table for $name"; exit 1; }
  # `extern "system"` is Microsoft's convention only if the crate is compiled for Windows.
  target=(); grep -q 'extern "system"' "$source" && target=(--target x86_64-windows)
  "$compiler" object --library-crates $libs --crate-name app --output "$out/$name.object" --baseline "${target[@]}" "${options[@]}" "$source"
  "$linker" link --unproved --target x86_64-windows --library-crates $libs --crate-name app --output "$out/$name.exe" "$out/$name.object" "$lib"/*.object
  python3 -B "$checker" "$out/$name.exe" --uses "${table[$name]}" --entry "$entry"
done

# A program that the link refuses, with the message that names the cause.
refused() {
  local message=$1 name=$2
  "$compiler" object --library-crates $libs --crate-name app --output "$out/$name.object" --baseline "${options[@]}" "$here/errors/$name.rt"
  if "$linker" link --unproved --target x86_64-windows --library-crates $libs --crate-name app --output "$out/$name.exe" "$out/$name.object" "$lib"/*.object 2> "$out/$name.stderr"; then
    echo "FAIL: the link of errors/$name.rt should have been refused"; exit 1
  fi
  grep -qF -- "$message" "$out/$name.stderr" || { echo "FAIL: wrong message for errors/$name.rt:"; cat "$out/$name.stderr"; exit 1; }
  [ ! -e "$out/$name.exe" ] || { echo "FAIL: a refused link left $name.exe"; exit 1; }
  echo "OK   refused: errors/$name.rt: $message"
}
refused "pointer to \`app::callback_c\` for Windows to call is made, and Windows calls only \`extern \"win64\"\` functions" callback_c
