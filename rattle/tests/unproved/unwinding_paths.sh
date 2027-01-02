#!/bin/bash
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

# Checks that no build with `--panic unwind` loses a panic on its way. The compiler leaves out the test after a call that
# can't leave a panic behind, so each step here reaches one in a way that is hard to see: through a pointer, a `dyn`, a
# closure, a trait's own body, recursion, a call in tail position, or after another panic was caught. Each step holds a
# value, and asks whether it was dropped and whether anything ran that comes after the panic.
# This builds the standard library from its sources and runs the program, so it needs a sandbox.
set -euo pipefail

rattle=$(realpath -s "$RATTLE")
library=$(realpath -s "$(dirname "$0")/../../library")
mkdir -p "$1"
cd "$1"

cat > app.rt << 'END'
#![dialect(Rust)]

use std::cell::Cell;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock};

/// How many `Held` were dropped, and how often a line after a panic ran.
static DROPPED: AtomicU32 = AtomicU32::new(0);
static AFTER: AtomicU32 = AtomicU32::new(0);

struct Held(u32);

impl Drop for Held {
    fn drop(&mut self) {
        DROPPED.fetch_add(self.0, Relaxed);
    }
}

fn after() {
    AFTER.fetch_add(1, Relaxed);
}

#[inline(never)]
fn fails(at: u32) -> u32 {
    if at == 0 { panic!("reached") } else { at }
}

#[inline(never)]
fn never_fails(at: u32) -> u32 {
    at.wrapping_mul(3)
}

trait Step {
    fn step(&self, at: u32) -> u32;

    fn twice(&self, at: u32) -> u32 {
        let held = Held(1);
        let it = self.step(at);
        after();
        drop(held);
        it + self.step(at)
    }
}

struct Calm;
struct Wild;

impl Step for Calm {
    fn step(&self, at: u32) -> u32 {
        never_fails(at)
    }
}

impl Step for Wild {
    fn step(&self, at: u32) -> u32 {
        fails(at)
    }
}

#[inline(never)]
fn through_pointer(call: fn(u32) -> u32, at: u32) -> u32 {
    let _held = Held(1);
    let it = call(at);
    after();
    it
}

#[inline(never)]
fn through_dyn(step: &dyn Step, at: u32) -> u32 {
    let _held = Held(1);
    let it = step.step(at);
    after();
    it
}

#[inline(never)]
fn through_bound<T: Step>(step: &T, at: u32) -> u32 {
    let _held = Held(1);
    let it = step.step(at);
    after();
    it
}

#[inline(never)]
fn through_closure(call: impl Fn(u32) -> u32, at: u32) -> u32 {
    let _held = Held(1);
    let it = call(at);
    after();
    it
}

#[inline(never)]
fn through_box(mut call: Box<dyn FnMut(u32) -> u32>, at: u32) -> u32 {
    let _held = Held(1);
    let it = call(at);
    after();
    it
}

/// Each calls the other, and only the last of all these calls panics.
#[inline(never)]
fn even(left: u32) -> u32 {
    let _held = Held(1);
    let it = if left == 0 { fails(0) } else { odd(left - 1) };
    after();
    it
}

#[inline(never)]
fn odd(left: u32) -> u32 {
    let _held = Held(1);
    let it = if left == 0 { 1 } else { even(left - 1) };
    after();
    it
}

/// In tail position there is nothing to do but to return, so the caller has to look.
#[inline(never)]
fn in_tail(at: u32) -> u32 {
    fails(at)
}

fn tail_of_tails(left: u32, at: u32) -> u32 {
    if left == 0 { in_tail(at) } else { tail_of_tails(left - 1, at) }
}

/// The panic comes in some later round, after the word was clear for many.
#[inline(never)]
fn in_a_loop(rounds: u32) -> u32 {
    let mut sum = 0;
    for it in (0..rounds).rev() {
        let _held = Held(1);
        sum += fails(it);
        if it == 0 {
            after();
        }
    }
    after();
    sum
}

/// The old value is dropped at once if the call gives a new one, and by the way out if it doesn't.
#[inline(never)]
fn assigns(at: u32) -> u32 {
    fn gives(at: u32) -> Held {
        Held(fails(at))
    }
    let mut held = Held(1);
    held = gives(at);
    after();
    held.0
}

/// A panic that was caught in here must not hide the next one.
#[inline(never)]
fn after_a_caught_one(at: u32) -> u32 {
    let _held = Held(1);
    assert!(catch_unwind(|| fails(0)).is_err());
    let it = never_fails(1) + fails(at);
    after();
    it
}

/// What a destructor catches leaves the panic that runs it as it was.
struct Catches;

impl Drop for Catches {
    fn drop(&mut self) {
        assert!(std::thread::panicking());
        assert!(catch_unwind(|| fails(0)).is_err());
        assert!(std::thread::panicking());
        DROPPED.fetch_add(1, Relaxed);
    }
}

#[inline(never)]
fn catches_on_the_way(at: u32) -> u32 {
    let _held = Held(1);
    let _catches = Catches;
    let it = fails(at);
    after();
    it
}

/// The library calls back into the program.
fn through_library(way: u32) -> u32 {
    let _held = Held(1);
    let it = match way {
        0 => (0..4).rev().map(fails).sum(),
        1 => Some(0).map_or(1, fails),
        2 => OnceLock::new().get_or_init(|| fails(0)).wrapping_add(1),
        3 => format!("{}", Shows).len() as u32,
        4 => [1u32, 2, 0].iter().copied().fold(0, |sum, it| sum + fails(it)),
        _ => {
            let cell = Cell::new(0);
            Some(1).into_iter().for_each(|_| cell.set(fails(cell.get())));
            cell.get()
        }
    };
    after();
    it
}

struct Shows;

impl std::fmt::Display for Shows {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(out, "{}", fails(0))
    }
}

/// The library's own panics: an index, a division, a sum and an `unwrap`.
#[inline(never)]
fn checked(way: u32, none: u32, list: &[u32]) -> u32 {
    let _held = Held(1);
    let it = match way {
        0 => list[none as usize + 9],
        1 => 5 / none,
        2 => none - 1,
        _ => list.get(none as usize + 9).copied().unwrap(),
    };
    after();
    it
}

/// Runs it, and says whether it panicked, dropped so many, and ran nothing after.
fn panics(drops: u32, call: impl FnOnce() -> u32) -> bool {
    DROPPED.store(0, Relaxed);
    AFTER.store(0, Relaxed);
    let ended = catch_unwind(AssertUnwindSafe(call));
    let seen = (ended.is_err(), DROPPED.load(Relaxed), AFTER.load(Relaxed));
    if seen != (true, drops, 0) {
        eprintln!("panicked, dropped, went on: {seen:?} and not {drops} dropped");
    }
    seen == (true, drops, 0) && !std::thread::panicking()
}

/// Each step, with how many values it holds.
const STEPS: &[(&str, u32, fn() -> u32)] = &[
    ("pointer", 1, || through_pointer(fails, 0)),
    ("dyn", 1, || through_dyn(&Wild, 0)),
    ("bound", 1, || through_bound(&Wild, 0)),
    ("default body", 1, || Wild.twice(0)),
    ("closure", 1, || through_closure(|it| never_fails(1) + fails(it), 0)),
    ("box", 1, || through_box(Box::new(|it| fails(it)), 0)),
    ("each other", 7, || even(6)),
    ("tail", 1, || through_pointer(in_tail, 0)),
    ("tails", 1, || through_closure(|it| tail_of_tails(5, it), 0)),
    ("loop", 9, || in_a_loop(9)),
    ("assigned", 1, || assigns(0)),
    ("caught before", 1, || after_a_caught_one(0)),
    ("caught on the way", 2, || catches_on_the_way(0)),
    ("map", 1, || through_library(0)),
    ("map_or", 1, || through_library(1)),
    ("get_or_init", 1, || through_library(2)),
    ("format", 1, || through_library(3)),
    ("fold", 1, || through_library(4)),
    ("for_each", 1, || through_library(5)),
    ("index", 1, || checked(0, 0, &[1])),
    ("division", 1, || checked(1, 0, &[1])),
    ("overflow", 1, || checked(2, 0, &[1])),
    ("unwrap", 1, || checked(3, 0, &[1])),
];

fn main() -> std::process::ExitCode {
    std::panic::set_hook(Box::new(|_| {}));
    let mut wrong = 0;
    // The second round finds what the first left behind.
    for round in 1..=2 {
        for (name, drops, step) in STEPS {
            if !panics(*drops, step) {
                eprintln!("{name} goes wrong in round {round}");
                wrong += 1;
            }
        }
    }

    // The same calls without a panic go on to their end.
    let calm = through_pointer(never_fails, 1) + through_dyn(&Calm, 1) + through_bound(&Calm, 1) + Calm.twice(1);
    if calm != 15 || odd(6) != 1 || assigns(2) != 2 || after_a_caught_one(2) != 5 {
        eprintln!("a call without a panic goes wrong");
        wrong += 1;
    }

    // A lock that a panic left hears of it, and only that one.
    let (left, other) = (Mutex::new(1), Mutex::new(1));
    let ended = catch_unwind(AssertUnwindSafe(|| {
        let _guard = left.lock();
        fails(0)
    }));
    drop(other.lock());
    if ended.is_ok() || !left.is_poisoned() || other.is_poisoned() {
        eprintln!("a lock goes wrong");
        wrong += 1;
    }
    std::process::ExitCode::from(wrong)
}
END

for level in --baseline "" -O3 "-O3 --whole-program"; do
    app=app${level// /}
    # shellcheck disable=SC2086
    "$rattle" build --unproved $level --panic unwind --library-crates core,os,access,heap,global,alloc,std \
        --crate-name app --output "$app" core="$library/core/src/lib.rt" os="$library/os/src/lib.rt,core" \
        access="$library/access/src/lib.rt,core,os" heap="$library/heap/src/lib.rt,core,access,os" \
        global="$library/global/src/lib.rt,core" alloc="$library/alloc/src/lib.rt,core,global" \
        std="$library/std/src/lib.rt,core,access,alloc,global,heap,os" app=app.rt,core,std

    status=0
    "./$app" > output 2> errors || status=$?
    [[ $status == 0 ]] || { echo "$app: status $status"; cat output errors; exit 1; }
done
