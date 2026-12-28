// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Ramps, repeats and splines.

use crate::tools::vector::V;

/// From the start, and short of the end.
pub fn steps(from: f64, to: f64, step: f64) -> Vec<f64> {
    let count = ((to - from) / step).ceil() as i64;
    (0..count).map(|i| from + step * i as f64).collect()
}

pub fn hypot(a: f64, b: f64) -> f64 {
    (a * a + b * b).sqrt()
}

/// Quicker than the method, and right above minus a million.
pub fn floor(x: f64) -> i64 {
    (x + 1e6) as i64 - 1_000_000
}

/// How far x is past the last multiple of the period.
pub fn wrap(x: f64, period: f64) -> f64 {
    x - period * (x / period).floor()
}

/// The signed distance from the nearest multiple of the period.
pub fn offset(x: f64, period: f64) -> f64 {
    x - period * floor(x / period + 0.5) as f64
}

pub fn zigzag(x: f64, period: f64) -> f64 {
    offset(x, period).abs()
}

/// Goes smoothly from 0 to 1 as x goes from one end to the other.
pub fn ramp(from: f64, to: f64, x: f64) -> f64 {
    match (x - from) / (to - from) {
        t if t < 0.0 => 0.0,
        t if t > 1.0 => 1.0,
        t => t * t * (3.0 - 2.0 * t),
    }
}

/// 1 at 0, and 0 from the width on.
pub fn bump(x: f64, width: f64) -> f64 {
    ramp(width, 0.0, x.abs())
}

/// A smooth curve through the knots, for t from 0 to 1.
pub fn spline(knots: &[V], t: f64) -> V {
    let last = knots.len() - 1;
    let i = ((t * last as f64) as usize).min(last - 1);
    let t = t * last as f64 - i as f64;
    let (a, b) = (knots[i.max(1) - 1], knots[i]);
    let (c, d) = (knots[i + 1], knots[(i + 2).min(last)]);
    b + (c - a + (a * 2.0 - b * 5.0 + c * 4.0 - d + ((b - c) * 3.0 + d - a) * t) * t) * (t / 2.0)
}

/// Places along a spline, each a gap from the last.
pub fn spaced(knots: &[V], gap: f64) -> Vec<V> {
    let mut places = vec![knots[0]];
    for i in 0..9000 {
        let p = spline(knots, i as f64 / 9000.0);
        if (p - places[places.len() - 1]).length() > gap {
            places.push(p);
        }
    }
    places
}
