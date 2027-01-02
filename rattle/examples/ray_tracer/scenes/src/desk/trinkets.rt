// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Coins, a key and an inkpot.

use crate::desk::set::{BRASS, EBONY, GOLD, Paint, SILVER, Set, paint};
use crate::desk::texture::{cloud, noise};
use crate::tools::curves::{bump, ramp, spline};
use crate::tools::random::Random;
use crate::tools::vector::{Frame, UP, V, circle, v};

pub fn coins(set: &mut Set) {
    set.random = Random(3000);
    let (gold, silver) = (GOLD.gloss(0.93), SILVER.gloss(0.95));

    // The watch leans on the first two.
    let stacks = [
        (36.0, 107.0, 14, gold),
        (68.0, 117.5, 14, silver),
        (96.0, 150.0, 5, gold),
        (140.0, 184.0, 1, silver),
        (186.0, 196.0, 1, gold),
        (218.0, 160.0, 2, gold),
    ];
    for (x, z, count, metal) in stacks {
        for i in 0..count {
            let place = v(
                x + set.pick(-1.3, 1.3),
                2.3 * i as f64,
                z + set.pick(-1.3, 1.3),
            );
            let turns = set.pick(0.0, 1.0);
            coin(set, Frame::new(place, UP, turns), metal);
        }
    }
    let leaning = Frame::new(v(125.0, 2.1, 194.0), v(-0.14, 1.0, 0.09), 0.1);
    coin(set, leaning, gold);
}

/// It bears a cross in a wreath, and has a milled edge.
fn coin(set: &mut Set, coin: Frame, metal: Paint) {
    set.skin(0.2, 0.6, |a, b| {
        let r = 12.2 * b;
        let cross = ramp(-0.3, 0.3, circle(4.0 * a).x - 0.7 + 0.12 * r) * ramp(7.0, 6.4, r);
        let leaves = ramp(-0.7, 0.4, circle(22.0 * a + 0.4 * (r - 9.6).abs()).x);
        let relief = cross.max(bump(r, 2.5)) + 0.7 * leaves * bump(r - 9.6, 1.7);
        let p = coin.at(circle(a) * r + UP * (1.8 + 0.4 * relief));
        (p, metal.tarnished(p))
    });
    set.ring(coin.raised(1.65), 12.3, 0.65, metal);
    for i in 0..84 {
        let edge = circle(i as f64 / 84.0) * 12.6;
        let ridge = |t: f64| (coin.at(edge + UP * (0.6 + 1.1 * t)), 0.5);
        set.tube(5, metal.tarnished(coin.at(edge)), ridge);
    }
}

/// The origin is in the middle of its bow.
pub fn key(set: &mut Set, key: Frame) {
    let steel = paint(v(0.55, 0.53, 0.5)).gloss(0.94);
    for turns in [0.22, 0.5, 0.78] {
        set.ring(
            Frame {
                origin: key.at(circle(turns) * 8.5),
                ..key
            },
            6.5,
            1.7,
            steel,
        );
    }
    set.tube(
        240,
        steel,
        |t| (
            key.at(v(5.0 + 72.0 * t, 0.0, 0.0)),
            2.4 + bump(t - 0.13, 0.1),
        ),
    );
    for x in [8.0, 21.0, 23.5, 56.0] {
        let collar = Frame::new(key.at(v(x, 0.0, 0.0)), key.x, 0.0);
        set.ring(collar, 2.5, 1.1, steel);
    }

    // The bit, less its wards.
    for i in 0..36 * 40 {
        let (x, z) = (0.4 * (i % 36) as f64 - 7.0, 0.4 * (i / 36) as f64);
        if !(x.abs() < 2.2 && z > 10.0 || x.abs() > 2.8 && (z - 7.0).abs() < 2.6) {
            let p = key.at(v(66.0 + x, -0.14 * z, z));
            set.inlay(p + UP, v(0.0, 1.0, 0.14).unit(), 1.1, steel.tarnished(p));
        }
    }
}

/// The inkpot's outline, from inside its neck.
const POT: [V; 13] = [
    v(8.0, 28.0, 0.0),
    v(7.5, 38.0, 0.0),
    v(9.5, 42.0, 0.0),
    v(12.5, 40.0, 0.0),
    v(10.6, 36.5, 0.0),
    v(11.5, 32.5, 0.0),
    v(19.0, 29.5, 0.0),
    v(22.0, 27.0, 0.0),
    v(22.3, 23.0, 0.0),
    v(22.2, 14.0, 0.0),
    v(22.6, 5.0, 0.0),
    v(22.4, 1.5, 0.0),
    v(20.0, 0.0, 0.0),
];

/// It is of speckled stoneware, and a pen stands in it.
pub fn inkpot(set: &mut Set, pot: Frame) {
    set.skin(0.3, 0.8, |a, b| {
        let (outline, way) = (spline(&POT, b), circle(a));
        let thrown = 0.2 * noise(way * 0.5 + UP * (0.35 * outline.y)) + 0.5 * noise(way);
        let p = way * (outline.x + thrown) + UP * outline.y;
        let run = cloud(v(p.x / 7.0, p.y / 25.0, p.z / 7.0), 4);
        let bare = ramp(0.5, 0.72, cloud(p * 0.8, 2)).max(ramp(6.0, 5.0, p.y + 3.0 * run));
        let glaze = (v(0.27, 0.25, 0.2) * (1.0 + 0.35 * run)).mix(v(0.1, 0.068, 0.048), bare);
        let stain = ramp(0.27, 0.14, b + 0.2 * cloud(p * 0.2, 4));
        let coat = paint(glaze.mix(v(0.008, 0.011, 0.024), stain.sqrt())).gloss(0.25);
        (pot.at(p), coat)
    });
    let pen = |height: f64| pot.at(v(0.4 * height - 12.5, height, 0.0));
    set.tube(70, BRASS, |t| (pen(30.0 + 22.0 * t), 2.9));
    let girth = |t: f64| 2.9 - 1.7 * t + 1.2 * bump(t - 0.2, 0.45);
    set.tube(300, EBONY.gloss(0.88), |t| (pen(52.0 + 68.0 * t), girth(t)));
}
