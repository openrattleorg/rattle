// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Books in worn, gilt leather.

use crate::desk::set::{Paint, Set, paint};
use crate::desk::texture::{cloud, noise};
use crate::tools::curves::{bump, offset, ramp};
use crate::tools::vector::{Frame, V, circle, v};
use std::f64::consts::PI;

fn leather(p: V, dye: V, edge: f64, gilt: f64) -> (V, Paint) {
    let (mottle, fleck) = (cloud(p * 0.05, 5), cloud(p * 0.6, 3));
    let worn = ramp(0.5, 1.2, 0.8 * edge + 0.6 * mottle + 0.55 * fleck);
    let color = (dye * (1.0 + 0.6 * mottle + 0.25 * fleck)).mix(v(0.27, 0.17, 0.1), worn);
    let hide = paint(color).gloss(0.3 - 0.3 * worn);
    let leaf = paint(v(0.62, 0.37, 0.13)).gloss(0.55);
    let warp = 0.4 * noise(p * 0.03) + 0.08 * fleck;
    (
        p + v(warp, warp, warp),
        if gilt + 0.6 * fleck - worn > 0.5 {
            leaf
        } else {
            hide
        },
    )
}

/// It lies with its spine to the front. The origin is the spine's lower left.
pub fn book(set: &mut Set, book: Frame, size: V, dye: V) {
    // The cover.
    set.skin(0.42, 0.75, |a, b| {
        let (x, z) = (size.x * a, size.z * b);
        let inset = x.min(size.x - x).min(z).min(size.z - z);
        let gilt = bump(inset - 8.0, 0.9) + bump(inset - 10.5, 0.6);
        let y = size.y - 0.9 * bump(z - 3.0, 2.5) - 0.1 * gilt;
        leather(book.at(v(x, y, -z)), dye, bump(inset, 6.0), gilt)
    });

    // The spine has six panels, with a flower in each.
    set.skin(0.28, 0.5, |a, b| {
        let (x, arc) = (offset(6.0 * a, 1.0).abs() * size.x / 6.0, circle(0.5 * b));
        let (band, y) = (bump(x, 2.8), -0.5 * size.y * arc.x);
        let q = v(size.x / 12.0 - x, y, 0.0);
        let petals = 6.5 - 7.0 * (q.unit().x * q.unit().y).abs();
        let flower = bump(q.length() - petals, 1.0) + bump(q.length(), 2.6);
        let rules = bump(x - 4.0, 0.7) + bump(x - 5.6, 0.5);
        let p = v(size.x * a, 0.5 * size.y + y, (6.5 + 1.7 * band) * arc.z);
        let edge = 0.8 * band + bump(arc.z, 0.6);
        leather(book.at(p), dye, edge, flower + rules)
    });

    // The boards' edges and the pages.
    for y in [1.5, size.y - 1.5] {
        set.skin(0.4, 0.7, |a, b| {
            let p = v(-1.5 * circle(b).z, y + 1.5 * circle(b).x, -size.z * a);
            leather(book.at(p), dye, 0.8, 0.0)
        });
    }
    set.skin(0.3, 0.5, |a, b| {
        let leaf = noise(v(3.0 * a, 2.2 * size.y * b, size.x));
        let z = (size.z - 3.0) * (a - 1.0) + 4.0 * (PI * b).sin();
        let p = v(3.0 + 0.2 * leaf, 1.0 + (size.y - 3.0) * b, z);
        let foxing = 0.35 * noise(v(a, 2.0 * p.y, 0.0)) + 0.3 * cloud(p * 0.1, 3);
        (book.at(p), paint(v(0.4, 0.28, 0.16) * (1.0 + foxing)))
    });
}
