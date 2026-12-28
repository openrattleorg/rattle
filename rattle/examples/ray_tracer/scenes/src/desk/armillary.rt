// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! A globe of the stars in brass rings.

use crate::desk::numerals::{hours, ticks};
use crate::desk::set::{BRASS, GOLD, INK, Set, paint};
use crate::desk::texture::cloud;
use crate::tools::curves::spline;
use crate::tools::random::Random;
use crate::tools::vector::{Frame, UP, V, circle, v};

const GLOBE: f64 = 33.0;

/// The outline of the turned foot, from the top.
const FOOT: [V; 15] = [
    v(3.0, 39.0, 0.0),
    v(6.5, 37.0, 0.0),
    v(3.6, 34.0, 0.0),
    v(4.4, 29.0, 0.0),
    v(8.5, 23.0, 0.0),
    v(7.5, 19.0, 0.0),
    v(4.6, 16.5, 0.0),
    v(7.0, 13.0, 0.0),
    v(14.0, 10.5, 0.0),
    v(17.0, 10.0, 0.0),
    v(21.0, 8.8, 0.0),
    v(24.5, 6.0, 0.0),
    v(26.0, 4.0, 0.0),
    v(28.0, 3.4, 0.0),
    v(30.0, 3.0, 0.0),
];

pub fn build(set: &mut Set, stand: Frame) {
    set.skin(0.36, 2.0, |a, b| {
        let outline = spline(&FOOT, b);
        let p = stand.at(circle(a) * outline.x + UP * outline.y);
        (p, BRASS.tarnished(p))
    });
    set.ring(stand.raised(2.0), 30.0, 2.2, BRASS);
    set.beads(stand.raised(4.6), 26.7, 0.9, BRASS);
    set.ring(stand.raised(16.3), 5.0, 1.2, BRASS);

    let (center, facing) = (stand.at(UP * 92.0), circle(0.29));
    let meridian = Frame::new(center, facing, 0.0);
    let sky = Frame::new(center, UP - meridian.x * 0.55, 0.0);
    band(set, meridian, 50.5, v(3.2, 0.0, 0.0));
    band(set, stand.raised(92.0), 57.5, v(3.4, 0.0, 0.0));
    let zodiac = Frame::new(center, facing * -0.3 - sky.y, 0.0);
    band(set, zodiac, 45.0, v(0.0, -4.0, 0.0));
    for turns in [0.1, 0.35] {
        let hoop = Frame::new(center, sky.at(circle(turns)) - center, 0.0);
        set.ring(hoop, 43.0, 0.9, BRASS);
    }
    for height in [-38.0, 38.0] {
        set.ring(sky.raised(height), 20.1, 0.8, BRASS);
    }
    set.tube(400, BRASS, |t| (sky.at(UP * (120.0 * t - 56.0)), 1.3));
    set.ball(sky.at(UP * 58.0), 3.2, BRASS);
    set.ball(sky.at(UP * -56.5), 2.4, BRASS);
    globe(set, sky);
}

/// An engraved hoop. `half` leads from its middle to an edge, outward and up.
fn band(set: &mut Set, frame: Frame, reach: f64, half: V) {
    let normal = v(-half.y, half.x, 0.0).unit();
    set.skin(0.22, 0.8, |a, b| {
        let q = half * (2.0 * b - 1.0) + normal * 0.8;
        let p = frame.at(circle(a) * (reach + q.x) + UP * q.y);
        let scale = b > 0.62 && ticks(a, 180.0, 0.25) || ticks(a + 1.0 / 24.0, 12.0, 0.02);
        let cut = scale || (b - 0.62).abs() < 0.025 || hours(a, reach / 2.2, (b - 0.34) / 0.2);
        (
            p,
            if cut {
                INK
            } else {
                BRASS.gloss(0.93).tarnished(p)
            },
        )
    });
    for edge in [half, half * -1.0] {
        set.ring(frame.raised(edge.y), reach + edge.x, 0.95, BRASS);
    }
}

fn globe(set: &mut Set, sky: Frame) {
    set.random = Random(4000);
    let stars: Vec<(Frame, f64)> = (0..260)
        .map(|_| {
            let way = set.direction();
            let star = Frame::new(sky.origin + way * GLOBE, way, set.pick(0.0, 1.0));
            (star, set.pick(0.0, 1.0))
        })
        .collect();
    set.skin(0.22, 0.7, |a, b| {
        let arc = circle(0.5 * b);
        let p = sky.at((circle(a) * arc.z + UP * arc.x) * GLOBE);
        let grid = ticks(a, 12.0, 0.014 / arc.z) || ticks(b, 6.0, 0.014);
        let star = stars.iter().any(|&(star, size)| {
            let d = p - star.origin;
            let rays = || d.dot(star.x).abs().sqrt() + d.dot(star.z).abs().sqrt();
            d.dot(d) < 9.0 && rays() < 0.85 + size.powi(3)
        });
        let blue = paint(v(0.034, 0.074, 0.165) * (1.0 + 0.6 * cloud(p * 0.12, 5))).gloss(0.68);
        (
            p,
            if grid || star {
                GOLD.gloss(0.7).tarnished(p)
            } else {
                blue
            },
        )
    });
}
