// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Surfaces are made of overlapping balls, each about a pixel from the next.

use crate::hall::building::{Kind, LENGTH, WIDTH, nearest, paving};
use crate::hall::stone::weather;
use crate::hall::texture::{cell, cloud, jitter, wobble};
use crate::tools::curves::ramp;
use crate::tools::props::{at, rgb};
use crate::tools::vector::{UP, V, bytes, octant, point, v};
use optics::{Camera, Color, Point, Shape, Thing};

const UNITS_PER_METER: f64 = 2200.0;

/// The size of a grain that is out of sight, and of one in sight for each meter from the eye.
const COARSE: f64 = 0.05;
const FINE: f64 = 1.3 / 1450.0;

fn place(p: V) -> Point {
    point((p - v(0.0, 0.0, 14.0)) * UNITS_PER_METER)
}

pub fn color(shares: V) -> Color {
    bytes(shares * 255.0)
}

/// It scatters `matte` of the light and mirrors `shine` of it, but always absorbs a little.
fn thing(shape: Shape, matte: V, shine: f64) -> Thing {
    let gloss = (255.0 * shine / (shine + matte.y)) as u8;
    let Color { red, green, blue } = color(matte + v(shine, shine, shine));
    Thing {
        shape,
        color: rgb(red.min(254), green.min(254), blue.min(254)),
        gloss,
        glow: rgb(0, 0, 0),
    }
}

pub fn ball(center: V, radius: f64, matte: V, shine: f64) -> Thing {
    let radius = (radius * UNITS_PER_METER).round() as i16;
    thing(
        Shape::Ball {
            center: place(center),
            radius,
        },
        matte,
        shine,
    )
}

pub fn block(low: V, high: V, matte: V, shine: f64) -> Thing {
    thing(
        Shape::Block {
            low: place(low),
            high: place(high),
        },
        matte,
        shine,
    )
}

/// A cube moved to just under a surface. Along the surface it abuts its neighbors where it can.
fn sunk(p: V, size: f64, normal: V, gap: f64) -> (V, V) {
    let corner = |side: f64| {
        let reach = |n: f64| match n.abs() < 0.15 {
            true => 0.5 * side,
            false => 0.55 * side - n * (gap + 0.55 * size),
        };
        p + v(reach(normal.x), reach(normal.y), reach(normal.z))
    };
    (corner(-size), corner(size))
}

/// How far p is from the weathered stone.
pub fn away(p: V) -> f64 {
    let part = nearest(p);
    if part.away.abs() > 0.06 {
        part.away
    } else {
        weather(part, p).away
    }
}

pub fn slope(p: V, step: f64) -> V {
    let here = away(p);
    let rise = |x: f64, y: f64, z: f64| (away(p + v(x, y, z) * step) - here) / step;
    v(
        rise(1.0, 0.0, 0.0),
        rise(0.0, 1.0, 0.0),
        rise(0.0, 0.0, 1.0),
    )
}

/// A level camera with a shift lens. `half` and `top` bound the picture at one meter.
#[derive(Clone, Copy)]
pub struct View {
    pub eye: V,
    pub ahead: V,
    pub half: f64,
    pub top: f64,
}

impl View {
    fn right(self) -> V {
        v(self.ahead.z, 0.0, -self.ahead.x)
    }

    pub fn camera(self) -> Camera {
        let corner = self.ahead - self.right() * self.half + UP * self.top;
        Camera {
            eye: place(self.eye),
            corner: point(corner * (12800.0 / self.half)),
            right: point(self.right() * 25600.0),
            down: at(0, -14400, 0),
        }
    }

    /// Whether anything near p is in sight. Below the water is the hall's reflection.
    pub fn sees(self, p: V) -> bool {
        let ray = p - self.eye;
        let (depth, tall) = (ray.dot(self.ahead), 0.5625 * self.half);
        let wide_by = ray.dot(self.right()).abs() - depth * self.half;
        let high_by = (ray.y - depth * (self.top - tall)).abs() - depth * tall;
        let (mut clear, mut t) = (wide_by.max(high_by) < 0.15, 0.1);
        while clear && t < ray.length() {
            let q = p - ray.unit() * t;
            let room = nearest(v(q.x, q.y.abs(), q.z)).away + 0.09;
            (clear, t) = (room > 0.0, t + room.max(0.04));
        }
        clear
    }

    /// Halves a cube until it is no larger than `fine`, wherever a surface crosses it.
    pub fn carve(self, things: &mut Vec<Thing>, p: V, size: f64, mut fine: f64) {
        let outside = (p.y - 4.3)
            .max(-0.7 - p.x)
            .max(p.x - WIDTH)
            .max(p.z - LENGTH - 0.7);
        let solid = away(p);
        if outside > size || (size < 0.5 && solid.min(p.y).abs() > 1.2 * size) {
            return;
        }
        if size == COARSE {
            let pixel = FINE * (p - self.eye).dot(self.ahead).max(3.0);
            let mirrored = || if self.sees(p.by(1.0, -1.0, 1.0)) {
                1.6 * pixel
            } else {
                COARSE
            };
            fine = if self.sees(p) { pixel } else { mirrored() };
        }
        let seed = cell(p * 2000.0);
        if size > COARSE || size > fine * (1.2 + 0.15 * wobble(seed)) {
            for i in 0..8 {
                self.carve(things, p + octant(i) * size, size / 2.0, fine);
            }
            return;
        }

        if 0.0 < p.y && p.y < size && away(p.by(1.0, 0.0, 1.0)) > -0.001 {
            things.push(self.water(p.by(1.0, 0.0, 1.0), size / 2.0));
        }
        let slope = slope(p, 0.4 * size);
        let (normal, gap) = (slope.unit(), solid / slope.length().max(0.6));
        let spot = p - normal * gap + normal.cross(jitter(seed)) * (0.3 * size);
        if gap.abs() < 0.58 * size && spot.y > -0.002 {
            let stone = weather(nearest(spot), spot);
            let wet = ramp(0.012, 0.004, spot.y + 0.007 * cloud(spot * 3.0, 5));
            let polish = if stone.kind == Kind::Paving {
                0.04 + 0.1 * wet
            } else {
                0.0
            };
            let radius = (1.25 * size).min(0.045);
            let matte = stone.color(spot) * (1.0 - 0.65 * wet);
            // Blocks are quicker to trace, and will do where it is flat or out of sight.
            things.push(if normal.y > 0.99 || (fine == COARSE && p.x > 0.2) {
                let (low, high) = sunk(p, size, normal, gap);
                block(low, high, matte, polish)
            } else {
                ball(spot - normal * radius, radius, matte, polish)
            });
        }
    }

    /// Each tile of water has the color of its bed, and mirrors more at a grazing angle.
    fn water(self, p: V, half: f64) -> Thing {
        let bed = weather(paving(p), p);
        let shine = 0.27 + 0.73 * (1.0 - (self.eye - p).unit().y).powi(5);
        let matte = (bed.color(p) * 0.2).mix(
            v(0.002, 0.022, 0.014),
            0.88 * ramp(-0.01, 0.03, bed.away),
        );
        let low = p - v(half, 0.003, half);
        let high = p + v(half, 0.0, half);
        block(low, high, matte * (1.0 - shine), shine)
    }
}
