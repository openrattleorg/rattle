#!/bin/bash
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

# Checks the library's unsafe code in a build with `--panic unwind`. Everything that a collection calls, such as a
# comparison, a hash, a clone, a closure or an allocator, panics at its first call, then at its second, and so on until nothing panics
# any more. No value may be dropped twice, whatever the panic interrupted. Where a function's values are in pieces
# during such a call, the panic has to end the program (rfcs/2080-unwinding.md). This builds the standard library from
# its sources and runs the program, so it needs a sandbox.
set -euo pipefail

rattle=$(realpath -s "$RATTLE")
library=$(realpath -s "$(dirname "$0")/../../library")
mkdir -p "$1"
cd "$1"

cat > app.rt << 'END'
#![dialect(Rust)]

use std::alloc::{AllocError, Allocator, Global};
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, LinkedList, VecDeque};
use std::hash::{Hash, Hasher};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};

const MOST: usize = 1 << 20;

/// How many calls are left until one panics. 0 means that none does.
static LEFT: AtomicUsize = AtomicUsize::new(0);
static MADE: AtomicUsize = AtomicUsize::new(0);
static DROPPED: [AtomicBool; MOST] = [const { AtomicBool::new(false) }; MOST];
static TWICE: AtomicUsize = AtomicUsize::new(0);

/// Each call that a collection makes comes here.
fn turn() {
    let left = LEFT.load(Relaxed);
    if left > 0 {
        LEFT.store(left - 1, Relaxed);
        if left == 1 {
            panic!("its turn");
        }
    }
}

/// A value that knows whether it was dropped before.
struct Item {
    key: u32,
    id: usize,
}

fn item(key: u32) -> Item {
    Item { key, id: MADE.fetch_add(1, Relaxed) }
}

impl Drop for Item {
    fn drop(&mut self) {
        if DROPPED[self.id].swap(true, Relaxed) {
            TWICE.fetch_add(1, Relaxed);
        }
    }
}

impl Clone for Item {
    fn clone(&self) -> Item {
        turn();
        item(self.key)
    }
}

impl PartialEq for Item {
    fn eq(&self, other: &Item) -> bool {
        turn();
        self.key == other.key
    }
}

impl Eq for Item {}

impl PartialOrd for Item {
    fn partial_cmp(&self, other: &Item) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Item {
    fn cmp(&self, other: &Item) -> Ordering {
        turn();
        self.key.cmp(&other.key)
    }
}

impl Hash for Item {
    fn hash<H: Hasher>(&self, state: &mut H) {
        turn();
        self.key.hash(state);
    }
}

fn items(count: u32) -> Vec<Item> {
    (0..count).map(|at| item(at * 7 % count)).collect()
}

fn made(key: u32) -> Item {
    turn();
    item(key)
}

/// Only its `allocate` takes a turn, since a panic that leaves a destructor ends the program anyway.
#[derive(Clone, Copy)]
struct Turning;

unsafe impl Allocator for Turning {
    fn allocate(&self, size: usize, align: usize) -> Result<*mut u8, AllocError> {
        turn();
        Global.allocate(size, align)
    }

    unsafe fn deallocate(&self, block: *mut u8, size: usize, align: usize) {
        unsafe { Global.deallocate(block, size, align) }
    }
}

type Case = (&'static str, fn());

/// A panic in one of these leaves the collection whole, or loses some of its values.
const WHOLE: &[Case] = &[
    ("clone a vector", || drop(items(9).clone())),
    ("fill a vector", || drop(vec![item(1); 9])),
    ("collect", || drop((0..9).map(made).collect::<Vec<_>>())),
    ("extend", || items(3).extend((0..9).map(made))),
    ("resize", || items(3).resize(9, item(1))),
    ("retain", || {
        items(9).retain(|it| {
            turn();
            it.key % 2 == 0
        })
    }),
    ("dedup", || items(9).dedup()),
    ("make an array", || drop(std::array::from_fn::<Item, 5, _>(|at| made(at as u32)))),
    ("map an array", || drop([item(1), item(2), item(3)].map(|it| made(it.key)))),
    ("compare vectors", || assert!(items(9) == items(9))),
    ("take a value apart", || {
        let parts = (made(1), [items(2), items(3)], [Some(item(4)), Some(item(5))]);
        let (first, [second, third], pair) = parts;
        turn();
        if let [Some(low), Some(high)] = pair
            && low <= high
        {
            turn();
            drop((third, low));
        }
        turn();
        drop((second, first));
    }),
    ("a deque", || {
        let mut deque: VecDeque<Item> = (0..5).map(made).collect();
        deque.push_front(made(7));
        drop(deque.clone());
        deque.extend((0..5).map(made));
    }),
    ("a list", || {
        let mut list: LinkedList<Item> = (0..5).map(made).collect();
        list.push_front(made(7));
        drop(list.clone());
    }),
    ("a tree", || {
        let mut tree = BTreeMap::new();
        for it in items(150) {
            tree.insert(it, item(0));
        }
        let probe = item(3);
        assert!(tree.remove(&probe).is_some());
        *tree.entry(item(3)).or_insert_with(|| made(1)) = made(2);
        drop(tree.clone());
    }),
    ("a tree's range", || {
        let set: BTreeSet<Item> = items(40).into_iter().collect::<Vec<_>>().into_iter().fold(BTreeSet::new(), |mut set, it| {
            set.insert(it);
            set
        });
        let (from, to) = (item(3), item(30));
        assert!(set.range(&from..&to).count() == 27);
    }),
    ("a small table", || {
        let mut table = HashMap::new();
        for it in items(12) {
            table.insert(it, item(0));
        }
        let probe = item(3);
        assert!(table.remove(&probe).is_some());
        *table.entry(item(3)).or_insert_with(|| made(1)) = made(2);
        drop(table.clone());
    }),
    ("options", || {
        let mut option = None;
        option.get_or_insert_with(|| made(1));
        drop(option.map(|it| made(it.key)).filter(|_| {
            turn();
            false
        }));
    }),
    ("replace a box", || {
        let mut boxed = Box::new(made(1));
        *boxed = made(2);
        drop(boxed.clone());
    }),
    ("an allocator's shared value", || {
        let mut shared = Rc::new_in(item(1), Turning);
        let twin = shared.clone();
        *Rc::make_mut(&mut shared) = item(2);
        let weak = Rc::downgrade(&shared);
        drop((Rc::into_inner(shared), weak.upgrade()));
        drop((weak, Rc::try_unwrap(twin)));
    }),
    ("the same on any thread", || {
        let mut shared = Arc::new_in(item(1), Turning);
        let twin = shared.clone();
        *Arc::make_mut(&mut shared) = item(2);
        let weak = Arc::downgrade(&shared);
        drop((Arc::into_inner(shared), weak.upgrade()));
        drop((weak, Arc::try_unwrap(twin)));
    }),
];

/// In one of these some call's panic ends the program.
const IN_PIECES: &[Case] = &[
    ("sort", || items(60).sort()),
    ("sort-unstable", || items(60).sort_unstable()),
    ("heap", || {
        let mut heap: BinaryHeap<Item> = items(20).into_iter().collect();
        heap.push(item(30));
        drop(heap.pop());
    }),
    ("tree-retain", || {
        let mut tree: BTreeMap<u32, Item> = (0..40).map(|key| (key, item(key))).collect();
        tree.retain(|key, _| {
            turn();
            key % 3 == 0
        });
    }),
    ("tree-append", || {
        let mut tree: BTreeMap<Item, u32> = BTreeMap::new();
        let mut other = BTreeMap::new();
        for it in items(80) {
            if it.key % 2 == 0 { tree.insert(it, 0) } else { other.insert(it, 0) };
        }
        tree.append(&mut other);
    }),
    ("table", || {
        let mut table = HashMap::new();
        for it in items(3000) {
            table.insert(it, 0);
        }
    }),
    ("shared-detach", || {
        let mut shared = Rc::new_in(item(1), Turning);
        let weak = Rc::downgrade(&shared);
        Rc::make_mut(&mut shared);
        drop((shared, weak));
    }),
    ("threads-detach", || {
        let mut shared = Arc::new_in(item(1), Turning);
        let weak = Arc::downgrade(&shared);
        Arc::make_mut(&mut shared);
        drop((shared, weak));
    }),
];

/// Runs it with a panic at its first call, its second and so on. Returns how many of its calls panicked.
fn at_every_turn(case: fn(), step: usize) -> usize {
    let (mut at, mut panics) = (1, 0);
    loop {
        LEFT.store(at, Relaxed);
        let ended = catch_unwind(AssertUnwindSafe(case)).is_ok();
        LEFT.store(0, Relaxed);
        if ended {
            return panics;
        }
        (at, panics) = (at + step, panics + 1);
    }
}

fn main() -> std::process::ExitCode {
    std::panic::set_hook(Box::new(|_| {}));
    let asked = std::env::args().nth(1);
    let mut wrong = false;
    for (name, case) in WHOLE.iter().chain(IN_PIECES) {
        let is_whole = WHOLE.iter().any(|whole| whole.0 == *name);
        if asked.as_deref().map_or(!is_whole, |asked| asked != *name) {
            continue;
        }
        // A long case gets a panic at every few calls only.
        let panics = at_every_turn(*case, if *name == "a tree" { 7 } else { 1 });
        let twice = TWICE.swap(0, Relaxed);
        println!("{name}: {panics} panics, {twice} dropped twice");
        wrong |= twice > 0 || panics == 0;
    }
    std::process::ExitCode::from(wrong as u8)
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

    for case in sort sort-unstable heap tree-retain tree-append table shared-detach threads-detach; do
        status=0
        "./$app" $case > output 2> errors || status=$?
        ((status > 128)) || { echo "$app: a panic in $case gives $status"; cat output errors; exit 1; }
        grep -q "cannot unwind" errors || { echo "$app $case: another message:"; cat errors; exit 1; }
    done
done
