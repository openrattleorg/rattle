// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The bookcase and its books.

use crate::room::set::{Set, matte, shiny};
use crate::room::texture::{grain, mottle, noise, speck};
use crate::tools::curves::{hypot, ramp, steps, wrap, zigzag};
use crate::tools::random::Random;
use crate::tools::vector::{V, v};

pub const WALNUT: V = v(60.0, 37.0, 24.0);
const PAPER: V = v(196.0, 178.0, 142.0);
const CLOTHS: [V; 14] = [
    v(92.0, 28.0, 23.0),
    v(30.0, 48.0, 40.0),
    v(27.0, 37.0, 58.0),
    v(176.0, 160.0, 128.0),
    v(100.0, 62.0, 36.0),
    v(22.0, 21.0, 21.0),
    v(200.0, 194.0, 178.0),
    v(56.0, 35.0, 25.0),
    v(150.0, 110.0, 52.0),
    v(70.0, 90.0, 102.0),
    v(150.0, 56.0, 30.0),
    v(122.0, 108.0, 86.0),
    v(34.0, 31.0, 30.0),
    v(186.0, 176.0, 156.0),
];

#[derive(Clone, Copy)]
struct Book {
    thick: f64,
    tall: f64,
    cloth: V,
    series: f64,
    seed: f64,
}

impl Book {
    fn new(set: &mut Set, room: f64) -> Book {
        let cloth = CLOTHS[set.pick(0.0, 14.0) as usize].fade(WALNUT, 0.16) * set.pick(0.6, 1.0)
            + set.stray(2.0);
        let thick = 11.0 + set.pick(1.0, 7.0) * set.pick(1.0, 6.0);
        Book {
            thick,
            tall: room * set.pick(0.6, 0.9),
            cloth,
            series: set.pick(0.0, 1e5),
            seed: set.pick(0.0, 1e4),
        }
    }

    /// The color at a place on its spine.
    fn spine(self, across: f64, up: f64) -> V {
        let own = |k: f64| speck(self.series, k);
        let (side, height) = ((across - self.thick / 2.0).abs(), up / self.tall);
        let (gilt, mut ground) = (v(176.0, 136.0, 68.0), self.cloth);
        let letter = speck(across / 2.0 + self.seed, up / 3.0);
        if own(1.0) < 0.35 {
            // An old book has a label and gilt rules,
            let label = height > 0.64 && height < 0.8;
            if label && own(2.0) < 0.6 {
                ground = CLOTHS[(own(3.0) * 3.0) as usize] * 0.7;
            }
            let panel = if own(4.0) < 0.5 { 0.166 } else { 0.76 };
            let rule = zigzag(height - 0.14, panel) * self.tall < 1.6;
            let title = label && wrap(up, 10.0) < 5.0 && side < 0.32 * self.thick;
            if rule || title {
                ground = ground.fade(gilt, 0.1 + 0.8 * letter);
            }
        } else {
            // and a new one has a jacket with its title down the middle.
            if own(2.0) < 0.4 && (height - own(3.0).round()).abs() < 0.1 + 0.25 * own(4.0) {
                ground = CLOTHS[(own(5.0) * 14.0) as usize];
            }
            let ink = if ground.y > 85.0 {
                v(26.0, 22.0, 22.0)
            } else {
                PAPER
            };
            let word = height < 0.9
                && height > 0.25 + 0.35 * speck(self.seed, 1.0)
                && speck(self.seed, up / 7.0) > 0.2;
            if word && side < 1.5 + 0.16 * self.thick * own(6.0) && letter > 0.38 {
                ground = ground.fade(ink, 0.8);
            }
            if hypot(side, up - 18.0) < 5.0 {
                ground = ground.fade(ink, letter);
            }
        }
        let blotch = mottle(v(across, up / 2.0, self.seed), 24.0);
        let rubbed = ramp(
            4.0,
            0.0,
            (self.thick / 2.0 - side).min(up).min(self.tall - up),
        );
        ground.fade(PAPER * 0.7, rubbed * (0.12 + 0.5 * blotch)) * (1.0 + 0.16 * blotch)
    }

    fn stand(self, set: &mut Set, foot: V, lean: f64) {
        let wide = self.thick / (self.thick / 2.0).round();
        for up in steps(0.0, self.tall, 2.4) {
            let p = foot + v(lean * up, up, 0.0);
            let size = v(self.thick, 2.4, 160.0);
            set.block(p - v(0.0, 0.0, 160.0), size, matte(self.cloth));
            for across in steps(0.0, self.thick - 0.1, wide) {
                let t = (across + wide / 2.0) / self.thick;
                let size = v(wide, 2.4, 0.4 + 0.55 * self.thick * t * (1.0 - t));
                let coat = matte(self.spine(t * self.thick, up));
                set.block(p + v(across, 0.0, 0.0), size, coat);
            }
        }
    }
}

/// Gives the top of the pile.
pub fn pile(set: &mut Set, mut foot: V, count: i32, angle: f64, room: f64) -> V {
    for _ in 0..count {
        let (book, askew) = (Book::new(set, room), angle + set.pick(-0.2, 0.2));
        let (long, wide) = (book.tall / 2.0, book.tall * 0.36);
        // A turned grid of blocks would overlap, so this one is sheared to follow the spine.
        let (sin, cos) = askew.sin_cos();
        let cell = |height: f64| v(2.0, height, 2.0 / cos);
        for column in steps(-book.tall, book.tall, 2.0) {
            for z in steps(-wide, wide, 2.0) {
                let x = (column - z * sin) / cos;
                let p = foot + v(x, 0.0, z).turn(askew);
                let edge = (long - x.abs()).min(wide + z);
                if edge < 0.0 {
                    continue;
                }
                let cover = matte(book.cloth * (1.0 + 0.15 * noise(p * 0.03)));
                set.block(p + v(0.0, book.thick - 2.4, 0.0), cell(2.4), cover);
                if edge < 8.0 {
                    set.block(p, cell(2.4), cover);
                }
                if z >= wide - 2.0 || (edge > 3.0 && edge < 8.0) {
                    for y in steps(0.0, book.thick - 2.4, 2.0) {
                        let leaf = PAPER * (0.75 + 0.25 * speck(y, book.seed));
                        let tint = if z >= wide - 2.0 {
                            book.spine(y, x + long)
                        } else {
                            leaf
                        };
                        set.block(p + v(0.0, y, 0.0), cell(2.0), matte(tint));
                    }
                }
            }
        }
        foot.y += book.thick + 0.6;
    }
    foot
}

pub fn build(set: &mut Set) {
    let levels = [
        100.0, 470.0, 810.0, 1120.0, 1420.0, 1700.0, 1980.0, 2260.0, 2540.0,
    ];
    let back = v(2340.0, 2700.0, 40.0);
    set.block(v(1900.0, 0.0, -20.0), back, matte(WALNUT));
    let flat = |p: V| shiny(WALNUT * grain(p.x, p.y + p.z, p.y / 90.0), 0.08);
    let plinth = v(2340.0, 74.0, 20.0);
    set.tiled(v(1900.0, 0.0, 260.0), plinth, v(16.0, 2.0, 20.0), flat);
    for left in steps(1900.0, 4300.0, 780.0) {
        let upright = |p: V| shiny(WALNUT * grain(p.y, p.x + p.z, left), 0.08);
        let low = v(left - 17.0, 0.0, 0.0);
        let side = v(34.0, 2700.0, 300.0);
        set.tiled(low, side, v(34.0, 24.0, 3.0), upright);
        let low = v(left - 22.0, 0.0, 300.0);
        let trim = v(44.0, 2700.0, 8.0);
        set.tiled(low, trim, v(2.0, 16.0, 8.0), upright);
    }
    for level in 0..7 {
        let (y, room): (f64, f64) = (levels[level], levels[level + 1] - levels[level] - 28.0);
        let plank = v(2340.0, 28.0, 296.0);
        set.tiled(v(1900.0, y - 28.0, 0.0), plank, v(30.0, 28.0, 5.0), flat);
        let lip = v(2340.0, 26.0, 3.0);
        set.tiled(v(1900.0, y - 27.0, 296.0), lip, v(16.0, 2.0, 3.0), flat);
        for bay in 0..3 {
            set.random = Random((77 + 1000 * level + 50000 * bay) as i64);
            let start = v(1919.0 + 780.0 * bay as f64, y, 0.0);
            shelf(set, start, room, (3 * level + 5 * bay) % 7);
        }
    }
}

fn shelf(set: &mut Set, start: V, room: f64, kind: usize) {
    let end = [740.0, 650.0, 450.0, 740.0, 690.0, 520.0, 740.0][kind];
    let (mut x, mut book, mut front) = (0.0, Book::new(set, room), 270.0);
    while x + book.thick < end {
        let foot = start + v(x, 0.0, front + set.pick(-3.0, 3.0));
        let lean = set.pick(-0.008, 0.008);
        book.stand(set, foot, lean);
        x += book.thick + set.pick(0.8, 3.0);
        book = Book {
            seed: book.seed + 71.0,
            cloth: book.cloth * set.pick(0.88, 1.1),
            ..book
        };
        let sequel = if speck(book.series, 1.0) < 0.2 {
            0.72
        } else {
            0.08
        };
        if set.pick(0.0, 1.0) > sequel {
            book = Book::new(set, room);
            front = set.pick(256.0, 284.0);
        }
    }
    if kind == 2 {
        pile(set, start + v(600.0, 0.0, 195.0), 5, 0.0, 280.0);
    } else if x + book.thick + 40.0 < 740.0 {
        book.stand(set, start + v(x + 0.2 * book.tall, 0.0, front), -0.2);
    }
    if kind == 5 {
        vase(set, start + v(668.0, 3.0, 220.0));
    }
}

fn vase(set: &mut Set, foot: V) {
    let (tall, neck) = (set.pick(130.0, 210.0), set.pick(4.2, 5.6));
    let side = |t: f64| (36.0 + 21.0 * (neck * t).sin(), tall * t);
    let outline: Vec<_> = steps(0.0, 1.0, 0.04).into_iter().map(side).collect();
    let glaze = v(84.0, 76.0, 62.0).fade(v(46.0, 62.0, 60.0), set.pick(-1.0, 1.5));
    let coat = |p: V| shiny(glaze * (1.0 + 0.5 * mottle(p, 30.0)), 0.3);
    set.lathe(foot, &outline, 4.0, coat);
}
