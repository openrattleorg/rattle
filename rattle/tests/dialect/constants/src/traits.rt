// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! A trait's constants, which are methods here.

trait Packed {
    const BYTES: usize;
    const BOUNDS: [u8; 2] = [0, 1 << 4];
    const UNIT: &'static str = "byte";
    const VERSION: u8 = 3;
}

impl Packed for u16 {
    const BYTES: usize = 1 + 1;
}

impl<T: Packed> Packed for Option<T> {
    const BYTES: usize = T::BYTES;
    const UNIT: &'static str = "octet";
}

struct Revised<const N: u8>;

impl<const N: u8> Packed for Revised<N> {
    const BYTES: usize = 0;
    const VERSION: u8 = N;
}

fn version<T: Packed>(_: &T) -> u8 {
    T::VERSION
}

fn hidden() -> impl Packed {
    Revised::<7>
}

fn sum<T: Packed>() -> usize {
    T::BYTES + T::BOUNDS[1] as usize + T::UNIT.len()
}

pub fn check() {
    assert!([0u8; <Option<u16>>::BYTES].len() == 2);
    assert!(sum::<u16>() == 22 && sum::<Option<u16>>() == 23);
    assert!(matches!(3, u16::VERSION));
    assert!(version(&Revised::<5>) == 5 && version(&hidden()) == 7);
}
