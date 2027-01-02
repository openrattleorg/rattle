#!/usr/bin/env bash
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

# check.sh COMPILER [OUT]: builds the pe crate, tests it and writes a hello.exe, then reads that file back.
#
# COMPILER is a `rattle` binary. It needs no Bazel and no proofs: the build is the compiler's `--unproved` one.
# OUT is a folder for what is built (default: a new one under $TMPDIR). The checkout is not written to.
# With ANTT set to an `antt` binary, it also checks specs/ and compares it with hello.exe and with the samples of sample/.
#
# One line for each step: `ok` or `FAIL`. The exit status is 0 only if every step passed.
# PE_CRATE names another copy of this crate's folder, which planted.sh uses for the bugs that it plants.
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd)
crate=$(cd "${PE_CRATE:-$here/..}" && pwd)
rattle=$(cd "$here/../../../.." && pwd)
[ -f "$rattle/bootstrap/steps.sh" ] || { echo "check.sh: $rattle is not the rattle/ folder" >&2; exit 2; }
[ $# -ge 1 ] && [ -x "$1" ] || { echo "usage: check.sh COMPILER [OUT]" >&2; exit 2; }
compiler=$(realpath "$1")
out=$(realpath -m "${2:-$(mktemp -d)}")
mkdir -p "$out/std" "$out/pe" "$out/sample" "$out/tests" "$out/spec_sample" "$out/check_image"
failed=0

pass() { printf 'ok    %s\n' "$1"; }
fail() { printf 'FAIL  %s\n' "$1"; failed=1; }

libs=core,os,access,heap,global,alloc,std
std_options=()
for name in ${libs//,/ }; do
  std_options+=(--interface "$out/std/$name.interface" --codegen-interface "$out/std/$name.codegen-interface")
done

# build FOLDER NAME ROOT [--tests] [DEPENDENCY]: the three steps that make a crate's object. DEPENDENCY is a built crate's path without extension.
build() {
  local folder=$1 name=$2 root=$3; shift 3
  local flags=() dependency=()
  while [ $# -gt 0 ]; do
    case $1 in --tests) flags+=(--tests) ;; *) dependency+=(--interface "$1.interface" --codegen-interface "$1.codegen-interface") ;; esac
    shift
  done
  local common=(--library-crates "$libs" --crate-name "$name" "${flags[@]}")
  "$compiler" interface "${common[@]}" --output "$folder/$name.interface" "${std_options[@]}" "${dependency[@]}" "$root" &&
  "$compiler" codegen-interface "${common[@]}" --output "$folder/$name.codegen-interface" "${std_options[@]}" "${dependency[@]}" "$root" &&
  "$compiler" object "${common[@]}" --output "$folder/$name.object" --baseline "${std_options[@]}" "${dependency[@]}" "$root"
}

# compare_spec ANTT CRATE ANTT_FOLDER OUT: antt accepts specs/, and the bytes that it defines are the ones in OUT: of
# hello.exe the headers, the import section, the relocation table and the debug directory; all of sample.exe; and all of
# the mapped headers and tables, with the numbers that go with them. A test on samples, not a proof. It runs in a
# subshell, which stops at the first failure.
compare_spec() (
  set -e
  antt=$1 crate=$2 lib=$3 out=$4
# The modules have the names that a build of the crate gives them: Rattle.pe.specs and its children.
project=$out/spec; mkdir -p "$project/src/pe/specs"; cd "$project"
cat > antt-project.json <<J
{"name": "Rattle", "mounts": {"std": "$lib/lib", "native": "$lib/lib/native"}, "native-extensions": ["nat"]}
J
echo "pub mod pe" > src/Lib.antt
echo "pub mod specs" > src/pe.antt
printf 'pub mod Sample\n' | cat - "$crate/specs/Lib.antt" > src/pe/specs.antt
for module in "$crate"/specs/*.antt; do
  [ "${module##*/}" = Lib.antt ] || cp "$module" src/pe/specs/
done
# hello.exe: .text 102 bytes, .rdata 45 (and then its debug directory), .idata 159, .data 8, no zeros after it, a
# relocation table of 24 bytes. The spec's debug directory has a hash of zeros: the file's build id is checked by the
# reader (check_image.rt), so it is zeroed here.
# The import directory table is 40 bytes, the address tables begin 72 bytes into .idata and are 32 bytes long,
# and the two places are at 0x2018 and 0x4000.
# The other samples have the inputs of sample/src/main.rt.
python3 -I - > src/pe/specs/Sample.antt <<'PY'
def name(text):
    return "(" + " ∷ ".join(str(b) for b in text.encode()) + " ∷ [])"
def dll(library, functions):
    return "record { name = %s; functions = %s ∷ [] }" % (name(library), " ∷ ".join(name(f) for f in functions))
def section(label, rva, memory, flags):
    return ("record { name = %s; rva = %d; memory = %d; offset = %d; raw = 4096; flags = %d }"
            % (name(label.ljust(8, "\0")), rva, memory, rva, flags))
print("""from Prim.Native.Nat use ℕ, ◌+◌
from Rattle.pe.specs use Sizes, debug_block, debug_file_offset, debug_offset, headers, relocation_table, rva
from Rattle.pe.specs.Image use image
from Rattle.pe.specs.Imports use
    Dll, address_offset, address_tables_at, directory_bytes, idata, slot, table_bytes, thunk_bytes
from Rattle.pe.specs.Mapped use
    Section, debug_at, relocations_at, slots_bytes, tables, headers as mapped-headers
from std.List use List, [], ◌∷◌
from native.List use replicate

sizes : Sizes
sizes = record { text = 102; rodata = 45; imports = 159; variables = 8; bss = 0; relocations = 24 }

first : Dll
first = %s

second : Dll
second = %s

hello_dlls : List Dll
hello_dlls = first ∷ []

sample_dlls : List Dll
sample_dlls = first ∷ second ∷ []

sections : List Section
sections = %s
  ∷ %s
  ∷ %s ∷ []
""" % (dll("kernel32.dll", ["GetStdHandle", "WriteFile", "ExitProcess"]), dll("user32.dll", ["MessageBoxA", "Beep"]),
       section(".text", 4096, 100, 0x60000020), section(".rdata", 8192, 4096, 0x40000040),
       section(".data", 12288, 10000, 0xc0000040)))
print("""pub hello_headers : List ℕ
hello_headers = headers sizes 0 (directory_bytes hello_dlls) (address_tables_at hello_dlls) (thunk_bytes hello_dlls)

pub hello_imports : List ℕ
hello_imports = idata (rva sizes 2) hello_dlls

pub hello_imports_size : List ℕ
hello_imports_size = table_bytes hello_dlls ∷ []

pub hello_relocations : List ℕ
hello_relocations = relocation_table (8216 ∷ 16384 ∷ [])

-- The debug directory ends .rdata: its entry and data, with a hash of zeros, and its place in the file.
pub hello_debug : List ℕ
hello_debug = debug_block (rva sizes 1 + debug_offset sizes + 28) (debug_file_offset sizes + 28) (replicate 32 0)

pub hello_debug_at : ℕ
hello_debug_at = debug_file_offset sizes

pub sample_image : List ℕ
sample_image =
  image sample_dlls 1 (195 ∷ 204 ∷ 204 ∷ []) (1 ∷ 2 ∷ 3 ∷ 4 ∷ 5 ∷ []) (replicate 8 9) 5000 (16384 ∷ [])
    (replicate 32 0)

pub mapped_headers : List ℕ
mapped_headers = mapped-headers sections 4112 28672 sample_dlls 24576 (relocations_at sample_dlls) 3145728

pub mapped_tables : List ℕ
mapped_tables = tables 24576 sample_dlls

-- Layout::import is the address of .idata, 0x3000 in the sample, and the entry's offset in it.
pub mapped_numbers : List ℕ
mapped_numbers =
  slots_bytes sample_dlls ∷ relocations_at sample_dlls ∷ debug_at sample_dlls
  ∷ slot sample_dlls 0 0 ∷ (12288 + address_offset sample_dlls 0 0)
  ∷ slot sample_dlls 0 2 ∷ (12288 + address_offset sample_dlls 0 2)
  ∷ slot sample_dlls 1 0 ∷ (12288 + address_offset sample_dlls 1 0)
  ∷ slot sample_dlls 1 1 ∷ (12288 + address_offset sample_dlls 1 1)
  ∷ []""")
PY
"$antt" check src > check.log 2>&1 || { cat check.log; echo "antt refused specs/"; exit 1; }
for value in hello_headers hello_imports hello_imports_size hello_relocations hello_debug hello_debug_at \
  sample_image mapped_headers mapped_tables mapped_numbers; do
  "$antt" nf src/pe/specs/Sample.antt "$value" > "$value.txt"
done
python3 -I - "$out" <<'PY'
import re, sys
out = sys.argv[1]
read = lambda f: open(out + "/" + f, "rb").read()
nums = lambda f: [int(x) for x in re.findall(r"\d+", open(f + ".txt").read())]
def differ(what, spec, file):
    if bytes(spec) == file: return
    at = [i for i in range(min(len(spec), len(file))) if spec[i] != file[i]][:6]
    print("spec and file differ in %s: %d and %d bytes, at %s" % (what, len(spec), len(file), at)); sys.exit(1)

d = bytearray(read("hello.exe"))
h, r, g, g_at = nums("hello_headers"), nums("hello_relocations"), nums("hello_debug"), nums("hello_debug_at")[0]
i, i_size = nums("hello_imports"), nums("hello_imports_size")[0]
d[g_at + 32:g_at + 64] = bytes(32); d = bytes(d)
differ("the debug directory of hello.exe", g, d[g_at:g_at + len(g)])
differ("the headers of hello.exe", h, d[:len(h)])
# The sections follow the headers, each 512 bytes here: .text, .rdata, .idata, .data, .reloc.
differ("the import section of hello.exe", i, d[len(h) + 0x200 * 2:][:i_size])
differ("the relocation table of hello.exe", r, d[len(h) + 0x200 * 4:][:len(r)])

s = bytearray(read("spec_sample/sample.exe"))
spec = nums("sample_image")
# The build id is the only thing that is not the specification's: the 32 bytes after the length word 32.
entry = s.find((16).to_bytes(4, "little") + (36).to_bytes(4, "little")) - 12
s[entry + 32:entry + 64] = bytes(32)
differ("sample.exe", spec, bytes(s))

m = read("spec_sample/mapped.bin")
mh, mt = nums("mapped_headers"), nums("mapped_tables")
differ("the mapped headers", mh, m[:4096])
differ("the mapped tables", mt, m[4096:])
written = [int(x) for x in open(out + "/spec_sample/mapped.txt").read().split()]
if nums("mapped_numbers") != written:
    print("spec and code differ in the mapped numbers:", nums("mapped_numbers"), written); sys.exit(1)
print("accepted; equals hello.exe (headers %d, imports %d, relocations %d, debug %d bytes), sample.exe (%d), "
      "mapped headers (%d) and tables (%d) and %d numbers; build ids zeroed"
      % (len(h), len(i), len(r), len(g), len(spec), len(mh), len(mt), len(written)))
PY
)

# 1. The standard library, with the compiler's own `compile` function.
if ( cd "$rattle" && source bootstrap/steps.sh && set +u && compile "$compiler" "$out/std" library/std ) > "$out/std.log" 2>&1; then
  pass "standard library built"
else
  fail "standard library did not build ($out/std.log)"; tail -5 "$out/std.log" >&2; exit 1
fi

# 2. The crate with the one below it (the hash), the program that writes hello.exe, and the reader.
if build "$out/pe" pe_hash "$crate/pe_hash/src/lib.rt" > "$out/pe.log" 2>&1 &&
   build "$out/pe" pe "$crate/src/lib.rt" "$out/pe/pe_hash" >> "$out/pe.log" 2>&1 &&
   build "$out/pe" pe_hello "$crate/hello/src/main.rt" "$out/pe/pe" >> "$out/pe.log" 2>&1 &&
   build "$out/sample" pe_sample "$crate/sample/src/main.rt" "$out/pe/pe" >> "$out/pe.log" 2>&1 &&
   build "$out/check_image" check_image "$here/check_image.rt" >> "$out/pe.log" 2>&1 &&
   # Each crate's object, and the standard library's.
   "$compiler" link --unproved --library-crates "$libs" --crate-name pe_hello --output "$out/write_hello" "$out"/pe/*.object "$out"/std/*.object >> "$out/pe.log" 2>&1 &&
   "$compiler" link --unproved --library-crates "$libs" --crate-name pe_sample --output "$out/write_sample" "$out/pe/pe.object" "$out/pe/pe_hash.object" "$out"/sample/*.object "$out"/std/*.object >> "$out/pe.log" 2>&1 &&
   "$compiler" link --unproved --library-crates "$libs" --crate-name check_image --output "$out/check_image/check_image" "$out/check_image/check_image.object" "$out"/std/*.object >> "$out/pe.log" 2>&1; then
  pass "pe, the hello writer and the sample writer built"
else
  fail "pe or a writer did not build ($out/pe.log)"; tail -5 "$out/pe.log" >&2; exit 1
fi

# 3. The crate's #[test]s, each in a process of its own, as rattle_test runs them.
harness="$out/tests/harness-src"
mkdir -p "$harness"; cp "$rattle/bazel/harness/plain.rt" "$rattle/bazel/harness/protocol.rt" "$harness/"
if build "$out/tests" pe "$crate/src/lib.rt" --tests "$out/pe/pe_hash" > "$out/tests.log" 2>&1 &&
   "$compiler" test-list --tests --library-crates "$libs" --crate-name pe --output "$out/tests/pe.tests" "${std_options[@]}" --interface "$out/pe/pe_hash.interface" "$crate/src/lib.rt" >> "$out/tests.log" 2>&1 &&
   build "$out/tests" pe_harness "$harness/plain.rt" "$out/tests/pe" >> "$out/tests.log" 2>&1 &&
   "$compiler" link --unproved --library-crates "$libs" --crate-name pe_harness --output "$out/tests/harness" "$out"/tests/*.object "$out/pe/pe_hash.object" "$out"/std/*.object >> "$out/tests.log" 2>&1; then
  total=0; bad=()
  while read -r id name; do
    total=$((total + 1))
    timeout 60 "$out/tests/harness" "$id" > /dev/null 2>&1
    [ $? = 50 ] || bad+=("$name")
  done < "$out/tests/pe.tests"
  if [ ${#bad[@]} = 0 ] && [ $total -gt 0 ]; then pass "tests: $total passed"; else fail "tests: ${#bad[@]} of $total failed: ${bad[*]}"; fi
else
  fail "tests did not build ($out/tests.log)"; tail -5 "$out/tests.log" >&2
fi

# 4. hello.exe, and a second reader of it.
if "$out/write_hello" "$out/hello.exe" > "$out/hello.log" 2>&1; then
  pass "hello.exe written ($(stat -c %s "$out/hello.exe") bytes, sha256 $(sha256sum "$out/hello.exe" | cut -c1-16))"
  if verdict=$("$out/check_image/check_image" "$out/hello.exe" 2>&1); then pass "reader: ${verdict%% sections*}"; else fail "reader: ${verdict#FAIL: }"; fi
else
  fail "write_hello did not run ($out/hello.log)"; exit 1
fi

# 4b. The same input gives the same bytes, build id included: the writer runs again and the files are compared.
if "$out/write_hello" "$out/hello2.exe" > "$out/hello2.log" 2>&1 && cmp -s "$out/hello.exe" "$out/hello2.exe"; then
  pass "hello.exe is the same on a second run"
else
  fail "hello.exe differs on a second run ($out/hello2.log)"
fi

# 5. The spec in AnTT: accepted, and equal to what is written on these samples.
if [ -n "${ANTT:-}" ]; then
  if ! "$out/write_sample" "$out/spec_sample" > "$out/spec.log" 2>&1; then
    fail "spec: write_sample did not run ($out/spec.log)"
  elif compare_spec "$(realpath "$ANTT")" "$crate" "$rattle/../antt" "$out" > "$out/spec.log" 2>&1; then
    pass "spec: $(tail -1 "$out/spec.log")"
  else
    fail "spec: $(tail -1 "$out/spec.log")"
  fi
else
  echo "skip  spec: set ANTT to an antt binary to check specs/"
fi
exit $failed
