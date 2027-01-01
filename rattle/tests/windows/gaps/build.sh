#!/usr/bin/env bash
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

# build.sh COMPILER LIBDIR OUT LINKER: links each program of src/ for Windows into OUT/NAME.exe. They test the calls of `std` that
# Windows did not have before `winstdgaps` (`File::try_clone`, `fs::copy`, and the Linux calls `open`, `stat`, `unlink`, `rename`,
# `renameat`, `dup`, `dup2`, `dup3`, `access`, `faccessat`, `faccessat2` of `std::os::linux`), and which thread is the main one. Run the files on Windows with run.cmd.
# COMPILER, LIBDIR and LINKER are those of ../std/build.sh.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
compiler=$(realpath "$1"); lib=$(realpath "$2"); out=$(realpath -m "$3"); linker=$(realpath "$4")
libs=core,os,access,heap,global,alloc,std
options=(); for name in ${libs//,/ }; do options+=(--interface "$lib/$name.interface" --codegen-interface "$lib/$name.codegen-interface"); done
mkdir -p "$out"
# A panic prints the path that its file was given by.
cd "$here"
for source in src/*.rt; do
  name=$(basename "$source" .rt)
  "$compiler" object --target x86_64-windows --library-crates $libs --crate-name app --output "$out/$name.object" --baseline "${options[@]}" "$source"
  "$linker" link --unproved --target x86_64-windows --library-crates $libs --crate-name app --output "$out/$name.exe" "$out/$name.object" "$lib"/*.object
  echo "OK   $name"
done
