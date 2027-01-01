#!/bin/bash
# Copyright 2026 Anthropic PBC
# SPDX-License-Identifier: Apache-2.0

# A theorem covers the files that only an expansion names, so an edit of one puts it out of date.
set -euo pipefail

work=$1
shift
logic=(--logic-hashes "$LOGIC_HASHES")
while (($#)); do
  logic+=(--logic "$1=$2")
  shift 2
done
mkdir -p "$work/top"

# step STEP ARGUMENT...
step() {
  "$RATTLE" "$1" --crate-name app --library-crates app --threads 8 --output "$work/app.$1" "${@:2}"
}

proving_step() {
  step "$@" "${logic[@]}" --checked-logic "$work/app.logic"
}

echo '#[lang = "prelude"] pub mod prelude {} mod top; fn main() -> u8 { top::get() }' > "$work/app.rt"
echo '#![conditional]
macro_rules! declare { ($name:ident $($rest:item)*) => { mod $name; $($rest)* }; }
declare!(named mod there;);
pub fn get() -> u8 { named::pass(there::SEVEN) }' > "$work/top.rt"
echo '#![conditional]
pub fn pass(value: u8) -> u8 { value }' > "$work/top/named.rt"
echo '#![conditional]
pub const SEVEN: u8 = 7;' > "$work/top/there.rt"

step logic "${logic[@]}"
proving_step contracts "$work/app.rt"
proving_step theorem "$work/app.rt" --contracts "$work/app.contracts"
proving_step verdict --fuel 0 --no-fallback "$work/app.theorem"

for file in top/named.rt top/there.rt; do
  cp "$work/$file" "$work/kept"
  echo '// edited' >> "$work/$file"
  if proving_step verdict --fuel 0 --no-fallback "$work/app.theorem" 2> "$work/errors" ||
    ! grep -qF "$file has changed" "$work/errors"; then
    echo "an edit of $file went unseen"
    cat "$work/errors"
    exit 1
  fi
  cp "$work/kept" "$work/$file"
done
