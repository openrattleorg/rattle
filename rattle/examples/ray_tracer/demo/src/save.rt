// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Writes a scene in the format that `claim` reads.

use optics::{Color, Point, Scene, Shape, Thing};

pub fn file(scene: &Scene) -> Vec<u8> {
    let (mut file, camera) = (File(Vec::new()), scene.camera);
    file.word(scene.width);
    file.word(scene.height);
    for point in [camera.eye, camera.corner, camera.right, camera.down] {
        file.point(point);
    }
    file.point(scene.sun.center);
    file.word(scene.sun.radius as u16);
    file.color(scene.sun.color);
    file.color(scene.sky);
    file.count(scene.things.len());
    file.count(scene.noise.len());
    for thing in &scene.things {
        file.thing(*thing);
    }
    for throw in &scene.noise {
        for die in *throw {
            file.word(die);
        }
    }
    file.0
}

struct File(Vec<u8>);

impl File {
    fn word(&mut self, word: u16) {
        self.0.extend_from_slice(&word.to_le_bytes());
    }

    fn count(&mut self, count: usize) {
        self.0.extend_from_slice(&(count as u32).to_le_bytes());
    }

    fn point(&mut self, point: Point) {
        for number in [point.x, point.y, point.z] {
            self.word(number as u16);
        }
    }

    fn color(&mut self, it: Color) {
        self.0.extend_from_slice(&[it.red, it.green, it.blue]);
    }

    fn thing(&mut self, thing: Thing) {
        let (kind, first, second) = match thing.shape {
            Shape::Ball { center, radius: x } => (0, center, Point { x, y: 0, z: 0 }),
            Shape::Block { low, high } => (1, low, high),
        };
        self.color(thing.color);
        self.0.push(thing.gloss);
        self.color(thing.glow);
        self.0.push(kind);
        self.point(first);
        self.point(second);
    }
}
