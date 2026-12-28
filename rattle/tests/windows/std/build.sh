#!/usr/bin/env bash
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

# build.sh COMPILER LIBDIR OUT LINKER: links each program test of library/std/tests for Windows into OUT/exe/KEY.exe, where KEY is
# the program's folder and name (list.py). COMPILER, LIBDIR and LINKER are those of ../build.sh: a `rattle` (or `bootstrap`), the
# folder of the standard library that it built (core, os, access, heap, global, alloc and std, each with .object, .interface and
# .codegen-interface), and the program `link_windows`. OUT/manifest.json is list.py's, and OUT/cwd is the folder that the
# programs run in (the files that Bazel gives a test: the one folder that `ls` lists). run.ps1 runs the files on Windows, and
# compare.py compares what they did with what the tests say.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
tests=$here/../../../library/std/tests
compiler=$(realpath "$1"); lib=$(realpath "$2"); out=$(realpath -m "$3"); linker=$(realpath "$4")
libs=core,os,access,heap,global,alloc,std
options=(); for name in ${libs//,/ }; do options+=(--interface "$lib/$name.interface" --codegen-interface "$lib/$name.codegen-interface"); done
mkdir -p "$out/exe" "$out/cwd/library/std/tests/system/ls"
cp -r "$tests/system/ls/listed" "$out/cwd/library/std/tests/system/ls/"
python3 -B "$here/list.py" "$tests" > "$out/manifest.json"
failed=0
while IFS=' ' read -r key root table; do
  # `table_space` of the program's BUILD.bazel: the tables of generic code, which Linux maps without committing them.
  extra=(); [ "$table" = - ] || extra=(--table-space "$table")
  if "$compiler" object --library-crates $libs --crate-name app --output "$out/exe/$key.object" --baseline "${options[@]}" "$tests/$root" &&
    "$linker" link --unproved --target x86_64-windows "${extra[@]}" --library-crates $libs --crate-name app --output "$out/exe/$key.exe" "$out/exe/$key.object" "$lib"/*.object; then
    echo "OK   $key"
  else
    # run.ps1 runs every .exe it finds, including one left by a previous build.
    rm -f -- "$out/exe/$key.exe"
    echo "FAIL $key"; failed=1
  fi
  rm -f "$out/exe/$key.object"
done < <(python3 -B -c 'import json, sys
for p in json.load(open(sys.argv[1])):
    print(p["key"], p["folder"] + "/" + p["root"], p["table_space"] or "-")' "$out/manifest.json")
exit $failed
