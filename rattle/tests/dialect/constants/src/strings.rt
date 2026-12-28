// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Equal strings in a body share a static.

pub fn check() {
    let (first, other, again) = ("one", "two", "one");
    assert!(first == again && first != other);
    assert!(first.as_ptr() as usize == again.as_ptr() as usize);
}
