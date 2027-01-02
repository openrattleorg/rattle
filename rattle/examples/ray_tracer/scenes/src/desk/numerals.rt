// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Roman numerals.

use crate::tools::curves::offset;
use crate::tools::vector::V;
use std::f64::consts::TAU;

const HOURS: [&str; 12] = [
    "XII", "I", "II", "III", "IIII", "V", "VI", "VII", "VIII", "IX", "X", "XI",
];

/// Whether there is ink at a place. The text is centered, and y runs from -1 up to 1.
fn inked(text: &str, x: f64, y: f64) -> bool {
    let width = |letter: u8| if letter == b'I' { 0.42 } else { 0.84 };
    let mut x = x + text.bytes().map(width).fold(0.0, |sum, it| sum + it) / 2.0;
    for letter in text.bytes() {
        if 0.0 <= x && x < width(letter) && y.abs() < 1.0 {
            // Each letter is a thick stroke, its thin reflection, and serifs.
            let slant = match letter {
                b'V' => 0.12 * (y + 1.0),
                b'X' => 0.24 * y,
                _ => 0.0
            };
            let x = x - width(letter) / 2.0;
            return (x + slant).abs() < 0.125 || (x - slant).abs() < 0.055 || y.abs() > 0.9;
        }
        x -= width(letter);
    }
    false
}

/// The twelve hours round a circle. Lengths are in half heights of a letter.
pub fn hours(turns: f64, reach: f64, y: f64) -> bool {
    let hour = 12.0 * turns + 3.0;
    let text = HOURS[hour.round() as usize % 12];
    inked(text, offset(hour, 1.0) / 12.0 * TAU * reach, y)
}

/// Even marks round a circle, each taking a share of its space.
pub fn ticks(turns: f64, count: f64, share: f64) -> bool {
    offset(turns * count, 1.0).abs() < share / 2.0
}
