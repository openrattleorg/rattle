#!/bin/bash
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

# Checks that a panic unwinds in a build with `--panic unwind`: each function drops what it holds, and `catch_unwind` or
# the end of `main` or of a thread stops it. Whoever joins that thread, or takes a lock that it held, hears of it, and
# what a closure was to make once is still to be made. A panic of the library's own, such as an overflow's, unwinds
# like any other. This builds the standard library from its sources and runs the
# program, so it needs a sandbox.
set -euo pipefail

rattle=$(realpath -s "$RATTLE")
library=$(realpath -s "$(dirname "$0")/../../library")
mkdir -p "$1"
cd "$1"

# The program's status is the number of the first step that went wrong.
cat > app.rt << 'END'
#![dialect(Rust)]

use std::cell::RefCell;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, LazyLock, Mutex, Once, OnceLock, PoisonError, RwLock, TryLockError};
use std::thread;

/// Writes its letter when it is dropped.
struct Note<'a>(&'a RefCell<String>, char);

impl Drop for Note<'_> {
    fn drop(&mut self) {
        self.0.borrow_mut().push(self.1);
    }
}

fn caught<R>(function: impl FnOnce() -> R) -> Result<R, String> {
    catch_unwind(AssertUnwindSafe(function)).map_err(|payload| match payload.downcast_ref::<String>() {
        Some(message) => message.clone(),
        None => String::from("no string"),
    })
}

fn fails(message: &str) -> Vec<String> {
    if !message.is_empty() {
        panic!("failed: {message}");
    }
    vec![String::from("kept")]
}

fn holds_two(log: &RefCell<String>, message: &str) -> Vec<String> {
    let _first = Note(log, 'a');
    let made = {
        let _second = Note(log, 'b');
        fails(message)
    };
    log.borrow_mut().push('c');
    made
}

fn takes(_note: Note<'_>, made: Vec<String>) -> usize {
    made.len()
}

fn in_a_loop(log: &RefCell<String>) -> usize {
    let mut count = 0;
    for letter in ['x', 'y', 'z'] {
        let _note = Note(log, letter);
        if letter == 'y' {
            fails("in a loop");
        }
        count += 1;
    }
    count
}

fn calls(log: &RefCell<String>, function: &dyn Fn() -> usize) -> usize {
    let _note = Note(log, 'd');
    function() + 1
}

/// It catches a panic of its own while another one drops it.
struct Catches<'a>(&'a RefCell<String>);

impl Drop for Catches<'_> {
    fn drop(&mut self) {
        let inner = caught(|| fails("inside"));
        self.0.borrow_mut().push(if inner.is_err() { 'i' } else { '?' });
    }
}

fn is_failure<R>(result: Result<R, String>, message: &str) -> bool {
    result.err().as_deref() == Some(message)
}

fn steps() -> u8 {
    let log = RefCell::new(String::new());
    if caught(|| holds_two(&log, "")) != Ok(vec![String::from("kept")]) || log.take() != "bca" {
        return 1;
    }
    if !is_failure(caught(|| holds_two(&log, "two")), "failed: two") {
        return 2;
    }
    if log.take() != "ba" {
        return 3;
    }
    if !is_failure(caught(|| takes(Note(&log, 'p'), fails("argument"))), "failed: argument") || log.take() != "p" {
        return 4;
    }
    if !is_failure(caught(|| in_a_loop(&log)), "failed: in a loop") || log.take() != "xy" {
        return 5;
    }
    let own = Note(&log, 'o');
    let function = move || {
        let _own = &own;
        fails("closure").len()
    };
    if !is_failure(caught(|| calls(&log, &function)), "failed: closure") || log.take() != "d" {
        return 6;
    }
    drop(function);
    if log.take() != "o" {
        return 7;
    }
    let outer = caught(|| {
        let _catches = Catches(&log);
        fails("outside")
    });
    if !is_failure(outer, "failed: outside") || log.take() != "i" {
        return 8;
    }
    let nested = caught(|| {
        let _note = Note(&log, 'n');
        if caught(|| fails("first")).is_ok() {
            return 0;
        }
        fails("second").len()
    });
    if !is_failure(nested, "failed: second") || log.take() != "n" {
        return 9;
    }
    0
}

/// Notes whether a panic drops it.
struct Asks<'a>(&'a RefCell<String>);

impl Drop for Asks<'_> {
    fn drop(&mut self) {
        self.0.borrow_mut().push(if thread::panicking() { 'p' } else { 'q' });
    }
}

/// Counts up under the lock when it is dropped.
struct Counts<'a>(&'a Mutex<u32>);

impl Drop for Counts<'_> {
    fn drop(&mut self) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) += 1;
    }
}

fn thread_steps() -> u8 {
    if thread::spawn(|| fails("").len()).join().ok() != Some(1) {
        return 21;
    }
    let joined = thread::spawn(|| fails("in a thread")).join();
    let message = joined.err().and_then(|payload| payload.downcast_ref::<String>().cloned());
    if message.as_deref() != Some("failed: in a thread") {
        return 22;
    }

    // A scope waits for the others, whoever panics.
    let done = AtomicUsize::new(0);
    let left = caught(|| thread::scope(|scope| {
        scope.spawn(|| done.fetch_add(1, Ordering::Relaxed));
        fails("in a scope");
    }));
    if !is_failure(left, "failed: in a scope") || done.load(Ordering::Relaxed) != 1 {
        return 23;
    }
    let unjoined = caught(|| thread::scope(|scope| {
        scope.spawn(|| fails("not joined"));
        scope.spawn(|| done.fetch_add(1, Ordering::Relaxed));
    }));
    if unjoined.is_ok() || done.load(Ordering::Relaxed) != 2 {
        return 24;
    }
    let seen = caught(|| thread::scope(|scope| scope.spawn(|| fails("joined")).join().is_err()));
    if seen != Ok(true) {
        return 25;
    }

    let log = RefCell::new(String::new());
    drop(Asks(&log));
    let _ = caught(|| {
        let _asks = Asks(&log);
        fails("asked")
    });
    if log.take() != "qp" || thread::panicking() {
        return 26;
    }
    0
}

fn lock_steps() -> u8 {
    let shared = Arc::new(Mutex::new(1));
    let copy = shared.clone();
    let holder = thread::spawn(move || {
        let mut held = copy.lock().unwrap();
        *held = 2;
        fails("holding a lock");
    });
    if holder.join().is_ok() || !shared.is_poisoned() {
        return 31;
    }
    match shared.lock() {
        Ok(_) => return 32,
        Err(error) => {
            if *error.into_inner() != 2 {
                return 33;
            }
        }
    }
    if !matches!(shared.try_lock(), Err(TryLockError::Poisoned(_))) {
        return 34;
    }
    shared.clear_poison();
    if shared.is_poisoned() || shared.lock().is_err() {
        return 35;
    }

    // A lock that a destructor takes during a panic is given back whole.
    let count = Mutex::new(0);
    let _ = caught(|| {
        let _counts = Counts(&count);
        fails("counted")
    });
    if count.is_poisoned() || *count.lock().unwrap() != 1 {
        return 36;
    }

    let lock = RwLock::new(5);
    let _ = caught(|| {
        let _reader = lock.read().unwrap();
        fails("reading")
    });
    if lock.is_poisoned() {
        return 37;
    }
    let _ = caught(|| {
        let _writer = lock.write().unwrap();
        fails("writing")
    });
    if !lock.is_poisoned() || lock.read().is_ok() || lock.write().is_ok() {
        return 38;
    }
    if lock.into_inner().map_err(PoisonError::into_inner) != Err(5) {
        return 39;
    }

    // Whoever waits for a condition hears of it too.
    let pair = Arc::new((Mutex::new(false), Condvar::new()));
    let copy = pair.clone();
    let guard = pair.0.lock().unwrap();
    let teller = thread::spawn(move || {
        let mut told = copy.0.lock().unwrap();
        *told = true;
        copy.1.notify_one();
        fails("telling");
    });
    let mut waited = Ok(guard);
    loop {
        match waited {
            Ok(guard) => {
                if *guard {
                    return 40;
                }
                waited = pair.1.wait(guard);
            }
            Err(error) => {
                if !*error.into_inner() {
                    return 41;
                }
                break;
            }
        }
    }
    if teller.join().is_ok() {
        return 42;
    }
    0
}

fn once_steps() -> u8 {
    let once = Once::new();
    if caught(|| once.call_once(|| { fails("once"); })) != Err(String::from("failed: once")) || once.is_completed() {
        return 51;
    }
    let mut ran = false;
    if caught(|| once.call_once(|| ran = true)).is_ok() || ran || caught(|| once.wait()).is_ok() {
        return 52;
    }
    let mut poisoned = false;
    once.call_once_force(|state| poisoned = state.is_poisoned());
    if !poisoned || !once.is_completed() {
        return 53;
    }
    once.call_once(|| { fails("not run"); });
    once.wait();

    let cell = OnceLock::new();
    if caught(|| *cell.get_or_init(|| fails("cell").len())).is_ok() || cell.get().is_some() {
        return 54;
    }
    if *cell.get_or_init(|| 7) != 7 || cell.set(8) != Err(8) || cell.get() != Some(&7) {
        return 55;
    }

    let lazy: LazyLock<usize, _> = LazyLock::new(|| fails("lazy").len());
    if caught(|| *lazy) != Err(String::from("failed: lazy")) || caught(|| *lazy).is_ok() {
        return 56;
    }

    // Who waits for a closure that panics runs its own.
    let shared = Arc::new((OnceLock::new(), AtomicUsize::new(0)));
    let copy = shared.clone();
    let first = thread::spawn(move || {
        copy.0.get_or_init(|| {
            copy.1.store(1, Ordering::SeqCst);
            thread::sleep(std::time::Duration::from_millis(200));
            fails("while another waits").len()
        });
    });
    while shared.1.load(Ordering::SeqCst) == 0 {
        thread::yield_now();
    }
    if *shared.0.get_or_init(|| 9) != 9 {
        return 57;
    }
    if first.join().is_ok() {
        return 58;
    }
    0
}

/// Each is a panic of the library's own, or of an operator.
#[inline(never)]
fn fails_in_place(way: u32, numbers: &[i32], zero: i32) -> i32 {
    let cell = RefCell::new(zero);
    match way {
        0 => i32::MAX + zero + 1,
        1 => numbers[numbers.len()],
        2 => 7 / zero,
        3 => 1 << (zero + 32),
        4 => -(i32::MIN + zero),
        5 => {
            let _held = cell.borrow_mut();
            let second = *cell.borrow();
            second
        }
        6 => numbers.get(9).copied().unwrap(),
        _ => {
            let mut sum = i32::MAX;
            sum += zero + 1;
            sum
        }
    }
}

fn core_steps() -> u8 {
    let texts = [
        "attempt to add with overflow",
        "index out of bounds: the len is 2 but the index is 2",
        "attempt to divide by zero",
        "attempt to shift left with overflow",
        "attempt to negate with overflow",
        "RefCell already mutably borrowed",
        "called `Option::unwrap()` on a `None` value",
        "attempt to add with overflow",
    ];
    let log = RefCell::new(String::new());
    for (way, text) in texts.iter().enumerate() {
        let result = caught(|| {
            let _note = Note(&log, 'c');
            fails_in_place(way as u32, &[1, 2], 0)
        });
        if !result.err().unwrap_or_default().starts_with(text) {
            return 61 + way as u8;
        }
    }
    if log.take() != "cccccccc" {
        return 69;
    }

    static RUNS: AtomicUsize = AtomicUsize::new(0);
    std::panic::set_hook(Box::new(|_| {
        RUNS.fetch_add(1, Ordering::Relaxed);
    }));
    let result = caught(|| fails_in_place(0, &[], 0));
    drop(std::panic::take_hook());
    if result.is_ok() || RUNS.load(Ordering::Relaxed) != 1 {
        return 70;
    }
    if thread::spawn(|| fails_in_place(2, &[], 0)).join().is_ok() {
        return 71;
    }
    0
}

struct Says(&'static str);

impl Drop for Says {
    fn drop(&mut self) {
        println!("{}", self.0);
    }
}

struct Fails;

impl Drop for Fails {
    fn drop(&mut self) {
        fails("destructor");
    }
}

extern "C" fn for_c() {
    fails("extern");
}

fn main() -> std::process::ExitCode {
    let _says = Says("main is left");
    match std::env::args().nth(1).as_deref() {
        Some("main") => {
            fails("main");
        }
        Some("overflow") => {
            fails_in_place(0, &[], 0);
        }
        Some("destructor") => {
            let _ = caught(|| drop(Fails));
        }
        Some("extern") => {
            let _ = caught(|| for_c());
        }
        _ => {
            let wrong = [steps(), thread_steps(), lock_steps(), once_steps(), core_steps()];
            return std::process::ExitCode::from(wrong.into_iter().find(|step| *step != 0).unwrap_or(0));
        }
    }
    std::process::ExitCode::from(20)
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
    [[ $status == 0 ]] || { echo "$app: step $status went wrong"; cat errors; exit 1; }

    # A panic that leaves main drops what it holds, writes what is buffered and ends with Rust's status.
    status=0
    "./$app" main > output 2> errors || status=$?
    [[ $status == 101 && $(cat output) == "main is left" ]] \
        || { echo "$app: a panic that leaves main gives $status and"; cat output errors; exit 1; }
    grep -q "failed: main" errors || { echo "$app: the panic has no message"; exit 1; }

    # So does an overflow that nothing can catch.
    status=0
    "./$app" overflow > output 2> errors || status=$?
    [[ $status == 101 && $(cat output) == "main is left" ]] \
        || { echo "$app: an overflow that leaves main gives $status and"; cat output errors; exit 1; }
    grep -q "add with overflow" errors || { echo "$app: the overflow has no message"; exit 1; }

    # A panic may leave neither of these, so the program is aborted. For a destructor this differs from Rust on purpose,
    # which unwinds out of one that no panic runs. RFC 2080 says so, and changes together with this.
    for case in "destructor:: the destructor of Fails" "extern:"; do
        name=${case%%:*}
        status=0
        "./$app" "$name" > output 2> errors || status=$?
        ((status == 132)) || { echo "$app: a panic that leaves $name gives $status"; exit 1; }
        grep -q "panic in a function that cannot unwind${case#*:}\$" errors \
            || { echo "$app $name: another message:"; cat errors; exit 1; }
    done
done
