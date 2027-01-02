// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! A desk by a window. Lengths are in millimeters, and colors are from 0 to 1.

mod armillary;
mod books;
mod cloth;
mod numerals;
mod set;
mod study;
mod teapot;
mod texture;
mod trinkets;
mod watch;

use crate::desk::set::{Set, place};
use crate::tools::props::rgb;
use crate::tools::random::Random;
use crate::tools::ties::untie;
use crate::tools::vector::{Frame, UP, V, v};
use optics::{Camera, Color, Scene, Sun};

const SUN: V = v(-1000.0, 430.0, 330.0);
const SUNLIGHT: Color = rgb(236, 184, 132);
const SKY: Color = rgb(158, 174, 200);

pub fn scene(width: u16, height: u16) -> Scene {
    let mut set = Set {
        things: Vec::new(),
        random: Random(0),
    };
    arrange(&mut set);

    let camera = camera(v(130.0, 305.0, 900.0), v(20.0, 53.0, 0.0));
    let sun = Sun {
        center: place(SUN),
        radius: 470,
        color: SUNLIGHT,
    };
    Scene {
        things: untie(set.things),
        sun,
        sky: SKY,
        camera,
        width,
        height,
        noise: set.random.throws(),
    }
}

fn arrange(set: &mut Set) {
    let level = |x, y, z, turns| Frame::new(v(x, y, z), UP, turns);
    let (green, brown) = (v(0.07, 0.085, 0.074), v(0.115, 0.058, 0.041));
    study::build(set);
    let lower = level(128.0, 0.0, 38.0, -0.075);
    books::book(set, lower, v(185.0, 31.0, 125.0), green);
    let upper = level(143.0, 31.0, 6.0, -0.025);
    books::book(set, upper, v(160.0, 25.0, 105.0), brown);
    teapot::build(set, level(22.0, 77.0, -70.0, 0.0));
    let stand = level(-146.0, 2.5, 50.0, 0.0);
    cloth::napkin(set, level(-272.0, 0.0, 308.0, -0.115), stand.origin);
    armillary::build(set, stand);
    cloth::purse(set, level(166.0, 0.0, 112.0, 0.04));
    let propped = Frame::new(v(38.0, 25.6, 134.0), v(-0.2, 0.6, 0.77), -0.07);
    watch::build(set, propped);
    trinkets::coins(set);
    let tilted = Frame::new(v(-84.0, 2.0, 224.0), v(-0.025, 1.0, 0.0), -0.055);
    trinkets::key(set, tilted);
    trinkets::inkpot(set, level(212.0, 56.0, -52.0, 0.0));
}

fn camera(eye: V, target: V) -> Camera {
    let ahead = (target - eye).unit();
    let side = ahead.cross(UP).unit();
    let (right, down) = (side * 640.0, ahead.cross(side) * 360.0);
    let corner = ahead * 1135.0 - (right + down) * 0.5;
    Camera {
        eye: place(eye),
        corner: place(corner),
        right: place(right),
        down: place(down),
    }
}
