// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The hall as its masons drew it: how far each point is from the nearest part.

use crate::hall::texture::{cell, cloud, noise};
use crate::tools::curves::{floor, hypot, offset, ramp};
use crate::tools::vector::{V, v};

pub const BAY: f64 = 3.4;
pub const WIDTH: f64 = 3.0 * BAY;
pub const LENGTH: f64 = 7.0 * BAY;
/// The height at which the arches start.
const SPRING: f64 = 2.2;

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Paving,
    Wall,
    Dressed,
    Brick,
    Clay,
}

/// Its courses of stones run `along`, and are stacked `across`.
#[derive(Clone, Copy)]
pub struct Part {
    pub away: f64,
    pub kind: Kind,
    pub along: f64,
    pub across: f64,
    pub seed: i64,
}

impl Part {
    fn or(self, other: Part) -> Part {
        if self.away < other.away { self } else { other }
    }
}

fn dressed(away: f64, across: f64, seed: i64) -> Part {
    Part {
        away,
        kind: Kind::Dressed,
        along: 0.0,
        across,
        seed,
    }
}

/// What two solids share, with the edge worn round.
fn both(a: f64, b: f64, wear: f64) -> f64 {
    if a > -wear && b > -wear {
        hypot(a + wear, b + wear) - wear
    } else {
        a.max(b)
    }
}

/// How far inside an arch a point is, and how far around it.
fn arch(side: f64, up: f64, radius: f64) -> (f64, f64) {
    if up < 0.0 {
        return (radius - side, up);
    }
    let reach = hypot(side, up);
    (radius - reach, radius * 3.0 * up / (2.0 * reach + side))
}

pub fn nearest(p: V) -> Part {
    let wear = 0.008 + (0.05 + 0.08 * ramp(0.5, 0.2, p.y)) * ramp(-0.2, 0.8, cloud(p * 6.0, 3));
    let post = v(offset(p.x, BAY), p.y, offset(p.z, BAY));
    let seed = cell((p - post) * 3.0 + v(0.5, 0.5, 0.5)) % 9973;
    let rest = if p.y > 1.2 {
        vault(p, post, seed, wear)
    } else {
        paving(p).or(jars(p))
    };
    rest.or(walls(p, wear))
        .or(column(post, SPRING, seed, wear))
        .or(stair(p, wear))
}

/// The floor has sagged, and there is water wherever it is below zero.
pub fn paving(p: V) -> Part {
    let shore = hypot((p.x - 5.7) / 3.1, (p.z - 8.0) / 8.5) + 0.22 * noise(p.by(0.7, 0.0, 0.6));
    let height = 0.05 * (shore.min(1.6) - 1.0);
    Part {
        away: p.y - height,
        kind: Kind::Paving,
        along: p.x,
        across: p.z,
        seed: 0,
    }
}

fn column(p: V, top: f64, seed: i64, wear: f64) -> Part {
    let (x, z, r, down) = (p.x.abs(), p.z.abs(), hypot(p.x, p.z), top - p.y);
    let slab = |reach: f64, y: f64, half: f64| {
        let square = both(x - reach, z - reach, wear);
        both(square, (p.y - y).abs() - half, wear)
    };
    let ring = |reach: f64, y: f64, half: f64| hypot((r - reach).max(0.0), p.y - y) - half;
    let shaft = dressed((r - 0.235 + 0.008 * p.y).max(-down), 0.7 * p.y, seed);
    if down > 1.0 {
        let rolls = ring(0.28, 0.27, 0.055)
            .min(ring(0.24, 0.39, 0.034))
            .min(ring(0.22, 0.33, 0.04));
        return shaft.or(dressed(slab(0.35, 0.0, 0.22).min(rolls), 0.0, seed + 1));
    }
    // The capital is a bell, in two tiers of leaves that curl out at their tips.
    let angle = arch(x.max(z), x.min(z), 1.0).1;
    let flare = ((0.54 - down) / 0.4).clamp(0.0, 1.0);
    let bell = r + (x.max(z) - r) * 0.7 * flare * flare - 0.21 - 0.05 * flare * flare;
    let leaves = |turn: f64, tip: f64| {
        let side = 0.26 * offset(angle + turn, 0.785).abs();
        let outline = -arch(side + 0.06, tip + 0.14 - down, 0.152).0;
        let curl = 0.02 + 0.055 * ramp(tip + 0.17, tip - 0.02, down)
            - 0.012 * ramp(0.02, 0.0, side);
        both(bell - curl, outline, 0.008)
    };
    let carved = bell
        .min(leaves(0.0, 0.13))
        .min(leaves(0.393, 0.31))
        .max((down - 0.32).abs() - 0.22);
    let abacus = slab(0.39, top - 0.04, 0.04).min(slab(0.35, top - 0.09, 0.05));
    let capital = carved.min(abacus).min(ring(0.23, top - 0.55, 0.027));
    shaft.or(dressed(capital, 0.0, seed + 2))
}

/// Two pointed tunnels of brick cross in each bay, on ribs of stone.
fn vault(p: V, post: V, seed: i64, wear: f64) -> Part {
    let (x, z, up) = (post.x.abs(), post.z.abs(), p.y - SPRING);
    let tunnel = |from_post: f64| arch(2.0 - from_post, up, 1.85);
    let rib = |side: f64, from_post: f64, half: f64, depth: f64, number: i64| {
        let (inside, around) = tunnel(from_post);
        let (a, b) = (side - half, inside - depth);
        let chamfered = both(a.max(b), (a + b + 0.05) * 0.707, 1.5 * wear);
        let own = seed + number + 7 * (cell(post * 0.1) % 97) * (number / 5);
        dressed(chamfered.max(-up), around, own)
    };
    let (inside, across) = tunnel(x.max(z));
    let along = if x > z { p.z } else { p.x };
    let web = Part {
        away: inside.max(-up),
        kind: Kind::Brick,
        along,
        across,
        seed: 0,
    };
    let diagonal = rib((x - z).abs() * 0.707, (x + z) / 2.0, 0.075, 0.125, 5);
    let all = web
        .or(rib(z, x, 0.13, 0.19, 3))
        .or(rib(x, z, 0.13, 0.19, 4))
        .or(diagonal);
    Part {
        away: all.away.max(-0.3 - p.x),
        ..all
    }
}

fn walls(p: V, wear: f64) -> Part {
    let wall = |away, along, seed| Part {
        away,
        kind: Kind::Wall,
        along,
        across: p.y,
        seed,
    };
    // An opening has a ring of wedges around it.
    let pierce = |solid: Part, hole: (f64, f64), up: f64, seed: i64| {
        let away = both(solid.away, hole.0, wear);
        if up > 0.0 && hole.0 > -0.26 {
            dressed(away, 1.3 * hole.1, seed)
        } else {
            Part { away, ..solid }
        }
    };
    let door = arch((p.x - 1.5 * BAY).abs(), p.y - 2.3, 0.8);
    let end = pierce(
        wall((p.z - LENGTH - 0.3).abs() - 0.3, p.x, 1),
        door,
        p.y - 2.3,
        2,
    );
    let blind = wall(WIDTH - p.x, p.z, 3).or(end);
    if p.x > 1.5 {
        return blind;
    }
    // Each window has two lights, a small column between them, and a round eye above.
    let (side, seed) = (
        offset(p.z - BAY / 2.0, BAY).abs(),
        11 * floor(2.0 * p.z / BAY),
    );
    let (inside, around) = arch(side + 0.25, p.y - SPRING, 1.45);
    let opening = (inside.min(p.y - 0.5), around);
    let outer = pierce(
        wall((p.x + 0.28).abs() - 0.28, p.z + p.x, 5),
        opening,
        p.y - SPRING,
        seed,
    );
    let lights = arch((side - 0.62).abs() + 0.1, p.y - 2.1, 0.61)
        .0
        .max(2.1 - p.y);
    let holes = lights.max(0.36 - hypot(side, p.y - 3.04));
    let plate = wall(both((p.x + 0.3).abs() - 0.1, holes, 0.03 + wear), p.z, 6);
    let small = column(
        v(p.x + 0.3, p.y - 0.5, offset(side, 1.2)) * 3.0,
        4.8,
        floor(p.z / BAY),
        wear,
    );
    blind.or(outer).or(plate).or(Part {
        away: small.away / 3.0,
        across: 0.0,
        ..small
    })
}

fn stair(p: V, wear: f64) -> Part {
    let step = |n: f64| {
        let outline = ((p.x - 1.5 * BAY).abs() - 1.3).max(LENGTH - 1.4 + 0.33 * n - p.z);
        let away = both(outline, p.y - 0.17 * n, 0.02 + wear);
        dressed(away, 0.4 * p.x, n as i64)
    };
    step(1.0).or(step(2.0)).or(step(3.0))
}

fn jars(p: V) -> Part {
    let jar = |x: f64, z: f64, size: f64| {
        let (r, y) = (hypot(p.x - x, p.z - z) / size, p.y / size);
        let belly = hypot(r, (y - 0.6) * if y < 0.6 { 0.52 } else { 1.05 }) - 0.34;
        let body = belly.min((r - 0.15).max(y - 0.97)).max(0.11 - r);
        let away = size * body.min(hypot(r - 0.15, y - 0.97) - 0.032);
        Part {
            away,
            kind: Kind::Clay,
            along: 0.0,
            across: 0.0,
            seed: floor(10.0 * z),
        }
    };
    jar(2.35, 10.9, 0.86)
        .or(jar(9.6, 14.6, 1.0))
        .or(jar(9.65, 15.4, 0.85))
}
