#!/bin/bash
# Copyright 2026 Anthropic PBC
# SPDX-License-Identifier: Apache-2.0

# Fails if the library has an intrinsic that the reference lacks, or the reference has an intrinsic
# that the backend lacks. It compares only names. Of std's system calls the reference has
# just the few that the compiler makes: here, those that the specs of compiler/cli allow. Stage 1
# stops if it needs another, but only after hours.

set -euo pipefail
cd "$(dirname "$0")/../.."
lang=reference/src/Encoding/Lang.antt vectors=reference/src/Encoding/Vectors.antt
backend=bootstrap/backend/src allows=compiler/cli/specs/Allows.antt

intrinsics() {
  grep -RhoE --include='*.rt' '#\[intrinsic = "\w+' library/{alloc,core,os,std}/src | cut -d '"' -f 2 | sort -u
}

# The names in the lists after `calls_named`, which may go on over several lines.
system_calls() {
  tr '\n' ' ' < $allows | grep -oE 'calls_named[[:space:]]*\[[^]]*\]' | grep -oE '"\w+"' | tr -d '"' | sort -u
}

gaps() {
  for name in $(system_calls); do
    grep -q "\"$name\"" $lang || echo "$lang lacks the system call $name, which $allows allows"
  done
  # The reference defines uninit and stage itself.
  for name in $(intrinsics | grep -vxE 'uninit|stage'); do
    grep -q "\"$name\"" $lang $vectors || echo "$lang lacks $name"
  done
  for name in $(grep -oE '\bMir\.[a-z_0-9]+' $lang | cut -d . -f 2 | sort -u); do
    # The backend leaves these out, so stage 1 mustn't run them.
    [[ $name =~ ^(user_abort|heap_overflow|copy_sign|sqrt|to_whole)$ ]] && continue
    grep -rqw "$name" $backend || echo "$backend lacks $name"
  done
}

! gaps | grep . >&2
