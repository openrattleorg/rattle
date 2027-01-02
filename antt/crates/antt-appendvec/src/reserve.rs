// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The reservation under an [`AppendVec`](crate::AppendVec): `cap` bytes of address space
//! mapped `PROT_NONE` — committed nowhere, charged against no overcommit limit in any Linux
//! mode or on macOS — and made readable-writable in chunks, by the writer, as the written
//! prefix approaches the writable frontier. The chunks start small and double, up to
//! [`CHUNK`], so that a table that is barely written commits barely anything: Windows charges
//! memory when it is committed, not when it is touched. A too-small
//! address-space limit (`ulimit -v`) shows HERE, at reservation, as an error the caller reports
//! and exits on; nothing faults later on that account.
//!
//! On Windows the same shape is `VirtualAlloc(MEM_RESERVE, PAGE_NOACCESS)` for the reservation,
//! `VirtualAlloc(MEM_COMMIT, PAGE_READWRITE)` for each chunk made writable and
//! `VirtualFree(MEM_RELEASE)` on drop: reserved pages are charged against no commit limit there
//! either. The system calls live in `sys`, one module per operating system family.

use std::ptr::NonNull;
use std::sync::atomic::{AtomicUsize, Ordering};

/// The most that is made writable at a time: large enough that the system call is rare (one
/// per 64 MiB written), small enough that commit charge tracks use.
pub(crate) const CHUNK: usize = 64 << 20;

/// The least that is made writable at a time, and so what a table that has had one entry
/// written commits. A chunk is as large as what is writable already, between this and
/// [`CHUNK`]: the calls are few (at most ten from nothing to `CHUNK`) and what is committed is
/// never more than twice what was written, until `CHUNK`.
pub(crate) const FIRST_CHUNK: usize = 256 << 10;

/// True only under Miri (`cargo miri` alone sets `cfg(miri)`), which checks the crate's `unsafe`
/// against Rust's aliasing and memory models (docs/parallelism.md, "Tested how"). Miri models an
/// anonymous mapping only as readable and writable, and has no `mprotect`; so under it a
/// reservation is mapped accessible at once and [`Region::ensure_writable`] only moves the
/// frontier. `false` in every other build, where its two uses fold away — and harmless were it
/// ever true of one.
const MIRI: bool = cfg!(miri);

/// Why a reservation failed.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ReserveError {
    /// `mmap` refused: usually the process's address-space limit (`RLIMIT_AS`, `ulimit -v`) is
    /// below what was asked; `errno` says.
    Refused { bytes: usize, errno: i32 },
    /// `mprotect` refused to make a tier of an interner index writable (a tier is committed
    /// when the index is made, or when the writer fills the one before it; `bytes` is what was
    /// asked for): usually the system's commit limit under strict overcommit accounting, or a
    /// memory limit on the process; `errno` says.
    CommitRefused { bytes: usize, errno: i32 },
    /// the requested entry count or byte size exceeds the supported limit
    TooLarge,
    /// the owner could not put in what it puts into every new reservation: a table was sized too
    /// small, the operating system would not commit the memory, or the owner met another limit of
    /// its own on the way. No function of this crate returns it: the owner does.
    NoRoom,
}

impl std::fmt::Display for ReserveError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            ReserveError::Refused { bytes, errno } => {
                if bytes >= 1 << 30 {
                    write!(
                        f,
                        "cannot reserve {:.1} GiB",
                        bytes as f64 / (1u64 << 30) as f64
                    )?;
                } else {
                    write!(f, "cannot reserve {} MiB", bytes.div_ceil(1 << 20))?;
                }
                write!(
                    f,
                    " of address space: {}{}",
                    std::io::Error::from_raw_os_error(errno),
                    if sys::is_address_space_errno(errno) {
                        " — an address-space limit such as ulimit -v is the usual cause"
                    } else {
                        ""
                    }
                )
            }
            ReserveError::CommitRefused { bytes, errno } => write!(
                f,
                "cannot commit {} MiB for an interner index: {} — the system's commit limit under \
                 strict overcommit accounting, or a memory limit on the process, is the usual cause",
                bytes.div_ceil(1 << 20),
                std::io::Error::from_raw_os_error(errno)
            ),
            ReserveError::TooLarge => write!(
                f,
                "a table size does not fit: the requested entry count or byte size \
                 exceeds the supported limit"
            ),
            ReserveError::NoRoom => write!(
                f,
                "there is no room for the kernel's built-in definitions: a table is sized too small, \
                 the operating system would not commit its memory, or the thread's stack budget is \
                 all but spent"
            ),
        }
    }
}

impl std::error::Error for ReserveError {}

/// The process's address-space limit (`RLIMIT_AS`, what `ulimit -v` sets), in bytes, if it
/// has a finite one: what every reservation here counts against. For a caller sizing its
/// reservations to fit (antt's default arena under a limit).
/// Windows has no such per-process limit: there it is always `None`.
pub fn address_space_limit() -> Option<usize> {
    sys::address_space_limit()
}

#[cfg(unix)]
mod sys {
    pub(super) fn address_space_limit() -> Option<usize> {
        let mut rl = libc::rlimit {
            rlim_cur: 0,
            rlim_max: 0,
        };
        // SAFETY: getrlimit only writes the rlimit struct passed to it; RLIMIT_AS exists on every
        // unix this builds for.
        let rc = unsafe { libc::getrlimit(libc::RLIMIT_AS, &mut rl) };
        if rc != 0 || rl.rlim_cur == libc::RLIM_INFINITY {
            return None;
        }
        usize::try_from(rl.rlim_cur).ok()
    }

    pub(super) fn is_address_space_errno(errno: i32) -> bool {
        errno == libc::ENOMEM
    }

    /// Map `len` bytes anonymous and private, readable-writable if `accessible`, else with no
    /// access; `Err(errno)` if refused.
    pub(super) fn reserve(len: usize, accessible: bool) -> Result<*mut u8, i32> {
        let access = if accessible {
            libc::PROT_READ | libc::PROT_WRITE
        } else {
            libc::PROT_NONE
        };
        // SAFETY: an anonymous private mapping at an address of the kernel's choosing; it
        // aliases nothing. The arguments are valid for mmap(2).
        let p = unsafe {
            libc::mmap(
                std::ptr::null_mut(),
                len,
                access,
                libc::MAP_PRIVATE | libc::MAP_ANONYMOUS,
                -1,
                0,
            )
        };
        if p == libc::MAP_FAILED {
            return Err(super::errno());
        }
        Ok(p.cast())
    }

    /// Make `[p, p + len)` readable-writable.
    ///
    /// # Safety
    /// The range lies inside one mapping `reserve` made, page-aligned at both ends.
    pub(super) unsafe fn commit(p: *mut u8, len: usize) -> Result<(), i32> {
        // SAFETY: per the caller's contract; making our own anonymous pages accessible affects no
        // other memory.
        let r = unsafe { libc::mprotect(p.cast(), len, libc::PROT_READ | libc::PROT_WRITE) };
        if r != 0 {
            return Err(super::errno());
        }
        Ok(())
    }

    /// Unmap a whole mapping `reserve` made.
    ///
    /// # Safety
    /// `p`/`len` are exactly what `reserve` returned and was given, and nothing uses it after.
    pub(super) unsafe fn release(p: *mut u8, len: usize) {
        // SAFETY: per the caller's contract.
        let r = unsafe { libc::munmap(p.cast(), len) };
        debug_assert_eq!(r, 0, "munmap failed: errno {}", super::errno());
    }

    /// The bytes of `[p, p + len)` that the process may read and write, from the kernel's list of
    /// its mappings.
    #[cfg(all(test, not(miri), target_os = "linux"))]
    pub(super) fn committed_in(p: *mut u8, len: usize) -> usize {
        let (lo, hi) = (p as usize, p as usize + len);
        let maps = std::fs::read_to_string("/proc/self/maps").expect("/proc/self/maps");
        let mut committed = 0;
        for line in maps.lines() {
            let mut fields = line.split_whitespace();
            let (range, perms) = (fields.next().unwrap(), fields.next().unwrap());
            let (from, to) = range.split_once('-').unwrap();
            let from = usize::from_str_radix(from, 16).unwrap();
            let to = usize::from_str_radix(to, 16).unwrap();
            if perms.starts_with("rw") {
                committed += to.min(hi).saturating_sub(from.max(lo));
            }
        }
        committed
    }

    pub(super) fn page_size() -> usize {
        // SAFETY: sysconf has no preconditions.
        let p = unsafe { libc::sysconf(libc::_SC_PAGESIZE) };
        usize::try_from(p).ok().filter(|&p| p > 0).unwrap_or(4096)
    }
}

/// kernel32's virtual-memory calls, declared here by hand so the crate takes no dependency
/// beyond libc (antt/Cargo.toml: the dependency table is the allowlist).
#[cfg(windows)]
mod sys {
    use std::ffi::c_void;

    const MEM_COMMIT: u32 = 0x1000;
    const MEM_RESERVE: u32 = 0x2000;
    const MEM_RELEASE: u32 = 0x8000;
    const PAGE_NOACCESS: u32 = 0x01;
    const PAGE_READWRITE: u32 = 0x04;
    const ERROR_NOT_ENOUGH_MEMORY: i32 = 8;
    const ERROR_COMMITMENT_LIMIT: i32 = 1455;

    #[repr(C)]
    struct SystemInfo {
        processor_architecture: u16,
        reserved: u16,
        page_size: u32,
        minimum_application_address: *mut c_void,
        maximum_application_address: *mut c_void,
        active_processor_mask: usize,
        number_of_processors: u32,
        processor_type: u32,
        allocation_granularity: u32,
        processor_level: u16,
        processor_revision: u16,
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn VirtualAlloc(address: *mut c_void, size: usize, kind: u32, protect: u32) -> *mut c_void;
        fn VirtualFree(address: *mut c_void, size: usize, kind: u32) -> i32;
        fn GetSystemInfo(info: *mut SystemInfo);
        #[cfg(all(test, not(miri)))]
        fn VirtualQuery(address: *const c_void, info: *mut MemoryInfo, length: usize) -> usize;
    }

    /// `MEMORY_BASIC_INFORMATION`, which `VirtualQuery` fills.
    #[cfg(all(test, not(miri)))]
    #[repr(C)]
    struct MemoryInfo {
        base_address: *mut c_void,
        allocation_base: *mut c_void,
        allocation_protect: u32,
        partition_id: u16,
        region_size: usize,
        state: u32,
        protect: u32,
        kind: u32,
    }

    pub(super) fn address_space_limit() -> Option<usize> {
        None
    }

    pub(super) fn is_address_space_errno(errno: i32) -> bool {
        errno == ERROR_NOT_ENOUGH_MEMORY || errno == ERROR_COMMITMENT_LIMIT
    }

    /// Reserve `len` bytes of address space (committed too, readable-writable, if `accessible`);
    /// `Err(GetLastError())` if refused.
    pub(super) fn reserve(len: usize, accessible: bool) -> Result<*mut u8, i32> {
        let (kind, protect) = if accessible {
            (MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE)
        } else {
            (MEM_RESERVE, PAGE_NOACCESS)
        };
        // SAFETY: a fresh reservation at an address of the system's choosing; it aliases nothing.
        let p = unsafe { VirtualAlloc(std::ptr::null_mut(), len, kind, protect) };
        if p.is_null() {
            return Err(super::errno());
        }
        Ok(p.cast())
    }

    /// Commit `[p, p + len)` readable-writable.
    ///
    /// # Safety
    /// The range lies inside one reservation `reserve` made, page-aligned at both ends.
    pub(super) unsafe fn commit(p: *mut u8, len: usize) -> Result<(), i32> {
        // SAFETY: per the caller's contract; committing our own reserved pages affects no other
        // memory.
        let r = unsafe { VirtualAlloc(p.cast(), len, MEM_COMMIT, PAGE_READWRITE) };
        if r.is_null() {
            return Err(super::errno());
        }
        Ok(())
    }

    /// Release a whole reservation `reserve` made.
    ///
    /// # Safety
    /// `p` is exactly what `reserve` returned, and nothing uses it after.
    pub(super) unsafe fn release(p: *mut u8, _len: usize) {
        // SAFETY: per the caller's contract; MEM_RELEASE takes size 0 and the base address.
        let r = unsafe { VirtualFree(p.cast(), 0, MEM_RELEASE) };
        debug_assert_ne!(r, 0, "VirtualFree failed: error {}", super::errno());
    }

    /// The bytes of `[p, p + len)` that are committed, from `VirtualQuery`'s walk over the pages.
    #[cfg(all(test, not(miri)))]
    pub(super) fn committed_in(p: *mut u8, len: usize) -> usize {
        let (mut at, end, mut committed) = (p as usize, p as usize + len, 0);
        while at < end {
            // SAFETY: MemoryInfo is integers and pointers, so zeroed is a valid value of it.
            let mut info: MemoryInfo = unsafe { std::mem::zeroed() };
            // SAFETY: VirtualQuery only writes the struct passed to it, whose size is given, and
            // reads no memory of the range it asks about.
            let got =
                unsafe { VirtualQuery(at as *const c_void, &mut info, size_of::<MemoryInfo>()) };
            assert_ne!(got, 0, "VirtualQuery failed: error {}", super::errno());
            let to = (at + info.region_size).min(end);
            if info.state == MEM_COMMIT {
                committed += to - at;
            }
            at = to;
        }
        committed
    }

    pub(super) fn page_size() -> usize {
        // SAFETY: GetSystemInfo only writes the struct passed to it, which is all-integer and
        // pointer fields, so zeroed is a valid value of it.
        let info = unsafe {
            let mut info: SystemInfo = std::mem::zeroed();
            GetSystemInfo(&mut info);
            info
        };
        usize::try_from(info.page_size)
            .ok()
            .filter(|&p| p > 0)
            .unwrap_or(4096)
    }
}

/// One anonymous private mapping: `len` bytes (whole pages) from `start`, of which the first
/// `writable` (whole pages) are `PROT_READ | PROT_WRITE` and the rest
/// `PROT_NONE` (under Miri all of it is accessible: see `MIRI`). Unmapped on drop.
pub(crate) struct Region {
    start: NonNull<u8>,
    len: usize,
    /// the page size, kept so that the slow path of `ensure_writable` asks the system once
    page: usize,
    /// bytes from `start` that are readable and writable; only grows; advanced by the one
    /// writer (ensure_writable takes &self because the Region sits in the shared AppendVec, but
    /// only the Writer calls it — a relaxed atomic is enough for its own later reads, and
    /// readers never consult it: they stay below the published length, which is below it)
    writable: AtomicUsize,
}

impl Region {
    /// Reserve `bytes` (rounded up to whole pages) aligned to at least `align`.
    pub(crate) fn reserve(bytes: usize, align: usize) -> Result<Region, ReserveError> {
        let page = page_size();
        assert!(
            align <= page,
            "alignment {align} above the page size {page}: the system cannot guarantee it"
        );
        // ensure_writable advances the frontier by whole chunks and mprotect wants page-aligned
        // addresses (it returns EINVAL otherwise — every later push would be refused, no UB)
        assert!(
            CHUNK.is_multiple_of(page) && FIRST_CHUNK.is_multiple_of(page),
            "a chunk is not a whole number of pages"
        );
        // at least one page, a whole number of pages
        let len = bytes
            .max(1)
            .checked_add(page - 1)
            .ok_or(ReserveError::TooLarge)?
            / page
            * page;
        // offsets into one allocation must fit an isize (`ptr::add`, `slice::from_raw_parts`); a
        // 64-bit mmap refuses such a size anyway, a 32-bit one might not
        if len > isize::MAX as usize {
            return Err(ReserveError::TooLarge);
        }
        // no access rights, so touching it before ensure_writable faults (which is the point) —
        // except under Miri, where it is accessible at once (see MIRI)
        let p =
            sys::reserve(len, MIRI).map_err(|errno| ReserveError::Refused { bytes: len, errno })?;
        let start =
            NonNull::new(p).expect("the system returned a null reservation without failing");
        Ok(Region {
            start,
            len,
            page,
            writable: AtomicUsize::new(0),
        })
    }

    pub(crate) fn start(&self) -> NonNull<u8> {
        self.start
    }

    /// Make at least the first `upto` bytes writable (no-op if they already are), in a chunk as
    /// large as what is writable now, between `FIRST_CHUNK` and `CHUNK`. Called by the one
    /// writer before it writes below `upto`. `Err(errno)` if the system will not commit more
    /// (strict overcommit accounting, or a resident-memory limit).
    #[inline]
    pub(crate) fn ensure_writable(&self, upto: usize) -> Result<(), i32> {
        let have = self.writable.load(Ordering::Relaxed);
        if upto <= have {
            return Ok(());
        }
        self.grow(have, upto, have.clamp(FIRST_CHUNK, CHUNK))
    }

    /// Make at least the first `upto` bytes writable, and no more than the page they end in
    /// (no-op if they already are): for a caller that knows what it will use, as the index
    /// does, tier by tier. Called by the one writer, like `ensure_writable`.
    pub(crate) fn ensure_writable_exact(&self, upto: usize) -> Result<(), i32> {
        let have = self.writable.load(Ordering::Relaxed);
        if upto <= have {
            return Ok(());
        }
        self.grow(have, upto, self.page)
    }

    /// The slow path of both: advance the frontier from `have` to the first multiple of `step`
    /// (a whole number of pages) that is at least `upto`, but not past the reservation's end.
    #[cold]
    fn grow(&self, have: usize, upto: usize, step: usize) -> Result<(), i32> {
        // (the callers' early return needs no such check, since `have` never exceeds `len`)
        assert!(
            upto <= self.len,
            "asked to make bytes writable past the reservation's end"
        );
        let want = upto.div_ceil(step).saturating_mul(step).min(self.len);
        if !MIRI {
            // SAFETY: [start + have, start + want) lies inside this mapping (want <= len) and is
            // page-aligned at both ends: have is the want of an earlier call (or 0), and each want
            // is a multiple of a step or equal to len, where every step and len are whole pages.
            unsafe { sys::commit(self.start.as_ptr().add(have), want - have) }?;
        }
        self.writable.store(want, Ordering::Relaxed);
        Ok(())
    }

    /// How many bytes of this reservation the system has committed, by asking it (the tests'
    /// way to see what the code above does).
    #[cfg(all(test, not(miri), any(windows, target_os = "linux")))]
    pub(crate) fn committed_bytes(&self) -> usize {
        sys::committed_in(self.start.as_ptr(), self.len)
    }
}

impl Drop for Region {
    fn drop(&mut self) {
        // SAFETY: start/len are exactly the mapping reserve made; it is unmapped once, here,
        // when the last owner (the AppendVec, dropped after every Reader and the Writer, which
        // hold Arcs to it) goes.
        unsafe { sys::release(self.start.as_ptr(), self.len) };
    }
}

/// The smallest page that any system antt runs on maps. A reservation starts on a page, so it is
/// aligned to this much everywhere, whatever [`page_size`] says on the machine at hand; an element
/// type aligned to no more fits every reservation (`AppendVec::with_capacity`).
pub(crate) const SMALLEST_PAGE: usize = 4096;

fn page_size() -> usize {
    sys::page_size()
}

fn errno() -> i32 {
    std::io::Error::last_os_error().raw_os_error().unwrap_or(0)
}
