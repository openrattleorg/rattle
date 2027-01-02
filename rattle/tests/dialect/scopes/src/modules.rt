// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use shelf::prelude::*;

mod left {
    pub use super::right::*;

    pub const LEFT: u8 = 1;

    pub trait Same {}
}

mod right {
    pub use super::left::*;

    pub const RIGHT: u8 = 2;
}

mod other {
    pub trait Same {}
}

mod u16 {
    pub const MAX: u8 = 7;
}

use left::*;
use other::*;

trait Start {
    fn start() -> u8;
}

trait Restart {
    fn start() -> u8;
}

trait Vehicle {
    type Motor: Start;
}

struct Engine;

// Each waits for the next.
type Drive = Power;
type Power = Plant;
type Plant = Engine;

impl Engine {
    fn start() -> u8 {
        4
    }
}

mod distant {
    impl super::Start for super::Engine {
        fn start() -> u8 {
            5
        }
    }
}

fn start_any<V: Vehicle>() -> u8 {
    impl Vehicle for bool {
        type Motor = Drive;
    }
    V::Motor::start()
}

trait Spell {
    fn to_string(&self) -> u8 {
        6
    }
}

impl Spell for Engine {}

macro_rules! opened {
    ($($module:ident $name:ident)*) => {
        $(mod $module { use super::*; pub const $name: u8 = LEFT; } pub use $module::*;)*
    };
}

// So many globs are searched through an index.
opened!(a A b B c C d D e E f F g G h H i I j J k K l L m M n N o O p P q Q);

pub fn check() {
    mod local {
        pub(super) fn sum() -> u8 {
            super::LEFT + super::RIGHT
        }
    }

    assert!(local::sum() == 3 && right::LEFT == 1);
    assert!(shelf::one().twice() == shelf::hidden() && shelf::Book.pages() == 3);
    assert!(Engine::to_string(&Engine) == 6 && A + Q + RIGHT == 4);
    assert!(u16::MAX == 7 && u16::MIN == 0);
    assert!(start_any::<bool>() == 5 && <bool as Vehicle>::Motor::start() == 4);
}
