// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Vectors and frames.

use crate::tools::props::{at, rgb};
use optics::{Color, Point};
use std::f64::consts::TAU;
use std::ops::{Add, Mul, Sub};

pub const UP: V = v(0.0, 1.0, 0.0);

/// A place, a direction or a color.
#[derive(Clone, Copy)]
pub struct V {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

pub const fn v(x: f64, y: f64, z: f64) -> V {
    V { x, y, z }
}

impl Add for V {
    type Output = V;

    fn add(self, other: V) -> V {
        v(self.x + other.x, self.y + other.y, self.z + other.z)
    }
}

impl Sub for V {
    type Output = V;

    fn sub(self, other: V) -> V {
        v(self.x - other.x, self.y - other.y, self.z - other.z)
    }
}

impl Mul<f64> for V {
    type Output = V;

    fn mul(self, k: f64) -> V {
        self.by(k, k, k)
    }
}

impl V {
    pub fn by(self, x: f64, y: f64, z: f64) -> V {
        v(self.x * x, self.y * y, self.z * z)
    }

    pub fn dot(self, other: V) -> f64 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }

    pub fn cross(self, other: V) -> V {
        let V { x, y, z } = other;
        v(
            self.y * z - self.z * y,
            self.z * x - self.x * z,
            self.x * y - self.y * x,
        )
    }

    pub fn length(self) -> f64 {
        self.dot(self).sqrt()
    }

    /// Zero stays zero.
    pub fn unit(self) -> V {
        self * (1.0 / (self.length() + 1e-30))
    }

    pub fn mix(self, other: V, share: f64) -> V {
        self + (other - self) * share
    }

    /// Like `mix`, but it stops at either end.
    pub fn fade(self, other: V, share: f64) -> V {
        self.mix(other, share.clamp(0.0, 1.0))
    }

    /// About the upright axis, in radians.
    pub fn turn(self, angle: f64) -> V {
        let (sin, cos) = angle.sin_cos();
        v(
            self.x * cos + self.z * sin,
            self.y,
            self.z * cos - self.x * sin,
        )
    }
}

pub fn point(p: V) -> Point {
    at(p.x.round() as i16, p.y.round() as i16, p.z.round() as i16)
}

/// From channels of 0 to 255.
pub fn bytes(color: V) -> Color {
    rgb(color.x as u8, color.y as u8, color.z as u8)
}

/// A rotation that doesn't bring an axis back near an axis, even when it is repeated seven times.
pub fn askew(p: V) -> V {
    let x = p.dot(v(-10.0, -5.0, 10.0));
    let y = p.dot(v(11.0, -2.0, 10.0));
    let z = p.dot(v(-2.0, 14.0, 5.0));
    v(x, y, z) * (1.0 / 15.0)
}

/// A point of the level unit circle.
pub fn circle(turns: f64) -> V {
    let (sin, cos) = (TAU * turns).sin_cos();
    v(cos, 0.0, sin)
}

/// The middle of one eighth of the unit cube around the origin.
pub fn octant(i: i32) -> V {
    v(
        (i % 2) as f64 - 0.5,
        (i / 2 % 2) as f64 - 0.5,
        (i / 4) as f64 - 0.5,
    ) * 0.5
}

/// Where a thing is, and which way it faces.
#[derive(Clone, Copy)]
pub struct Frame {
    pub origin: V,
    pub x: V,
    pub y: V,
    pub z: V,
}

impl Frame {
    pub fn new(origin: V, up: V, turns: f64) -> Frame {
        let (y, way) = (up.unit(), circle(turns));
        let front = v(1.0, 0.0, 0.0).cross(y).unit();
        let x = y.cross(front) * way.x + front * way.z;
        let z = x.cross(y);
        Frame { origin, x, y, z }
    }

    pub fn at(self, p: V) -> V {
        self.origin + self.x * p.x + self.y * p.y + self.z * p.z
    }

    pub fn raised(self, height: f64) -> Frame {
        let origin = self.at(UP * height);
        Frame { origin, ..self }
    }
}
