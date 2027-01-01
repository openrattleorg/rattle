// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! TRUSTED: nodes in memory. The proof's class `Raw` states what it assumes of this file:
//! a node reads back as it was made, and a link or a cell holds only what was put there.
//!
//! A word is tag (8 bits), flags (5), three bits of this file's own, and an address or a leaf's aux (48).
//! A node at address p is: p[0] link, p[1] aux, p[2] len (32) top (24) weight (8), p[3..] kids.
//! Before it lie, if OPEN: p[-1] mask, p[-2] loose (32) count (32), then the list in halves; if CELLS: p[-1] key, p[-2 - k] cell k.
//! That is a FULL node. Most lasting nodes are SHORT: their aux and top are 0, the mask stands in top's place and gives loose, and
//! they begin at the upper half of p[1], which is the link: the low 16 bits of its word, and how far ahead it lies in units of 4 bytes.

#[cfg(miri)]
mod miri;
#[cfg(test)]
mod tests;

use super::hint;
#[cfg(miri)]
use miri::{madvise, mmap, munmap};

const OPEN: u64 = 8 << 8;
const FULL: u64 = 1 << 13;
const TASK: u64 = 1 << 14;
/// Without FULL. A leaf has neither bit, and a FULL node with cells has both.
const SHORT: u64 = 1 << 15;
const NODE: u64 = FULL | SHORT;
const CELLS: u64 = FULL | SHORT;
/// How many bytes ahead a SHORT node's link can lie.
const REACH: usize = 1 << 18;

#[derive(Clone, Copy)]
pub struct T(u64);

/// What a heap unwinds with at its limit.
pub struct Full;

/// Addresses: base <= next <= end <= base + size, and base..base + size is mapped. Under `ulimit` it grows in place, up to `most` bytes.
pub struct Arena {
    base: usize,
    next: usize,
    end: usize,
    size: usize,
    /// the bytes that it may hold until the next `reset`, at most `most`
    limit: usize,
    most: usize,
    grows: bool,
    task: u64,
}

/// The cells of the nodes in from..to. None at or above `clean` has been written.
/// Another arena may lie where this one has not yet grown, but only a task's nodes have cells, and no task meets another's.
pub struct Cells {
    from: usize,
    to: usize,
    clean: usize,
}

#[cfg(all(not(miri), not(windows), not(target_os = "macos")))]
unsafe extern "C" {
    fn mmap(at: usize, len: usize, prot: i32, flags: i32, fd: i32, offset: i64) -> usize;
    fn munmap(at: usize, len: usize) -> i32;
    fn madvise(at: usize, len: usize, advice: i32) -> i32;
}

#[cfg(all(target_os = "macos", not(miri)))]
use macos::{madvise, mmap, munmap};

/// macOS has these three, with numbers of its own, and its MADV_DONTNEED may leave the bytes as they were.
/// A cell that a past task wrote must read as zero, or it could serve a new task's key, so those pages are mapped afresh.
#[cfg(all(target_os = "macos", not(miri)))]
mod macos {
    unsafe extern "C" {
        #[link_name = "mmap"]
        fn system_mmap(at: usize, len: usize, prot: i32, flags: i32, fd: i32, offset: i64)
        -> usize;
        pub fn munmap(at: usize, len: usize) -> i32;
    }

    /// MAP_PRIVATE | MAP_ANON
    const PRIVATE_ANON: i32 = 0x1002;
    /// MAP_FIXED: replaces the pages that are there.
    const FIXED: i32 = 0x10;
    /// Linux's MADV_DONTNEED, which `reset` asks for: the pages read as zero from here on.
    const DONTNEED: i32 = 4;

    /// Linux's flags are taken as private and anonymous, which is all that `map` asks; the address stays a hint.
    pub unsafe fn mmap(at: usize, len: usize, prot: i32, _: i32, fd: i32, offset: i64) -> usize {
        // SAFETY: without MAP_FIXED nothing that is mapped moves.
        unsafe { system_mmap(at, len, prot, PRIVATE_ANON, fd, offset) }
    }

    /// DONTNEED maps the range afresh, so it reads as zero as on Linux. Other advice, such as for large pages, changes no
    /// byte, and is not taken.
    pub unsafe fn madvise(at: usize, len: usize, advice: i32) -> i32 {
        if advice != DONTNEED || len == 0 {
            return 0;
        }
        // SAFETY: the range is within the caller's mapping, which it replaces in place, and the caller reads none of it
        // until it is written.
        let made = unsafe { system_mmap(at, len, 3, PRIVATE_ANON | FIXED, -1, 0) };
        -i32::from(made != at)
    }
}

#[cfg(all(windows, not(miri)))]
pub use windows::room;
#[cfg(all(windows, not(miri)))]
use windows::{madvise, mmap, munmap};

/// Windows has not these three: what this file asks of them is done here with its own, as in the judge's `raw.rs`.
/// Memory is committed when it is mapped, so `map`'s mappings are counted at once, not as they are touched. So `hint::room` is
/// always limited, and a heap begins small and grows in place, as under `ulimit`.
#[cfg(all(windows, not(miri)))]
mod windows {
    use std::ffi::c_void;

    const COMMIT: u32 = 0x1000;
    const RESERVE: u32 = 0x2000;
    const DECOMMIT: u32 = 0x4000;
    const RELEASE: u32 = 0x8000;
    const READWRITE: u32 = 4;
    /// MADV_DONTNEED: the pages read as zero from here on.
    const DONTNEED: i32 = 4;
    /// What lies at an address is made of one allocation for each step, so that `reset` can give back all past `KEPT`.
    const STEP: usize = 1 << 21;

    /// MEMORY_BASIC_INFORMATION, at 64 bits
    #[repr(C)]
    struct Pages {
        base: *mut c_void,
        allocation: *mut c_void,
        first_access: u32,
        partition: u16,
        len: usize,
        state: u32,
        access: u32,
        kind: u32,
    }

    /// MEMORYSTATUSEX
    #[repr(C)]
    #[derive(Default)]
    struct Status {
        size: u32,
        load: u32,
        physical: [u64; 2],
        /// the most that may be committed, and what is left of it
        commit: [u64; 2],
        addresses: [u64; 3],
    }

    /// SYSTEM_INFO
    #[repr(C)]
    #[derive(Default)]
    struct SystemInfo {
        oem_id: u32,
        page_size: u32,
        min_address: usize,
        max_address: usize,
        active_processor_mask: usize,
        number_of_processors: u32,
        processor_type: u32,
        allocation_granularity: u32,
        processor_level: u16,
        processor_revision: u16,
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn VirtualAlloc(at: *mut c_void, len: usize, how: u32, access: u32) -> *mut c_void;
        fn VirtualFree(at: *mut c_void, len: usize, how: u32) -> i32;
        fn VirtualQuery(at: *const c_void, to: *mut Pages, size: usize) -> usize;
        fn GlobalMemoryStatusEx(to: *mut Status) -> i32;
        fn GetSystemInfo(to: *mut SystemInfo);
    }

    pub(super) fn page_size() -> usize {
        let mut info = SystemInfo::default();
        // SAFETY: `GetSystemInfo` writes only to `info`.
        unsafe { GetSystemInfo(&mut info) };
        usize::try_from(info.page_size)
            .ok()
            .filter(|&p| p > 0)
            .unwrap_or(4096)
    }

    /// At that address or nowhere, unless it is 0; `usize::MAX` if it fails. `map`'s addresses and lengths are whole
    /// numbers of 64 KiB, the granularity that Windows asks of an address.
    pub unsafe fn mmap(at: usize, len: usize, _: i32, _: i32, _: i32, _: i64) -> usize {
        // SAFETY: it takes addresses that are free, or fails.
        let take = |at: usize, len| unsafe {
            VirtualAlloc(at as *mut c_void, len, RESERVE | COMMIT, READWRITE) as usize
        };
        if at == 0 {
            return Some(take(0, len)).filter(|&p| p != 0).unwrap_or(usize::MAX);
        }
        for made in (0..len).step_by(STEP) {
            if take(at + made, STEP.min(len - made)) == 0 {
                // SAFETY: these steps were made just now.
                unsafe { munmap(at, made) };
                return usize::MAX;
            }
        }
        at
    }

    /// `munmap`, and each allocation that it asked Windows to take back, with the answer: a test sees that way
    /// what went, without a `VirtualQuery` afterward that races with another thread.
    #[cfg(test)]
    pub(super) unsafe fn munmap_seen(at: usize, len: usize) -> (i32, Vec<(usize, i32)>) {
        let mut released = Vec::new();
        // SAFETY: as for `munmap`.
        let done = unsafe {
            munmap_by(at, len, |base| {
                let ok = VirtualFree(base, 0, RELEASE);
                released.push((base as usize, ok));
                ok
            })
        };
        (done, released)
    }

    pub unsafe fn munmap(at: usize, len: usize) -> i32 {
        // SAFETY: `munmap_by` names only the base of an allocation of the caller's range.
        unsafe { munmap_by(at, len, |base| VirtualFree(base, 0, RELEASE)) }
    }

    /// What was mapped in several steps is given back in as many: an allocation goes whole or not at all, and
    /// nothing goes unless `at` begins one. All of it is looked at first, since a heap keeps what is not given back.
    /// A single reservation split into committed and decommitted regions (for example after a failed recommit in
    /// `madvise`) still shares one `AllocationBase` and is released once by that base.
    /// `release` gives the allocation at a base back, and 0 if that fails.
    unsafe fn munmap_by(at: usize, len: usize, mut release: impl FnMut(*mut c_void) -> i32) -> i32 {
        for free in [false, true] {
            let mut seen = 0;
            let mut cur_alloc: *mut c_void = std::ptr::null_mut();
            while seen < len {
                let mut pages = std::mem::MaybeUninit::<Pages>::uninit();
                let Some(from_addr) = at.checked_add(seen) else {
                    return -1;
                };
                let from = from_addr as *mut c_void;
                // SAFETY: it writes to `pages` alone, and says how much; the caller's range is mapped.
                let step = unsafe {
                    if VirtualQuery(from, pages.as_mut_ptr(), size_of::<Pages>()) == 0 {
                        return -1;
                    }
                    let pages = pages.assume_init();
                    if pages.len == 0
                        || pages.allocation.is_null()
                        || (pages.allocation != from && pages.allocation != cur_alloc)
                    {
                        return -1;
                    }
                    if free
                        && !cur_alloc.is_null()
                        && pages.allocation != cur_alloc
                        && release(cur_alloc) == 0
                    {
                        return -1;
                    }
                    cur_alloc = pages.allocation;
                    pages.len
                };
                let Some(next) = seen.checked_add(step) else {
                    return -1;
                };
                seen = next;
            }
            if !free && !cur_alloc.is_null() {
                let Some(end) = len
                    .checked_next_multiple_of(page_size())
                    .and_then(|rounded| at.checked_add(rounded))
                else {
                    return -1;
                };
                let mut after = std::mem::MaybeUninit::<Pages>::uninit();
                // SAFETY: it writes to `after` alone, and says how much.
                let split = unsafe {
                    VirtualQuery(end as *const c_void, after.as_mut_ptr(), size_of::<Pages>()) != 0
                        && after.assume_init().allocation == cur_alloc
                };
                // A range that ends inside an allocation would give back bytes past the rounded end.
                if split {
                    return -1;
                }
            }
            if free && !cur_alloc.is_null() && release(cur_alloc) == 0 {
                return -1;
            }
        }
        0
    }

    /// DONTNEED gives the pages back and takes them again, so they read as zero as on Linux. Other advice, such as
    /// for large pages, changes no byte, and is not taken.
    pub unsafe fn madvise(at: usize, len: usize, advice: i32) -> i32 {
        if advice != DONTNEED || len == 0 {
            return 0;
        }
        // SAFETY: the range is within the caller's mapping, and the caller reads none of it until it is written.
        let ok = unsafe {
            VirtualFree(at as *mut c_void, len, DECOMMIT) != 0
                && !VirtualAlloc(at as *mut c_void, len, COMMIT, READWRITE).is_null()
        };
        -i32::from(!ok)
    }

    /// The bytes that the process may still commit.
    pub fn room() -> usize {
        let mut status = Status {
            size: size_of::<Status>() as u32,
            ..Status::default()
        };
        // SAFETY: it writes to `status` alone, whose size it is told.
        let ok = unsafe { GlobalMemoryStatusEx(&mut status) } != 0;
        if ok {
            status.commit[1] as usize
        } else {
            usize::MAX
        }
    }
}

/// Fresh memory at that address, or anywhere if it is 0. It replaces no mapping.
fn map(at: usize, len: usize) -> Option<usize> {
    // read and write; private, anonymous, not reserved
    // SAFETY: the address is a hint, so nothing that is mapped moves.
    let base = unsafe { mmap(at, len, 3, 0x4022, -1, 0) };
    if base != usize::MAX && (at != 0 && base != at || (base + len) >> 48 != 0) {
        // SAFETY: it was made just now.
        unsafe { munmap(base, len) };
        return None;
    }
    (base != usize::MAX).then_some(base)
}

/// Asks for large pages past the first 8 MiB.
fn large_pages(a: &Arena) {
    // SAFETY: the range is within the mapping, or empty, and this advice changes no byte.
    unsafe { madvise(a.base + (1 << 23), a.size.saturating_sub(1 << 23), 14) };
}

/// # Safety
/// No node of the arena may be read after `reset` or its drop.
pub unsafe fn reserve(lasting: bool, bytes: usize) -> (Arena, Cells) {
    let found = hint::places(bytes).find_map(|(at, size)| Some((map(at, size)?, size, at != 0)));
    let Some((base, size, grows)) = found else {
        hint::no_room()
    };
    let most = if grows { bytes } else { size };
    let arena = Arena {
        base,
        next: base,
        end: base + size,
        size,
        limit: most,
        most,
        grows,
        task: if lasting { 0 } else { TASK },
    };
    large_pages(&arena);
    (
        arena,
        Cells {
            from: base,
            to: base + most,
            clean: base,
        },
    )
}

/// Moves `end` to `next` or past it, or unwinds.
#[cold]
fn grow(a: &mut Arena, next: usize) {
    let need = next - a.base;
    if need > a.limit {
        full()
    }
    let size = (need + need / 4).next_multiple_of(1 << 21).min(a.most);
    // (the tables that go with the nodes have to fit too)
    hint::want_room(size - a.size + if a.task == 0 { size / 4 } else { size });
    map(a.base + a.size, size - a.size).unwrap_or_else(|| hint::no_room());
    (a.size, a.end) = (size, a.base + size.min(a.limit));
    large_pages(a);
}

pub fn make_room(a: &mut Arena, bytes: usize) {
    if a.next + bytes > a.end {
        grow(a, a.next + bytes)
    }
}

impl Drop for Arena {
    fn drop(&mut self) {
        // SAFETY: the mapping is this arena's, and `reserve`'s caller reads no node of it from now on.
        unsafe { munmap(self.base, self.size) };
    }
}

pub fn reset(a: &mut Arena, c: &mut Cells, bytes: usize) {
    const KEPT: usize = 1 << 24;
    assert!(c.to == a.base + a.most);
    #[cfg(miri)]
    miri::move_away(a, c);
    // SAFETY: the range is within the mapping, and `reserve`'s caller reads no node in it from now on.
    if a.grows && a.size > KEPT && unsafe { munmap(a.base + KEPT, a.size - KEPT) } == 0 {
        a.size = KEPT;
    } else if used(a) > KEPT {
        // SAFETY: the same.
        if unsafe { madvise(a.base + KEPT, used(a) - KEPT, 4) } != 0 {
            hint::no_room();
        }
    }
    a.limit = bytes.min(a.most);
    (a.next, a.end, c.from, c.clean) = (a.base, a.base + bytes.min(a.size), a.base, a.base);
}

#[inline(always)]
pub fn used(a: &Arena) -> usize {
    a.next.wrapping_sub(a.base)
}

// The callers of these four have seen by the word's bits that the node has a word k.
#[inline(always)]
fn read(t: T, k: isize) -> u64 {
    // SAFETY: see above; its arena stands, by the contract of `reserve`.
    unsafe { ((t.0 >> 16) as *const u64).offset(k).read_unaligned() }
}

#[inline(always)]
fn write(t: T, k: isize, w: u64) {
    // SAFETY: as for `read`; the caller holds the arena or its cells by `&mut`.
    unsafe { ((t.0 >> 16) as *mut u64).offset(k).write_unaligned(w) }
}

/// The same in halves of words.
#[inline(always)]
fn read_half(t: T, k: isize) -> u64 {
    // SAFETY: as for `read`; the address of a node is a multiple of 4.
    unsafe { *((t.0 >> 16) as *const u32).offset(k) as u64 }
}

#[inline(always)]
fn write_half(t: T, k: isize, w: u64) {
    assert!(w >> 32 == 0);
    // SAFETY: as for `write` and `read_half`.
    unsafe { *((t.0 >> 16) as *mut u32).offset(k) = w as u32 }
}

#[inline(always)]
fn is_short(t: T) -> bool {
    t.0 & NODE == SHORT
}

#[inline(always)]
fn read_if(t: T, bits: u64, k: isize) -> u64 {
    if t.0 & bits == bits { read(t, k) } else { 0 }
}

#[inline(always)]
pub fn word(t: T) -> u64 {
    t.0
}

#[inline(always)]
pub fn same(a: T, b: T) -> bool {
    a.0 == b.0
}

#[inline(always)]
pub fn lasting(t: T) -> bool {
    (t.0 & NODE != 0) & (t.0 & TASK == 0)
}

#[inline(always)]
pub fn tag(t: T) -> u8 {
    t.0 as u8
}

#[inline(always)]
pub fn flags(t: T) -> u8 {
    (t.0 >> 8) as u8 & 31
}

#[inline(always)]
pub fn aux(t: T) -> u64 {
    if t.0 & FULL != 0 {
        read(t, 1)
    } else if t.0 & SHORT != 0 {
        0
    } else {
        t.0 >> 16
    }
}

#[inline(always)]
pub fn len(t: T) -> usize {
    if t.0 & NODE == 0 {
        0
    } else {
        read(t, 2) as u32 as usize
    }
}

#[inline(always)]
pub fn top(t: T) -> u64 {
    if t.0 & NODE == 0 {
        0
    } else {
        std::hint::select_unpredictable(t.0 & FULL != 0, read(t, 2) >> 32 & 0xff_ffff, 0)
    }
}

#[inline(always)]
pub fn weight(t: T) -> u8 {
    if t.0 & NODE == 0 {
        1
    } else {
        (read(t, 2) >> 56) as u8
    }
}

#[inline(always)]
pub fn kid(t: T, i: usize) -> T {
    assert!(i < len(t));
    T(read(t, 3 + i as isize))
}

#[inline(always)]
pub fn mask(t: T) -> u64 {
    if is_short(t) {
        read(t, 2) >> 32 & 0xff_ffff
    } else {
        read_if(t, FULL | OPEN, -1)
    }
}

#[inline(always)]
fn bits(mask: u64) -> usize {
    64 - mask.leading_zeros() as usize
}

#[inline(always)]
pub fn loose(t: T) -> usize {
    if is_short(t) {
        bits(mask(t))
    } else {
        read_if(t, FULL | OPEN, -2) as u32 as usize
    }
}

#[inline(always)]
pub fn listed(t: T) -> usize {
    (read_if(t, FULL | OPEN, -2) >> 32) as usize
}

#[inline(always)]
pub fn listed_at(t: T, k: usize) -> usize {
    assert!(k < listed(t));
    read_half(t, -5 - k as isize) as usize
}

#[inline(always)]
pub fn leaf(tag: u8, flags: u8, aux: u64) -> T {
    assert!(flags < 32 && aux >> 48 == 0);
    T(aux << 16 | (flags as u64) << 8 | tag as u64)
}

#[cold]
fn full() -> ! {
    std::panic::resume_unwind(Box::new(Full))
}

#[inline(always)]
fn node(a: &mut Arena, before: usize, label: T, aux: u64, top: u64, weight: u8, kids: &[T]) -> T {
    if (kids.len() | before) >> 32 != 0 || top >> 24 != 0 {
        full()
    }
    if 8 * (before + 3 + kids.len()) > a.end.wrapping_sub(a.next) {
        grow(a, a.next + 8 * (before + 3 + kids.len()))
    }
    let at = a.next.wrapping_add(8 * before);
    a.next = at.wrapping_add(8 * (3 + kids.len()));
    let (t, mut all) = (T((at as u64) << 16 | FULL | a.task | label.0), 0);
    write(t, 0, 0);
    write(t, 1, aux);
    write(t, 2, (weight as u64) << 56 | top << 32 | kids.len() as u64);
    for (i, k) in kids.iter().enumerate() {
        write(t, (i as isize).wrapping_add(3), k.0);
        all |= k.0;
    }
    assert!(all & TASK <= a.task, "a lasting node over a task's");
    t
}

#[inline(never)]
fn short_node(a: &mut Arena, label: T, mask: u64, weight: u8, kids: &[T]) -> T {
    let at = (a.next - 12).max(a.base);
    let next = at + 8 * (3 + kids.len());
    if kids.len() >> 32 != 0 {
        full()
    }
    if next > a.end {
        grow(a, next)
    }
    a.next = next;
    let t = T((at as u64) << 16 | SHORT | label.0);
    write_half(t, 3, 0);
    write(t, 2, (weight as u64) << 56 | mask << 32 | kids.len() as u64);
    for (i, k) in kids.iter().enumerate() {
        assert!(k.0 & TASK == 0, "a lasting node over a task's");
        write(t, 3 + i as isize, k.0);
    }
    t
}

#[inline(always)]
pub fn closed_node(
    a: &mut Arena,
    tag: u8,
    flags: u8,
    aux: u64,
    top: u64,
    weight: u8,
    kids: &[T],
    cells: bool,
) -> T {
    let label = leaf(tag, flags, 0);
    assert!(label.0 & OPEN == 0);
    if a.task == 0 && aux | top == 0 {
        return short_node(a, label, 0, weight, kids);
    }
    let t = node(
        a,
        3 * cells as usize,
        T(label.0 | (CELLS * cells as u64)),
        aux,
        top,
        weight,
        kids,
    );
    if cells {
        (-3..0).for_each(|k| write(t, k, 0));
    }
    t
}

#[inline(always)]
pub fn open_node(
    a: &mut Arena,
    tag: u8,
    flags: u8,
    aux: u64,
    top: u64,
    weight: u8,
    kids: &[T],
    mask: u64,
    loose: usize,
    list: &Vec<usize>,
) -> T {
    let label = leaf(tag, flags, 0);
    assert!(label.0 & OPEN != 0 && loose >> 32 == 0);
    if a.task | aux | top | mask >> 24 == 0 && loose == bits(mask) && list.is_empty() {
        return short_node(a, label, mask, weight, kids);
    }
    let t = node(a, 2 + list.len().div_ceil(2), label, aux, top, weight, kids);
    write(t, -1, mask);
    write(t, -2, (list.len() << 32 | loose) as u64);
    list.iter()
        .enumerate()
        .for_each(|(k, &x)| write_half(t, -5 - k as isize, x as u64));
    t
}

#[inline(always)]
pub fn owns(a: &Arena, t: T) -> bool {
    (t.0 & NODE != 0) & (((t.0 >> 16) as usize).wrapping_sub(a.base) < a.size)
}

/// Of a node of this arena, one more than its offset in bytes; else 0. Also 0 once an empty link could not reach a new node.
#[inline(always)]
pub fn age(a: &Arena, t: T) -> usize {
    let at = ((t.0 >> 16) as usize).wrapping_sub(a.base);
    if owns(a, t)
        && (t.0 & FULL != 0 || read_half(t, 3) != 0 || used(a).wrapping_sub(at) < REACH - 512)
    {
        at + 1
    } else {
        0
    }
}

/// The bit that the nodes of a task's arena have; of another arena 0.
#[inline(always)]
pub fn sign(a: &Arena) -> u64 {
    a.task
}

#[inline(always)]
fn short_link(t: T, half: u64) -> T {
    T(if half == 0 {
        0
    } else {
        ((t.0 >> 16) + 4 * (half >> 16)) << 16 | half & 0xffff
    })
}

#[inline(always)]
pub fn link(a: &Arena, t: T) -> T {
    if age(a, t) == 0 {
        T(0)
    } else if t.0 & FULL != 0 {
        T(read(t, 0))
    } else {
        short_link(t, read_half(t, 3))
    }
}

#[inline(always)]
pub fn set_link(a: &mut Arena, t: T, to: T) {
    if owns(a, t) && t.0 & FULL != 0 {
        write(t, 0, to.0)
    } else if owns(a, t) {
        let ahead = (to.0 >> 16).wrapping_sub(t.0 >> 16) / 4;
        let half = (ahead & 0xffff) << 16 | to.0 & 0xffff;
        if same(short_link(t, half), to) {
            write_half(t, 3, half)
        }
    }
}

/// The node has cells, which are empty or serve this key.
#[inline(always)]
pub fn serves(c: &Cells, key: T, t: T) -> bool {
    t.0 & CELLS == CELLS
        && (c.from..c.to).contains(&((t.0 >> 16) as usize))
        && (read(t, -1) == key.0 || read(t, -2) | read(t, -3) == 0)
}

#[inline(always)]
pub fn cell(c: &Cells, kind: u8, key: T, t: T) -> T {
    assert!(kind < 2 && serves(c, key, t));
    T(read(t, -2 - kind as isize))
}

#[inline(always)]
pub fn set_cell(c: &mut Cells, kind: u8, key: T, t: T, v: T) {
    assert!(kind < 2 && serves(c, key, t));
    c.clean = c.clean.max((t.0 >> 16) as usize + 1);
    write(t, -1, key.0);
    write(t, -2 - kind as isize, v.0);
}

#[inline(always)]
pub fn forget(c: &mut Cells) {
    c.from = c.clean;
}
