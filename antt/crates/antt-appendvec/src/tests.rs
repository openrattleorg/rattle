// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

#[test]
fn push_publish_get_truncate() {
    let (v, mut w) = AppendVec::<u32>::with_capacity(1000).unwrap();
    assert_eq!((v.len(), v.capacity(), w.used()), (0, 1000, 0));
    for i in 0..10u32 {
        assert_eq!(w.push(i * 3).unwrap(), i as usize);
    }
    // written but not published: the writer sees them, readers do not
    assert_eq!(w.get(9), 27);
    assert_eq!(v.len(), 0);
    let r0 = v.reader();
    assert!(r0.is_empty());
    w.publish();
    assert_eq!(v.len(), 10);
    assert_eq!(v.get(4), 12);
    // a snapshot taken before the publication still sees nothing until refreshed
    assert_eq!(r0.len(), 0);
    let mut r1 = v.reader();
    assert_eq!((r1.len(), r1.get(9)), (10, 27));
    // the unpublished tail can be truncated and rewritten; the published prefix cannot
    w.push(100).unwrap();
    w.push(101).unwrap();
    assert_eq!(w.used(), 12);
    w.truncate(10);
    assert_eq!(w.push(200).unwrap(), 10);
    w.publish();
    r1.refresh();
    assert_eq!((r1.len(), r1.get(10)), (11, 200));
    assert_eq!(w.extend_from_slice(&[7, 8, 9]).unwrap(), 11);
    assert_eq!(w.slice(11, 14), &[7, 8, 9]); // the writer reads its unpublished tail in place
    w.publish();
    assert_eq!((v.len(), v.get(13)), (14, 9));
    r1.refresh();
    assert_eq!(r1.slice(10, 14), &[200, 7, 8, 9]);
    assert!(r1.slice(5, 5).is_empty());
}

/// An element aligned to the smallest page, the most that `with_capacity` takes, is written and
/// read back in place: the reservation starts on a page, so each of its slots is aligned. (A
/// zero-sized element, or one aligned to more, does not compile: see `with_capacity`.)
#[test]
fn an_element_aligned_to_the_smallest_page_is_stored() {
    #[derive(Clone, Copy, PartialEq, Debug)]
    #[repr(align(4096))]
    struct Paged(u32);
    let (v, mut w) = AppendVec::<Paged>::with_capacity(3).unwrap();
    for i in 0..3 {
        assert_eq!(w.push(Paged(i)).unwrap(), i as usize);
    }
    w.publish();
    let r = v.reader();
    assert_eq!((r.get(0), r.get(2)), (Paged(0), Paged(2)));
}

#[test]
#[should_panic(expected = "published 3")]
fn truncating_below_the_published_length_panics() {
    let (_v, mut w) = AppendVec::<u8>::with_capacity(16).unwrap();
    w.extend_from_slice(&[1, 2, 3]).unwrap();
    w.publish();
    w.truncate(2);
}

#[test]
#[should_panic(expected = "with 2 readable")]
fn reading_past_the_published_length_panics() {
    let (v, mut w) = AppendVec::<u8>::with_capacity(16).unwrap();
    w.extend_from_slice(&[1, 2, 3]).unwrap(); // three written…
    w.truncate(2);
    w.publish(); // …two published
    w.push(9).unwrap(); // a third written again, unpublished
    assert_eq!(v.get(1), 2);
    let _ = v.get(2);
}

#[test]
fn capacity_is_a_refusal_not_growth() {
    let (v, mut w) = AppendVec::<u64>::with_capacity(3).unwrap();
    w.extend_from_slice(&[1, 2, 3]).unwrap();
    assert_eq!(w.push(4), Err(Full::Capacity { cap: 3 }));
    assert_eq!(w.extend_from_slice(&[4]), Err(Full::Capacity { cap: 3 }));
    w.publish();
    assert_eq!((v.len(), v.get(2)), (3, 3));
}

/// The reservation is address space, not memory: gigabytes reserve instantly on a machine that
/// would refuse to commit them, and only what is written is ever made writable.
#[test]
#[cfg_attr(
    miri,
    ignore = "to Miri a mapping is memory: it would allocate the 8 GiB"
)]
fn a_large_reservation_costs_nothing_until_written() {
    let (v, mut w) = AppendVec::<u64>::with_capacity(1 << 30).unwrap(); // 8 GiB of address space
    assert_eq!(v.capacity(), 1 << 30);
    for i in 0..100_000u64 {
        w.push(i).unwrap();
    }
    w.publish();
    assert_eq!(v.get(99_999), 99_999);
}

/// A live reader follows a writer on another thread with no refresh, and still refuses what is not published.
#[test]
fn a_live_reader_reads_what_has_been_published_since() {
    const N: usize = 64;
    let (v, mut w) = AppendVec::<u64>::with_capacity(N + 1).unwrap();
    let (live, still) = (v.reader().live(true), v.reader());
    let (send, published) = std::sync::mpsc::channel();
    let reader = std::thread::spawn(move || {
        for i in published {
            assert_eq!(live.get(i), i as u64);
            assert_eq!(live.slice(i, i + 1), [i as u64]);
        }
        assert!(live.covers(N) && !live.covers(N + 1));
        let past = std::panic::AssertUnwindSafe(|| live.get(usize::MAX));
        assert!(std::panic::catch_unwind(past).is_err());
    });
    for i in 0..N {
        w.push(i as u64).unwrap();
        w.publish();
        send.send(i).unwrap();
    }
    w.push(0).unwrap();
    drop(send);
    reader.join().unwrap();
    assert!(still.now() == 0 && !still.covers(1));
}

/// One writer publishing in batches while several readers chase the published length: every
/// value a reader can read is the value that was written (slot i holds f(i)), lengths never go
/// backward, and at the end everyone sees everything.
#[test]
fn readers_chasing_a_publishing_writer_see_only_written_values() {
    // (under Miri, which interprets every access: sixteen publications, not minutes of them)
    const N: usize = if cfg!(miri) { 3_000 } else { 200_000 };
    let f = |i: usize| (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xABCD;
    let (v, mut w) = AppendVec::<u64>::with_capacity(N).unwrap();
    let readers: Vec<_> = (0..4)
        .map(|k| {
            let v = Arc::clone(&v);
            std::thread::spawn(move || {
                let mut r = v.reader();
                let mut seen = 0usize;
                let mut checked = 0u64;
                while seen < N {
                    r.refresh();
                    assert!(r.len() >= seen, "published length went backward");
                    // check the newly visible slots: all of them for reader 0, a stride for the
                    // others
                    let step = if k == 0 { 1 } else { 7 + k };
                    let mut i = seen;
                    while i < r.len() {
                        assert_eq!(r.get(i), f(i), "slot {i}");
                        checked += 1;
                        i += step;
                    }
                    seen = r.len();
                    std::hint::spin_loop();
                }
                checked
            })
        })
        .collect();
    let mut i = 0;
    while i < N {
        let batch = (i % 977) + 1;
        for j in i..(i + batch).min(N) {
            w.push(f(j)).unwrap();
        }
        i = w.used();
        w.publish();
    }
    let checked: Vec<u64> = readers.into_iter().map(|r| r.join().unwrap()).collect();
    assert_eq!(
        checked[0], N as u64,
        "reader 0 read every slot exactly once"
    );
    assert_eq!(v.len(), N);
}

#[test]
fn the_writer_moves_between_threads_and_stays_the_only_one() {
    let (v, mut w) = AppendVec::<u16>::with_capacity(64).unwrap();
    w.push(1).unwrap();
    w.publish();
    let w = std::thread::spawn(move || {
        let mut w = w;
        w.push(2).unwrap();
        w.publish();
        w
    })
    .join()
    .unwrap();
    assert_eq!((v.len(), v.get(1), w.used()), (2, 2, 2));
}

/// The interner index: ids recorded under their keys' hashes are found again by a probe that
/// confirms candidates against the table; absent keys are misses; a colliding hash is told
/// apart by the confirmation; and "full" comes at half capacity, not at the last slot.
#[test]
fn the_index_finds_what_was_inserted_and_confirms_candidates() {
    let (table, mut tw) = AppendVec::<u64>::with_capacity(1000).unwrap();
    let (ix, mut iw) = AtomicIndex::with_capacity(64).unwrap();
    assert_eq!(ix.capacity(), 64);
    let h = |k: u64| k.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    // intern 20 keys: write the entry (published here; a writer may also publish later), index it
    for k in 0..20u64 {
        let key = k * 1000 + 7;
        let id = tw.push(key).unwrap() as u32;
        tw.publish();
        iw.insert(h(key), id).unwrap();
    }
    let r = table.reader();
    for k in 0..20u64 {
        let key = k * 1000 + 7;
        let found = ix.find(h(key), u32::MAX, |id| r.get(id as usize) == key);
        assert_eq!(found, Some(k as u32));
    }
    assert_eq!(
        ix.find(h(999), u32::MAX, |id| r.get(id as usize) == 999),
        None
    );
    // a forced collision (same hash, different key) is resolved by the confirmation
    let id = tw.push(424242).unwrap() as u32;
    tw.publish();
    iw.insert(h(7), id).unwrap(); // same hash as key 7
    let mut r = table.reader();
    r.refresh();
    assert_eq!(
        ix.find(h(7), u32::MAX, |id| r.get(id as usize) == 424242),
        Some(id)
    );
    assert_eq!(
        ix.find(h(7), u32::MAX, |id| r.get(id as usize) == 7),
        Some(0)
    );
    // half full is full
    let mut n = iw.len();
    let mut k = 100u64;
    let err = loop {
        match iw.insert(h(k), 0) {
            Ok(()) => {
                n += 1;
                k += 1;
            }
            Err(e) => break e,
        }
    };
    assert_eq!(err, IndexFull::Capacity { cap: 64 });
    assert_eq!(n, 32);
}

/// A reader probing while the writer inserts slots for entries it has NOT yet published (it
/// publishes in batches, as antt's driver does at each settle): the reader is offered only ids
/// below the table length it acquired — published, final — so every hit confirms against the
/// table and no read ever reaches an unpublished slot; at the end everything is found.
#[test]
fn an_index_probed_while_written_never_yields_an_unpublished_id() {
    const N: u64 = if cfg!(miri) { 1_000 } else { 20_000 };
    let h = |k: u64| (k ^ 0x5555).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    let (table, mut tw) = AppendVec::<u64>::with_capacity(N as usize).unwrap();
    let (ix, mut iw) = AtomicIndex::with_capacity(4 * N as usize).unwrap();
    let reader = {
        let (table, ix) = (Arc::clone(&table), Arc::clone(&ix));
        std::thread::spawn(move || {
            let mut r = table.reader();
            let mut hits = 0u64;
            for round in 0..200u64 {
                r.refresh();
                for k in (round * 97 % N..N).step_by(61) {
                    // only ids below the snapshot are offered; those are published and final
                    if let Some(id) = ix.find(h(k), r.len() as u32, |id| r.get(id as usize) == k) {
                        assert_eq!(table.get(id as usize), k);
                        hits += 1;
                    }
                }
            }
            hits
        })
    };
    // the order antt's driver uses: write the entry, index it at once, publish in batches later
    // (the prober's `visible` is what keeps it off the unpublished ones meanwhile)
    for k in 0..N {
        let id = tw.push(k).unwrap() as u32;
        iw.insert(h(k), id).unwrap();
        if k % 64 == 63 {
            tw.publish();
        }
    }
    tw.publish();
    let _ = reader.join().unwrap();
    let r = table.reader();
    for k in (0..N).step_by(7) {
        assert_eq!(
            ix.find(h(k), u32::MAX, |id| r.get(id as usize) == k),
            Some(k as u32)
        );
    }
}

/// The writer may index an entry BEFORE publishing it (antt's driver does: it interns into its
/// unpublished tail). A prober that passes the table length it acquired as `visible` is never
/// offered that id — its confirmation closure is not even called with it — and mints nothing
/// wrong; once the entry is published and the prober refreshes, it is found.
#[test]
fn a_slot_written_before_its_entry_is_published_is_invisible_until_it_is() {
    let (table, mut tw) = AppendVec::<u64>::with_capacity(100).unwrap();
    let (ix, mut iw) = AtomicIndex::with_capacity(64).unwrap();
    let h = |k: u64| k.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    let id = tw.push(77).unwrap() as u32; // written, NOT published
    iw.insert(h(77), id).unwrap(); // indexed already
    let mut r = table.reader();
    let mut offered = Vec::new();
    let found = ix.find(h(77), r.len() as u32, |cand| {
        offered.push(cand);
        r.get(cand as usize) == 77
    });
    assert_eq!((found, offered.is_empty()), (None, true));
    tw.publish();
    r.refresh();
    assert_eq!(
        ix.find(h(77), r.len() as u32, |cand| r.get(cand as usize) == 77),
        Some(id)
    );
}

/// The chain antt's arena builds across SEVERAL vectors (docs/parallelism.md, "ordering"): a node
/// names an interned entry, which names a span of a payload table. The writer publishes what is named
/// before what names it — payload, then interned entries, then nodes — and a reader takes its
/// lengths in the reverse order, nodes FIRST; Release on each publication and Acquire on each
/// snapshot make that enough for whatever a visible node names, and the span of a visible entry
/// reached without a node (as a prober of the interner's index reaches one), to be readable.
#[test]
fn a_reader_that_takes_the_node_length_first_can_read_whatever_a_visible_node_names() {
    const SETTLES: usize = if cfg!(miri) { 80 } else { 20_000 };
    const READERS: usize = 3;
    fn word(k: usize) -> u64 {
        (k as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1
    }
    // entry `e`'s span is below the payload length taken after the entry's, and holds its words
    fn check_entry(i: &Reader<(u32, u32)>, p: &Reader<u64>, e: usize) {
        let (start, end) = i.get(e);
        let span = p.slice(start as usize, end as usize);
        assert!(!span.is_empty());
        for (k, w) in span.iter().enumerate() {
            assert_eq!(*w, word(start as usize + k), "entry {e}");
        }
    }
    let (payload, mut pw) = AppendVec::<u64>::with_capacity(4 * SETTLES).unwrap();
    let (interned, mut iw) = AppendVec::<(u32, u32)>::with_capacity(SETTLES).unwrap();
    let (nodes, mut nw) = AppendVec::<u32>::with_capacity(2 * SETTLES).unwrap();
    // How many readers have read the tables HALF-BUILT: the writer waits for all of them at its
    // midpoint, so no run passes with the readers arriving after the writing is over. Relaxed on
    // purpose: the test is about what orders the threads, so its own scaffolding orders nothing.
    let half_built = Arc::new(AtomicUsize::new(0));
    let readers: Vec<_> = (0..READERS)
        .map(|_| {
            let (mut n, mut i, mut p) = (nodes.reader(), interned.reader(), payload.reader());
            let half_built = Arc::clone(&half_built);
            std::thread::spawn(move || {
                let (mut seen, mut entries, mut told) = (0usize, 0usize, false);
                while seen < 2 * SETTLES {
                    n.refresh(); // first
                    i.refresh();
                    p.refresh();
                    for at in seen..n.len() {
                        check_entry(&i, &p, n.get(at) as usize); // through a node
                    }
                    for e in entries..i.len() {
                        check_entry(&i, &p, e); // on its own
                    }
                    (seen, entries) = (n.len(), i.len());
                    if !told && 0 < seen && seen < 2 * SETTLES {
                        told = true;
                        half_built.fetch_add(1, Ordering::Relaxed);
                    }
                    std::hint::spin_loop();
                }
                (seen, entries)
            })
        })
        .collect();
    for s in 0..SETTLES {
        if s == SETTLES / 2 {
            // (a reader that has died cannot report: it is met at the join below instead)
            while half_built.load(Ordering::Relaxed) < READERS
                && !readers.iter().any(|r| r.is_finished())
            {
                std::thread::yield_now();
            }
        }
        // one interned entry over a fresh span of one to four payload words, written as antt
        // writes a payload — by slice; two nodes name it
        let start = pw.used();
        let span: Vec<u64> = (0..=s % 4).map(|k| word(start + k)).collect();
        pw.extend_from_slice(&span).unwrap();
        let id = iw.push((start as u32, pw.used() as u32)).unwrap() as u32;
        nw.push(id).unwrap();
        nw.push(id).unwrap();
        // settle as antt does: tables whole, nodes only below the open segment — here the
        // second node, which the next settle publishes
        pw.publish();
        iw.publish();
        nw.publish_to(nw.used() - 1);
    }
    nw.publish();
    for r in readers {
        // the lengths a reader ends on: every node and, taken after it, every entry
        assert_eq!(r.join().unwrap(), (2 * SETTLES, SETTLES));
    }
}

/// The reservation is made writable a chunk at a time, each as large as what is writable already
/// and none above 64 MiB: writing across a chunk's end commits the next one, from the frontier on,
/// while readers read what is published below it. (Here the chunk that ends at 64 MiB is the last
/// small one, and the next is a whole 64 MiB.)
/// (Not under Miri, which has no page protections to advance and would interpret nine million
/// pushes.)
#[test]
#[cfg_attr(miri, ignore = "Miri has no page protections, and this writes 72 MiB")]
fn writing_across_a_chunk_boundary_commits_the_next_chunk() {
    const N: usize = 9 << 20; // 72 MiB of u64: one boundary crossed
    let f = |i: usize| (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0x5A5A;
    let (v, mut w) = AppendVec::<u64>::with_capacity(2 * N).unwrap();
    let reader = {
        let v = Arc::clone(&v);
        std::thread::spawn(move || {
            let mut r = v.reader();
            let mut seen = 0;
            while seen < N {
                r.refresh();
                for i in (seen..r.len()).step_by(4099) {
                    assert_eq!(r.get(i), f(i), "slot {i}");
                }
                seen = r.len();
                std::hint::spin_loop();
            }
        })
    };
    for i in 0..N {
        w.push(f(i)).unwrap();
        if i % 65_521 == 0 {
            w.publish();
        }
    }
    w.publish();
    reader.join().unwrap();
    // the slots on either side of the boundary, and the last
    let boundary = (64 << 20) / 8;
    let r = v.reader();
    for i in [boundary - 1, boundary, boundary + 1, N - 1] {
        assert_eq!(r.get(i), f(i));
    }
}

/// A size whose byte count exceeds `isize::MAX` is refused before anything is mapped: offsets
/// within one allocation must fit an `isize`.
#[test]
fn a_reservation_above_isize_max_bytes_is_refused() {
    let too_large = isize::MAX as usize + 1;
    assert_eq!(
        AppendVec::<u8>::with_capacity(too_large).err(),
        Some(ReserveError::TooLarge)
    );
    assert_eq!(
        AppendVec::<u64>::with_capacity(too_large / 8).err(),
        Some(ReserveError::TooLarge)
    );
}

/// An index whose tiers are committed one at a time, as the writer comes to them, is read by
/// threads that probe while it grows over every tier boundary: a reader that sees an entry only
/// ever touches committed pages (natively an uncommitted one faults and ends the test), finds
/// every entry that was inserted before it looked, and finds no entry that was never inserted.
/// `n` entries go into an index of `cap` slots: past each boundary, at least.
fn grow_an_index_under_readers(cap: usize, n: usize) {
    fn h(k: u64) -> u64 {
        // (splitmix64: the low bits, which pick a slot, are as good as the high ones)
        let mut x = k.wrapping_add(0x9E37_79B9_7F4A_7C15);
        x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        x ^ (x >> 31)
    }
    let (ix, mut iw) = AtomicIndex::with_capacity(cap).unwrap();
    let done = Arc::new(AtomicUsize::new(0));
    let readers: Vec<_> = (0..3u64)
        .map(|r| {
            let (ix, done) = (Arc::clone(&ix), Arc::clone(&done));
            std::thread::spawn(move || {
                let (mut seed, mut looked) = (r + 1, 0usize);
                loop {
                    // entries below `seen` were inserted before this Acquire (the writer's
                    // Release store follows each insertion)
                    let seen = done.load(Ordering::Acquire);
                    if seen > 0 {
                        for _ in 0..16 {
                            seed = h(seed);
                            let k = seed % seen as u64;
                            assert_eq!(
                                ix.find(h(k), u32::MAX, |id| u64::from(id) == k),
                                Some(k as u32)
                            );
                            // a key that was never inserted
                            let absent = h(!k);
                            assert_eq!(ix.find(absent, u32::MAX, |_| false), None);
                            looked += 1;
                        }
                    }
                    if seen == n {
                        return looked;
                    }
                    std::thread::yield_now();
                }
            })
        })
        .collect();
    for k in 0..n as u64 {
        iw.insert(h(k), k as u32).unwrap();
        // (in batches: a reader with a stale count only looks at fewer entries)
        if k % 61 == 60 || k + 1 == n as u64 {
            done.store(k as usize + 1, Ordering::Release);
        }
    }
    for r in readers {
        assert!(r.join().unwrap() > 0);
    }
    assert_eq!(iw.len(), n);
    for k in (0..n as u64).step_by(if cfg!(miri) { 1 } else { 997 }) {
        assert_eq!(
            ix.find(h(k), u32::MAX, |id| u64::from(id) == k),
            Some(k as u32)
        );
    }
}

#[test]
fn an_index_grows_over_every_tier_boundary_with_readers_probing() {
    if cfg!(miri) {
        // (tiers of 16, 256 and 4096 slots: boundaries at 8 and 128 entries)
        grow_an_index_under_readers(1 << 12, 1 << 11);
    } else {
        // tiers of 16 Ki and 64 Ki slots; of 16 Ki, 256 Ki and 1 Mi; of 16 Ki, 256 Ki, 4 Mi and 16 Mi
        // (past the last boundary, at 2 Mi + 128 Ki + 8 Ki entries, the tier that is most of the index)
        grow_an_index_under_readers(1 << 16, 1 << 15);
        grow_an_index_under_readers(1 << 20, 1 << 19);
        grow_an_index_under_readers(1 << 24, (2 << 20) + (136 << 10) + 1000);
    }
}

/// A full index refuses by capacity, keeps what it holds and still answers.
#[test]
fn a_full_index_stays_readable() {
    let (ix, mut iw) = AtomicIndex::with_capacity(16).unwrap();
    for k in 0..8u64 {
        iw.insert(k << 40 | k, k as u32).unwrap();
    }
    assert_eq!(iw.insert(1, 9), Err(IndexFull::Capacity { cap: 16 }));
    assert_eq!(iw.len(), 8);
    assert_eq!(ix.find(3 << 40 | 3, u32::MAX, |id| id == 3), Some(3));
}

/// What a table commits, as the system says (Windows: the pages in the state `MEM_COMMIT`; Linux:
/// the ranges that can be read and written).
#[cfg(all(not(miri), any(windows, target_os = "linux")))]
mod committed {
    use super::*;

    #[test]
    fn a_vector_commits_nothing_at_first_and_follows_what_is_written() {
        let (v, mut w) = AppendVec::<u64>::with_capacity(1 << 30).unwrap(); // 8 GiB of address space
        assert_eq!(v.region.committed_bytes(), 0);
        w.push(1).unwrap();
        assert_eq!(v.region.committed_bytes(), reserve::FIRST_CHUNK);
        let block = vec![7u64; 1 << 17]; // 1 MiB
        let mut written = 8;
        while written < 130 << 20 {
            w.extend_from_slice(&block).unwrap();
            written += 1 << 20;
            let committed = v.region.committed_bytes();
            assert!(
                committed >= written,
                "{committed} committed of {written} written"
            );
            // never more than twice what is written, and a chunk past it once chunks are full
            let room = if written < reserve::CHUNK {
                2 * written
            } else {
                written + reserve::CHUNK
            };
            assert!(
                committed <= room,
                "{committed} committed of {written} written"
            );
        }
        w.publish();
        // what was committed in pieces reads as one
        let r = v.reader();
        assert_eq!((r.get(0), r.get(r.len() - 1)), (1, 7));
    }

    #[test]
    fn an_index_commits_a_tier_when_it_comes_to_it() {
        // 2^26 slots, as the literal interner's: 547 MiB in the four tiers, of which the first is 128 KiB
        let (ix, mut iw) = AtomicIndex::with_capacity(1 << 26).unwrap();
        let kib = |slots: usize| slots * 8;
        let tier = |i: usize| [1usize << 14, 1 << 18, 1 << 22, 1 << 26][i];
        assert_eq!(ix.committed_bytes(), kib(tier(0)));
        let mut k = 0u64;
        let mut put = |n: usize| {
            for _ in 0..n {
                iw.insert(k.wrapping_mul(0x9E37_79B9_7F4A_7C15), k as u32)
                    .unwrap();
                k += 1;
            }
        };
        // the first tier fills to a half; the entry after that commits the second
        put(tier(0) / 2);
        assert_eq!(ix.committed_bytes(), kib(tier(0)));
        put(1);
        assert_eq!(ix.committed_bytes(), kib(tier(0) + tier(1)));
        put(tier(1) / 2 - 1);
        assert_eq!(ix.committed_bytes(), kib(tier(0) + tier(1)));
        put(1);
        assert_eq!(ix.committed_bytes(), kib(tier(0) + tier(1) + tier(2)));
        // (the last tier, 512 MiB, is not committed until two million entries are in the third)
        assert!(ix.committed_bytes() < 40 << 20);
    }
}

/// `make_room` does the head of `insert` ahead of it: at a tier boundary it commits the next
/// tier and lets readers probe it, twice is once, and the `insert` after it cannot be refused.
#[cfg(all(not(miri), any(windows, target_os = "linux")))]
#[test]
fn make_room_moves_to_the_next_tier_before_the_insert_and_only_once() {
    let (ix, mut iw) = AtomicIndex::with_capacity(1 << 20).unwrap();
    let h = |k: u64| k.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    let half = 1usize << 13; // the first tier has 2^14 slots
    for k in 0..half as u64 {
        iw.make_room().unwrap();
        iw.insert(h(k), k as u32).unwrap();
    }
    // the first tier is half full, and nothing has moved yet
    let (first, both) = (8 * (1usize << 14), 8 * ((1usize << 14) + (1 << 18)));
    assert_eq!(ix.committed_bytes(), first);
    assert_eq!(ix.tiers_in_use(), 1);
    iw.make_room().unwrap();
    assert_eq!(ix.committed_bytes(), both);
    assert_eq!(ix.tiers_in_use(), 2);
    assert_eq!(iw.len(), half);
    // again: the same
    iw.make_room().unwrap();
    assert_eq!((ix.committed_bytes(), ix.tiers_in_use()), (both, 2));
    // and the insert goes into the new tier, finding what the first tier holds as well
    iw.insert(h(1 << 40), 7).unwrap();
    assert_eq!(ix.tiers_in_use(), 2);
    assert_eq!(ix.find(h(1 << 40), u32::MAX, |id| id == 7), Some(7));
    assert_eq!(ix.find(h(5), u32::MAX, |id| id == 5), Some(5));
    // at capacity it refuses by capacity, as insert does, and changes nothing
    let (ix, mut iw) = AtomicIndex::with_capacity(16).unwrap();
    for k in 0..8u64 {
        iw.make_room().unwrap();
        iw.insert(h(k), k as u32).unwrap();
    }
    assert_eq!(iw.make_room(), Err(IndexFull::Capacity { cap: 16 }));
    assert_eq!(iw.insert(h(9), 9), Err(IndexFull::Capacity { cap: 16 }));
    assert_eq!(ix.find(h(3), u32::MAX, |id| id == 3), Some(3));
}
