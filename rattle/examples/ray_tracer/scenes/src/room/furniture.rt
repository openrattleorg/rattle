// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! What has gathered around the armchair.

use crate::room::books::{WALNUT, pile};
use crate::room::set::{BRASS, Set, matte, shiny};
use crate::room::texture::{grain, mottle};
use crate::tools::curves::{ramp, steps};
use crate::tools::random::Random;
use crate::tools::vector::{UP, V, v};
use std::f64::consts::TAU;

pub fn build(set: &mut Set) {
    table(set, v(2440.0, 0.0, 1380.0));
    lamp(set, v(1740.0, 0.0, 300.0));
    painting(set, v(800.0, 1470.0, 0.0), 620.0, 480.0);
    set.random = Random(477);
    pile(set, v(700.0, 0.0, 1230.0), 5, 0.5, 350.0);
    pile(set, v(3050.0, 0.0, 620.0), 6, 0.9, 340.0);
}

fn table(set: &mut Set, foot: V) {
    let wood = |p: V| shiny(WALNUT * (1.2 * grain(p.x, p.z, 3.0)), 0.25);
    for z in steps(-239.0, 239.0, 2.0) {
        let half = (240.0 * 240.0 - z * z).sqrt();
        let low = foot + v(-half, 542.0, z);
        set.tiled(low, v(2.0 * half, 18.0, 2.0), v(12.0, 18.0, 2.0), wood);
    }
    let rim = &[(230.0, 540.0), (241.0, 549.0), (242.0, 559.0)];
    set.lathe(foot, rim, 5.0, wood);
    let stem = [
        (8.0, 150.0),
        (30.0, 170.0),
        (30.0, 235.0),
        (14.0, 250.0),
        (30.0, 280.0),
        (35.0, 310.0),
        (27.0, 345.0),
        (14.0, 400.0),
        (11.0, 470.0),
        (24.0, 485.0),
        (13.0, 500.0),
        (36.0, 538.0),
    ];
    let turned = |p: V| shiny(WALNUT * grain(p.y, p.x, 1.0), 0.25);
    set.lathe(foot, &stem, 4.0, turned);
    for angle in steps(0.2, TAU, TAU / 3.0) {
        for t in steps(0.0, 1.0, 0.005) {
            let p = v(25.0 + 215.0 * t, 16.0 + 185.0 * ramp(0.95, 0.05, t), 0.0).turn(angle);
            let coat = shiny(WALNUT * grain(300.0 * t, 0.0, angle), 0.2);
            set.ball(foot + p, 20.0 - 7.0 * t, coat);
        }
    }
    set.random = Random(907);
    pile(set, foot + v(70.0, 560.0, -40.0), 2, 0.3, 280.0);
    teacup(set, foot + v(-110.0, 562.0, 110.0));
}

fn teacup(set: &mut Set, cup: V) {
    let china = shiny(v(215.0, 212.0, 200.0), 0.12);
    let outline = [
        (68.0, 11.0),
        (40.0, 1.0),
        (20.0, 3.0),
        (33.0, 18.0),
        (40.0, 40.0),
        (43.0, 68.0),
    ];
    set.lathe(cup, &outline, 2.4, |_| china);
    for a in steps(-2.0, 2.0, 0.05) {
        let handle = cup + v(47.0 + 19.0 * a.cos(), 41.0 + 18.0 * a.sin(), 0.0).turn(0.3);
        set.ball(handle, 3.4, china);
    }
}

fn lamp(set: &mut Set, foot: V) {
    let base = &[(120.0, 4.0), (118.0, 16.0), (30.0, 30.0), (8.0, 60.0)];
    set.lathe(foot, base, 5.0, |_| BRASS);
    let (elbow, head) = (foot + UP * 1280.0, foot + v(-100.0, 1500.0, 360.0));
    set.taper(foot, elbow, 9.0, 8.0, BRASS);
    set.ball(elbow, 19.0, BRASS);
    set.rod(elbow + (elbow - head) * 0.3, head, 6.0, BRASS);
    let mut dome = vec![(0.0, 0.0), (20.0, -5.0)];
    dome.extend(
        steps(0.2, 1.6, 0.1)
            .iter()
            .map(|a| (118.0 * a.sin(), 110.0 * a.cos() - 165.0)),
    );
    set.lathe(
        head,
        &dome,
        4.0,
        |p| if p.y > -55.0 {
            BRASS
        } else {
            shiny(v(20.0, 30.0, 26.0), 0.6)
        },
    );
}

/// Hills in mist, framed.
fn painting(set: &mut Set, low: V, wide: f64, tall: f64) {
    for x in steps(0.0, wide, 2.0) {
        for y in steps(0.0, tall, 2.0) {
            let (edge, mut tint) = (x.min(y).min(wide - x).min(tall - y), v(170.0, 160.0, 138.0));
            for hill in steps(0.0, 4.0, 1.0) {
                let below = 0.66 * tall - 52.0 * hill
                    + 46.0 * mottle(v(x, 0.0, 700.0 * hill), 170.0)
                    - y;
                let ink = 0.4 + 0.2 * hill - below / 260.0 + 0.12 * mottle(v(x, y, 0.0), 16.0);
                if below > 0.0 {
                    tint = v(170.0, 160.0, 138.0).fade(v(16.0, 19.0, 20.0), ink);
                }
            }
            let (depth, coat) = if edge < 18.0 {
                (34.0, matte(WALNUT * 0.4))
            } else if edge < 82.0 {
                (20.0, shiny(v(206.0, 200.0, 184.0), 0.04))
            } else {
                (17.0, shiny(tint, 0.04))
            };
            set.block(low + v(x, y, 0.0), v(2.0, 2.0, depth), coat);
        }
    }
}
