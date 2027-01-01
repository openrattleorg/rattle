// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The walls and the windows.

use crate::room::set::{BRASS, Coat, Set, lit, matte, pad, shiny};
use crate::room::texture::{mottle, noise, speck};
use crate::tools::curves::{ramp, steps, wrap};
use crate::tools::vector::{V, v};
use std::f64::consts::TAU;

const PLASTER: V = v(200.0, 195.0, 182.0);
const ENAMEL: Coat = shiny(v(188.0, 185.0, 174.0), 0.04);

pub fn build(set: &mut Set) {
    // Out of sight, a faint glow stands in for the bounces after the fourth.
    let unseen = lit(PLASTER, v(3.0, 3.0, 3.0));
    set.block(v(-250.0, 3100.0, -200.0), v(5600.0, 100.0, 6400.0), unseen);
    set.block(v(5000.0, 0.0, -200.0), v(100.0, 3100.0, 6400.0), unseen);
    set.block(v(-250.0, 0.0, 6000.0), v(5600.0, 3100.0, 100.0), unseen);
    let brick = matte(v(110.0, 80.0, 62.0));
    set.block(v(-250.0, 0.0, -200.0), v(5600.0, 3100.0, 180.0), brick);
    let dark = matte(v(16.0, 11.0, 8.0));
    set.block(v(-250.0, -100.0, -200.0), v(5600.0, 96.0, 6400.0), dark);
    let lintel = v(200.0, 200.0, 6000.0);
    set.block(v(-200.0, 2900.0, 0.0), lintel, matte(PLASTER));
    for (z, length) in [(-20.0, 640.0), (1920.0, 620.0), (3840.0, 2160.0)] {
        let plaster = |p: V| matte(PLASTER * (0.95 + 0.06 * mottle(p, 260.0)));
        let size = v(200.0, 2900.0, length);
        set.tiled(v(-200.0, 0.0, z), size, v(200.0, 14.0, 14.0), plaster);
        for (jut, height) in [(30.0, 18.0), (20.0, 130.0), (14.0, 150.0), (7.0, 168.0)] {
            set.block(v(0.0, 1.0, z), v(jut, height, length), ENAMEL);
        }
    }
    window(set, 620.0);
    window(set, 2540.0);
    curtain(set, 1900.0);
}

fn window(set: &mut Set, z: f64) {
    // The casing.
    for (jut, from, width) in [
        (14.0, 0.0, 90.0),
        (22.0, 4.0, 12.0),
        (24.0, 62.0, 30.0),
        (33.0, 76.0, 20.0),
    ] {
        set.block(v(0.0, 0.0, z - from - width), v(jut, 2950.0, width), ENAMEL);
        let beyond = v(0.0, 0.0, z + 1300.0 + from);
        set.block(beyond, v(jut, 2950.0, width), ENAMEL);
    }

    // The frames and the bars.
    for (depth, flare) in [(22.0, 0.0), (15.0, 4.0), (7.0, 8.0)] {
        for (middle, reach) in [
            (20.0, 55.0),
            (340.0, 4.0),
            (650.0, 42.0),
            (960.0, 4.0),
            (1280.0, 55.0),
        ] {
            let half: f64 = reach + flare;
            let low = v(-150.0 - depth, 0.0, z + middle - half);
            set.block(low, v(2.0 * depth, 2900.0, 2.0 * half), ENAMEL);
        }
        for (middle, reach) in [
            (110.0, 110.0),
            (730.0, 4.0),
            (1240.0, 4.0),
            (1750.0, 4.0),
            (2300.0, 45.0),
        ] {
            let half: f64 = reach + flare;
            let low = v(-151.0 - depth, middle - half, z);
            set.block(low, v(2.0 * depth, 2.0 * half, 1300.0), ENAMEL);
        }
    }

    // The sill and the bolt.
    let oak = matte(v(90.0, 62.0, 40.0));
    set.block(v(-200.0, 0.0, z), v(110.0, 28.0, 1300.0), oak);
    let bolt = |x: f64, y: f64| v(x, y, z + 650.0);
    set.rod(bolt(-120.0, 30.0), bolt(-120.0, 2300.0), 6.0, BRASS);
    set.rod(bolt(-118.0, 1000.0), bolt(-118.0, 1120.0), 14.0, BRASS);
    set.rod(bolt(-85.0, 1045.0), bolt(-85.0, 1075.0), 16.0, BRASS);
    balcony(set, z);
}

fn balcony(set: &mut Set, z: f64) {
    let rail = matte(v(17.0, 16.0, 15.0));
    let stone = matte(v(130.0, 122.0, 108.0));
    set.block(v(-800.0, -100.0, z - 1100.0), v(600.0, 90.0, 2600.0), stone);
    for (y, radius) in [(90.0, 8.0), (830.0, 7.0), (950.0, 15.0)] {
        let from = v(-760.0, y, z - 1100.0);
        set.rod(from, v(-760.0, y, z + 1180.0), radius, rail);
    }
    for bar in steps(z - 1100.0, z + 1180.0, 114.0) {
        set.block(v(-765.0, 0.0, bar), v(10.0, 950.0, 10.0), rail);
        for a in steps(0.0, TAU, 0.05) {
            let ring = v(-760.0, 886.0 + 49.0 * a.sin(), bar + 62.0 + 49.0 * a.cos());
            set.ball(ring, 4.0, rail);
        }
    }
}

/// Light comes through between the threads.
fn curtain(set: &mut Set, z: f64) {
    for s in steps(0.0, 520.0, 0.9) {
        let shade = set.pick(0.88, 1.0);
        for y in steps(set.pick(14.0, 18.0), 2950.0, 18.0) {
            let phase = s / 13.0 + 2.4 * noise(v(s / 80.0, y / 1500.0, 3.0));
            let x = 105.0
                + (44.0 - y / 170.0) * phase.sin()
                + 5.0 * mottle(v(s, y / 3.0, 0.0), 80.0);
            let sway = 9.0 * (2.0 * phase).sin()
                + 30.0 * noise(v(s / 200.0, y / 900.0, 8.0))
                + y / 40.0;
            let thick = if y < 100.0 || s < 8.0 { 1.4 } else { 0.8 };
            let linen = lit(v(232.0, 224.0, 206.0) * shade, v(2.0, 1.6, 1.1));
            set.block(v(x, y, z - 60.0 + s + sway), v(thick, 18.0, thick), linen);
        }
    }
}

pub fn bricks(set: &mut Set) {
    for x in steps(0.0, 1960.0, 2.6) {
        for y in steps(0.0, 2450.0, 2.6) {
            // Which brick this is.
            let p = v(x, y, 0.0);
            let up = y + 4.0 * noise(p * 0.003);
            let row = (up / 74.0).floor();
            let length = if wrap(row, 6.0) < 1.0 { 112.0 } else { 222.0 };
            let over = x
                + 111.0 * row
                + 50.0 * speck(row, 1.0)
                + 14.0 * noise(v(x / 200.0, row, 0.0));
            let own = |k: f64| speck((over / length).floor() + 100.0 * k, row);

            // Its relief.
            let inner = v(
                wrap(over, length) - length / 2.0,
                wrap(up, 74.0) - 39.0 + 4.0 * own(5.0),
                0.0,
            );
            let q = p + v(0.0, 0.0, 900.0 * own(0.0));
            let edge = pad(inner, v(length / 2.0 - 5.0, 32.0, 99.0), 7.0) + 3.6 * mottle(q, 26.0);
            let (face, pit) = (ramp(1.5, -2.5, edge), ramp(0.42, 0.8, mottle(q, 17.0)));
            let proud = 2.0
                + 4.0 * own(1.0)
                + 0.04 * inner.x * (own(6.0) - 0.5)
                + 1.6 * mottle(q, 44.0)
                - 3.0 * pit;

            // Its color.
            let clay = v(122.0, 58.0, 38.0)
                .fade(v(150.0, 98.0, 66.0), own(2.0))
                .fade(v(62.0, 46.0, 42.0), 3.0 * own(3.0) - 2.1);
            let fired = clay * (0.7 + 0.3 * own(4.0) + 0.28 * mottle(q, 50.0) - 0.25 * pit);
            let lime = ramp(0.05, 1.1, 0.8 * mottle(p, 600.0) + 0.6 * mottle(q, 34.0));
            let tint = v(138.0, 124.0, 106.0)
                .fade(fired, face)
                .fade(v(185.0, 172.0, 152.0), 0.8 * lime);
            let shade = set.pick(0.85, 1.1) * (0.9 + 0.2 * mottle(p, 380.0));
            let depth = 10.0 + face * proud + 1.5 * mottle(p, 70.0) + set.pick(0.0, 0.5);
            set.block(v(x, y, -21.0), v(2.6, 2.6, depth), matte(tint * shade));
        }
    }
}
