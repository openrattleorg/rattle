#!/bin/bash
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

# Checks that a local shares the return slot of the call that fills it, even when the call's arguments take several
# steps. `check` keeps two such results of 408 bytes, so a compiler that copies them needs at least three slots at
# once. The program measures the stack that `check` uses, and gives 2 if that is too much. It also keeps the results
# borrowed across an early return and a later destructor, and gives 1 or another number if a value is wrong.
set -euo pipefail
work=$1
mkdir -p "$work"
cat > "$work/app.rt" <<'END'
use core::hint::black_box;

#[derive(Drop)]
struct Packet { bytes: [u8; 408] }

#[inline(never)]
fn packet(x: u8) -> Packet { Packet { bytes: [x; 408] } }

#[inline(never)]
fn read(bytes: &[u8; 408], i: usize) -> u8 { bytes[i] }

// Where the stack is, in a function that `main` and `check` call alike.
#[inline(never)]
fn depth() -> usize {
    let here = black_box(0u8);
    black_box(&here) as *const u8 as usize
}

#[inline(never)]
fn check(i: usize, inside: &mut usize) -> u8 {
    let seeds = [3u8, 7];
    let first = packet(seeds[i]);
    let second = packet(read(&first.bytes, i) + 1);
    *inside = depth();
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
    let outside = depth();
    let mut inside = 0;
    let sum = check(0, &mut inside) + check(1, &mut inside);
    if outside - inside >= 3 * 408 { return 2; }
    sum - 18
}
END
"$RATTLE" build --unproved -O3 --library-crates core --crate-name app --output "$work/app" \
    "core=$(dirname "$0")/../../library/core/src/lib.rt" "app=$work/app.rt,core"
chmod +x "$work/app"
"$work/app"
