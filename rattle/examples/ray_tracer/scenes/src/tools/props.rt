// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Shorthand for things in a scene's own units.

use optics::{Color, Point, Shape, Thing};
use std::ops::Range;

pub fn at(x: i16, y: i16, z: i16) -> Point {
    Point { x, y, z }
}

pub fn around(middle: i16, reach: i16) -> Range<i16> {
    middle - reach..middle + reach
}

pub fn polar(radius: f64, angle: f64) -> (i16, i16) {
    ((radius * angle.cos()) as i16, (radius * angle.sin()) as i16)
}

pub const fn rgb(red: u8, green: u8, blue: u8) -> Color {
    Color { red, green, blue }
}

#[derive(Clone, Copy)]
pub struct Material {
    color: Color,
    gloss: u8,
    glow: Color,
}

pub const fn paint(red: u8, green: u8, blue: u8) -> Material {
    Material {
        color: rgb(red, green, blue),
        gloss: 0,
        glow: rgb(0, 0, 0),
    }
}

impl Material {
    pub const fn gloss(self, gloss: u8) -> Material {
        Material { gloss, ..self }
    }

    pub const fn glow(self, red: u8, green: u8, blue: u8) -> Material {
        Material {
            glow: rgb(red, green, blue),
            ..self
        }
    }

    pub fn ball(self, center: Point, radius: i16) -> Thing {
        self.shaped(Shape::Ball { center, radius })
    }

    pub fn block(self, x: Range<i16>, y: Range<i16>, z: Range<i16>) -> Thing {
        let (low, high) = (at(x.start, y.start, z.start), at(x.end, y.end, z.end));
        self.shaped(Shape::Block { low, high })
    }

    /// A block with a square floor.
    pub fn pillar(self, x: i16, y: Range<i16>, z: i16, reach: i16) -> Thing {
        self.block(around(x, reach), y, around(z, reach))
    }

    fn shaped(self, shape: Shape) -> Thing {
        let Material { color, gloss, glow } = self;
        Thing {
            shape,
            color,
            gloss,
            glow,
        }
    }
}
