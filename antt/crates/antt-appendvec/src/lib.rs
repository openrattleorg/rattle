// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Append-only vectors of FIXED capacity that exactly one thread appends to while any number
//! of threads read the already-published prefix without a lock — the storage under antt's
//! session term arena (docs/parallelism.md).
//! This is the one crate of antt's own with `unsafe` code that `antt-terms` depends on (`libc`
//! stands beneath it); the kernel itself keeps `#![forbid(unsafe_code)]`. The module [`sha_ni`] is
//! here only because it too needs `unsafe`, which its caller antt-text forbids. The kernel does not call it,
//! and it has nothing to do with vectors.
//!
//! The protocol, once: an [`AppendVec`] reserves `cap` slots of address space up front and
//! never moves them ([`reserve`]); its [`Writer`] — one value, returned by the constructor, not
//! `Clone` — writes slots at positions `len..` and then PUBLISHES a new `len` with a Release
//! store; readers ([`Reader`]) read a slot only below a `len` they loaded
//! with Acquire. No slot below a published `len` is ever written again. So every read of a
//! slot happens-after that slot's one write, and nothing races (the SAFETY comments below say
//! this again where it is relied on). What the types here do NOT know: whether an index that a
//! reader holds was issued by THIS vector. No SAFETY comment leans on that: an index from another
//! vector reads the slot it names here, or panics (docs/parallelism.md, "The duty on indices").
#![allow(unsafe_code)]
#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use std::cell::Cell;
use std::marker::PhantomData;
use std::ptr::NonNull;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

mod index;
mod reserve;
pub mod sha_ni;
pub use index::{AtomicIndex, IndexFull, IndexWriter};
pub use reserve::{ReserveError, address_space_limit};

/// The published length, on a cache line of its own: readers load it (rarely — a [`Reader`]
/// snapshots it) while the writer stores it at every publication; keeping it off the line that
/// holds `buf`/`cap`, which every `get` reads, keeps those reads from missing when it moves.
#[repr(align(128))]
struct Published(AtomicUsize);

/// A fixed-capacity vector of `T: Copy` whose published prefix is immutable and readable from
/// any thread. Created together with its one [`Writer`] by [`AppendVec::with_capacity`].
pub struct AppendVec<T> {
    /// start of the reservation: `cap` slots of `T`, never moved or freed while `self` lives
    buf: NonNull<T>,
    cap: usize,
    len: Published,
    region: reserve::Region,
    /// INVARIANT in `T` (`fn(T) -> T`), as a `Cell<T>` is: the `Writer` writes `T`s into storage
    /// the readers read back at the type the vector was made with, so a `Writer<&'long X>`
    /// shrunk to `Writer<&'short X>` by covariance could publish a short-lived reference for a
    /// `Reader<&'long X>` to read after it died. (The kernel's element types carry no lifetimes;
    /// this keeps the crate sound for any `T`.)
    _owns: PhantomData<fn(T) -> T>,
}

// SAFETY: the only interior mutation is (a) the writer's slot writes above `len`, reached
// through the one `Writer` (below), and (b) the atomic `len`; a `&AppendVec<T>` lets a thread
// read published slots — immutable `T: Copy` values written-before (Release/Acquire on `len`)
// — and nothing else. So sharing `&AppendVec<T>` across threads is sound when `T` itself may
// be sent and shared. `T` is invariant (`_owns`), so what is read back has exactly the type —
// lifetimes included — of what was written.
unsafe impl<T: Copy + Send + Sync> Sync for AppendVec<T> {}
// SAFETY: `AppendVec<T>` owns its reservation and plain `T: Copy` values; moving it to another
// thread moves nothing thread-affine.
unsafe impl<T: Copy + Send + Sync> Send for AppendVec<T> {}

/// The out-of-line failure of a bounds check (the checks sit on the evaluator's hottest path, so
/// their panic's formatting must not be inlined with them).
#[cold]
#[inline(never)]
fn out_of_bounds(what: &str, i: usize, len: usize) -> ! {
    panic!("{what}({i}) with {len} readable")
}

/// Why a push was refused: the vector is at capacity (the arena turns this into a located
/// `ResourceLimit`), or the operating system would not commit more of the reservation.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Full {
    Capacity { cap: usize },
    Commit { errno: i32 },
}

impl<T: Copy> AppendVec<T> {
    /// Reserve `cap` slots (address space only: memory is committed as slots are written) and
    /// return the vector, shareable, with its one writer.
    ///
    /// `T` is not zero-sized, and it is aligned to no more than 4096 bytes, the smallest page that
    /// any system antt runs on maps: a reservation starts on a page, so every slot is aligned. A
    /// program that asks for another `T` is refused when it is compiled, not when it runs, so no
    /// call fails for its type alone. Neither of these compiles:
    ///
    /// ```compile_fail,E0080
    /// let made = antt_appendvec::AppendVec::<()>::with_capacity(4);
    /// ```
    ///
    /// ```compile_fail,E0080
    /// #[derive(Clone, Copy)]
    /// #[repr(align(8192))]
    /// struct Wide(u8);
    /// let made = antt_appendvec::AppendVec::<Wide>::with_capacity(4);
    /// ```
    pub fn with_capacity(cap: usize) -> Result<(Arc<AppendVec<T>>, Writer<T>), ReserveError> {
        const {
            assert!(
                std::mem::size_of::<T>() > 0,
                "AppendVec of a zero-sized type"
            );
            assert!(
                std::mem::align_of::<T>() <= reserve::SMALLEST_PAGE,
                "AppendVec of a type aligned to more than the smallest page"
            );
        }
        let bytes = cap
            .checked_mul(std::mem::size_of::<T>())
            .ok_or(ReserveError::TooLarge)?;
        let region = reserve::Region::reserve(bytes, std::mem::align_of::<T>())?;
        let buf = region.start().cast::<T>();
        let vec = Arc::new(AppendVec {
            buf,
            cap,
            len: Published(AtomicUsize::new(0)),
            region,
            _owns: PhantomData,
        });
        let writer = Writer {
            buf,
            cap,
            vec: Arc::clone(&vec),
            used: 0,
        };
        Ok((vec, writer))
    }

    /// Slots reserved.
    pub fn capacity(&self) -> usize {
        self.cap
    }

    /// Slots published: everything below is immutable and readable.
    #[inline]
    pub fn len(&self) -> usize {
        self.len.0.load(Ordering::Acquire)
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The published slot `i` (the crate's tests; antt reads through [`Reader`] and [`Writer`]).
    ///
    /// # Panics
    /// If `i` is not below the published length.
    #[cfg(test)]
    pub fn get(&self, i: usize) -> T {
        let len = self.len();
        if i >= len {
            out_of_bounds("AppendVec::get", i, len);
        }
        // SAFETY: as Reader::get (the canonical argument), with len loaded here.
        unsafe { self.buf.as_ptr().add(i).read() }
    }

    /// A snapshot reader: the published length is loaded once, here, and `get` is then one
    /// compare and one load. Refresh it ([`Reader::refresh`]) to see later publications.
    pub fn reader(self: &Arc<Self>) -> Reader<T> {
        Reader {
            buf: self.buf,
            len: Cell::new(self.len()),
            live: false,
            vec: Arc::clone(self),
        }
    }
}

/// THE writer of one [`AppendVec`]: the only value through which slots are written. Not
/// `Clone`; whoever holds it is the one writer (antt moves a session's writers, together, into
/// its one driver). Writes go to the unpublished tail `[len, used)` and become visible only at
/// [`Writer::publish`]. Invariant in `T`, like the vector — this must not compile:
///
/// ```compile_fail
/// fn shrink<'a>(w: antt_appendvec::Writer<&'static str>) -> antt_appendvec::Writer<&'a str> {
///     w
/// }
/// ```
pub struct Writer<T> {
    /// the vector's `buf` and `cap`, copied so that a fetch is pointer-plus-index with no hop
    /// through the `Arc` (the driver's checks read through the writer: docs/parallelism.md)
    buf: NonNull<T>,
    cap: usize,
    /// keeps the mapping alive (and is where `len` is published); invariant in `T` through it
    vec: Arc<AppendVec<T>>,
    /// slots written so far (published or not): `len <= used <= cap`
    used: usize,
}

// SAFETY: a Writer is plain data plus an Arc to a Sync vector; the raw pointer is a copy of the
// vector's own and is used only under the protocol above. Moving the writer to another thread
// moves the right to write with it (it is the only one).
unsafe impl<T: Copy + Send + Sync> Send for Writer<T> {}

impl<T: Copy> Writer<T> {
    /// Append `x` to the unpublished tail; its index. Visible to readers after [`publish`].
    ///
    /// [`publish`]: Writer::publish
    #[inline]
    pub fn push(&mut self, x: T) -> Result<usize, Full> {
        let i = self.used;
        if i >= self.cap {
            return Err(Full::Capacity { cap: self.cap });
        }
        self.vec
            .region
            .ensure_writable((i + 1) * std::mem::size_of::<T>())
            .map_err(|errno| Full::Commit { errno })?;
        // SAFETY: i < cap, so the slot is inside the reservation, and ensure_writable made it
        // writable; i >= len (used never drops below len: truncate asserts it), so no reader can
        // be reading it — readers stay below a published len —; and self is the only Writer
        // (constructed once, not Clone, &mut here), so no other thread writes it.
        unsafe { self.buf.as_ptr().add(i).write(x) };
        self.used = i + 1;
        Ok(i)
    }

    /// Append every element of `xs`; the index of the first.
    #[inline]
    pub fn extend_from_slice(&mut self, xs: &[T]) -> Result<usize, Full> {
        let first = self.used;
        let end = first
            .checked_add(xs.len())
            .filter(|&e| e <= self.cap)
            .ok_or(Full::Capacity { cap: self.cap })?;
        if xs.is_empty() {
            return Ok(first);
        }
        self.vec
            .region
            .ensure_writable(end * std::mem::size_of::<T>())
            .map_err(|errno| Full::Commit { errno })?;
        // SAFETY: as push, for the slots first..end: inside the reservation (end <= cap),
        // writable, at or above len, written by the one writer; source and destination cannot
        // overlap (xs is a safe slice the caller holds; the tail is reachable only through self).
        unsafe {
            std::ptr::copy_nonoverlapping(xs.as_ptr(), self.buf.as_ptr().add(first), xs.len())
        };
        self.used = end;
        Ok(first)
    }

    /// Slots `start..end` of what this writer has written, published or not, borrowed in place
    /// (no push can happen while the borrow lives: both take `self`).
    ///
    /// # Panics
    /// If `end > used` or `start > end`.
    #[inline]
    pub fn slice(&self, start: usize, end: usize) -> &[T] {
        assert!(
            start <= end && end <= self.used,
            "Writer::slice({start}..{end}) with {} written",
            self.used
        );
        // SAFETY: start..end ⊆ 0..used: every slot written by this writer, inside the reservation
        // and writable memory; nobody else writes below used while &self is borrowed (pushes
        // need &mut self; no other Writer exists); T: Copy so the slice is plain initialized data.
        unsafe { std::slice::from_raw_parts(self.buf.as_ptr().add(start), end - start) }
    }

    /// Slot `i` of what this writer has written, published or not.
    ///
    /// # Panics
    /// If `i >= used`.
    #[inline]
    pub fn get(&self, i: usize) -> T {
        if i >= self.used {
            out_of_bounds("Writer::get", i, self.used);
        }
        // SAFETY: i < used <= cap: written through this Writer, on this thread or on one that
        // held it before — whatever handed it over (a mutex, a channel, a spawn) ordered those
        // writes before this read; nobody else writes it.
        unsafe { self.buf.as_ptr().add(i).read() }
    }

    /// Forget the unpublished slots from `n` on: the next push writes slot `n`. Never below
    /// the published length, and no memory is returned.
    ///
    /// # Panics
    /// If `n` is below the published length or above what was written.
    pub fn truncate(&mut self, n: usize) {
        let len = self.published();
        assert!(
            len <= n && n <= self.used,
            "Writer::truncate({n}): published {len}, written {}",
            self.used
        );
        self.used = n;
    }

    /// Make everything written so far visible to readers.
    pub fn publish(&mut self) {
        self.publish_to(self.used);
    }

    /// Make the slots below `n` visible to readers, keeping `[n, used)` unpublished (a prefix
    /// that is final while the tail above it may still be truncated).
    ///
    /// # Panics
    /// If `n` is below what is already published or above what is written.
    pub fn publish_to(&mut self, n: usize) {
        let len = self.published();
        assert!(
            len <= n && n <= self.used,
            "Writer::publish_to({n}): published {len}, written {}",
            self.used
        );
        // Release: every slot write below n happens-before any Acquire load that sees this value
        if n > len {
            self.vec.len.0.store(n, Ordering::Release);
        }
    }

    /// Slots written (published or not).
    #[inline]
    pub fn used(&self) -> usize {
        self.used
    }

    /// Slots published (a plain read of what this writer itself last stored).
    #[inline]
    pub fn published(&self) -> usize {
        self.vec.len.0.load(Ordering::Relaxed)
    }

    pub fn capacity(&self) -> usize {
        self.cap
    }

    /// The vector this writes (to hand out readers from the writing side).
    pub fn vec(&self) -> &Arc<AppendVec<T>> {
        &self.vec
    }
}

/// A reader with a SNAPSHOT of the published length: `get` is one compare against the snapshot
/// and one load, no atomic. Keep one per task and [`refresh`](Reader::refresh) it between
/// tasks rather than making a new one (a new one clones an `Arc`: an atomic write to a line
/// every thread reads — docs/parallelism.md, "stage two, landed", on per-item handles).
pub struct Reader<T> {
    /// the vector's `buf`, copied: a fetch is one compare against `len` and one load
    buf: NonNull<T>,
    len: Cell<usize>,
    /// it looks again at what is published before it refuses an index
    live: bool,
    /// keeps the mapping alive
    vec: Arc<AppendVec<T>>,
}

// SAFETY: a Reader reads only published, immutable slots of a Sync vector it keeps alive; the
// raw pointer is a copy of the vector's own.
unsafe impl<T: Copy + Send + Sync> Send for Reader<T> {}

impl<T: Copy> Reader<T> {
    /// The snapshot's length: slots below it are readable through this reader.
    #[inline]
    pub fn len(&self) -> usize {
        self.len.get()
    }

    /// This reader, following what is published from now on if `live`.
    pub fn live(self, live: bool) -> Reader<T> {
        Reader { live, ..self }
    }

    /// Whether the first `n` entries can be read.
    #[inline]
    pub fn covers(&self, n: usize) -> bool {
        n <= self.len.get() || n <= self.now()
    }

    /// The snapshot's length, after a live reader has taken a new snapshot.
    #[inline]
    pub fn now(&self) -> usize {
        if self.live {
            self.len.set(self.vec.len());
        }
        self.len.get()
    }

    pub fn is_empty(&self) -> bool {
        self.len.get() == 0
    }

    /// Slot `i`, below the snapshot.
    ///
    /// # Panics
    /// If `i >= self.now()` — for a reader that is not live, also when the slot has been published since: refresh first.
    #[inline]
    pub fn get(&self, i: usize) -> T {
        if i >= self.len.get() && i >= self.now() {
            out_of_bounds("Reader::get", i, self.len.get());
        }
        // SAFETY: (the read side's canonical argument) i < self.len, a value of the published
        // length loaded with Acquire (in reader/refresh/now) by this thread or by one that then sent
        // this Reader — itself a synchronizing edge, so the read happens-after that
        // Acquire; the writer wrote slot i before its Release store of a len > i and never
        // writes a slot below a published len again; so the slot is initialized, within the
        // reservation (len <= cap), and not being written.
        unsafe { self.buf.as_ptr().add(i).read() }
    }

    /// Slots `start..end`, all below the snapshot, borrowed in place.
    ///
    /// # Panics
    /// If `end > self.now()` or `start > end`.
    #[inline]
    pub fn slice(&self, start: usize, end: usize) -> &[T] {
        assert!(
            start <= end && self.covers(end),
            "Reader::slice({start}..{end}) with a snapshot of {}",
            self.len.get()
        );
        // SAFETY: start..end ⊆ 0..len, a published length acquired as for `get`: the slots are
        // initialized, immutable from now on, inside the mapping the Arc keeps alive for at
        // least as long as &self; see Reader::get.
        unsafe { std::slice::from_raw_parts(self.buf.as_ptr().add(start), end - start) }
    }

    /// Take a new snapshot of the published length (Acquire). Lengths only grow, so every
    /// index readable before stays readable.
    pub fn refresh(&mut self) {
        let now = self.vec.len();
        debug_assert!(now >= self.len.get());
        self.len.set(now);
    }

    pub fn vec(&self) -> &Arc<AppendVec<T>> {
        &self.vec
    }
}

#[cfg(test)]
mod tests;
