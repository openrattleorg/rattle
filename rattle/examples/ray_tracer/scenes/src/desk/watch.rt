// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! A gold pocket watch. Its y leads out of the dial, and its z toward six o'clock.

use crate::desk::numerals::{hours, ticks};
use crate::desk::set::{GOLD, Paint, Set, paint};
use crate::desk::texture::cloud;
use crate::tools::curves::{bump, offset, ramp, spaced};
use crate::tools::vector::{Frame, UP, V, circle, v};
use std::f64::consts::TAU;

const BLUED_STEEL: Paint = paint(v(0.07, 0.1, 0.2)).gloss(0.93);
const SECONDS: V = v(0.0, 0.0, 14.4);

pub fn build(set: &mut Set, watch: Frame) {
    // The case.
    set.ring(watch, 26.5, 4.5, GOLD);
    set.beads(watch.raised(3.2), 29.8, 0.55, GOLD);
    set.ring(watch.raised(5.0), 26.8, 1.7, GOLD);
    set.skin(
        0.6,
        3.0,
        |a, b| (
            watch.at(circle(-a) * (27.0 * b) + UP * (3.0 * b * b - 7.4)),
            GOLD,
        ),
    );

    let face = watch.raised(4.9);
    set.skin(0.15, 0.4, |a, b| {
        let p = circle(a) * (25.5 * b);
        let sunk = face.at(p - UP * (0.2 * ramp(7.6, 6.6, (p - SECONDS).length())));
        (sunk, dial(p))
    });
    hand(set, face.raised(0.8), 0.592, 14.5, 0.8);
    hand(set, face.raised(1.5), 0.862, 23.0, 0.2);
    set.ring(face.raised(1.3), 1.0, 0.6, BLUED_STEEL);
    set.ball(face.at(UP * 1.5), 0.8, GOLD);
    set.tube(
        50,
        BLUED_STEEL,
        |t| (
            face.at(SECONDS + circle(0.36) * (7.5 * t - 2.0)),
            0.45 - 0.2 * t,
        ),
    );
    set.ball(face.at(SECONDS), 0.8, BLUED_STEEL);

    // The stem, the fluted crown and the bow.
    let stem = Frame::new(watch.origin, watch.z * -1.0, 0.0);
    let neck = |t: f64| (stem.at(UP * (30.0 + 4.0 * t)), 2.6 + 0.6 * t);
    set.tube(20, GOLD, neck);
    set.ball(stem.at(UP * 39.0), 3.2, GOLD);
    for i in 0..22 {
        set.tube(30, GOLD, |t| {
            let arc = circle(0.5 * t);
            let flute = stem.at(
                circle(i as f64 / 22.0) * (4.1 * arc.z) + UP * (39.0 + 2.9 * arc.x),
            );
            (flute, 0.55)
        });
    }
    set.ring(
        Frame {
            origin: stem.at(UP * 41.0),
            ..watch
        },
        8.2,
        1.15,
        GOLD,
    );
    chain(set, watch.at(v(-6.5, 0.0, -43.0)));
}

fn printed(p: V) -> bool {
    let polar = |p: V| (p.length(), 1.0 + p.z.atan2(p.x) / TAU);
    let (r, turns) = polar(p - SECONDS);
    if r < 7.4 {
        let marks = r > 5.4 && ticks(turns, 60.0, 0.3) || r > 4.2 && ticks(turns, 12.0, 0.12);
        return r < 6.5 && (r > 6.3 || marks);
    }
    let (r, turns) = polar(p);
    let (track, marks) = (
        (r - 23.2).abs(),
        ticks(turns, 60.0, 0.1) || ticks(turns, 12.0, 0.07),
    );
    track < 0.85 && (track > 0.64 || marks) || hours(turns, 5.8, (r - 18.2) / 3.2)
}

fn dial(p: V) -> Paint {
    let ink = (0..8)
        .filter(|&i| printed(p + circle(i as f64 / 8.0) * 0.09))
        .count();
    let age = ramp(-0.6, 1.8, cloud(p * 0.2, 5));
    let cream = v(0.4, 0.37, 0.32).mix(v(0.25, 0.21, 0.15), age);
    paint(cream * 0.6f64.powi(ink as i32)).gloss(0.15)
}

fn hand(set: &mut Set, hub: Frame, turns: f64, length: f64, spade: f64) {
    set.tube(130, BLUED_STEEL, |t| {
        let radius = 0.55 - 0.3 * t + spade * bump(t - 0.7, 0.17);
        (hub.at(circle(turns) * (length * t)), radius)
    });
}

fn chain(set: &mut Set, from: V) {
    let knots = [
        from,
        from + v(-6.0, -16.0, -1.0),
        from + v(-12.0, -38.0, 2.0),
        v(-6.0, 3.0, 124.0),
        v(-17.0, 2.0, 146.0),
        v(-14.0, 2.0, 172.0),
        v(10.0, 2.0, 186.0),
        v(36.0, 2.0, 184.0),
        v(54.0, 2.0, 187.0),
        v(62.0, 2.0, 198.0),
        v(66.0, 2.0, 211.0),
    ];
    let joints = spaced(&knots, 4.2);
    for i in 1..joints.len() {
        let (middle, way) = (
            joints[i].mix(joints[i - 1], 0.5),
            (joints[i] - joints[i - 1]).unit(),
        );
        let (side, roll) = (
            way.cross(UP).unit(),
            circle(0.25 * i as f64 + set.pick(0.09, 0.16)),
        );
        let wide = side * roll.x + side.cross(way) * roll.z;
        let oval = |arc: V| middle + way * (2.75 * arc.x) + wide * (1.7 * arc.z);
        set.tube(56, GOLD, |t| (oval(circle(t)), 0.65));
    }
    let end = joints[joints.len() - 1];
    set.tube(120, GOLD, |t| {
        let radius = 1.3 + 0.7 * bump(offset(2.0 * t, 1.0), 0.15);
        (end + circle(-0.1) * (30.0 * t - 15.0), radius)
    });
}
