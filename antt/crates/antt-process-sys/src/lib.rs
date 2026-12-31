// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0
// Modified by the Open Rattle contributors, 2026.

//! The process-level system calls that std does not offer safely: an exit status in place of an abort where memory runs out
//! ([`exit_where_memory_ran_out`]), no huge pages ([`no_huge_pages`]), an exit that runs nothing more ([`exit_now`]), two
//! questions about processes, on Windows what a process and the machine hold of memory (`working_set_bytes`, `committed_bytes`, `machine_memory`), who an open file or folder is (`file_id`) and how many names it has (`link_count`), and on macOS the calling thread's CPU time
//! (`thread_cpu_time`), the resident and physical memory sizes (`resident_bytes`, `physical_memory`)
//! and the load commands of the running executable (`own_load_commands`). Each unsafe block carries its safety argument; nothing here touches antt's own data.
#![allow(unsafe_code)]
#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

/// End this process NOW with `code`: no destructors, no atexit handlers, no flushing beyond what
/// the caller did. For a thread that must end the whole process (the watcher of what the process holds).
pub fn exit_now(code: u8) -> ! {
    // SAFETY: _exit never returns and touches no Rust state.
    unsafe { libc::_exit(i32::from(code)) }
}

/// Install `handler` for `sig` (SIG_IGN, SIG_DFL or a function), asserting in debug builds that the
/// kernel accepted it.
#[cfg(unix)]
fn set_signal(sig: libc::c_int, handler: libc::sighandler_t) {
    // SAFETY: signal(2) with a valid disposition; installing one has no memory preconditions
    // (what a HANDLER may do is argued where the handler is defined).
    let previous = unsafe { libc::signal(sig, handler) };
    debug_assert_ne!(previous, libc::SIG_ERR, "signal({sig}) refused");
}

/// From now on, a thread that aborts the process while its `errno` says "out of memory" writes `says` to standard error
/// and ends the process with status `code`, where the process would die of SIGABRT (a shell shows that as 134).
///
/// Where code that cannot go on without memory is refused it (a `Vec` that grows, a `Box`, a `String`), Rust prints
/// "memory allocation of N bytes failed" and aborts. Stable Rust offers no hook there, so the abort's signal is caught.
/// `abort(3)` raises it on the thread that calls it. What tells this abort from another is that thread's `errno`: the
/// system call that refused the allocator memory left ENOMEM there, and between the refusal and the abort Rust as a
/// rule only writes its line. To look at each allocation's result instead can be made exact, and was measured: about one
/// instruction in a hundred more, in every run.
///
/// Any other abort kills the process by the signal, as before: a bug in the program, a SIGABRT sent from outside.
///
/// The test is not exact, either way. It can miss: if Rust's line cannot be written (standard error is closed, or its
/// reader has gone), or Rust prints a backtrace after it (RUST_BACKTRACE is set), or the allocator refuses a size without asking the system, `errno` says something else, and the
/// process dies of the signal as before. And it can take too much: `errno` keeps its value until something else on the
/// thread sets it, so an abort after a refusal that the thread recovered from (a `try_reserve` that failed) is taken
/// for want of memory if nothing has set it in between. Rust's own line above `says`, or its absence, still tells the
/// two apart.
///
/// Forked children inherit the handler, and the forking thread's `errno`. Call it once; a second call changes nothing.
///
/// On Windows it does nothing: Rust aborts there with `__fastfail`, which raises no signal a handler could catch, so
/// the process ends with the fast-fail status as before.
pub fn exit_where_memory_ran_out(code: u8, says: &'static str) {
    #[cfg(unix)]
    on_unix(code, says);
    #[cfg(not(unix))]
    let _ = (code, says);
}

#[cfg(unix)]
fn on_unix(code: u8, says: &'static str) {
    static ENDS: std::sync::OnceLock<(u8, &'static str)> = std::sync::OnceLock::new();
    if ENDS.set((code, says)).is_err() {
        return;
    }
    extern "C" fn on_abort(_: libc::c_int) {
        // (it reads the calling thread's errno and allocates nothing)
        let refused = std::io::Error::last_os_error().raw_os_error() == Some(libc::ENOMEM);
        if refused && let Some((code, says)) = ENDS.get() {
            // SAFETY: write and _exit are async-signal-safe (OnceLock::get is an acquire load of an initialized
            // cell); `says` is a static string, read for its own length; _exit never returns.
            unsafe {
                libc::write(2, says.as_ptr().cast(), says.len());
                libc::_exit(i32::from(*code));
            }
        }
        // SAFETY: signal and raise are async-signal-safe. The signal takes its default course.
        unsafe {
            libc::signal(libc::SIGABRT, libc::SIG_DFL);
            libc::raise(libc::SIGABRT);
        }
    }
    set_signal(
        libc::SIGABRT,
        on_abort as extern "C" fn(libc::c_int) as libc::sighandler_t,
    );
}

/// From now on the system gives this process no transparent huge pages, even where its allocator asks for them.
/// Children inherit this. Where the system refuses the call, or is not Linux, nothing changes.
pub fn no_huge_pages() {
    #[cfg(target_os = "linux")]
    {
        let (on, unused): (libc::c_ulong, libc::c_ulong) = (1, 0);
        // SAFETY: the call takes and returns plain numbers and touches no memory of ours.
        unsafe { libc::prctl(libc::PR_SET_THP_DISABLE, on, unused, unused, unused) };
    }
}

/// Whether another process group is in the foreground of standard error's terminal. Windows has
/// no process groups in a terminal's foreground: there it is always `false`.
#[cfg(unix)]
pub fn is_a_background_job() -> bool {
    // SAFETY: both calls take and return plain numbers and touch no memory of ours.
    let (in_front, own) = unsafe { (libc::tcgetpgrp(libc::STDERR_FILENO), libc::getpgrp()) };
    in_front != -1 && in_front != own
}

/// See the unix one: Windows has no foreground process group.
#[cfg(not(unix))]
pub fn is_a_background_job() -> bool {
    false
}

/// Whether a process with this id exists right now (`kill(pid, 0)`: no signal is sent). A process
/// of another user's counts as existing (EPERM).
#[cfg(unix)]
pub fn pid_alive(pid: u32) -> bool {
    let Ok(pid) = libc::pid_t::try_from(pid) else {
        return false;
    };
    if pid <= 0 {
        return false;
    }
    // SAFETY: kill with signal 0 performs only the existence and permission check.
    let r = unsafe { libc::kill(pid, 0) };
    r == 0 || std::io::Error::last_os_error().raw_os_error() == Some(libc::EPERM)
}

/// Whether a process with this id exists and has not exited. A process the caller may not open
/// counts as existing (ERROR_ACCESS_DENIED), as EPERM does on unix.
#[cfg(windows)]
pub fn pid_alive(pid: u32) -> bool {
    use std::ffi::c_void;
    const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
    const ERROR_ACCESS_DENIED: i32 = 5;
    const STILL_ACTIVE: u32 = 259;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn OpenProcess(access: u32, inherit: i32, pid: u32) -> *mut c_void;
        fn GetExitCodeProcess(process: *mut c_void, code: *mut u32) -> i32;
        fn CloseHandle(handle: *mut c_void) -> i32;
    }
    if pid == 0 {
        return false;
    }
    // SAFETY: OpenProcess takes plain numbers and returns a handle we own, or null.
    let process = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if process.is_null() {
        return std::io::Error::last_os_error().raw_os_error() == Some(ERROR_ACCESS_DENIED);
    }
    let mut code = 0u32;
    // SAFETY: `process` is the open handle above, `code` a valid place for the exit code; the
    // handle is closed once, here.
    unsafe {
        let ok = GetExitCodeProcess(process, &mut code) != 0;
        CloseHandle(process);
        ok && code == STILL_ACTIVE
    }
}

/// Time the calling thread has spent on the CPU, excluding sleep and scheduling delays.
#[cfg(target_os = "macos")]
pub fn thread_cpu_time() -> Option<std::time::Duration> {
    let mut time = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: clock_gettime writes one timespec to the live, aligned output and retains no pointer.
    if unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut time) } != 0 {
        return None;
    }
    Some(std::time::Duration::new(
        time.tv_sec.try_into().ok()?,
        time.tv_nsec.try_into().ok()?,
    ))
}

/// This process's resident bytes, excluding address space it only reserved.
#[cfg(target_os = "macos")]
pub fn resident_bytes() -> Option<u64> {
    let mut info = std::mem::MaybeUninit::<libc::proc_taskinfo>::uninit();
    let size = size_of::<libc::proc_taskinfo>() as libc::c_int;
    // SAFETY: getpid takes no arguments. PROC_PIDTASKINFO writes at most `size` bytes
    // to the aligned buffer for one proc_taskinfo and returns the number written.
    let written = unsafe {
        libc::proc_pidinfo(
            libc::getpid(),
            libc::PROC_PIDTASKINFO,
            0,
            info.as_mut_ptr().cast(),
            size,
        )
    };
    if written != size {
        return None;
    }
    // SAFETY: the call filled the whole proc_taskinfo.
    Some(unsafe { info.assume_init() }.pti_resident_size)
}

/// The machine's physical memory in bytes. macOS page sizes vary by architecture.
#[cfg(target_os = "macos")]
pub fn physical_memory() -> Option<u64> {
    // SAFETY: sysconf takes only the name of the value to read.
    let (pages, size) = unsafe {
        (
            libc::sysconf(libc::_SC_PHYS_PAGES),
            libc::sysconf(libc::_SC_PAGESIZE),
        )
    };
    if pages <= 0 || size <= 0 {
        return None;
    }
    (pages as u64).checked_mul(size as u64)
}

/// The load commands of the running executable, as the loader mapped them into this process: the
/// bytes after the 64-bit Mach-O header, `sizeofcmds` long. They are the ones of the file that was
/// started, even if a rebuild has since put another file at its path. `None` where the loader gives
/// no header, or one that is not a 64-bit program's.
#[cfg(target_os = "macos")]
pub fn own_load_commands() -> Option<&'static [u8]> {
    // (libc's binding of this call is deprecated in favor of the crate mach2; one declaration
    // here costs less than a dependency)
    unsafe extern "C" {
        /// dyld's header of loaded image `index`, or null: `<mach-o/dyld.h>`.
        fn _dyld_get_image_header(index: u32) -> *const u8;
    }
    // MH_MAGIC_64: a 64-bit header, in this machine's byte order; MH_EXECUTE: a program, not a
    // library; and the 64-bit header's length
    const MAGIC_64: u32 = 0xfeed_facf;
    const EXECUTE: u32 = 2;
    const HEADER_64: usize = 32;
    // SAFETY: the call takes a number and returns a pointer that the loader owns, or null. Image 0
    // is the main executable.
    let header = unsafe { _dyld_get_image_header(0) };
    if header.is_null() {
        return None;
    }
    // SAFETY: a non-null result points at a mapped Mach-O header, at least 28 bytes, aligned to
    // 4. Its first field is `magic`, `filetype` is at byte 12 and `sizeofcmds` at byte 20, in the
    // 32-bit and the 64-bit header alike.
    let (magic, kind, size) = unsafe {
        (
            header.cast::<u32>().read(),
            header.add(12).cast::<u32>().read(),
            header.add(20).cast::<u32>().read(),
        )
    };
    // (image 0 is the main executable in every dyld; this makes it a check, not an assumption)
    if magic != MAGIC_64 || kind != EXECUTE {
        return None;
    }
    // SAFETY: in a 64-bit image the load commands follow the 32-byte header directly, `sizeofcmds`
    // bytes in all, and the linker maps them with the header in the first segment. The main
    // executable is never unloaded, and nothing writes to that segment, so the bytes are there,
    // unchanged, for the rest of the process.
    Some(unsafe { std::slice::from_raw_parts(header.add(HEADER_64), size as usize) })
}

/// A module that the loader mapped into this process: the program, or a DLL ([`own_modules`]).
#[cfg(windows)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Module(usize);

/// The module that holds `code`, a function of the caller's, and the main program where that is another module: a program can
/// have its code in a DLL. `None` where the loader does not know one of them.
#[cfg(windows)]
pub fn own_modules(code: fn()) -> Option<(Module, Option<Module>)> {
    use std::ffi::c_void;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetModuleHandleW(name: *const u16) -> *mut c_void;
        fn GetModuleHandleExW(flags: u32, address: *const u16, module: *mut *mut c_void) -> i32;
    }
    // GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS: the second argument is an address in the module, not a name;
    // GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT: the call counts no use of it
    const FROM_ADDRESS: u32 = 4;
    const UNCHANGED_REFCOUNT: u32 = 2;
    // SAFETY: with no name it gives the address of the program's own image, and counts no use of it.
    let program = unsafe { GetModuleHandleW(std::ptr::null()) };
    let mut own = std::ptr::null_mut();
    // SAFETY: with FROM_ADDRESS the call only looks up which module holds the address. It writes a handle, or null, into `own`.
    let found = unsafe {
        GetModuleHandleExW(
            FROM_ADDRESS | UNCHANGED_REFCOUNT,
            code as *const u16,
            &mut own,
        )
    };
    if found == 0 || own.is_null() || program.is_null() {
        return None;
    }
    let module = |it: *mut c_void| Module(it.expose_provenance());
    Some((module(own), (own != program).then(|| module(program))))
}

/// `len` bytes of a module, `at` bytes from where the loader mapped it into this process. They are the ones
/// of the file that was loaded, even if a rebuild has since put another file at its path. `None` if not all of them are there.
#[cfg(windows)]
pub fn image_of(module: Module, at: u32, len: usize) -> Option<Vec<u8>> {
    use std::ffi::c_void;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentProcess() -> *mut c_void;
        fn ReadProcessMemory(
            process: *mut c_void,
            from: *const c_void,
            to: *mut c_void,
            len: usize,
            read: *mut usize,
        ) -> i32;
    }
    let base = std::ptr::with_exposed_provenance::<c_void>(module.0);
    let (mut bytes, mut read) = (vec![0; len], 0);
    // SAFETY: the system copies `len` bytes into `bytes`, which has so many, and fails where the source cannot be read.
    let done = unsafe {
        ReadProcessMemory(
            GetCurrentProcess(),
            base.wrapping_byte_add(at as usize),
            bytes.as_mut_ptr().cast(),
            len,
            &mut read,
        )
    };
    (done != 0 && read == len).then_some(bytes)
}

/// What Windows says of the machine's memory, in bytes ([`machine_memory`]).
#[cfg(windows)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MachineMemory {
    /// the physical memory that the machine has (`ullTotalPhys`)
    pub total: u64,
    /// the physical memory that can be reused at once, without writing its contents to disk (`ullAvailPhys`)
    pub available: u64,
    /// how much more this process can commit: the least of its own limit and the system's (`ullAvailPageFile`)
    pub commit_left: u64,
}

/// What the machine has, and what is left of it, as `GlobalMemoryStatusEx` says; `None` if it refuses.
/// It allocates nothing and takes no lock of ours.
#[cfg(windows)]
pub fn machine_memory() -> Option<MachineMemory> {
    /// `MEMORYSTATUSEX` of sysinfoapi.h: two `DWORD`s, then seven `DWORDLONG`s
    #[repr(C)]
    struct Status {
        length: u32,
        memory_load: u32,
        total_phys: u64,
        avail_phys: u64,
        total_page_file: u64,
        avail_page_file: u64,
        total_virtual: u64,
        avail_virtual: u64,
        avail_extended_virtual: u64,
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GlobalMemoryStatusEx(status: *mut Status) -> i32;
    }
    let mut status = Status {
        length: size_of::<Status>() as u32,
        memory_load: 0,
        total_phys: 0,
        avail_phys: 0,
        total_page_file: 0,
        avail_page_file: 0,
        total_virtual: 0,
        avail_virtual: 0,
        avail_extended_virtual: 0,
    };
    // SAFETY: `status` is a valid place of the size that `length` says, and the call writes into it alone.
    let done = unsafe { GlobalMemoryStatusEx(&mut status) };
    (done != 0).then_some(MachineMemory {
        total: status.total_phys,
        available: status.avail_phys,
        commit_left: status.avail_page_file,
    })
}

/// The working set of this process in bytes: the pages of it that are in memory now (`WorkingSetSize` of
/// `GetProcessMemoryInfo`), as `VmRSS` is on Linux. Address space that is reserved, or committed but never touched
/// (the unused part of a thread's stack, a heap that the program committed whole), is not in it. `None` if the call fails.
/// It allocates nothing and takes no lock of ours.
#[cfg(windows)]
pub fn working_set_bytes() -> Option<u64> {
    memory_counters().map(|(working_set, _)| working_set)
}

/// The memory that this process has committed, in bytes (`PrivateUsage` of `GetProcessMemoryInfo`): what Windows charges
/// against the system's commit limit, touched or not. Reserved address space is not in it. `None` if the call fails.
/// It allocates nothing and takes no lock of ours.
#[cfg(windows)]
pub fn committed_bytes() -> Option<u64> {
    memory_counters().map(|(_, private)| private)
}

/// The working set and the private (committed) bytes of this process.
#[cfg(windows)]
fn memory_counters() -> Option<(u64, u64)> {
    use std::ffi::c_void;
    /// `PROCESS_MEMORY_COUNTERS_EX` of psapi.h: two `DWORD`s, then eight `SIZE_T`s
    #[repr(C)]
    struct Counters {
        cb: u32,
        page_fault_count: u32,
        peak_working_set_size: usize,
        working_set_size: usize,
        quota_peak_paged_pool_usage: usize,
        quota_paged_pool_usage: usize,
        quota_peak_non_paged_pool_usage: usize,
        quota_non_paged_pool_usage: usize,
        pagefile_usage: usize,
        peak_pagefile_usage: usize,
        private_usage: usize,
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentProcess() -> *mut c_void;
        /// `GetProcessMemoryInfo` of psapi.h, as Kernel32.dll exports it since Windows 7
        fn K32GetProcessMemoryInfo(process: *mut c_void, counters: *mut Counters, cb: u32) -> i32;
    }
    let mut counters = Counters {
        cb: size_of::<Counters>() as u32,
        page_fault_count: 0,
        peak_working_set_size: 0,
        working_set_size: 0,
        quota_peak_paged_pool_usage: 0,
        quota_paged_pool_usage: 0,
        quota_peak_non_paged_pool_usage: 0,
        quota_non_paged_pool_usage: 0,
        pagefile_usage: 0,
        peak_pagefile_usage: 0,
        private_usage: 0,
    };
    // SAFETY: the pseudo-handle of the current process needs no closing and has the access that the call asks for;
    // `counters` is a valid place of the size that `cb` says, and the call writes into it alone.
    let done = unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut counters, counters.cb) };
    (done != 0).then_some((
        counters.working_set_size as u64,
        counters.private_usage as u64,
    ))
}

/// Who an open file or folder is on a volume whose file ids stand still: the volume's serial number and the file's 128-bit id
/// (`FILE_ID_INFO`). Two of these are equal only if both handles name the same file.
#[cfg(windows)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FileId {
    volume: u64,
    file: [u8; 16],
}

/// The [`FileId`] of an open file or folder, or `None` if it cannot be given with the guarantee below.
///
/// What Microsoft documents (`BY_HANDLE_FILE_INFORMATION`, `FILE_ID_INFO`): the volume serial number and the file id identify a file on one
/// computer, and two OPEN handles are of the same file if both are equal. A file that has an open handle is not freed, so while the caller
/// holds `file` open, no other file gets its id. (After the last handle is closed, NTFS may give the id away again, rarely: its low 16 bits
/// above the index are a sequence number that counts up for each reuse of the record. So an id that was read once and kept is no proof
/// once the file is closed. The caller must compare with the id of a handle that it still holds.)
///
/// `None` unless both of these hold, so that every volume that is not known to be fit is refused:
/// - `GetFileInformationByHandleEx` gives a `FileIdInfo` that is not all zero. FAT, FAT32 and exFAT answer `ERROR_INVALID_PARAMETER`; their
///   ids, if they had any, would come from the place of the directory entry and change on a rename ([MS-FSCC], Appendix B).
/// - The volume says `FILE_SUPPORTS_OPEN_BY_FILE_ID`, which NTFS and ReFS always set and a share on the network does not (measured: a
///   loopback SMB share of an NTFS volume answers the id but not the flag). An id that a server makes up for several file systems behind one share
///   need not be unique.
///
/// The file need not be opened for more than `FILE_READ_ATTRIBUTES`. A folder is opened for this with `FILE_FLAG_BACKUP_SEMANTICS`.
#[cfg(windows)]
pub fn file_id(file: &std::fs::File) -> Option<FileId> {
    use std::ffi::c_void;
    use std::os::windows::io::AsRawHandle;
    /// `FILE_ID_INFO` of winbase.h: a `ULONGLONG`, then a `FILE_ID_128` (16 bytes)
    #[repr(C)]
    struct Info {
        volume: u64,
        file: [u8; 16],
    }
    /// `FileIdInfo` of `FILE_INFO_BY_HANDLE_CLASS`
    const FILE_ID_INFO: i32 = 18;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetFileInformationByHandleEx(
            file: *mut c_void,
            class: i32,
            info: *mut Info,
            size: u32,
        ) -> i32;
        /// every out-parameter may be null
        fn GetVolumeInformationByHandleW(
            file: *mut c_void,
            volume_name: *mut u16,
            volume_name_size: u32,
            serial: *mut u32,
            max_component: *mut u32,
            flags: *mut u32,
            file_system_name: *mut u16,
            file_system_name_size: u32,
        ) -> i32;
    }
    let handle = file.as_raw_handle();
    let mut info = Info {
        volume: 0,
        file: [0; 16],
    };
    // SAFETY: `handle` is open for as long as `file` is borrowed; `info` is a valid place of the size that the call is told, and the call writes into it alone.
    let done = unsafe {
        GetFileInformationByHandleEx(handle, FILE_ID_INFO, &mut info, size_of::<Info>() as u32)
    };
    if done == 0 {
        return None;
    }
    let mut flags = 0u32;
    // SAFETY: as above; the names and the serial number are not asked for (null, size 0), and `flags` is a valid place that the call writes into alone.
    let done = unsafe {
        GetVolumeInformationByHandleW(
            handle,
            std::ptr::null_mut(),
            0,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            &mut flags,
            std::ptr::null_mut(),
            0,
        )
    };
    if done == 0 {
        return None;
    }
    judge(info.volume, info.file, flags)
}

/// `file_id`'s verdict on what the two calls said: an id that is all zeros is none, and the volume must say `FILE_SUPPORTS_OPEN_BY_FILE_ID`.
#[cfg(windows)]
fn judge(volume: u64, file: [u8; 16], flags: u32) -> Option<FileId> {
    const FILE_SUPPORTS_OPEN_BY_FILE_ID: u32 = 0x0100_0000;
    (file != [0; 16] && flags & FILE_SUPPORTS_OPEN_BY_FILE_ID != 0)
        .then_some(FileId { volume, file })
}

/// How many names (hard links) the open file has: `nNumberOfLinks` of `BY_HANDLE_FILE_INFORMATION`, which `GetFileInformationByHandle` fills in.
/// Microsoft documents it as "the number of links to this file. For the FAT file system this member is always 1. For the NTFS file system, it can be
/// more than 1", and says that the call "may fail, return partial information, or full information" depending on the file system and the server.
/// `None` if the call fails. The same number as `MetadataExt::nlink` gives on Unix, which `std` offers on Windows only under an unstable feature.
///
/// The file need not be opened for more than `FILE_READ_ATTRIBUTES`.
#[cfg(windows)]
pub fn link_count(file: &std::fs::File) -> Option<u32> {
    use std::ffi::c_void;
    use std::os::windows::io::AsRawHandle;
    /// `BY_HANDLE_FILE_INFORMATION` of fileapi.h: a `DWORD` of attributes, three `FILETIME`s (two `DWORD`s each), the volume's serial number,
    /// the size (two `DWORD`s), the number of links, and the file index (two `DWORD`s)
    #[repr(C)]
    struct Info {
        attributes: u32,
        times: [u32; 6],
        volume_serial_number: u32,
        size: [u32; 2],
        number_of_links: u32,
        index: [u32; 2],
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetFileInformationByHandle(file: *mut c_void, info: *mut Info) -> i32;
    }
    let mut info = Info {
        attributes: 0,
        times: [0; 6],
        volume_serial_number: 0,
        size: [0; 2],
        number_of_links: 0,
        index: [0; 2],
    };
    // SAFETY: the handle is open for as long as `file` is borrowed; `info` is a valid place of the size that the structure has, and the call writes into it alone.
    let done = unsafe { GetFileInformationByHandle(file.as_raw_handle(), &mut info) };
    (done != 0).then_some(info.number_of_links)
}

#[cfg(all(test, windows))]
mod tests {
    use std::os::windows::fs::OpenOptionsExt;

    /// `FILE_FLAG_BACKUP_SEMANTICS`, which opens a folder, and `FILE_READ_ATTRIBUTES`
    fn open(path: &std::path::Path) -> std::io::Result<std::fs::File> {
        let all = 0x1 | 0x2 | 0x4;
        let mut open = std::fs::OpenOptions::new();
        open.access_mode(0x80)
            .share_mode(all)
            .custom_flags(0x0200_0000);
        open.open(path)
    }

    /// A function of this program is in the program, so there is one module. One of a DLL is in that DLL, and the program comes beside it.
    #[test]
    fn a_function_is_in_the_module_that_holds_its_code() {
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn GetProcAddress(module: *mut std::ffi::c_void, name: *const u8) -> *const ();
            fn GetModuleHandleA(name: *const u8) -> *mut std::ffi::c_void;
        }
        fn here() {}
        let (program, other) = super::own_modules(here).expect("the program's module");
        assert_eq!(other, None);
        // SAFETY: both names end with a zero byte, and every process has kernel32.
        let code = unsafe {
            GetProcAddress(
                GetModuleHandleA(c"kernel32.dll".as_ptr().cast()),
                c"GetTickCount".as_ptr().cast(),
            )
        };
        assert!(!code.is_null());
        // SAFETY: it is the address of a function, and nobody calls it by this type.
        let code = unsafe { std::mem::transmute::<*const (), fn()>(code) };
        let (dll, other) = super::own_modules(code).expect("the DLL's module");
        assert_ne!(dll, program);
        assert_eq!(other, Some(program));

        // Each begins as an image does, and nothing is read from beyond it.
        for module in [program, dll] {
            assert_eq!(super::image_of(module, 0, 2).as_deref(), Some(&b"MZ"[..]));
        }
        let headers = |module| super::image_of(module, 0, 0x400).expect("its headers");
        assert_ne!(headers(program), headers(dll));
        assert_eq!(super::image_of(super::Module(0), 0, 2), None);
    }

    /// What the volume and the id must say. A FAT volume gives no id at all, and a share on the network has the id but not the flag (both measured).
    #[test]
    fn an_id_counts_only_where_the_volume_says_that_ids_stand_still() {
        let (open_by_id, other_flags) = (0x0100_0000, 0x00c7_00fe);
        let id = [1; 16];
        assert!(super::judge(7, id, open_by_id).is_some());
        assert!(super::judge(7, id, open_by_id | other_flags).is_some());
        assert_eq!(
            super::judge(7, id, other_flags),
            None,
            "a share on the network"
        );
        assert_eq!(super::judge(7, id, 0), None);
        assert_eq!(super::judge(7, [0; 16], open_by_id), None, "no id");
        assert_ne!(
            super::judge(7, id, open_by_id),
            super::judge(8, id, open_by_id)
        );
        assert_ne!(
            super::judge(7, id, open_by_id),
            super::judge(7, [2; 16], open_by_id)
        );
    }

    /// A folder keeps its id when it is renamed or looked at again, another folder has another, and a file has one too.
    #[test]
    fn a_folder_has_an_id_that_a_rename_keeps() {
        let dir = std::env::temp_dir().join(format!("antt-file-id-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let (a, b) = (dir.join("a"), dir.join("b"));
        std::fs::create_dir_all(&a).expect("a folder");
        std::fs::create_dir_all(&b).expect("a folder");
        let held = open(&a).expect("held");
        let id = super::file_id(&held)
            .expect("an id: the temporary folder is on a local NTFS or ReFS volume");
        assert_eq!(super::file_id(&open(&a).expect("again")), Some(id));
        assert_ne!(super::file_id(&open(&b).expect("another")), Some(id));
        let moved = dir.join("moved");
        std::fs::rename(&a, &moved).expect("renamed while held");
        assert_eq!(super::file_id(&held), Some(id));
        assert_eq!(super::file_id(&open(&moved).expect("moved")), Some(id));
        std::fs::write(dir.join("f"), "").expect("a file");
        assert!(super::file_id(&open(&dir.join("f")).expect("a file")).is_some());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A file has one name, and two once a hard link is made to it. (Both are on the volume of the temporary folder: NTFS or ReFS, which have links.)
    #[test]
    fn a_hard_link_is_a_second_name() {
        let dir = std::env::temp_dir().join(format!("antt-link-count-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("folder");
        let (a, b) = (dir.join("a"), dir.join("b"));
        std::fs::write(&a, "x").expect("write");
        assert_eq!(
            super::link_count(&std::fs::File::open(&a).expect("open")),
            Some(1)
        );
        std::fs::hard_link(&a, &b).expect("hard link");
        assert_eq!(
            super::link_count(&std::fs::File::open(&a).expect("open")),
            Some(2)
        );
        assert_eq!(
            super::link_count(&std::fs::File::open(&b).expect("open")),
            Some(2)
        );
        std::fs::remove_file(&b).expect("remove");
        assert_eq!(
            super::link_count(&std::fs::File::open(&a).expect("open")),
            Some(1)
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[cfg(all(test, unix))]
mod tests_unix {
    // These tests run only on Unix. On Windows, `pid_alive` uses a different implementation
    // (`OpenProcess` / `GetExitCodeProcess`) and is not covered by these Unix tests.

    /// The current process exists.
    #[test]
    fn the_current_process_is_alive() {
        assert!(super::pid_alive(std::process::id()));
    }

    /// PID 0 is not a process: it is refused.
    #[test]
    fn pid_zero_is_not_alive() {
        assert!(!super::pid_alive(0));
    }

    /// A pid that does not fit in `pid_t` is refused.
    #[test]
    fn a_pid_too_large_is_refused() {
        assert!(!super::pid_alive(u32::MAX));
    }
}
