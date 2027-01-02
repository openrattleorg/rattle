#!/bin/bash
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

# `object --whole-program --bodies FILE` makes one object of the crates it is given, while the crate of
# FILE keeps an object of its own. Checks that the two link into a program that runs, and that a crate
# whose object is missing is named.
set -euo pipefail

rattle=$(realpath -s "$RATTLE")
core=$(realpath -s "$(dirname "$0")/../../library/core/core")
mkdir -p "$1"
cd "$1"

cat > counting.rt << 'END'
#[derive(Drop)]
pub struct Counter { pub count: u8 }
#[inline(never)]
pub fn add(counter: &mut Counter, by: u8) { counter.count = counter.count.wrapping_add(by); }
#[inline(never)]
pub fn largest(numbers: &[u8]) -> Option<u8> { numbers.iter().copied().max() }
#[inline(never)]
pub fn is_never_called() -> u8 { 9 }
END
cat > app.rt << 'END'
fn main() -> u8 {
    let mut counter = counting::Counter { count: 30 };
    counting::add(&mut counter, 5);
    match counting::largest(&[3, 7, 5]) {
        Some(largest) => counter.count.wrapping_add(largest),
        None => 1,
    }
}
END

below=(--interface "$core.rti" --codegen-interface "$core.rtc")
"$rattle" interface --crate-name counting "${below[@]}" --output counting.rti --codegen-output counting.rtc counting.rt
"$rattle" bodies --crate-name counting "${below[@]}" --output counting.rtb counting.rt
"$rattle" bodies --crate-name app "${below[@]}" --interface counting.rti --codegen-interface counting.rtc \
    --output app.rtb app.rt

join=("$rattle" object -O3 --whole-program --crate-name app)
"${join[@]}" --output joined.rto --bodies "$core.rtb" app.rtb counting.rtb
"$rattle" link --unproved --crate-name app --output app "$core.rts" joined.rto
status=0
./app || status=$?
if [[ $status != 42 ]]; then
    echo "the program of a joined object exited with $status, expected 42"
    exit 1
fi

# The joined object still needs the object of the crate that it left out.
if "$rattle" link --unproved --crate-name app --output without joined.rto 2> without.log; then
    echo "a link without the object of core was accepted"
    exit 1
fi
if ! grep -qF '`app` depends on `core`, whose object is missing' without.log; then
    echo "the refusal does not name both crates:"
    cat without.log
    exit 1
fi

# Without `--bodies` for it, nothing says where its code is.
if "${join[@]}" --output alone.rto app.rtb counting.rtb 2> alone.log; then
    echo "an object that leaves out core without saying so was accepted"
    exit 1
fi
if ! grep -qF 'depends on `core`, whose object is missing' alone.log; then
    echo "the refusal does not say that core is missing:"
    cat alone.log
    exit 1
fi
