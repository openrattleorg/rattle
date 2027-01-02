#!/bin/bash
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

# The planted bug for gdb.sh: the program's `.debug_frame` is renamed, so gdb cannot unwind from the
# code and a backtrace loses the callers. gdb.sh has to fail.
# If it passes, it does not check what it says it checks. Same inputs as gdb.sh.
set -euo pipefail
here=$(realpath -s "$(dirname "$0")")

# A build failure or a debugger that cannot start is not a lost caller.
PLANT_NO_FRAME='' bash "$here/gdb.sh" "$1"
if out=$(PLANT_NO_FRAME=1 bash "$here/gdb.sh" "$1" 2>&1); then
    echo "gdb.sh passes without .debug_frame, so it does not need it"
    exit 1
fi
printf '%s\n' "$out" > "$1.planted.log"
if ! grep -Eq '^missing: #[1-3] ' <<< "$out"; then
    echo "gdb.sh failed for a reason other than a missing caller:"
    echo "$out"
    exit 1
fi
echo "gdb_planted.sh ok: gdb.sh detects a missing caller without .debug_frame"
