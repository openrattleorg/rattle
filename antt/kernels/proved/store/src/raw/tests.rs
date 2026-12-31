// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Small enough for Miri (miri.sh), which judges each access; those named `threads` run under many schedules.

use super::*;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Mutex;

fn arena(lasting: bool) -> (Arena, Cells) {
    // SAFETY: each test reads a node only while its arena stands and has not been reset.
    unsafe { reserve(lasting, 1 << 21) }
}

fn number(n: u64) -> T {
    leaf(4, 0, n)
}

/// What a node was made of: tag, flags, aux, top, weight, kids, mask, loose, list.
type Parts = (u8, u8, u64, u64, u8, Vec<u64>, u64, usize, Vec<usize>);

fn make(a: &mut Arena, parts: &Parts, cells: bool) -> T {
    let (tag, flags, aux, top, weight, kids, mask, loose, list) = parts.clone();
    let kids = Vec::from_iter(kids.into_iter().map(T));
    match flags & 8 {
        0 => closed_node(a, tag, flags, aux, top, weight, &kids, cells),
        _ => open_node(a, tag, flags, aux, top, weight, &kids, mask, loose, &list),
    }
}

fn parts(t: T) -> Parts {
    let kids = Vec::from_iter((0..len(t)).map(|k| word(kid(t, k))));
    let list = Vec::from_iter((0..listed(t)).map(|k| listed_at(t, k)));
    let (m, l) = (mask(t), loose(t));
    (
        tag(t),
        flags(t),
        aux(t),
        top(t),
        weight(t),
        kids,
        m,
        l,
        list,
    )
}

/// Each shape of node, at the edges of each field.
fn shapes(kids: &[T]) -> Vec<Parts> {
    let mut all = Vec::new();
    let kids = Vec::from_iter(kids.iter().map(|&k| word(k)));
    for (aux, top) in [(0, 0), (u64::MAX, 0), (0, 0xff_ffff)] {
        all.push((127, 23, aux, top, 255, kids.clone(), 0, 0, vec![]));
        for (mask, loose, list) in [
            (0xff_ffff, 24, vec![]),
            (1, 2, vec![]),
            (1 << 24, 25, vec![]),
            (u64::MAX, 0xffff_ffff, vec![0xffff_fffe]),
            (0, 70, vec![69, 64]),
            (1, 200, Vec::from_iter(137..200)),
        ] {
            all.push((1, 31, aux, top, 1, kids.clone(), mask, loose, list));
        }
    }
    all
}

#[test]
fn nodes_of_each_shape_read_back_beside_those_of_each_other() {
    for lasting in [true, false] {
        let (mut a, _) = arena(lasting);
        let all = [shapes(&[]), shapes(&[number(!0 >> 16), T(0)])].concat();
        let mut made = Vec::new();
        for (k, first) in all.iter().enumerate() {
            for second in [0, 1, 4, 7, 21].map(|step| &all[(k + step) % all.len()]) {
                let pair = [first, second].map(|it| make(&mut a, it, !lasting));
                set_link(&mut a, pair[0], pair[1]);
                made.push((pair, [first, second]));
            }
        }
        for ([x, y], [first, second]) in made {
            assert_eq!([&parts(x), &parts(y)], [first, second]);
            assert!(same(link(&a, x), y) && same(link(&a, y), T(0)));
            assert_eq!(self::lasting(x), lasting);
        }
    }
}

#[test]
fn an_arena_is_filled_to_its_last_word_and_no_further() {
    for (lasting, aux) in [(true, 0), (true, 1), (false, 0)] {
        // SAFETY: no node is read after the drop.
        let (mut a, _) = unsafe { reserve(lasting, 1 << 12) };
        let mut made = Vec::new();
        for kids in [100, 7, 1, 0] {
            let kids = vec![number(kids as u64); kids];
            let fill = || {
                loop {
                    made.push(closed_node(&mut a, 9, 0, aux, 0, 1, &kids, false));
                }
            };
            let end = catch_unwind(AssertUnwindSafe(fill));
            assert!(end.is_err_and(|it| it.is::<Full>()));
        }
        assert!(used(&a) <= 1 << 12 && used(&a) + 24 > 1 << 12);
        for t in made {
            assert!((0..len(t)).all(|k| self::aux(kid(t, k)) == len(t) as u64));
        }
    }
}

/// On Windows it grows in place, in steps, and a reset gives back those past the first 16 MiB.
#[cfg(not(miri))]
#[test]
fn a_large_arena_is_filled_again_after_a_reset() {
    // SAFETY: no node is read after the reset that follows it.
    let (mut a, mut c) = unsafe { reserve(false, (1 << 26) + 4096) };
    for bytes in [1 << 26, (1 << 26) + 4096, 1 << 20] {
        reset(&mut a, &mut c, bytes);
        if cfg!(windows) {
            assert!(a.grows && a.size <= 1 << 24);
        }
        let mut made = Vec::new();
        while used(&a) + 8 * 1003 <= bytes {
            let kids = vec![number(made.len() as u64); 1000];
            made.push(closed_node(&mut a, 9, 0, 1, 0, 1, &kids, false));
        }
        assert!(made.len() >= bytes / (8 * 1003));
        for (k, &t) in made.iter().enumerate() {
            assert!(same(kid(t, 0), number(k as u64)) && same(kid(t, 999), kid(t, 0)));
        }
    }
}

/// What a reset gives back reads as zero on every system, as a cell that a past task wrote must not serve a new one.
#[cfg(not(miri))]
#[test]
fn what_a_reset_gives_back_reads_as_zero() {
    const KEPT: usize = 1 << 24;
    const USED: usize = 1 << 25;
    // SAFETY: no node is read after the reset that follows it.
    let (mut a, mut c) = unsafe { reserve(false, USED) };
    for _ in 0..2 {
        make_room(&mut a, USED);
        // SAFETY: base..base + USED is mapped, and no node lies in it.
        unsafe { std::ptr::write_bytes(a.base as *mut u8, 0xA5, USED) };
        a.next = a.base + USED;
        reset(&mut a, &mut c, USED);
        make_room(&mut a, USED);
        // SAFETY: the same.
        let past =
            unsafe { std::slice::from_raw_parts((a.base + KEPT) as *const u64, (USED - KEPT) / 8) };
        assert!(past.iter().all(|&w| w == 0));
    }
}

#[cfg(all(windows, not(miri)))]
#[test]
fn steps_are_taken_and_given_back_all_or_none() {
    const STEP: usize = 1 << 21;
    let mut far = hint::places(1 << 30);
    let at = (far.find_map(|(at, _)| map(at, 3 * STEP))).expect("room");
    let word = (at + STEP) as *mut u64;
    // SAFETY: the steps are this test's, and `word` is used only while its step stands.
    unsafe {
        *word = 7;
        assert_eq!(munmap(at + 2 * STEP, STEP), 0);
        assert_eq!(munmap(at, 3 * STEP), -1);
        assert_eq!(munmap(at + 4096, STEP), -1);
        assert!(map(at - STEP, 3 * STEP).is_none());
        assert!(map(at - STEP, STEP) == Some(at - STEP) && *word == 7);
        assert_eq!(munmap(at - STEP, 3 * STEP), 0);
    }
}

#[test]
fn a_short_link_reaches_what_age_promises_and_holds_nothing_else() {
    let (mut a, _) = arena(true);
    let short =
        |a: &mut Arena, kids: usize| closed_node(a, 9, 0, 0, 0, 1, &vec![T(0); kids], false);
    let [linked, far] = [(); 2].map(|()| short(&mut a, 0));
    let row = Vec::from_iter((0..60).map(|_| short(&mut a, 0)));
    set_link(&mut a, linked, far);
    let room = REACH - used(&a);
    short(&mut a, room / 8);
    let near = *row.iter().find(|&&it| age(&a, it) != 0).expect("in reach");
    // (no node has more before it)
    let list = Vec::from_iter(64..128);
    let over = open_node(&mut a, 9, 8, 0, 0, 1, &[near], 0, 128, &list);
    set_link(&mut a, near, over);
    let beyond = short(&mut a, 0);
    assert!(same(link(&a, near), over) && same(link(&a, linked), far));
    assert_eq!(age(&a, far), 0);
    for to in [beyond, linked, number(5)] {
        set_link(&mut a, far, to);
        assert!(same(link(&a, far), T(0)));
    }
    let (mut other, _) = arena(true);
    set_link(&mut other, linked, T(0));
    assert!(same(link(&other, linked), T(0)) && same(link(&a, linked), far));
    assert!(owns(&a, far) && !owns(&other, far) && !owns(&a, number(word(far) >> 16)));
}

#[test]
fn cells_serve_one_key_until_they_are_forgotten() {
    let (mut a, mut c) = arena(false);
    let (key, other) = (number(1), number(2));
    for _ in 0..2 {
        reset(&mut a, &mut c, 1 << 12);
        let [x, y] = [(); 2].map(|()| closed_node(&mut a, 9, 0, 0, 0, 1, &[key], true));
        let plain = closed_node(&mut a, 9, 0, 0, 0, 1, &[key], false);
        assert!(serves(&c, other, x) && !serves(&c, key, plain) && !serves(&c, key, key));
        assert!(same(cell(&c, 0, key, x), T(0)) && same(cell(&c, 1, key, x), T(0)));
        set_cell(&mut c, 1, key, x, y);
        assert!(same(cell(&c, 1, key, x), y) && same(cell(&c, 0, key, x), T(0)));
        assert!(!serves(&c, other, x) && same(kid(x, 0), key));
        forget(&mut c);
        assert!(!serves(&c, key, x) && serves(&c, other, y));
    }
}

#[test]
fn a_lasting_node_is_not_made_over_a_tasks() {
    let ((mut lasting, _), (mut task, _)) = (arena(true), arena(false));
    let kid = closed_node(&mut task, 9, 0, 0, 0, 1, &[], false);
    for aux in [0, 1] {
        let over = || closed_node(&mut lasting, 9, 0, aux, 0, 1, &[kid], false);
        assert!(catch_unwind(AssertUnwindSafe(over)).is_err());
    }
}

/// As the door does: one thread at a time makes lasting nodes and links them, and all read those that were made, with no lock.
#[test]
fn threads_read_nodes_while_their_neighbors_and_links_are_written() {
    let shared = Mutex::new((arena(true).0, T(0)));
    std::thread::scope(|s| {
        for _ in 0..3 {
            s.spawn(|| {
                let (mut own, _) = arena(false);
                for k in 0..6 {
                    let shape = &shapes(&[shared.lock().expect("whole").1])[[0, 1, 4, 7][k % 4]];
                    let t = {
                        let (a, last) = &mut *shared.lock().expect("whole");
                        let t = make(a, shape, false);
                        set_link(a, *last, t);
                        *last = t;
                        t
                    };
                    assert_eq!(&parts(t), shape);
                    let over = closed_node(&mut own, 9, 0, 0, 0, 1, &[t], true);
                    set_link(&mut own, t, over);
                    assert!(same(link(&own, t), T(0)) && len(kid(t, 0)) < 2);
                }
            });
        }
    });
}

#[cfg(all(windows, not(miri)))]
#[test]
fn windows_munmap_releases_a_reservation_split_by_decommit() {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn VirtualFree(at: *mut std::ffi::c_void, len: usize, how: u32) -> i32;
    }
    const DECOMMIT: u32 = 0x4000;
    let len = 3 * 65_536;
    // SAFETY: allocates a fresh 192 KiB reservation owned solely by this test.
    let at = unsafe { super::windows::mmap(0, len, 0, 0, 0, 0) };
    assert_ne!(at, usize::MAX);
    // Split the single reservation into [COMMIT, RESERVE, COMMIT], as a failed recommit in madvise does.
    // SAFETY: the middle 64 KiB lies inside the reservation allocated above.
    assert_ne!(
        unsafe { VirtualFree((at + 65_536) as *mut std::ffi::c_void, 65_536, DECOMMIT) },
        0
    );
    // An interior address still must not release anything.
    // SAFETY: probes an interior address of the live reservation.
    let mut released = Vec::new();
    assert_eq!(
        unsafe { super::windows::munmap_recording(at + 65_536, 2 * 65_536, &mut released) },
        -1
    );
    // A range ending inside a split reservation must not release pages past `at + len`.
    // SAFETY: probes a prefix ending inside the live reservation.
    assert_eq!(
        unsafe { super::windows::munmap_recording(at, 2 * 65_536, &mut released) },
        -1
    );
    assert!(released.is_empty());
    // Releasing from the reservation base must release the whole split reservation.
    // SAFETY: releases the reservation allocated above.
    assert_eq!(
        unsafe { super::windows::munmap_recording(at, len, &mut released) },
        0
    );
    assert_eq!(released.len(), 1);
    assert_eq!(released[0].0, at);
    assert_ne!(released[0].1, 0);
    // Free memory (null AllocationBase) must be rejected.
    // SAFETY: probes the unmapped null region (never owned by any allocation).
    released.clear();
    assert_eq!(
        unsafe { super::windows::munmap_recording(0, 65_536, &mut released) },
        -1
    );
    assert!(released.is_empty());
}

#[cfg(all(windows, not(miri)))]
#[test]
fn windows_munmap_releases_non_page_aligned_mapping() {
    let page = super::windows::page_size();
    let len = page + 1;
    // SAFETY: allocates a fresh mapping owned solely by this test.
    let at = unsafe { super::windows::mmap(0, len, 0, 0, 0, 0) };
    assert_ne!(at, usize::MAX);
    let mut released = Vec::new();
    // Asking for only the first page of a two-page allocation must be rejected.
    // SAFETY: probes a strict page prefix of the live allocation.
    assert_eq!(
        unsafe { super::windows::munmap_recording(at, page, &mut released) },
        -1
    );
    assert!(released.is_empty());
    // Asking for the original unaligned length must release the rounded-up allocation.
    // SAFETY: releases the allocation created above.
    assert_eq!(
        unsafe { super::windows::munmap_recording(at, len, &mut released) },
        0
    );
    assert_eq!(released.len(), 1);
    assert_eq!(released[0].0, at);
    assert_ne!(released[0].1, 0);

    // On a three-page allocation, `page + 1` rounds to two pages and must still be rejected.
    let three = 3 * page;
    // SAFETY: allocates a fresh three-page mapping owned solely by this test.
    let at3 = unsafe { super::windows::mmap(0, three, 0, 0, 0, 0) };
    assert_ne!(at3, usize::MAX);
    released.clear();
    // SAFETY: probes a range ending before the final page of the live allocation.
    assert_eq!(
        unsafe { super::windows::munmap_recording(at3, len, &mut released) },
        -1
    );
    assert!(released.is_empty());
    // SAFETY: releases the allocation created above.
    assert_eq!(
        unsafe { super::windows::munmap_recording(at3, three, &mut released) },
        0
    );
    assert_eq!(released.len(), 1);
    assert_eq!(released[0].0, at3);
    assert_ne!(released[0].1, 0);
}
