// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! A `const fn` gives the same while compiling as at run time.

const fn squares() -> [u16; 6] {
    let (mut all, mut index) = ([0; 6], 0);
    while index < 6 {
        all[index] = (index * index) as u16;
        index += 1;
    }
    all
}

const fn mix(left: i64, right: i64) -> i64 {
    (-left << 3) / right % 7 - (right >> 1)
}

const fn percent(share: f32) -> u8 {
    (share * 100.0) as u8
}

const fn half(number: u32) -> u32 {
    assert!(number % 2 == 0, "it is odd");
    match number {
        0 => unreachable!(),
        _ => number / 2,
    }
}

const fn ratio(left: f32, right: f32) -> f32 {
    left / right
}

struct Options {
    name: Option<String>,
    width: u8,
}

const USUAL: Options = Options { name: None, width: 3 };
const WIDTHS: [u8; 9] = [USUAL.width; 9];
const UNDEFINED: f32 = ratio(0.0, 0.0);
const SQUARES: [u16; 6] = squares();
const MIXED: i64 = mix(11, 5);
const SHARES: (u8, u8) = (percent(0.25), percent(9.0));
const WIDENED: f64 = 0.5f32 as f64;
const NOTHING: Vec<u8> = Vec::new();
const _: () = assert!(half(8) == 4);

pub fn check() {
    assert!(SQUARES[5] == 25 && squares()[5] == 25);
    assert!(MIXED == -5 && mix(11, 5) == -5);
    assert!(SHARES.0 == 25 && SHARES.1 == 255);
    assert!(WIDENED == 0.5);
    assert!(WIDTHS[8] == 3 && UNDEFINED.to_bits() == 0x7fc0_0000);
    assert!(NOTHING.is_empty());
    assert!([0u8; half(6) as usize].len() == 3);
}
