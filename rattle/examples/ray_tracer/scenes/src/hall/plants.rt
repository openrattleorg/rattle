// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The garden, and what has crept or blown in from it.

use crate::hall::building::BAY;
use crate::hall::grains::{View, away, ball, block, slope};
use crate::hall::texture::{jitter, noise, wobble};
use crate::tools::vector::{UP, V, v};
use optics::Thing;

fn leaf(things: &mut Vec<Thing>, at: V, normal: V, size: f64, color: V, seed: i64) {
    let length = normal.cross(jitter(seed)).unit();
    let width = normal.cross(length).unit();
    for i in -7..8 {
        for j in -5..6 {
            let (a, b) = (i as f64 / 7.0, j as f64 / 7.0);
            if b.abs() <= 0.68 * (1.0 - a * a) * (1.0 - 0.4 * a) {
                let curl = 0.3 * b * b + 0.25 * wobble(seed).abs() * a * a;
                let spot = at + (length * a + width * b + normal * curl) * size;
                let shade = color * (1.0 + 0.3 * noise(spot * 60.0));
                things.push(ball(spot, 0.115 * size, shade, 0.01));
            }
        }
    }
}

fn ivy(things: &mut Vec<Thing>, mut p: V, seed: i64) {
    let mut heading = UP;
    for n in 1000 * seed..1000 * seed + 260 + (170.0 * wobble(seed)) as i64 {
        let normal = slope(p, 0.02).unit();
        heading = (heading + jitter(n) * 0.25 + v(0.0, 0.04, 0.0)).unit();
        p = p + heading * 0.008 - normal * (0.5 * (away(p) - 0.005));
        things.push(ball(p, 0.005, v(0.16, 0.13, 0.1), 0.0));
        if n % 5 == 0 {
            let green = v(0.13, 0.2, 0.11).mix(v(0.3, 0.4, 0.18), wobble(n).abs());
            let facing = (normal + jitter(n + 1) * 0.6 + v(0.0, 0.5, 0.0)).unit();
            let at = p + normal * 0.05 + jitter(n + 2) * 0.06;
            leaf(things, at, facing, 0.036 + 0.013 * wobble(n + 3), green, n);
        }
    }
}

fn bough(things: &mut Vec<Thing>, view: View, from: V, reach: V, forks: i64, green: V, seed: i64) {
    let (tip, radius) = (from + reach, 0.004 + 0.03 * reach.dot(reach));
    if tip.z < 28.5 && (forks > 2 || view.sees(tip) || view.sees(tip.by(1.0, -1.0, 1.0))) {
        let bark = v(0.14, 0.12, 0.1);
        things.extend((0..30).map(|i| ball(from.mix(tip, i as f64 / 30.0), radius, bark, 0.0)));
        for n in 99 * seed..99 * seed + if forks < 3 { 22 } else { 0 } {
            let at = from.mix(tip, wobble(n).abs()) + jitter(n) * 0.13;
            let (blade, shade) = (jitter(-n).unit() * 0.013, green * (1.0 + 0.6 * wobble(-n)));
            for (i, width) in [(0.0, 0.008), (1.0, 0.011), (2.0, 0.009), (3.0, 0.005)] {
                things.push(ball(at + blade * i, width, shade, 0.0));
            }
        }
    }
    for n in 3 * seed..3 * seed + if forks > 0 { 3 } else { 0 } {
        let next = (reach.unit() + jitter(n) * 0.95).unit() * (0.8 * reach.length());
        let fork = from.mix(tip, 1.0 - 0.2 * (n % 3) as f64);
        bough(things, view, fork, next, forks - 1, green, n);
    }
}

pub fn plant(things: &mut Vec<Thing>, view: View) {
    let lawn = v(0.3, 0.32, 0.22);
    things.push(block(v(-14.0, -1.0, -0.5), v(14.0, -0.06, 28.5), lawn, 0.0));
    for n in 0..40 {
        let root = match n {
            0..=4 => v(2.6 + 0.9 * n as f64, -0.3, 27.3),
            _ => v(-8.0 + 2.5 * wobble(n), -0.3, 10.5 + 0.35 * n as f64),
        };
        let green = v(0.28, 0.36, 0.2).mix(v(0.52, 0.54, 0.26), wobble(n + 50).abs());
        let size = if n % 5 == 0 {
            1.45
        } else {
            0.62 + 0.2 * wobble(n + 99)
        };
        bough(things, view, root, v(0.0, size, 0.0), 6, green, n + 1);
    }
    for n in 0..50 {
        let root = v(0.15, 0.3, BAY * (3 + n % 3) as f64 + 0.6 * wobble(n + 70));
        ivy(things, root, n);
    }
    // Fallen leaves gather by the windows and in corners.
    for n in 0..9000 {
        let p = v(5.0, 0.03, 12.0) + jitter(n).by(5.0, 0.0, 9.0);
        let sheltered = away(p + v(0.0, 0.3, 0.0)) < 0.27;
        let chance = 0.02 + 0.25 * noise(p).max(0.0) / p.x + if sheltered { 0.4 } else { 0.0 };
        if wobble(n + 7).abs() < chance {
            let at = v(p.x, (p.y - away(p) + 0.006).max(0.0), p.z);
            let brown = v(0.22, 0.16, 0.12).mix(v(0.55, 0.42, 0.24), wobble(n + 9).abs());
            let normal = UP + jitter(n + 1) * 0.1;
            leaf(things, at, normal, 0.033 + 0.012 * wobble(n), brown, n + 2);
        }
    }
}
