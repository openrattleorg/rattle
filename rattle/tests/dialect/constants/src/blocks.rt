// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! `const { .. }`.

const fn triangle(rows: u8) -> u8 {
    rows * (rows + 1) / 2
}

fn kept() -> &'static u8 {
    &const { triangle(4) }
}

pub fn check() {
    const { assert!(triangle(3) == 6) };
    let own = &mut const { triangle(2) };
    *own += 1;

    let mut all: Vec<u8> = const { Vec::new() };
    all.push(*own);
    assert!(*kept() == 10 && all[0] == 4);

    let pointer: fn(u8) -> u8 = const { |it| it / 2 };
    let closure = const {
        let mask = triangle(2);
        move |it: u8| it & mask
    };
    assert!(pointer(4) == 2 && closure(6) == 2);
}
