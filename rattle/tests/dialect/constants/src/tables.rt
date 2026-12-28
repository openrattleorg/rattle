// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! A long constant is read where it lies, and a write to it goes to a copy.

const STEPS: [u8; 10] = [1, 2, 4, 7, 11, 16, 22, 29, 37, 40 + 6];
const LAST: u8 = STEPS[9];

fn step(index: usize) -> u8 {
    STEPS[index]
}

fn all() -> &'static [u8] {
    &STEPS
}

pub fn check() {
    STEPS[0] = 9;
    let mut own = STEPS;
    own[1] = 0;
    assert!(step(0) == 1 && step(1) == 2 && own[1] == 0);
    assert!(all().len() == 10 && LAST == 46);
}
