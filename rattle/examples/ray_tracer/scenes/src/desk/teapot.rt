// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! A silver teapot. Its body is one ball.

use crate::desk::set::{EBONY, SILVER, Set, paint};
use crate::desk::texture::cloud;
use crate::tools::curves::{ramp, spline};
use crate::tools::random::Random;
use crate::tools::vector::{Frame, UP, V, circle, v};

/// In the spout and the handle, z is the radius.
const SPOUT: [V; 6] = [
    v(-52.0, -24.0, 20.0),
    v(-76.0, -19.0, 15.0),
    v(-92.0, 0.0, 10.5),
    v(-99.0, 25.0, 7.6),
    v(-109.0, 44.0, 5.8),
    v(-123.0, 51.0, 4.4),
];

fn handle(t: f64) -> V {
    let arc = circle(0.36 - 0.68 * t);
    v(
        80.0 + 41.0 * arc.x + 7.0 * arc.z,
        7.0 + 43.0 * arc.z,
        6.8 - 2.0 * t,
    )
}

pub fn build(set: &mut Set, pot: Frame) {
    set.ball(pot.origin, 70.0, SILVER);
    wear(set, pot);

    // The foot, the lid and the knob.
    set.ring(pot.raised(-74.0), 40.0, 3.0, SILVER);
    set.beads(pot.raised(-70.3), 39.0, 1.3, SILVER);
    set.ring(pot.raised(-67.0), 32.0, 5.0, SILVER);
    set.beads(pot.raised(58.6), 39.5, 1.35, SILVER);
    set.ring(pot.raised(61.0), 36.0, 2.2, SILVER);
    set.ring(pot.raised(64.2), 34.0, 1.3, SILVER);
    set.ball(pot.at(UP * 28.0), 49.0, SILVER);
    set.ring(pot.raised(77.0), 5.5, 1.8, SILVER);
    set.tube(40, SILVER, |t| (pot.at(UP * (77.0 + 19.0 * t)), 3.4 - t));
    set.ring(pot.raised(88.0), 4.5, 6.0, EBONY);

    let swept = |k: V| (pot.at(v(k.x, k.y, 0.0)), k.z);
    set.tube(260, SILVER, |t| swept(spline(&SPOUT, t)));
    let lip = Frame::new(swept(SPOUT[5]).0, UP * 0.5 - pot.x, 0.0);
    for i in 0..14 {
        set.ring(lip.raised(0.4 * i as f64), 3.8, 0.7, SILVER);
    }
    set.tube(330, EBONY, |t| swept(handle(t)));
    for from in [-0.03, 0.88] {
        let socket = |t: f64| swept(handle(from + 0.17 * t) + v(0.0, 0.0, 1.1));
        set.tube(64, SILVER, socket);
    }
}

/// Tarnish and hairline scratches are balls that barely break the surface.
fn wear(set: &mut Set, pot: Frame) {
    set.random = Random(1000);
    for _ in 0..300000 {
        let n = set.direction();
        let film = 0.02 + 0.45 * ramp(0.0, 0.9, cloud(n * 3.0, 5)) + ramp(0.7, 0.92, n.y.abs());
        if set.pick(0.0, 1.0) < film {
            let tarnish = paint(v(0.5, 0.41, 0.3)).gloss(0.85);
            set.inlay(pot.origin + n * 70.009, n, 0.8, tarnish);
        }
    }
    for _ in 0..260 {
        let (from, way) = (set.direction(), set.direction());
        for i in 0..set.pick(20.0, 160.0) as i32 {
            let n = (from + way * (0.0025 * i as f64)).unit();
            set.inlay(pot.origin + n * 70.003, n, 0.5, SILVER.gloss(0.85));
        }
    }
}
