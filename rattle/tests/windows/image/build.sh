#!/usr/bin/env bash
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

# build.sh COMPILER LIBDIR OUT LINKER: makes `image_test.dll` (mkdll.py), links each program of src/ against it with
# `--image`, reads each import table back (imports_of.py), and requires that each program of errors/ is refused with its message, and that
# each broken DLL of broken.py is refused. Run the files on Windows with run.cmd.
#
# COMPILER is a `rattle` (or `bootstrap`) that makes the objects, LINKER is the program `link_windows`. LIBDIR holds the standard library built for
# Windows (`--target x86_64-windows`): core, os, access, heap, global, alloc and std, each with .object, .interface and .codegen-interface, as for
# `../imports/build.sh`.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
compiler=$(realpath "$1"); lib=$(realpath "$2"); out=$(realpath -m "$3"); linker=$(realpath "$4")
libs=core,os,access,heap,global,alloc,std
options=(); for name in ${libs//,/ }; do options+=(--interface "$lib/$name.interface" --codegen-interface "$lib/$name.codegen-interface"); done
mkdir -p "$out"
dll=$out/image_test.dll
python3 -B "$here/mkdll.py" "$dll"

compile() { # NAME SOURCE
  "$compiler" object --library-crates $libs --crate-name app --output "$out/$1.object" --baseline "${options[@]}" "$2"
}
link() { # NAME OUTPUT [OPTION...]: links NAME.object with the standard library
  local name=$1 output=$2; shift 2
  "$linker" link --unproved --target x86_64-windows --library-crates $libs --crate-name app --output "$output" "$@" "$out/$name.object" "$lib"/*.object
}
runtime=api-ms-win-core-synch-l1-2-0.dll!WaitOnAddress,api-ms-win-core-synch-l1-2-0.dll!WakeByAddressSingle,api-ms-win-core-synch-l1-2-0.dll!WakeByAddressAll,kernel32.dll!TerminateProcess,kernel32.dll!GetStdHandle,kernel32.dll!WriteFile,kernel32.dll!VirtualAlloc,kernel32.dll!VirtualFree,kernel32.dll!SetErrorMode,kernel32.dll!CreateThread,kernel32.dll!CloseHandle,kernel32.dll!SwitchToThread,kernel32.dll!GetLastError,kernel32.dll!VirtualQuery

# What a program's table says: the runtime's 14 first, the DLL's functions last (in the order of their names, each once, and nowhere else),
# and the name of no folder.
declare -A dll_functions=(
  [calls]="image_add image_is_even image_low image_sum7"
  [tail]="image_tail"
  [names]="image_add"
  [unused]="image_add"
  [forward]="image_forward"
  [none]=""
  [order]="image_add"
)
for source in "$here"/src/*.rt; do
  name=$(basename "$source" .rt)
  [ -n "${dll_functions[$name]+set}" ] || { echo "FAIL: build.sh has no table for $name"; exit 1; }
  compile "$name" "$source"
  link "$name" "$out/$name.exe" --image "$dll"
  python3 -B "$here/imports_of.py" "$out/$name.exe" > "$out/$name.imports"
  [ "$(head -14 "$out/$name.imports" | paste -sd,)" = "$runtime" ] || { echo "FAIL: $name: the runtime's 14 are not first"; cat "$out/$name.imports"; exit 1; }
  wanted=$(for f in ${dll_functions[$name]}; do echo "image_test.dll!$f"; done)
  found=$(grep '^image_test.dll!' "$out/$name.imports" || true)
  [ "$found" = "$wanted" ] || { echo "FAIL: $name: the DLL's functions are not as wanted"; echo "$found"; exit 1; }
  # They are the last lines, so no other DLL follows.
  [ "$(tail -n "$(echo -n "$wanted" | grep -c .)" "$out/$name.imports" | grep -c '^image_test.dll!' || true)" = "$(echo -n "$wanted" | grep -c .)" ] || { echo "FAIL: $name: the DLL's functions are not last"; exit 1; }
  ! grep -qi '^[^!]*[/\\]' "$out/$name.imports" || { echo "FAIL: $name: a DLL name has a folder"; exit 1; }
  echo "OK   $name.exe: imports ${dll_functions[$name]:-nothing from the DLL}"
done
# The import descriptors: the DLL's is the last one, and there is none when the program calls nothing in it. `order` also imports
# from ws2_32.dll, which has to come before it.
python3 -B "$here/imports_of.py" --dlls "$out/order.exe" | paste -sd, | grep -qx 'api-ms-win-core-synch-l1-2-0.dll,kernel32.dll,ws2_32.dll,image_test.dll' ||
  { echo "FAIL: order: the DLLs are not api-ms-win-core-synch-l1-2-0.dll, kernel32.dll, ws2_32.dll and image_test.dll in that order"; python3 -B "$here/imports_of.py" --dlls "$out/order.exe"; exit 1; }
! python3 -B "$here/imports_of.py" --dlls "$out/none.exe" | grep -qx image_test.dll ||
  { echo "FAIL: none: the table holds a DLL that no call needs"; python3 -B "$here/imports_of.py" --dlls "$out/none.exe"; exit 1; }
echo "OK   the DLL's descriptor is last, and there is none for a program that calls nothing in it"
# `names` calls Windows' `GetLastError` (extern "win64") and the DLL has one too: it is imported once, from kernel32.dll.
[ "$(grep -c '!GetLastError$' "$out/names.imports")" = 1 ] && grep -q '^kernel32.dll!GetLastError$' "$out/names.imports" ||
  { echo "FAIL: GetLastError is not imported once from kernel32.dll"; exit 1; }

# The table is a function of the set of functions that the program uses: the objects in another order give the same table.
"$linker" link --unproved --target x86_64-windows --library-crates $libs --crate-name app --output "$out/calls-reversed.exe" --image "$dll" \
  $(ls "$lib"/*.object | sort -r) "$out/calls.object"
python3 -B "$here/imports_of.py" "$out/calls-reversed.exe" | cmp - "$out/calls.imports"
echo "OK   the table does not depend on the order of the objects"

# The DLL is named by its file's name, whatever folder it is in.
mkdir -p "$out/deep/er"
cp "$dll" "$out/deep/er/image_test.dll"
link calls "$out/calls-deep.exe" --image "$out/deep/er/image_test.dll"
python3 -B "$here/imports_of.py" "$out/calls-deep.exe" | cmp - "$out/calls.imports"
echo "OK   the import name has no folder"

# A program that the link refuses, with the message that names the cause.
refused() { # MESSAGE NAME [OPTION...]
  local message=$1 name=$2; shift 2
  if link "$name" "$out/$name.refused.exe" "$@" 2> "$out/$name.stderr"; then
    echo "FAIL: the link of $name should have been refused"; exit 1
  fi
  grep -qF -- "$message" "$out/$name.stderr" || { echo "FAIL: wrong message for $name:"; cat "$out/$name.stderr"; exit 1; }
  [ ! -e "$out/$name.refused.exe" ] || { echo "FAIL: a refused link left $name.refused.exe"; exit 1; }
  echo "OK   refused: $name: $message"
}
for source in "$here"/errors/*.rt; do compile "$(basename "$source" .rt)" "$source"; done
refused "image_test.dll lacks \`image_missing\`" missing --image "$dll"
refused "declares \`GetLastError\` with \`extern \"C\"\`" windows_name --image "$dll"
refused "imports \`image_add\` from Windows, which is not in the list" win64_not_widened --image "$dll"
# Without an `--image` nothing changes: a call in C's convention is refused.
refused "calls C code through \`image_add\`" calls
refused "calls C code through \`image_add\`" names
# A DLL that has the name of one of Windows' own files is not the one that Windows would load.
cp "$dll" "$out/kernel32.dll"; cp "$dll" "$out/API-MS-win-core-x.dll"
refused "Windows takes for one of its own files" calls --image "$out/kernel32.dll"
refused "Windows takes for one of its own files" calls --image "$out/API-MS-win-core-x.dll"
refused "isn't a valid DLL: it is not a PE file" calls --image "$out/calls.object"
refused "can't read $out/no-such.dll" calls --image "$out/no-such.dll"

# Broken DLLs, made from the good one: each is refused with a message and exit 1, none crashes the link.
python3 -B "$here/broken.py" "$dll" "$out/broken"
failures=0
for file in "$out"/broken/*.dll; do
  case=$(basename "$file" .dll)
  set +e
  link none "$out/broken.exe" --image "$file" > /dev/null 2> "$out/broken/$case.stderr"
  code=$?
  set -e
  expected=$(cat "${file%.dll}.expect")
  if [ "$code" != 1 ] || ! head -1 "$out/broken/$case.stderr" | grep -qF -- "$expected"; then
    echo "FAIL: broken/$case: exit $code, wanted 1 and \"$expected\":"; head -3 "$out/broken/$case.stderr"; failures=$((failures + 1))
  fi
done
[ "$failures" = 0 ] || exit 1
echo "OK   $(ls "$out"/broken/*.dll | wc -l) broken DLLs refused"
# And a good DLL with flipped bytes in its headers and tables: each answer is the link or a refusal, never anything else.
python3 -B "$here/fuzz.py" "$dll" "$out/none.object" "$lib" "$linker" "$out/fuzz" "${FUZZ_RUNS:-300}"
