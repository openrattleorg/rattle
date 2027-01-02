#!/bin/bash
# Copyright 2026 Anthropic PBC
# SPDX-License-Identifier: Apache-2.0

# Edits what a proof was made from, after its step has ended. The next step has to notice.
source "$(dirname "$0")/steps.sh"
library=core

prove() {
  step "$@" "${logic[@]}" --checked-logic "$work/core.logic"
}

verdict() {
  prove verdict app --fuel 0 --no-fallback "$work/app.theorem"
}

# refused TEXT COMMAND...
refused() {
  fails "${@:2}" && grep -q "$1" "$work/errors" ||
    { echo "expected an error with: $1"; cat "$work/errors"; exit 1; }
}

step logic core "${logic[@]}"

# A spec's file may have any name.
echo 'fn main() -> u8 { 7 }' > "$work/app.rt"
echo '-- none' > "$work/specs.txt"
prove contracts app --antt "Lib.antt=$work/specs.txt" "$work/app.rt"
prove theorem app --contracts "$work/app.contracts" "$work/app.rt"
verdict
echo >> "$work/specs.txt"
refused 'out of date, since .*specs.txt' verdict

# A file may leave itself out.
echo 'macro_rules! declare { () => { mod part; }; } declare!(); fn main() -> u8 { 7 }' > "$work/app.rs"
echo '#![cfg(test)]' > "$work/part.rs"
prove theorem app "$work/app.rs"
verdict
echo 'pub fn now_in() {}' > "$work/part.rs"
refused 'out of date, since .*part.rs' verdict
rm "$work/part.rs"

# A module may have only one file.
echo 'mod part; fn main() -> u8 { part::get() }' > "$work/app.rt"
echo 'pub fn get() -> u8 { 7 }' > "$work/part.rt"
prove theorem app "$work/app.rt"
mkdir "$work/part"
for rival in part.rs part/mod.rs; do
  verdict
  touch "$work/$rival"
  refused "out of date, since .*$rival is a second file" verdict
  rm "$work/$rival"
done

# The files beside contracts go with them.
echo 'pub struct It { pub value: u8 } pub fn get() -> u8 { 7 }' > "$work/lib.rt"
prove contracts lib "$work/lib.rt"
for extension in records layouts; do cp "$work/lib.contracts.$extension" "$work/older.$extension"; done
echo 'pub struct It { pub value: u64 } pub fn get() -> u8 { 7 } pub fn more() {}' > "$work/lib.rt"
step interface lib "$work/lib.rt"
prove contracts lib "$work/lib.rt"
prove theorem lib --contracts "$work/lib.contracts" "$work/lib.rt"
prove typing lib --contracts "$work/lib.contracts" "$work/lib.theorem"

# with_older EXTENSION FILE COMMAND...
with_older() {
  cp "$work/lib.contracts.$1" "$work/newer"
  cp "$2" "$work/lib.contracts.$1"
  refused "lib.contracts.$1 wasn't made with" "${@:3}"
  mv "$work/newer" "$work/lib.contracts.$1"
}

with_older layouts "$work/older.layouts" prove typing lib --contracts "$work/lib.contracts" "$work/lib.theorem"
with_older records "$work/app.contracts.layouts" \
  prove theorem lib --contracts "$work/lib.contracts" "$work/lib.rt"
with_older below "$work/older.layouts" prove theorem lib --contracts "$work/lib.contracts" "$work/lib.rt"

# A tree is copied with its proof, whose paths are absolute. The copy's sources count, once they differ.
mkdir -p "$work/tree/src" "$work/tree/out"
echo 'mod part; fn main() -> u8 { part::get() }' > "$work/tree/src/app.rt"
echo 'pub fn get() -> u8 { 7 }' > "$work/tree/src/part.rt"
"$RATTLE" theorem --crate-name app --library-crates core --threads 8 --output "$work/tree/out/app.theorem" \
  "${logic[@]}" --checked-logic "$work/core.logic" "$work/tree/src/app.rt"

# verdict_in TREE
verdict_in() {
  "$RATTLE" verdict --crate-name app --library-crates core --threads 8 --output "$1/out/app.verdict" \
    "${logic[@]}" --checked-logic "$work/core.logic" --fuel 0 --no-fallback "$1/out/app.theorem"
}

cp -r "$work/tree" "$work/copy"
verdict_in "$work/copy"
echo 'pub fn get() -> u8 { 8 }' > "$work/copy/src/part.rt"
refused 'out of date, since it was made from .*tree/src/part.rt, and .*copy/src/part.rt' verdict_in "$work/copy"
verdict_in "$work/tree"
cp "$work/tree/src/part.rt" "$work/copy/src/part.rt"
touch "$work/copy/src/part.rs"
refused 'copy/src/part.rs is a second file' verdict_in "$work/copy"
rm "$work/copy/src/part.rs" "$work/copy/src/part.rt"
refused "copy/src/part.rt can't be read" verdict_in "$work/copy"

# A source that is there but can't be read is no absent one, even if no other source is there.
rm "$work/copy/src/app.rt"
mkdir "$work/copy/src/part.rt"
refused "copy/src/part.rt beside this copy of it can't be read" verdict_in "$work/copy"

# What a step makes from a copied proof rests on the copy's sources, and on a second file beside them.
cp -r "$work/tree" "$work/typed"
"$RATTLE" typing --crate-name app --library-crates core --threads 8 --output "$work/typed/out/app.theorem2" \
  "${logic[@]}" --checked-logic "$work/core.logic" "$work/typed/out/app.theorem"
mv "$work/typed/out/app.theorem2" "$work/typed/out/app.theorem"
verdict_in "$work/typed"
touch "$work/typed/src/part.rs"
refused 'typed/src/part.rs is a second file' verdict_in "$work/typed"
rm "$work/typed/src/part.rs"
echo 'pub fn get() -> u8 { 8 }' > "$work/typed/src/part.rt"
refused 'out of date, since .*typed/src/part.rt has changed' verdict_in "$work/typed"

# A relative path leads to the copy where a step runs in it, also if the copy is in the original's tree.
whole=()
for word in "${logic[@]}"; do
  case $word in
    --* | /* | *=/*) ;;
    *=*) word="${word%%=*}=$PWD/${word#*=}" ;;
    *) word="$PWD/$word" ;;
  esac
  whole+=("$word")
done
rattle=$(realpath "$RATTLE")

# in_folder FOLDER STEP ARGUMENT..., whose output is in the folder.
in_folder() {
  (cd "$1" && "$rattle" "$2" --crate-name app --library-crates core --threads 8 --output "app.$2" \
    "${whole[@]}" --checked-logic "$work/core.logic" "${@:3}")
}

mkdir "$work/outer"
echo 'fn main() -> u8 { 7 }' > "$work/outer/app.rt"
echo '-- none' > "$work/outer/specs.txt"
in_folder "$work/outer" contracts --antt "Lib.antt=$work/outer/specs.txt" app.rt
cp -r "$work/outer" "$work/inner"
mv "$work/inner" "$work/outer/inner"
in_folder "$work/outer/inner" theorem --contracts app.contracts app.rt
echo >> "$work/outer/inner/specs.txt"
refused 'inner/specs.txt beside this copy of it differs' \
  in_folder "$work/outer/inner" theorem --contracts app.contracts app.rt

# With no sources beside it, a proof still goes by those that it was made from.
mkdir -p "$work/alone/out"
cp "$work/tree/out/app.theorem" "$work/alone/out/"
verdict_in "$work/alone"
