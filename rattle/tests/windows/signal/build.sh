#!/usr/bin/env bash
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

# build.sh COMPILER LIBDIR OUT LINKER: links each program of src/ for Windows into OUT/NAME.exe and reads each file back with
# check_mapped.py. These programs use `std::signal`, whose handler is a function of `std` that Windows calls
# (`SetConsoleCtrlHandler`), so they need the runtime's `_enter` and the three thread-slot functions that it calls
# (`TlsAlloc`, `TlsGetValue`, `TlsSetValue`). Run the files on Windows with run.cmd.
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

# The table: the runtime's 14 functions, then what the program calls in the order of the closed list (`check_mapped.py --uses`).
k=kernel32.dll!
tls=${k}TlsAlloc,${k}TlsGetValue,${k}TlsSetValue
sleeping=${k}Sleep,${k}WaitForSingleObject,${k}QueryPerformanceCounter,${k}QueryPerformanceFrequency,${k}CreateWaitableTimerExW,${k}SetWaitableTimerEx
signals=${k}SetConsoleCtrlHandler,${k}GenerateConsoleCtrlEvent
# `std::process::exit`, which the watchdog of quit.rt calls, flushes the standard streams: that reaches the console and Winsock.
exiting=${k}ExitProcess
printing=${k}GetConsoleMode,${k}WriteConsoleW,${k}GetFileType
sockets=ws2_32.dll!WSAGetLastError,ws2_32.dll!send,ws2_32.dll!sendto,ws2_32.dll!getsockopt
entry=4883e4f0
declare -A table=(
  [quit]="$exiting,$sleeping,$printing,$tls,$signals,$sockets"
  [unsubscribed]="$tls,$sleeping,$signals"
)

for source in "$here"/src/*.rt; do
  name=$(basename "$source" .rt)
  [ -n "${table[$name]+set}" ] || { echo "FAIL: build.sh has no table for $name"; exit 1; }
  "$compiler" object --library-crates $libs --crate-name app --output "$out/$name.object" --baseline "${options[@]}" "$source"
  "$linker" link --unproved --target x86_64-windows --library-crates $libs --crate-name app --output "$out/$name.exe" "$out/$name.object" "$lib"/*.object
  python3 -B "$checker" "$out/$name.exe" --uses "${table[$name]}" --entry "$entry"
done
