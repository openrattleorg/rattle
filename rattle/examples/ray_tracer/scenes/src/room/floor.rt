// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Herringbone parquet, and a rug.

use crate::room::set::{Set, matte, shiny};
use crate::room::texture::{grain, mottle, noise};
use crate::tools::curves::{ramp, steps, wrap, zigzag};
use crate::tools::vector::{UP, V, v};

const RED: V = v(76.0, 20.0, 16.0);
const NAVY: V = v(13.0, 16.0, 24.0);
const CREAM: V = v(124.0, 102.0, 76.0);
const OCHER: V = v(96.0, 56.0, 28.0);
const TEAL: V = v(36.0, 48.0, 50.0);

pub fn parquet(set: &mut Set) {
    for row in steps(-10.0, 90.0, 1.0) {
        for band in steps(-9.0, 9.0, 1.0) {
            let start = v(80.0 * row + 960.0 * band, -10.0, 80.0 * row);
            board(set, start, v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0));
            let next = start + v(0.0, 0.0, 80.0);
            board(set, next, v(0.0, 0.0, 1.0), v(1.0, 0.0, 0.0));
        }
    }
}

fn board(set: &mut Set, start: V, along: V, across: V) {
    if start.x < -680.0 || start.x > 5000.0 || start.z < -500.0 || start.z > 6000.0 {
        return;
    }
    let oak = v(84.0, 47.0, 26.0).fade(v(100.0, 64.0, 37.0), set.pick(0.0, 1.0))
        * set.pick(0.55, 1.05);
    let (seed, gap, polish) = (
        set.pick(0.0, 900.0),
        set.pick(0.8, 2.4),
        set.pick(0.8, 1.15),
    );
    let (rows, columns) = if start.z < 3000.0 && start.x < 3900.0 {
        (48.0, 48.0)
    } else {
        (2.0, 1.0)
    };
    let (long, wide) = ((480.0 - gap) / rows, (80.0 - gap) / columns);
    for a in steps(0.0, 479.9 - gap, long) {
        for b in steps(0.0, 79.9 - gap, wide) {
            let p = start + along * a + across * b;
            let rim = if columns > 1.0 && (b < 1.0 || b > 75.0) {
                0.55
            } else {
                1.0
            };
            let pores = 1.0 - 0.5 * ramp(0.2, 0.8, mottle(v(a / 9.0, b, 40.0 * seed), 11.0));
            let (figure, wear) = (grain(a, b, seed) * pores * rim, mottle(p, 420.0));
            let gloss = 0.27 * polish * figure * (1.0 - 0.5 * wear);
            if p.x > -200.0 {
                let size = along * long + across * wide + UP * 10.0;
                set.block(
                    p,
                    size,
                    shiny(
                        oak * (figure * (1.0 + 0.25 * wear)) + v(3.0, 5.0, 8.0),
                        gloss,
                    ),
                );
            }
        }
    }
}

/// One ball for each knot.
pub fn rug(set: &mut Set) {
    let lay = |p: V| {
        let ruck = 6.0 * ramp(0.2, 0.9, noise(v(p.x / 130.0, 0.0, p.z / 600.0)));
        v(2750.0, 4.0 + ruck, 1850.0 + 6.0 * noise(p * 0.004)) + p.turn(0.05)
    };
    for z in steps(-720.0, 720.0, 3.2) {
        for x in steps(-1050.0, 1050.0, 3.2) {
            let p = v(x, 0.0, z);
            let worn = design(x, z).fade(v(96.0, 72.0, 56.0), 0.1 + 0.3 * mottle(p, 240.0));
            let (shade, stray) = (set.pick(0.55, 0.85), set.stray(0.6));
            set.ball(lay(p) + stray, 3.0, matte(worn * shade));
        }

        // The fringe.
        let tip = v(
            set.pick(-1120.0, -1095.0),
            -2.0,
            z - 0.8 * wrap(z, 19.0) + 22.0 * noise(v((z / 19.0).floor() / 1.5, 0.0, 0.0)),
        );
        set.taper(lay(v(-1050.0, 0.0, z)), lay(tip), 1.4, 1.0, matte(CREAM));
    }
}

/// Three borders, and a field with a diamond in it.
fn design(x: f64, z: f64) -> V {
    let (end, side) = (1050.0 - x.abs(), 720.0 - z.abs());
    let (edge, run) = if end < side { (end, z) } else { (side, x) };
    let diamond = (x.abs() / 30.0).floor() * 20.0 + (z.abs() / 20.0).floor() * 20.0;
    if edge < 14.0 || (edge < 250.0 && zigzag(edge - 60.0, 130.0) < 5.0) {
        NAVY
    } else if edge > 60.0 && edge < 190.0 {
        motif(NAVY, zigzag(run, 170.0), (edge - 125.0).abs(), 19.0)
    } else if edge < 232.0 {
        motif(CREAM, zigzag(run, 56.0), zigzag(edge - 37.0, 175.0), 10.0)
    } else if zigzag(diamond - 340.0, 440.0) < 10.0 {
        CREAM
    } else if diamond < 340.0 || diamond > 780.0 {
        motif(NAVY, x.abs(), z.abs(), 23.0)
    } else {
        motif(RED, zigzag(x, 260.0), zigzag(z, 220.0), 17.0).mix(RED, 0.25)
    }
}

/// Noise looks designed once it is mirrored.
fn motif(ground: V, a: f64, b: f64, size: f64) -> V {
    let n = noise(v(a / size, b / size, size)) + noise(v(b / size, a / size, size));
    let dye = [NAVY, CREAM, RED, OCHER, NAVY, TEAL][(12.0 + 3.5 * n) as usize % 6];
    if n.abs() < 0.42 { ground } else { dye }
}
