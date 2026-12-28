// Modified by Anthropic, 2026-12-14
// See NOTICE for its origin and license.

const LIMIT: u8 = {
    const LIMIT: u8 = 2;
    LIMIT
};

/// Its blocks are numbered apart from those of `LIMIT`.
const PAIR: [u8; 2] = [
    {
        const PART: u8 = 3;
        PART
    },
    {
        const PART: u8 = 4;
        PART
    },
];

macro_rules! constant {
    ($name:ident = $value:expr) => { const $name: u8 = $value; };
}

fn variables() {
    let step: u8 = 1;
    let mut total: u8 = 0;
    macro_rules! add {
        ($extra:expr) => { total += step + $extra };
    }

    let step: u8 = 10;
    add!(step);
    assert!(total == 11);
}

fn labels() -> u8 {
    'exit: loop {
        macro_rules! leave {
            () => { break 'exit 1 };
        }
        'exit: loop {
            leave!();
        };
        return 2;
    }
}

fn items() {
    constant!(BASE = 3);
    let step: u8 = 1;
    macro_rules! next {
        () => { BASE + step };
    }

    let step: u8 = 10;
    assert!(next!() + step == 14 && shelf::count!(A B) == LIMIT);
}

struct Dial;

trait Near {
    fn read(&self) -> u8 {
        1
    }
}

impl Near for &Dial {}

mod unimported {
    pub trait Far {
        fn read(&self) -> u8 {
            2
        }

        fn nested(&self) -> u8;
    }
}

impl unimported::Far for Dial {
    fn nested(&self) -> u8 {
        fn inner(dial: &Dial) -> u8 {
            dial.read()
        }
        inner(self)
    }
}

mod writers {
    macro_rules! limit {
        ($value:expr) => { const LIMIT: u8 = $value; };
    }
    pub(crate) use limit;
}

use writers::limit as bound;

macro_rules! call {
    ($name:ident) => { $name!(6); };
}

fn imported() -> u8 {
    use self::writers as all;
    use all::limit;
    limit!(4);
    LIMIT
}

mod others {
    macro_rules! limit {
        ($value:expr) => { const LIMIT: u8 = 9; };
    }
    pub(crate) use limit;
}

fn imported_outside_a_block() -> u8 {
    use writers::limit;
    {
        use self::others as writers;
        limit!(7);
        LIMIT
    }
}

fn renamed() -> u8 {
    bound!(5);
    LIMIT
}

fn passed() -> u8 {
    call!(bound);
    LIMIT
}

pub fn check() {
    assert!(imported_outside_a_block() == 7);
    assert!(imported() == 4 && renamed() == 5 && passed() == 6);
    assert!(unimported::Far::nested(&Dial) == 2);
    variables();
    assert!(labels() == 1);
    items();
    assert!(PAIR[0] == 3 && PAIR[1] == 4);
}
