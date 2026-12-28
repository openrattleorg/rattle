// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! When things overlap at random, some of their faces round to the same place and would z-fight.

use crate::tools::props::at;
use optics::{Shape, Thing};
use std::collections::HashSet;

/// Where two blocks share a face and look different, cuts the earlier out of the later.
/// Also drops repeated balls and flat blocks. The same volume stays filled.
pub fn untie(things: Vec<Thing>) -> Vec<Thing> {
    let (mut kept, mut pieces) = (Vec::new(), Vec::new());
    let (mut balls, mut blocks) = (HashSet::new(), Tree::new(EVERYWHERE));
    for thing in things {
        match thing.shape {
            Shape::Ball { center, radius } => {
                if balls.insert([center.x, center.y, center.z, radius]) {
                    kept.push(thing);
                }
            }
            Shape::Block { low, high } => pieces.push(Block {
                low: [low.x, low.y, low.z],
                high: [high.x, high.y, high.z],
                look: look(thing),
            }),
        }
        while let Some(piece) = pieces.pop() {
            if let Some(rival) = blocks.rival(piece) {
                piece.cut(rival, &mut pieces);
            } else if (0..3).all(|i| piece.low[i] < piece.high[i]) {
                blocks.insert(piece);
                let shape = piece.shape();
                kept.push(Thing { shape, ..thing });
            }
        }
    }
    kept
}

fn look(thing: Thing) -> [u8; 7] {
    let (a, b) = (thing.color, thing.glow);
    [a.red, a.green, a.blue, thing.gloss, b.red, b.green, b.blue]
}

#[derive(Clone, Copy)]
struct Block {
    low: [i16; 3],
    high: [i16; 3],
    look: [u8; 7],
}

const EVERYWHERE: Block = Block {
    low: [i16::MIN; 3],
    high: [i16::MAX; 3],
    look: [0; 7],
};

impl Block {
    fn shape(self) -> Shape {
        let [low, high] = [self.low, self.high].map(|[x, y, z]| at(x, y, z));
        Shape::Block { low, high }
    }

    fn overlaps(self, other: Block) -> bool {
        let on = |i: usize| self.low[i] < other.high[i] && other.low[i] < self.high[i];
        on(0) && on(1) && on(2)
    }

    fn ties(self, other: Block) -> bool {
        self.overlaps(other)
            && self.look != other.look
            && (0..3).any(|i| self.low[i] == other.low[i] || self.high[i] == other.high[i])
    }

    fn split(self, axis: usize, place: i16) -> (Block, Block) {
        let (mut below, mut above) = (self, self);
        (below.high[axis], above.low[axis]) = (place, place);
        (below, above)
    }

    /// Adds the pieces that lie outside the hole.
    fn cut(mut self, hole: Block, pieces: &mut Vec<Block>) {
        for axis in [0, 2, 1] {
            if self.low[axis] < hole.low[axis] {
                let (piece, rest) = self.split(axis, hole.low[axis]);
                pieces.push(piece);
                self = rest;
            }
            if hole.high[axis] < self.high[axis] {
                let (rest, piece) = self.split(axis, hole.high[axis]);
                pieces.push(piece);
                self = rest;
            }
        }
    }
}

/// The blocks in a space. Once it is crowded, its halves hold them.
struct Tree {
    space: Block,
    blocks: Vec<Block>,
    halves: Vec<Tree>,
}

impl Tree {
    fn new(space: Block) -> Tree {
        Tree {
            space,
            blocks: Vec::new(),
            halves: Vec::new(),
        }
    }

    fn rival(&self, block: Block) -> Option<Block> {
        if !self.space.overlaps(block) {
            return None;
        }
        let here = self.blocks.iter().copied().find(|it| it.ties(block));
        here.or_else(|| self.halves.iter().find_map(|half| half.rival(block)))
    }

    fn insert(&mut self, block: Block) {
        if !self.space.overlaps(block) {
            return;
        }
        if self.blocks.len() == 64 {
            self.divide();
        }
        if self.halves.is_empty() {
            self.blocks.push(block);
        }
        for half in &mut self.halves {
            half.insert(block);
        }
    }

    fn divide(&mut self) {
        let Block { low, high, .. } = self.space;
        let width = |axis: &usize| high[*axis].abs_diff(low[*axis]);
        let axis = (0..3).max_by_key(width).unwrap();
        if width(&axis) > 16 {
            let (below, above) = self.space.split(axis, low[axis] / 2 + high[axis] / 2);
            self.halves = vec![Tree::new(below), Tree::new(above)];
            for block in std::mem::take(&mut self.blocks) {
                self.insert(block);
            }
        }
    }
}
