// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Builds any shape from balls and blocks.

use crate::room::texture::speck;
use crate::tools::curves::{hypot, steps};
use crate::tools::random::Random;
use crate::tools::vector::{V, bytes, octant, point, v};
use optics::{Point, Shape, Thing};
use std::f64::consts::TAU;

const UNITS_PER_MM: f64 = 5.0;

pub fn place(p: V) -> Point {
    point((p - v(0.0, 0.0, 1000.0)) * UNITS_PER_MM)
}

#[derive(Clone, Copy)]
pub struct Coat {
    color: V,
    gloss: f64,
    glow: V,
}

pub const fn shiny(color: V, gloss: f64) -> Coat {
    Coat {
        color,
        gloss,
        glow: v(0.0, 0.0, 0.0),
    }
}

pub const fn matte(color: V) -> Coat {
    shiny(color, 0.0)
}

pub const fn lit(color: V, glow: V) -> Coat {
    Coat {
        color,
        gloss: 0.0,
        glow,
    }
}

pub const BRASS: Coat = shiny(v(150.0, 112.0, 64.0), 0.88);

/// The things so far.
pub struct Set {
    pub things: Vec<Thing>,
    pub random: Random,
}

impl Set {
    pub fn pick(&mut self, from: f64, to: f64) -> f64 {
        self.random.pick(from, to)
    }

    pub fn stray(&mut self, reach: f64) -> V {
        v(
            self.pick(-1.0, 1.0),
            self.pick(-1.0, 1.0),
            self.pick(-1.0, 1.0),
        ) * reach
    }

    fn add(&mut self, shape: Shape, coat: Coat) {
        let dither = v(1.0, 1.0, 1.0) * speck(self.things.len() as f64, 5.0);
        let (gloss, glow) = ((255.0 * coat.gloss) as u8, bytes(coat.glow + dither));
        self.things.push(Thing {
            shape,
            color: bytes(coat.color + dither),
            gloss,
            glow,
        });
    }

    pub fn ball(&mut self, center: V, radius: f64, coat: Coat) {
        let (center, radius) = (place(center), (radius * UNITS_PER_MM) as i16);
        self.add(Shape::Ball { center, radius }, coat);
    }

    pub fn block(&mut self, low: V, size: V, coat: Coat) {
        let (low, high) = (place(low), place(low + size));
        self.add(Shape::Block { low, high }, coat);
    }

    /// A block cut into cells, each with its own coat.
    pub fn tiled(&mut self, low: V, size: V, cell: V, coat: impl Fn(V) -> Coat) {
        for x in steps(0.0, size.x, cell.x) {
            for y in steps(0.0, size.y, cell.y) {
                for z in steps(0.0, size.z, cell.z) {
                    let part = v(
                        cell.x.min(size.x - x),
                        cell.y.min(size.y - y),
                        cell.z.min(size.z - z),
                    );
                    self.block(low + v(x, y, z), part, coat(low + v(x, y, z)));
                }
            }
        }
    }

    pub fn rod(&mut self, from: V, to: V, radius: f64, coat: Coat) {
        self.taper(from, to, radius, radius, coat);
    }

    /// A rod that goes from the first radius to the last.
    pub fn taper(&mut self, from: V, to: V, first: f64, last: f64, coat: Coat) {
        for t in steps(
            0.0,
            1.0,
            (0.2 * first).clamp(0.8, 2.0) / (to - from).length(),
        ) {
            self.ball(from.fade(to, t), first + (last - first) * t, coat);
        }
    }

    /// Turns an outline of (radius, height) on a lathe.
    pub fn lathe(&mut self, foot: V, outline: &[(f64, f64)], wall: f64, coat: impl Fn(V) -> Coat) {
        for i in 1..outline.len() {
            let (a, b) = (outline[i - 1], outline[i]);
            for t in steps(0.0, 1.0, 0.4 * wall / hypot(b.0 - a.0, b.1 - a.1)) {
                let p = v(a.0, a.1, 0.0).fade(v(b.0, b.1, 0.0), t);
                for angle in steps(99.0 * t, 99.0 * t + TAU, 0.4 * wall / (p.x + 0.1)) {
                    self.ball(foot + p.turn(angle), wall, coat(p.turn(angle)));
                }
            }
        }
    }

    /// Lines the surface at distance 0 with balls, a step apart.
    pub fn mold(
        &mut self,
        at: V,
        angle: f64,
        step: f64,
        far: impl Fn(V) -> f64,
        coat: impl Fn(V) -> Coat,
    ) {
        let mut cells = vec![(v(0.1, 0.2, 0.3), 4096.0 * step)];
        while let Some((p, size)) = cells.pop() {
            let d = far(p);
            if size > 1.5 * step && d.abs() < 2.0 * size {
                for i in 0..8 {
                    cells.push((p + octant(i) * size, size / 2.0));
                }
            } else if d.abs() < 0.7 * step {
                let p = p + self.stray(0.35 * step);
                let d = far(p);
                let rise = |x, y, z| (far(p + v(x, y, z) * 0.1) - d) * 10.0;
                let slope = v(
                    rise(1.0, 0.0, 0.0),
                    rise(0.0, 1.0, 0.0),
                    rise(0.0, 0.0, 1.0),
                );
                let center = p - heading(slope) * (d / slope.length().max(0.5) + 2.4 * step);
                self.ball(at + center.turn(angle), 2.4 * step, coat(p));
            }
        }
    }
}

/// The distance to a box with round edges.
pub fn pad(p: V, reach: V, round: f64) -> f64 {
    // The box is symmetric, so mirror the point into the positive octant.
    let point = v(p.x.abs(), p.y.abs(), p.z.abs());
    let corner = reach - v(round, round, round);
    let clearance = corner - point;
    let depth = clearance.x.min(clearance.y).min(clearance.z);
    if depth >= 0.0 {
        return -depth - round;
    }
    let nearest = v(
        point.x.min(corner.x),
        point.y.min(corner.y),
        point.z.min(corner.z),
    );
    (point - nearest).length() - round
}

/// The lesser distance, with the corner between them filled in.
pub fn fillet(a: f64, b: f64, width: f64) -> f64 {
    let gap = (a - b).abs();
    if gap >= width {
        return a.min(b);
    }
    // The lesser is half of the sum less the gap, and only the gap varies with the shift.
    let mean_gap = (gap * gap + width * width) / (2.0 * width);
    (a + b - mean_gap) / 2.0
}

/// Just short of unit length, so that rounding never adds a step to a stride.
pub fn heading(way: V) -> V {
    way * (1.0 / (way.length() + 1e-9))
}
