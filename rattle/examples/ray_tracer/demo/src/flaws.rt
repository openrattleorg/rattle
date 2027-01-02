// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Says why a scene was refused.

use optics::{Point, Shape};
use ordinary::Flaw;

pub fn explain(flaw: Flaw) -> String {
    match flaw {
        Flaw::ZFighting(a, b) => format!("z-fighting between {} and {}", name(a), name(b)),
        Flaw::TooWhite(it) => format!("{} has a color of 255, and the limit is 254", name(it)),
        Flaw::HoldsTheEye(it) => format!("the camera is in or on {}", name(it)),
        Flaw::FlatBlock(it) => format!("{} has no volume", name(it)),
        Flaw::FlatView => "the camera's view has no area".to_string(),
        Flaw::PointSun => "the sun's radius is 0".to_string(),
    }
}

fn name(shape: Shape) -> String {
    let at = |Point { x, y, z }: Point| format!("({x}, {y}, {z})");
    match shape {
        Shape::Ball { center, radius } => format!("the ball of radius {radius} at {}", at(center)),
        Shape::Block { low, high } => format!("the block from {} to {}", at(low), at(high)),
    }
}
