// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The root's `extern crate` gives this module `library` and `count!`.

macro_rules! function {
    ($name:ident $body:block) => { fn $name() -> u8 $body };
}

function!(from_block {
    const FIRST: u8 = 1;
    assert!(FIRST == library::one());
    FIRST
});

pub fn check() {
    assert!(from_block() == count!(A));
}
