// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! A staircase in a shaft of evening sun.

use crate::tools::props::{at, paint, rgb};
use crate::tools::random::Random;
use optics::{Camera, Scene, Sun};

pub fn scene(width: u16, height: u16) -> Scene {
    let (plaster, clay) = (paint(150, 80, 52), paint(220, 24, 10));
    let (chalk, slate) = (paint(120, 140, 175), paint(50, 54, 60));
    let water = paint(80, 100, 115).gloss(255);
    let brass = paint(250, 205, 130).gloss(255);
    let pearl = paint(130, 125, 140).gloss(135).glow(2, 1, 1);
    let mut things = vec![
        water.block(-32000..32000, -900..-140, -32000..32000),
        slate.block(-20000..20000, -800..0, -600..2900),
        pearl.ball(at(5900, 1150, 1500), 1150),
        brass.ball(at(3300, 480, 2300), 480),
        // The wall around the door, the landing, and what lies beyond.
        plaster.block(-20000..3200, 0..14000, -300..0),
        plaster.block(4400..20000, 0..14000, -300..0),
        plaster.block(3100..4500, 0..4790, -300..0),
        plaster.block(3100..4500, 7300..14000, -300..0),
        chalk.block(2900..4900, 4690..4800, -100..1000),
        clay.block(-9000..9000, 0..14000, -9000..-8000),
        // Out of sight, these cut the sunlight to a shaft.
        plaster.block(-20000..-19500, 15050..30000, -300..14000),
        plaster.block(-20000..-19500, 0..10400, -300..14000),
    ];
    for step in 1..16 {
        let (x, y) = (540 * step - 5740, 300 * step);
        things.push(chalk.block(x..x + 440, y - 110..y, -100..1000));
    }
    let sun = Sun {
        center: at(-30000, 15000, 7000),
        radius: 220,
        color: rgb(255, 150, 56),
    };
    let camera = Camera {
        eye: at(-3500, 1400, 19000),
        corner: at(-3900, 7000, -21500),
        right: at(17120, 0, 4100),
        down: at(0, -9900, 0),
    };
    Scene {
        things,
        sun,
        sky: rgb(1, 5, 12),
        camera,
        width,
        height,
        noise: Random(0).throws(),
    }
}
