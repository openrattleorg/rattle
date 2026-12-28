// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! A weeping fig, a trailing vine and the trees outside.

use crate::room::set::{Coat, Set, heading, lit, matte, shiny};
use crate::room::texture::mottle;
use crate::tools::curves::{hypot, ramp, steps};
use crate::tools::random::Random;
use crate::tools::vector::{UP, V, v};
use std::f64::consts::TAU;

const BARK: Coat = matte(v(54.0, 44.0, 32.0));

pub fn build(set: &mut Set) {
    set.random = Random(127);
    fig(set, v(400.0, 0.0, 400.0));
    vine(set, v(2080.0, 2080.0, 300.0));
    trees(set);
}

fn fig(set: &mut Set, foot: V) {
    let pot = [
        (150.0, 28.0),
        (138.0, 5.0),
        (118.0, 8.0),
        (168.0, 290.0),
        (180.0, 294.0),
        (184.0, 340.0),
        (168.0, 340.0),
        (160.0, 305.0),
        (0.0, 310.0),
    ];
    set.lathe(foot, &pot, 6.0, |p| {
        let clay = v(76.0, 34.0, 20.0).fade(
            v(100.0, 82.0, 66.0),
            0.15 + 0.5 * mottle(v(p.x, 2.5 * p.y, p.z), 130.0),
        );
        matte(if p.y > 300.0 && hypot(p.x, p.z) < 160.0 {
            v(28.0, 22.0, 17.0)
        } else {
            clay
        })
    });
    branch(set, foot + UP * 300.0, v(0.0, 1.0, 0.06), 0);
    branch(set, foot + v(20.0, 200.0, 20.0), v(0.1, 1.0, 0.1), 0);
}

fn vine(set: &mut Set, crown: V) {
    let pot = &[(0.0, -96.0), (45.0, -96.0), (60.0, 0.0)];
    set.lathe(crown, pot, 4.0, |_| matte(v(170.0, 160.0, 140.0)));
    for _ in 0..11 {
        let (mut p, mut way) = (crown, v(set.pick(-1.2, 1.2), 0.9, 0.5));
        for _ in 0..set.pick(5.0, 22.0) as i32 {
            way = heading(way + v(0.0, -0.5, 0.0) + set.stray(0.25));
            set.rod(p, p + way * 38.0, 1.6, matte(v(70.0, 88.0, 36.0)));
            p = p + way * 38.0;
            let out = v(0.0, -0.3, 0.5) + set.stray(1.0);
            leaf(set, p, heading(out), 0.36);
        }
    }
}

/// They glow, since daylight comes through their leaves.
fn trees(set: &mut Set) {
    for _ in 0..300 {
        let clump = v(
            set.pick(-5800.0, -3400.0),
            set.pick(-1800.0, 2600.0),
            set.pick(-5000.0, -800.0),
        );
        let haze = 0.2 + 2.2 * ramp(-0.5, 0.7, mottle(clump, 900.0) + clump.y / 6000.0);
        for _ in 0..900 {
            let (p, radius) = (
                clump + set.stray(170.0) + set.stray(170.0),
                set.pick(4.0, 11.0),
            );
            let coat = lit(v(50.0, 58.0, 30.0), v(20.0, 22.0, 15.0) * haze);
            set.ball(p, radius, coat);
        }
    }
}

/// A trunk has order 0, a bough 1 and a twig 2.
fn branch(set: &mut Set, mut p: V, mut way: V, order: usize) {
    let (joints, girth, stride) = [(26, 14.0, 60.0), (8, 4.5, 46.0), (5, 1.8, 34.0)][order];
    for joint in 0..joints {
        way = heading(way + set.stray(0.12) + v(0.0, 0.12 - 0.16 * order as f64, 0.0));
        let radius: f64 = girth * (1.0 - 0.7 * joint as f64 / joints as f64);
        set.rod(p, p + way * stride, radius, BARK);
        p = p + way * stride;
        let out = v(1.0, 0.0, 0.0).turn(set.pick(0.0, TAU));
        if order == 2 {
            leaf(set, p, heading(out + way + v(0.0, -0.6, 0.0)), 0.22);
        } else if joint > [10, 1][order] {
            branch(set, p, out + way * 0.8, order + 1);
        }
    }
}

fn leaf(set: &mut Set, stalk: V, way: V, breadth: f64) {
    let side = heading(way.cross(v(0.0, 1.0, 0.3) + set.stray(0.7)));
    let (up, length) = (side.cross(way), set.pick(44.0, 80.0));
    let green = v(26.0, 42.0, 21.0).fade(v(76.0, 98.0, 36.0), set.pick(-0.2, 1.0));
    for t in steps(0.0, 1.0, 2.3 / length) {
        let half = 0.5 + breadth * length * 3.4 * t.sqrt() * (1.0 - t) * (1.0 - 0.6 * t);
        for s in steps(-half, half, 2.3) {
            let p = stalk
                + way * (length * t)
                + side * s
                + up * (0.3 * s.abs() - 0.25 * length * t * t);
            set.ball(p, 2.1, shiny(green, 0.15));
        }
    }
}
