#!/bin/bash
# Copyright 2026 Anthropic PBC
# SPDX-License-Identifier: Apache-2.0

# Tests the test runner, in the folder that it is given. It runs unproved programs, so it needs a sandbox.
set -eu
RATTLE=$(realpath -s "$RATTLE")
here=$(realpath -s "$(dirname "$0")")
mkdir -p "$1"
cd "$1"

below=(--interface core.rti --codegen-interface core.rtc --interface std.rti --codegen-interface std.rtc)

# library FOLDER NAME ROOT [OPTION]..: writes everything that a library ships.
library() {
  mkdir -p "$1"
  for step in interface:rti codegen-interface:rtc mir:rtm 'object --baseline:rto'; do
    $RATTLE ${step%:*} --crate-name "$2" --library-crates "$2" --output "$1/$2.${step#*:}" "${@:3}"
  done
}

test_list() {
  $RATTLE test-list --crate-name "$1" --output "$1.tests" "${below[@]}" "$2"
}

# harness CRATE ROOT
harness() {
  local tested=(--interface "$1.rti" --codegen-interface "$1.rtc")

  $RATTLE object --baseline --crate-name harness --output harness.rto "${below[@]}" "${tested[@]}" "$here/../../bazel/harness/$2.rt" &&
    $RATTLE link --unproved --crate-name harness --output "$1.$2.unproved" {core,os,access,heap,global,alloc,std,"$1",harness}.rto
}

run_tests() {
  test_list "$1" "$2" &&
    library . "$1" "$2" --tests "${below[@]}" &&
    harness "$1" plain &&
    harness "$1" with_io &&
    bash "$here/../../bazel/run_tests.sh" "$1".{plain,with_io}.unproved "$1.tests" 2 > "$1.txt"
}

lower=()
for crate in core os access heap global alloc std; do
  library . $crate "$here/../../library/$crate/src/lib.rt" "${lower[@]}"
  lower+=(--interface $crate.rti --codegen-interface $crate.rtc)
done

run_tests stack "$here/stack/src/lib.rt"
diff "$here/stack/report.txt" stack.txt

run_tests headers "$here/headers/src/lib.rt"

if run_tests endings "$here/endings/src/main.rt"; then exit 1; fi
diff "$here/endings/report.txt" endings.txt

if run_tests expectations "$here/expectations/src/lib.rt" 2> expectations.stderr; then exit 1; fi
diff "$here/expectations/report.txt" expectations.txt
sed -n "s|^\(thread '[^']*' \)\{0,1\}panicked at .*/src/||p" expectations.stderr | diff "$here/expectations/locations.txt" -

cp "$here/captures.rt" .
if test_list captures captures.rt 2> captures.stderr; then exit 1; fi
diff "$here/captures.stderr" captures.stderr

: > none.tests
if bash "$here/../../bazel/run_tests.sh" stack.{plain,with_io}.unproved none.tests > none.txt; then exit 1; fi

# The library is the same with its tests deleted, and with one edited.
awk -v RS= -v ORS='\n\n' '!/^ *#\[(test|cfg)/' "$here/stack/src/lib.rt" > deleted.rt
sed 's/check(left == 2/check(|| undefined);\n&/' "$here/stack/src/lib.rt" > edited.rt
library written stack "$here/stack/src/lib.rt" "${below[@]}"
for version in deleted edited; do
  if cmp -s "$here/stack/src/lib.rt" $version.rt; then exit 1; fi
  library $version stack $version.rt "${below[@]}"
  diff -r written $version
done
echo "the test runner works"
