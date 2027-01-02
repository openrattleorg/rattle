#!/bin/bash
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
#
# compiler.sh: prints the folder of the Rattle compiler that builds stack/ (rattle.sh says what is in it).
#
# STACK_RATTLE names one. Without it this is the compiler that CI uses, .github/rattle-compiler.json: it is fetched once,
# with gh, into the cache of this user, and again when that file names another or when rattle-std.sh, which builds its
# standard library, changes. With neither there is no build: no other compiler stands in.
set -euo pipefail
cd "$(dirname "$0")"
package=${STACK_RATTLE:-}
if [ -z "$package" ]; then
  pin=../.github/rattle-compiler.json
  if [ ! -f "$pin" ]; then
    echo "compiler.sh: STACK_RATTLE names no Rattle compiler, and there is no $pin that says which one to fetch" >&2
    exit 1
  fi
  at=${XDG_CACHE_HOME:-$HOME/.cache}/open-rattle/compiler-$(cat "$pin" rattle-std.sh | cksum | cut -d' ' -f1)
  if [ ! -d "$at" ]; then
    mkdir -p "${at%/*}"
    # In a folder of its own, and then in one step to its place: two runs at once never share half a compiler.
    new=$(mktemp -d "$at.XXXXXX")
    trap 'rm -rf "$new"' EXIT
    python3 -B ../.github/scripts/rattle_compiler.py fetch "$new/fetched" >&2
    [ -d "$at" ] || mv "$new/fetched" "$at"
  fi
  package=$at/package
fi
if [ ! -x "$package/rattle" ] || [ ! -f "$package/std-unwind/std.rti" ]; then
  printf 'compiler.sh: %q is not a package of the Rattle compiler\n' "$package" >&2
  exit 2
fi
(cd "$package" && pwd)
