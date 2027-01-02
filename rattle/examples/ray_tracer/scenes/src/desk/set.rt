// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Curved things, out of balls.

use crate::desk::texture::cloud;
use crate::tools::curves::{offset, ramp, wrap};
use crate::tools::props::rgb;
use crate::tools::random::{Random, hash};
use crate::tools::vector::{Frame, UP, V, circle, point, v};
use optics::{Point, Shape, Thing};

const UNITS_PER_MM: f64 = 24.0;

fn units(length: f64) -> i16 {
    (length * UNITS_PER_MM).round() as i16
}

pub fn place(p: V) -> Point {
    point(p * UNITS_PER_MM)
}

/// How far a place is from the grid, in units.
fn rounding(p: V) -> V {
    let p = p * UNITS_PER_MM;
    v(offset(p.x, 1.0), offset(p.y, 1.0), offset(p.z, 1.0))
}

#[derive(Clone, Copy)]
pub struct Paint {
    color: V,
    gloss: f64,
    glow: V,
}

pub const fn paint(color: V) -> Paint {
    Paint {
        color,
        gloss: 0.0,
        glow: v(0.0, 0.0, 0.0),
    }
}

pub const SILVER: Paint = paint(v(0.9, 0.87, 0.82)).gloss(0.982);
pub const GOLD: Paint = paint(v(0.95, 0.64, 0.3)).gloss(0.975);
pub const BRASS: Paint = paint(v(0.76, 0.54, 0.29)).gloss(0.965);
pub const EBONY: Paint = paint(v(0.085, 0.068, 0.06)).gloss(0.6);
pub const INK: Paint = paint(v(0.007, 0.007, 0.008));

impl Paint {
    pub const fn gloss(self, gloss: f64) -> Paint {
        Paint { gloss, ..self }
    }

    pub const fn glow(self, glow: V) -> Paint {
        Paint { glow, ..self }
    }

    pub fn tarnished(self, at: V) -> Paint {
        let film = ramp(-0.4, 0.8, cloud(at * 0.13, 5));
        paint(self.color.mix(v(0.2, 0.13, 0.07), 0.8 * film)).gloss(self.gloss - 0.03 * film)
    }
}

/// The things so far.
pub struct Set {
    pub things: Vec<Thing>,
    pub random: Random,
}

impl Set {
    pub fn pick(&mut self, from: f64, to: f64) -> f64 {
        self.random.pick(from, to)
    }

    pub fn direction(&mut self) -> V {
        let y = self.pick(-1.0, 1.0);
        circle(self.pick(0.0, 1.0)) * (1.0 - y * y).sqrt() + UP * y
    }

    fn add(&mut self, shape: Shape, paint: Paint) {
        let dither = wrap(self.things.len() as f64 * 0.754877666, 1.0);
        let byte = |x: f64| (255.0 * x + dither) as u8;
        let bytes = |c: V| rgb(byte(c.x), byte(c.y), byte(c.z));
        let (color, gloss, glow) = (bytes(paint.color), byte(paint.gloss), bytes(paint.glow));
        self.things.push(Thing {
            shape,
            color,
            gloss,
            glow,
        });
    }

    pub fn block(&mut self, low: V, high: V, paint: Paint) {
        self.add(
            Shape::Block {
                low: place(low),
                high: place(high),
            },
            paint,
        );
    }

    pub fn ball(&mut self, center: V, radius: f64, paint: Paint) {
        self.add(
            Shape::Ball {
                center: place(center),
                radius: units(radius),
            },
            paint,
        );
    }

    /// A ball that touches a surface from below. It slides a little, to where it rounds best.
    pub fn inlay(&mut self, at: V, normal: V, radius: f64, paint: Paint) {
        let center = at - normal * (units(radius) as f64 / UNITS_PER_MM);
        let mut best = center;
        for i in 0..12 {
            let slide = v(
                hash(3 * i) - 0.5,
                hash(3 * i + 1) - 0.5,
                hash(3 * i + 2) - 0.5,
            );
            let other = center + slide.cross(normal) * 0.12;
            if rounding(other).dot(normal).abs() < rounding(best).dot(normal).abs() {
                best = other;
            }
        }
        self.ball(best, radius, paint);
    }

    /// Covers a surface with balls, row by row. Both of its parameters run from 0 to 1.
    pub fn skin(&mut self, pitch: f64, radius: f64, surface: impl Fn(f64, f64) -> (V, Paint)) {
        const H: f64 = 1e-5;
        let mut b = 0.0005;
        while b < 1.0 {
            let (mut a, mut sum, mut count) = (0.0, 0.0, 0.0);
            while a < 1.0 {
                let (at, paint) = surface(a, b);
                let (along, across) = (surface(a + H, b).0 - at, surface(a, b + H).0 - at);
                let jitter = across.unit() * (pitch * self.pick(-0.3, 0.3));
                self.inlay(at + jitter, along.cross(across).unit(), radius, paint);
                a += (pitch * self.pick(0.65, 1.35) * H / along.length()).clamp(H, 0.2);
                sum += across.length();
                count += 1.0;
            }
            b += (pitch * H * count / sum).clamp(H, 0.1);
        }
    }

    /// Sweeps a ball of changing radius along a path. Each step stops where it rounds best.
    pub fn tube(&mut self, count: u32, paint: Paint, path: impl Fn(f64) -> (V, f64)) {
        for i in 0..count {
            let (mut best, mut least) = (path(0.0), 9.0);
            for j in 0..200 {
                let (center, radius) = path((i as f64 + j as f64 / 200.0) / count as f64);
                let off = rounding(center);
                let error = off.dot(off) + 3.0 * offset(radius * UNITS_PER_MM, 1.0).powi(2);
                if error < least {
                    (best, least) = ((center, radius), error);
                }
            }
            self.ball(best.0, best.1, paint);
        }
    }

    pub fn ring(&mut self, frame: Frame, reach: f64, radius: f64, paint: Paint) {
        let count = (24.0 * reach) as u32;
        self.tube(count, paint, |t| (frame.at(circle(t) * reach), radius));
    }

    pub fn beads(&mut self, frame: Frame, reach: f64, radius: f64, paint: Paint) {
        let count = (3.3 * reach / radius) as u32;
        for i in 0..count {
            let center = frame.at(circle(i as f64 / count as f64) * reach);
            self.ball(center, radius, paint);
        }
    }
}
