#!/bin/bash
# Copyright 2026 Anthropic PBC
# SPDX-License-Identifier: Apache-2.0

# Keep two borrowed call results live across argument evaluation and an early return.
set -euo pipefail
work=$1
mkdir -p "$work"
cat > "$work/app.rt" <<'END'
#[derive(Drop)]
struct Packet { bytes: [u8; 408] }

#[inline(never)]
fn packet(x: u8) -> Packet { Packet { bytes: [x; 408] } }

#[inline(never)]
fn read(bytes: &[u8; 408], i: usize) -> u8 { bytes[i] }

#[inline(never)]
fn check(i: usize) -> u8 {
    let seeds = [3u8, 7];
    let first = packet(seeds[i]);
    let second = packet(read(&first.bytes, i) + 1);
    if i == 0 { return read(&first.bytes, 407); }
    read(&first.bytes, 407) + read(&second.bytes, 0)
}

// A later destructor must still be able to read the earlier call result.
struct Guard<'a> {
    bytes: &'a [u8; 408],
    observed: &'a mut u8,
}

impl Drop for Guard<'_> {
    fn drop(&mut self) { *self.observed = read(self.bytes, 407); }
}

#[inline(never)]
fn guarded(x: u8, observed: &mut u8) {
    let first = packet(x);
    let _guard = Guard { bytes: &first.bytes, observed };
}

fn main() -> u8 {
    let mut observed = 0u8;
    guarded(42, &mut observed);
    if observed != 42 { return 1; }
    check(0) + check(1) - 18
}
END
"$RATTLE" build --unproved -O3 --library-crates core --crate-name app --output "$work/app" \
    "core=$(dirname "$0")/../../library/core/src/lib.rt" "app=$work/app.rt,core"
chmod +x "$work/app"
"$work/app"
