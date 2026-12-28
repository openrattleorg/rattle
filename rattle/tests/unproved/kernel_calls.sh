#!/bin/bash
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

# Checks the system calls that only a program with no verdict may make. A library's crate declares them, an
# app uses them, and an ordinary crate can't declare one. It runs the program, so it needs a sandbox.
set -euo pipefail

rattle=$(realpath -s "$RATTLE")
core=$(realpath -s "$(dirname "$0")/../../library/core/core")
mkdir -p "$1"
cd "$1"

cat > linux_calls.rt <<'END'
#[system_call = "mmap"]
pub unsafe fn mmap(at: usize, size: usize, access: u32, flags: u32, file: u32, offset: usize) -> isize;

#[system_call = "mprotect"]
pub unsafe fn mprotect(at: usize, size: usize, access: u32) -> isize;

#[system_call = "munmap"]
pub unsafe fn munmap(at: usize, size: usize) -> isize;

#[system_call = "rt_sigaction"]
pub unsafe fn rt_sigaction(signal: u32, new: usize, old: *mut u64, size: usize) -> isize;

#[system_call = "ioctl_tiocgpgrp"]
pub unsafe fn ioctl_tiocgpgrp(file: u32, command: u32, group: *mut u64) -> isize;

#[system_call = "madvise"]
pub unsafe fn madvise(at: usize, size: usize, advice: u32) -> isize;

#[system_call = "kill"]
pub unsafe fn kill(process: u32, signal: u32) -> isize;

#[system_call = "sysinfo"]
pub unsafe fn sysinfo(to: *mut u64) -> isize;

#[system_call = "prctl"]
pub unsafe fn prctl(option: u32, a: usize, b: usize, c: usize, d: usize) -> isize;

#[system_call = "tgkill"]
pub unsafe fn tgkill(process: u32, thread: u32, signal: u32) -> isize;
END

# The program's status is the number of the first step that went wrong.
cat > app.rt <<'END'
fn main() -> u8 {
    unsafe {
        // Private memory of its own, to read and write.
        let page = linux_calls::mmap(0, 4096, 3, 0x22, u32::MAX, 0);
        if page <= 0 {
            return 1;
        }
        let at = page as usize;
        let word = core::hint::black_box(core::ptr::without_provenance_mut::<u64>(at));
        word.write(7);
        if word.read() != 7 {
            return 2;
        }
        // Read only, and then forgotten, which leaves zeros.
        if linux_calls::mprotect(at, 4096, 1) != 0 || word.read() != 7 {
            return 3;
        }
        if linux_calls::madvise(at, 4096, 4) != 0 || word.read() != 0 {
            return 4;
        }
        // An address inside a page is EINVAL.
        if linux_calls::munmap(at + 1, 4096) != -22 || linux_calls::munmap(at, 4096) != 0 {
            return 5;
        }
        // It is unmapped, so it can't be protected: ENOMEM.
        if linux_calls::mprotect(at, 4096, 1) != -12 {
            return 6;
        }

        let mut words = [u64::MAX; 16];
        let room = words.as_mut_ptr();
        // The default way to take SIGABRT is 0.
        if linux_calls::rt_sigaction(6, 0, room, 8) != 0 || room.read() != 0 {
            return 7;
        }
        // The fifth word of `struct sysinfo` is the machine's memory.
        if linux_calls::sysinfo(room) != 0 || room.add(4).read() == 0 {
            return 8;
        }
        // No such file is open: EBADF.
        if linux_calls::ioctl_tiocgpgrp(u32::MAX, 0x540f, room) != -9 {
            return 9;
        }
        // PR_SET_THP_DISABLE, and what it set.
        if linux_calls::prctl(41, 1, 0, 0, 0) != 0 || linux_calls::prctl(42, 0, 0, 0, 0) != 1 {
            return 10;
        }
        // Signal 0 only asks whether there is a process, and thread 0 is EINVAL.
        if linux_calls::kill(0, 0) != 0 || linux_calls::tgkill(0, 0, 0) != -22 {
            return 11;
        }
    }
    42
}
END

# compile LIBRARIES: builds the two crates, where only those may declare a system call.
compile() {
    "$rattle" build --unproved --baseline --library-crates "$1" --crate-name app --output app \
        "core=$core.rti" linux_calls=linux_calls.rt,core app=app.rt,core,linux_calls
}

compile core,linux_calls
./app && status=0 || status=$?
[[ $status == 42 ]] || { echo "step $status went wrong"; exit 1; }

rm app
if compile core > log 2>&1; then
    echo "an ordinary crate declared a system call"
    exit 1
fi
[[ ! -e app ]] || { echo "a refused build left a program"; exit 1; }
grep -q 'library-crates' log || { echo "the refusal doesn't say why:"; cat log; exit 1; }

# A name that has no routine fails the link.
sed -i.old 's/"tgkill"/"reboot"/' linux_calls.rt
if compile core,linux_calls > log 2>&1; then
    echo "a system call without a routine was linked"
    exit 1
fi
grep -q 'SystemCall(' log || { echo "the link refuses something else:"; cat log; exit 1; }
