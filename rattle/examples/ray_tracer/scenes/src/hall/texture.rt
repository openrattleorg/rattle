// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The hall's own noise.

use crate::tools::curves::floor;
use crate::tools::random::{scramble, smooth};
use crate::tools::vector::{V, askew, v};

const ROW: i64 = 100_003;
const SHEET: i64 = 10_000_000_019;

/// A hash from -1 to 1.
pub fn wobble(n: i64) -> f64 {
    (scramble(n) as i64 >> 40) as f64 / 8388608.0
}

pub fn jitter(n: i64) -> V {
    v(wobble(3 * n), wobble(3 * n + 1), wobble(3 * n + 2))
}

/// A number for the unit cube that p is in.
pub fn cell(p: V) -> i64 {
    floor(p.x) + ROW * floor(p.y) + SHEET * floor(p.z)
}

/// From -1 to 1.
pub fn noise(p: V) -> f64 {
    smooth(p, ROW, SHEET, |n| wobble(n))
}

/// Layers of noise, each finer and fainter than the last, and askew to it.
pub fn cloud(mut p: V, layers: u32) -> f64 {
    let (mut sum, mut weight) = (0.0, 0.7);
    for _ in 0..layers {
        p = askew(p);
        sum += weight * noise(p);
        (p, weight) = (p * 2.1, weight * 0.68);
    }
    sum
}
