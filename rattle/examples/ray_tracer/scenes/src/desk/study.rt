// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The table, the wall behind it, and the room that only the metal sees.

use crate::desk::SUN;
use crate::desk::set::{Set, paint};
use crate::desk::texture::{cloud, noise};
use crate::tools::curves::{bump, ramp, wrap};
use crate::tools::random::{Random, hash};
use crate::tools::vector::{V, circle, v};

const PLASTER: V = v(0.072, 0.075, 0.076);

pub fn build(set: &mut Set) {
    table(set);
    plaster(set);
    walls(set);
    garden(set);
}

/// The height and color of old oak planks.
fn oak(x: f64, z: f64) -> (f64, V) {
    let plank = ((z + 230.0) / 172.0).floor();
    let (across, own) = (z + 144.0 - 172.0 * plank, 17.0 * plank);
    let knot = 1.0
        / (1.0
            + v((x - 60.0) / 42.0, 0.0, (z - 178.0) / 17.0)
                .length()
                .powi(2));
    let wave = 7.0 * noise(v(x / 170.0, own, z / 60.0)) + 0.7 * noise(v(x / 21.0, own, z / 9.0));
    let w = across + wave - knot * (z - 178.0);
    let depth = 38.0 + 0.045 * x + 9.0 * cloud(v(x / 260.0, own, z / 55.0), 4) + 16.0 * knot;
    let age = v(w + 50.0 * hash(plank as i64 + 5) - 25.0, depth, 0.0).length() / 3.3;
    let year = wrap(age + 0.9 * noise(v(age * 0.4, own, 0.0)), 1.0);
    let spring = ramp(0.0, 0.08, year) * ramp(0.6, 0.1, year);
    let pore = ramp(0.5, 0.95, noise(v(x / 4.5, own, w / 0.45)) + 0.65 * spring);
    let stain = cloud(v(x / 120.0, 3.0, z / 75.0), 6) + 0.7 * cloud(v(x / 130.0, own, w / 7.0), 5);
    let dry = ramp(0.15, 0.6, noise(v(x / 110.0, 7.0, z / 30.0)));
    let split = dry * bump(noise(v(x / 700.0, own, w / 24.0)), 0.045);
    let seam = ramp(
        82.5,
        85.6,
        across.abs() + 0.9 * cloud(v(x / 14.0, own, 0.0), 3),
    );
    let color = v(0.066, 0.046, 0.035).mix(v(0.19, 0.138, 0.103), ramp(-0.7, 0.8, stain));
    let figure = (1.0 - 0.24 * spring) * (1.0 - 0.5 * pore) * (1.0 - 0.55 * knot.powi(3));
    let height = -0.05 * pore - 0.06 * spring - 0.08 * split - 2.5 * seam * seam;
    let dirt = 0.8 * split.max(seam);
    (height, color * (figure * (1.0 - dirt)))
}

fn table(set: &mut Set) {
    // Scratches, on a grid of half millimeters.
    let mut wear = vec![0.0f64; 1640 * 1080];
    let cell = |x: f64, z: f64| (2.0 * z) as usize % 1080 * 1640 + (2.0 * x) as usize % 1640;
    for _ in 0..2600 {
        let (mut p, way) = (
            v(set.pick(0.0, 820.0), 0.0, set.pick(0.0, 540.0)),
            set.pick(0.0, 1.0),
        );
        let length = 4.0 + 200.0 * set.pick(0.0, 1.0).powi(5);
        let (bend, strength) = (set.pick(-2e-4, 2e-4), set.pick(-0.8, 0.9));
        for i in 0..length as i32 {
            p = p + circle(way + bend * i as f64) * 0.4;
            wear[cell(p.x, p.z)] = strength * set.pick(0.3, 1.0);
        }
    }
    set.skin(0.46, 0.85, |a, b| {
        let (x, z) = (720.0 * a - 360.0, 270.0 - 500.0 * b);
        let (y, color) = oak(x, z);
        let polish = (0.36 + 0.2 * noise(v(x / 40.0, 0.0, z / 15.0)) + 2.0 * y).max(0.0);
        let wood = paint(color * (1.0 + wear[cell(x + 361.0, z + 231.0)])).gloss(polish);
        (v(x, y, z), wood)
    });

    // Out of the frame, bigger pieces will do.
    for i in 0..60 * 350 {
        let (x, z) = (
            20.0 * (i % 60) as f64 - 620.0,
            2.0 * (i / 60) as f64 - 230.0,
        );
        if x < -360.0 || x >= 360.0 || z >= 270.0 {
            let wood = paint(oak(x, z).1).gloss(0.25);
            set.block(v(x, -3.0, z), v(x + 20.0, 0.0, z + 2.0), wood);
        }
    }
    let dark = paint(v(0.04, 0.03, 0.02));
    set.block(v(-620.0, -40.0, -240.0), v(580.0, -3.0, 470.0), dark);
}

fn plaster(set: &mut Set) {
    set.skin(0.45, 0.75, |a, b| {
        let p = v(-420.0 + 780.0 * a, 205.0 * b - 8.0, -230.0);
        let patch = ramp(0.1, 0.17, cloud(p * 0.016, 6));
        let grit = 0.1 * cloud(p * 0.17, 4) * (1.25 - 0.8 * patch) + 0.03 * noise(p * 1.9);
        let relief = 0.9 * noise(p * 0.025) + 0.16 * patch + grit;
        let coat = paint(PLASTER * (1.0 + 0.3 * cloud(p * 0.011, 6) + 0.06 * patch));
        (p + v(0.0, 0.0, relief), coat)
    });
}

fn walls(set: &mut Set) {
    // A faint glow stands for the light of bounces after the fourth.
    let lime = paint(v(0.76, 0.7, 0.6)).glow(v(2.0, 2.0, 2.0) * (1.0 / 255.0));
    let (timber, sash) = (paint(v(0.2, 0.13, 0.09)), paint(v(0.4, 0.38, 0.35)));
    let gray = paint(PLASTER);
    set.block(v(-680.0, -760.0, -260.0), v(1360.0, 1200.0, -232.0), gray);
    set.block(v(-680.0, 330.0, -260.0), v(1360.0, 1200.0, -231.0), lime);
    set.block(v(-680.0, -760.0, 1330.0), v(1360.0, 1200.0, 1360.0), lime);
    set.block(v(1330.0, -760.0, -260.0), v(1360.0, 1200.0, 1360.0), lime);
    set.block(v(-680.0, 1150.0, -260.0), v(1360.0, 1200.0, 1360.0), lime);
    let low = v(-1360.0, -790.0, -1360.0);
    set.block(low, v(1360.0, -750.0, 1360.0), timber);

    // The window, and the ceiling's beams.
    set.block(v(-660.0, -760.0, -260.0), v(-620.0, 110.0, 1360.0), lime);
    set.block(v(-660.0, 860.0, -260.0), v(-620.0, 1200.0, 1360.0), lime);
    set.block(v(-660.0, 110.0, -260.0), v(-620.0, 860.0, -70.0), lime);
    set.block(v(-660.0, 110.0, 650.0), v(-620.0, 860.0, 1360.0), lime);
    for i in 0..4 {
        let V { x, y, z } = v(-400.0, 110.0, -70.0) + v(450.0, 250.0, 240.0) * i as f64;
        set.block(v(-650.0, y - 10.0, -70.0), v(-632.0, y + 10.0, 650.0), sash);
        set.block(v(-650.0, 110.0, z - 10.0), v(-632.0, 860.0, z + 10.0), sash);
        set.block(v(x, 1060.0, -240.0), v(x + 100.0, 1150.0, 1340.0), timber);
    }

    // A door to a lamplit hall, a painting, and shelves of books.
    set.block(v(1310.0, -750.0, 330.0), v(1330.0, 800.0, 930.0), timber);
    let hall = timber.glow(v(0.17, 0.125, 0.08));
    set.block(v(1300.0, -750.0, 400.0), v(1330.0, 730.0, 860.0), hall);
    set.block(v(-450.0, 250.0, 1300.0), v(50.0, 720.0, 1330.0), timber);
    let canvas = paint(v(0.3, 0.4, 0.42));
    set.block(v(-400.0, 300.0, 1295.0), v(0.0, 670.0, 1330.0), canvas);
    set.block(v(280.0, -750.0, 1290.0), v(1180.0, 870.0, 1330.0), timber);
    for shelf in 0..6 {
        let y = 220.0 * shelf as f64 - 450.0;
        set.block(v(280.0, y - 22.0, 1170.0), v(1180.0, y, 1330.0), timber);
        for book in 0..28 {
            let (x, top) = (290.0 + 31.0 * book as f64, y + set.pick(120.0, 190.0));
            let color = v(set.pick(0.4, 1.0), 0.5, set.pick(0.3, 0.5)) * set.pick(0.2, 1.0);
            set.block(v(x, y, 1190.0), v(x + 28.0, top, 1300.0), paint(color));
        }
    }
}

/// Leaves dapple the sunlight.
fn garden(set: &mut Set) {
    set.random = Random(500);
    for _ in 0..2600 {
        let p = v(
            set.pick(-1300.0, -1150.0),
            set.pick(-200.0, 900.0),
            set.pick(-300.0, 1300.0),
        );
        // A gap lets the sun fall on the table.
        let seen = p - SUN * (p.x / SUN.x);
        let gap = bump(v(0.0, (seen.y - 15.0) * 1.3, seen.z - 50.0).length(), 230.0);
        if noise(seen * 0.013) > 1.5 * gap + (p.y - 680.0) / 500.0 {
            let radius = set.pick(9.0, 22.0);
            let leaf = paint(v(0.2, 0.28, 0.12)).glow(v(0.03, 0.04, 0.02));
            set.ball(p, radius, leaf);
        }
    }
}
