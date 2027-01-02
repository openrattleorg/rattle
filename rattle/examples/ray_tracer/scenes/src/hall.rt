// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! A flooded undercroft in the evening sun. Lengths are in meters, and colors are from 0 to 1.

mod building;
mod grains;
mod plants;
mod stone;
mod texture;

use crate::hall::building::{LENGTH, WIDTH};
use crate::hall::grains::{View, block, color};
use crate::tools::random::Random;
use crate::tools::ties::untie;
use crate::tools::vector::{point, v};
use optics::{Scene, Sun, Thing};

pub fn scene(width: u16, height: u16) -> Scene {
    let (eye, ahead) = (v(5.45, 1.0, 2.7), v(-0.22, 0.0, 1.0).unit());
    let view = View {
        eye,
        ahead,
        half: 0.64,
        top: 0.38,
    };
    let masons: Vec<_> = (0..32)
        .map(|i| std::thread::spawn(move || slice(view, i)))
        .collect();
    let mut things = cover();
    plants::plant(&mut things, view);
    for mason in masons {
        things.append(&mut mason.join().unwrap());
    }

    let center = point(v(-1.0, 0.29, -0.57) * 25000.0);
    let sun = Sun {
        center,
        radius: 170,
        color: color(v(1.0, 0.72, 0.4)),
    };
    let sky = color(v(0.28, 0.31, 0.355));
    Scene {
        things: untie(things),
        sun,
        sky,
        camera: view.camera(),
        width,
        height,
        noise: Random(0).throws(),
    }
}

/// The stone and water in one slice across the hall.
fn slice(view: View, number: i32) -> Vec<Thing> {
    let mut things = Vec::new();
    for i in 0..15 * 7 {
        let middle = v(
            (i % 15) as f64 - 0.5,
            (i / 15) as f64 - 0.5,
            number as f64 - 0.5,
        );
        view.carve(&mut things, middle * 0.8, 0.8, 0.0);
    }
    things
}

/// The roof and the blind walls keep light from leaking between the grains.
fn cover() -> Vec<Thing> {
    let rubble = |low, high, gray| block(low, high, v(gray, gray, gray), 0.0);
    let (side, inside, outside) = (WIDTH + 1.0, LENGTH + 0.1, LENGTH + 0.5);
    vec![
        rubble(v(-0.6, 4.15, -0.5), v(side, 4.5, LENGTH + 0.6), 0.3),
        rubble(v(WIDTH + 0.1, -1.0, -0.5), v(side, 4.2, LENGTH + 0.6), 0.3),
        rubble(v(-0.4, -1.0, inside), v(4.2, 4.2, outside), 0.3),
        rubble(v(6.0, -1.0, inside), v(side, 4.2, outside), 0.3),
        rubble(v(4.0, 3.2, inside), v(6.2, 4.2, outside), 0.3),
        rubble(v(3.4, -1.0, -0.5), v(side, 4.2, 0.0), 0.6),
    ]
}
