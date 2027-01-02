#!/usr/bin/env bash
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

# planted.sh COMPILER [NAME...]: plants bugs that a real change could make, each in a copy of the crate, and requires that check.sh
# fails for it. A bug is caught only if the crate still builds, the tests that fail are exactly the ones named here, and the second
# reader names the rule that is named here. A bug of the second list, spec_bugs, is caught by the comparison with specs/ instead:
# the crate still builds and check.sh says that the named part differs. Those need ANTT (see check.sh), and are skipped
# without it. With NAMEs, only those bugs are planted. The checkout is never written to. Exit 0 only if all that are
# planted are caught.
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd)
crate=$(cd "$here/.." && pwd)
[ $# -ge 1 ] && [ -x "$1" ] || { echo "usage: planted.sh COMPILER [NAME...]" >&2; exit 2; }
compiler=$1; shift
only=" $* "
work=$(mktemp -d)

# name | file | exact text | replacement | tests that must fail | rule that the reader must name
# (A rule that is empty means that the reader does not get to run: `seal` refuses the file, every test that writes an image fails,
# and so does `write_hello`.)
bugs=(
  "image-size|src/headers.rt|layout.image_size() as u32, layout.headers_size() as u32|layout.image_size() as u32 - 0x1000, layout.headers_size() as u32|pe::tests::optional_header_fields pe::tests::nothing_to_import_or_relocate|SizeOfImage is the end of the last section"
  "import-name|src/imports.rt|put_u64s(&mut out, &[section_rva + entry]);|put_u64s(&mut out, &[section_rva + entry + 1]);|pe::tests::imports_by_name|hint/name entries are 2-aligned"
  "repro-type|src/format.rt|pub const DEBUG_TYPE_REPRO: u32 = 16;|pub const DEBUG_TYPE_REPRO: u32 = 2;|pe::tests::debug_directory_has_one_repro_entry pe::tests::build_id_is_the_hash_of_the_file_with_its_own_bytes_zero pe::tests::build_id_is_the_same_for_the_same_input_and_changes_with_any_byte pe::tests::a_program_without_data_or_imports_has_a_build_id_too pe::tests::build_id_changes_with_a_byte_before_the_multiplier_of_fold_hasher pe::tests::mapped_tables_hold_the_debug_directory_and_seal_gives_it_the_hash|debug entry type is 16"
  "length-word|src/headers.rt|put_u32s(out, &[BUILD_ID_BYTES as u32]);|put_u32s(out, &[BUILD_ID_BYTES as u32 - 4]);|pe::tests::debug_directory_has_one_repro_entry pe::tests::build_id_is_the_hash_of_the_file_with_its_own_bytes_zero pe::tests::build_id_is_the_same_for_the_same_input_and_changes_with_any_byte pe::tests::a_program_without_data_or_imports_has_a_build_id_too pe::tests::build_id_changes_with_a_byte_before_the_multiplier_of_fold_hasher pe::tests::mapped_tables_hold_the_debug_directory_and_seal_gives_it_the_hash|debug data length word is the hash length"
  "hash-bytes|pe_hash/src/lib.rt|let hash = hash(file);|let hash = hash(&file[1..]);|pe::tests::build_id_is_the_hash_of_the_file_with_its_own_bytes_zero pe::tests::mapped_tables_hold_the_debug_directory_and_seal_gives_it_the_hash|build id is the SHA-256 of the file with its own bytes zero"
  "hash-step|pe_hash/src/lib.rt|e.rotate_right(25)|e.rotate_right(24)|pe::tests::sha256_is_what_others_compute|build id is the SHA-256 of the file with its own bytes zero"
  "directory-size|src/headers.rt|(debug as u32, DEBUG_ENTRY_BYTES as u32);|(debug as u32, DEBUG_BYTES as u32);|pe::tests::dos_header_and_signature pe::tests::coff_header pe::tests::optional_header_fields pe::tests::section_table pe::tests::imports_by_name pe::tests::relocation_blocks pe::tests::relocation_blocks_of_one_page pe::tests::nothing_to_import_or_relocate pe::tests::same_input_same_bytes pe::tests::contents_are_where_the_table_says pe::tests::debug_directory_has_one_repro_entry pe::tests::build_id_is_the_hash_of_the_file_with_its_own_bytes_zero pe::tests::build_id_is_the_same_for_the_same_input_and_changes_with_any_byte pe::tests::sealing_twice_changes_nothing pe::tests::a_program_without_data_or_imports_has_a_build_id_too pe::tests::build_id_changes_with_a_byte_before_the_multiplier_of_fold_hasher|"
  "data-address|src/headers.rt|DEBUG_DATA_BYTES as u32, data as u32, 0]|DEBUG_DATA_BYTES as u32, data as u32 + 4, 0]|pe::tests::debug_directory_has_one_repro_entry pe::tests::build_id_is_the_hash_of_the_file_with_its_own_bytes_zero pe::tests::build_id_is_the_same_for_the_same_input_and_changes_with_any_byte pe::tests::a_program_without_data_or_imports_has_a_build_id_too pe::tests::build_id_changes_with_a_byte_before_the_multiplier_of_fold_hasher pe::tests::mapped_tables_hold_the_debug_directory_and_seal_gives_it_the_hash|address and pointer name the same bytes"
  "data-pointer|src/build_id.rt|((data >> (8 * index)) & 0xff) as u8;|(((data + 1) >> (8 * index)) & 0xff) as u8;|pe::tests::debug_directory_has_one_repro_entry pe::tests::build_id_is_the_hash_of_the_file_with_its_own_bytes_zero pe::tests::build_id_is_the_same_for_the_same_input_and_changes_with_any_byte pe::tests::a_program_without_data_or_imports_has_a_build_id_too pe::tests::build_id_changes_with_a_byte_before_the_multiplier_of_fold_hasher pe::tests::mapped_tables_hold_the_debug_directory_and_seal_gives_it_the_hash|address and pointer name the same bytes"
  "unsealed|src/lib.rt|    seal(&mut file);|    // (no seal)|pe::tests::debug_directory_has_one_repro_entry pe::tests::build_id_is_the_hash_of_the_file_with_its_own_bytes_zero pe::tests::build_id_is_the_same_for_the_same_input_and_changes_with_any_byte pe::tests::sealing_twice_changes_nothing pe::tests::a_program_without_data_or_imports_has_a_build_id_too pe::tests::build_id_changes_with_a_byte_before_the_multiplier_of_fold_hasher|address and pointer name the same bytes"
  "outside-section|src/headers.rt|let debug = layout.rva(Part::Rodata) + layout.debug_offset();|let debug = layout.debug_offset();|pe::tests::dos_header_and_signature pe::tests::coff_header pe::tests::optional_header_fields pe::tests::section_table pe::tests::imports_by_name pe::tests::relocation_blocks pe::tests::relocation_blocks_of_one_page pe::tests::nothing_to_import_or_relocate pe::tests::same_input_same_bytes pe::tests::contents_are_where_the_table_says pe::tests::debug_directory_has_one_repro_entry pe::tests::build_id_is_the_hash_of_the_file_with_its_own_bytes_zero pe::tests::build_id_is_the_same_for_the_same_input_and_changes_with_any_byte pe::tests::sealing_twice_changes_nothing pe::tests::a_program_without_data_or_imports_has_a_build_id_too pe::tests::build_id_changes_with_a_byte_before_the_multiplier_of_fold_hasher|"
  "missing-block|src/relocations.rt|while start < places.len() {|while start + 1 < places.len() {|pe::tests::relocation_blocks|is not in .reloc"
)

# name | file | exact text | replacement | what check.sh's spec line has to say
# The import hint is also seen by a test; the two mapped ones are seen by the comparison only.
spec_bugs=(
  "spec-import-hint|src/imports.rt|put_u16s(&mut out, &[0]);|put_u16s(&mut out, &[1]);|differ in the import section of hello.exe"
  "spec-mapped-table|src/mapped.rt|&[REL_BASED_ABSOLUTE << 12, 0]);|&[REL_BASED_ABSOLUTE << 12, 1]);|differ in the mapped tables"
  "spec-mapped-header|src/mapped.rt|put_u32s(&mut out, &[0, image_size as u32, PAGE_BYTES as u32, 0]);|put_u32s(&mut out, &[0, image_size as u32, PAGE_BYTES as u32, 1]);|differ in the mapped headers"
)

wanted() { [ "$only" = "  " ] || [[ $only == *" $1 "* ]]; }

# plant NAME FILE FROM TO: a copy of the crate in $copy with the one text replaced.
plant() {
  copy="$work/$1"; mkdir -p "$copy"; cp -r "$crate/." "$copy/"
  python3 -I - "$copy/$2" "$3" "$4" <<'PY' || { echo "FAIL  $1: the text to replace is not in $2 exactly once"; return 1; }
import sys
path, old, new = sys.argv[1:]
text = open(path, encoding="utf-8").read()
if text.count(old) != 1: sys.exit(1)
open(path, "w", encoding="utf-8", newline="\n").write(text.replace(old, new))
PY
}

caught=0
planted=0
for bug in "${bugs[@]}"; do
  IFS='|' read -r name file from to tests rule <<< "$bug"
  wanted "$name" || continue
  planted=$((planted + 1))
  plant "$name" "$file" "$from" "$to" || continue
  report=$(PE_CRATE="$copy" bash "$here/check.sh" "$compiler" "$work/$name-out" 2>&1); status=$?
  failing=$(sed -n 's/^FAIL  tests: [0-9]* of [0-9]* failed: //p' <<< "$report")
  reader=$(sed -n 's/^FAIL  reader: //p' <<< "$report")
  if [ $status != 0 ] && ! grep -q "did not build" <<< "$report" && [ "$(tr ' ' '\n' <<< "$failing" | sort | tr '\n' ' ')" = "$(tr ' ' '\n' <<< "$tests" | sort | tr '\n' ' ')" ] && [[ $reader == *"$rule"* ]]; then
    echo "caught  $name: tests failed: $failing; reader: $reader"
    caught=$((caught + 1))
  else
    echo "MISSED  $name (status $status); wanted tests [$tests] and reader rule [$rule]; got:"; sed 's/^/        /' <<< "$report"
  fi
done
for bug in "${spec_bugs[@]}"; do
  IFS='|' read -r name file from to rule <<< "$bug"
  wanted "$name" || continue
  if [ -z "${ANTT:-}" ]; then echo "skip  $name: set ANTT to compare with specs/"; continue; fi
  planted=$((planted + 1))
  plant "$name" "$file" "$from" "$to" || continue
  report=$(PE_CRATE="$copy" bash "$here/check.sh" "$compiler" "$work/$name-out" 2>&1); status=$?
  spec=$(sed -n 's/^FAIL  spec: //p' <<< "$report")
  if [ $status != 0 ] && ! grep -q "did not build" <<< "$report" && [[ $spec == *"$rule"* ]]; then
    echo "caught  $name: spec: $spec"
    grep -E '^(ok  |FAIL)  (tests|reader)' <<< "$report" | cut -c1-60 | sed 's/^/        /'
    caught=$((caught + 1))
  else
    echo "MISSED  $name (status $status); wanted a spec line with [$rule]; got:"; sed 's/^/        /' <<< "$report"
  fi
done
rm -rf "$work"
echo "$caught of $planted planted bugs caught"
[ $planted -gt 0 ] && [ $caught = $planted ]
