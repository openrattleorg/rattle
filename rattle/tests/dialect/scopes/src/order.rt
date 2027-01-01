// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

macro_rules! inner {
    () => { 10 };
}

fn before() -> u8 {
    assert!(matches!(1, 1));
    inner!()
}

#[macro_use]
mod open {
    macro_rules! inner {
        () => { 20 };
    }
}

mod closed {
    macro_rules! inner {
        () => { 30 };
    }

    pub const OWN: u8 = inner!();
}

macro_rules! matches {
    () => { 40 };
}

pub fn check() {
    assert!(before() == 10 && inner!() == 20 && closed::OWN == 30 && matches!() == 40);
    assert!(shelf::outer!() == 1);
}
