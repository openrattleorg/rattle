#!/bin/bash
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

# Checks library/unproved/libc, the crate libc over Linux's system calls. It builds the standard library, the crate
# and a program from their sources, and runs the program, so it needs a sandbox.
set -euo pipefail

rattle=$(realpath -s "$RATTLE")
library=$(realpath -s "$(dirname "$0")/../../library")
mkdir -p "$1"
cd "$1"

# The program's status is the number of the first step that went wrong.
cat > app.rt <<'END'
use std::io::Error;

fn failed_with(number: i32) -> bool {
    Error::last_os_error().raw_os_error() == Some(number)
}

fn memory() -> u8 {
    unsafe {
        if libc::sysconf(libc::_SC_PAGESIZE) != 4096 || libc::sysconf(libc::_SC_PHYS_PAGES) < 1000 {
            return 1;
        }
        let access = libc::PROT_READ | libc::PROT_WRITE;
        let flags = libc::MAP_PRIVATE | libc::MAP_ANONYMOUS;
        let page = libc::mmap(std::ptr::null_mut(), 4096, access, flags, -1, 0);
        if page == libc::MAP_FAILED {
            return 2;
        }
        let word = page.cast::<u64>();
        word.write(7);
        if libc::madvise(page, 4096, libc::MADV_DONTNEED) != 0 || word.read() != 0 {
            return 3;
        }
        if libc::munmap(page, 4096) != 0 {
            return 4;
        }
        // Nothing is there now.
        if libc::mprotect(page, 4096, access) != -1 || !failed_with(libc::ENOMEM) {
            return 5;
        }
        // No room is empty.
        if libc::mmap(std::ptr::null_mut(), 0, access, flags, -1, 0) != libc::MAP_FAILED || !failed_with(libc::EINVAL) {
            return 6;
        }
        // Reading it doesn't take it away, and another thread has its own.
        if !failed_with(libc::EINVAL) || !std::thread::spawn(|| failed_with(0)).join() {
            return 7;
        }
        let mut limit = libc::rlimit { rlim_cur: 1, rlim_max: 0 };
        if libc::getrlimit(libc::RLIMIT_AS, &mut limit) != 0 || limit.rlim_cur > limit.rlim_max {
            return 8;
        }
    }
    0
}

fn process() -> u8 {
    unsafe {
        if libc::kill(libc::getpid(), 0) != 0 || libc::getpgrp() <= 0 {
            return 9;
        }
        // No such file is open.
        if libc::tcgetpgrp(-1) != -1 || !failed_with(libc::EBADF) {
            return 10;
        }
        if libc::prctl(libc::PR_SET_THP_DISABLE, 1, 0, 0, 0) != 0 || libc::prctl(libc::PR_GET_THP_DISABLE, 0, 0, 0, 0) != 1 {
            return 11;
        }
        // Nothing may handle SIGKILL.
        if libc::signal(9, libc::SIG_IGN) != libc::SIG_ERR || !failed_with(libc::EINVAL) {
            return 12;
        }
    }
    0
}

extern "C" fn ends(signal: libc::c_int) {
    unsafe {
        libc::write(1, "handled\n".as_ptr().cast(), 8);
        libc::_exit(36 + signal)
    }
}

extern "C" fn raises_again(signal: libc::c_int) {
    unsafe {
        libc::signal(signal, libc::SIG_DFL);
        libc::raise(signal);
        libc::_exit(13)
    }
}

extern "C" fn returns(_: libc::c_int) {}

fn main() -> u8 {
    let handler = match std::env::args().nth(1).as_deref() {
        Some("ends") => ends as extern "C" fn(libc::c_int),
        Some("raises-again") => raises_again as extern "C" fn(libc::c_int),
        Some("returns") => returns as extern "C" fn(libc::c_int),
        _ => {
            let wrong = memory();
            return if wrong != 0 { wrong } else { process() };
        }
    };
    unsafe {
        let handler = std::mem::transmute::<extern "C" fn(libc::c_int), libc::sighandler_t>(handler);
        if libc::signal(libc::SIGABRT, handler) != libc::SIG_DFL {
            return 14;
        }
        // It gives back what it was given, which can be set again.
        if libc::signal(libc::SIGABRT, libc::SIG_IGN) != handler || libc::signal(libc::SIGABRT, handler) != libc::SIG_IGN {
            return 16;
        }
        libc::raise(libc::SIGABRT);
    }
    15
}
END

build() { # [--baseline]
    "$rattle" build --unproved "$@" --library-crates core,os,access,heap,global,alloc,std,linux_calls \
    --crate-name app --output app \
    core="$library/core/src/lib.rt" os="$library/os/src/lib.rt,core" access="$library/access/src/lib.rt,core,os" \
    heap="$library/heap/src/lib.rt,core,access,os" global="$library/global/src/lib.rt,core" \
    alloc="$library/alloc/src/lib.rt,core,global" std="$library/std/src/lib.rt,core,access,alloc,global,heap,os" \
    linux_calls="$library/unproved/linux_calls/src/lib.rt,core" \
    libc="$library/unproved/libc/src/lib.rt,core,linux_calls,std" app=app.rt,core,std,libc
}

# gives STATUS [ARGUMENT]
gives() {
    ./app "${@:2}" > output && status=0 || status=$?
    [[ $status == "$1" ]] || { echo "app ${*:2} ended with $status, not $1"; exit 1; }
}

for level in --baseline ""; do
    build ${level:+"$level"}
    gives 0
    gives 42 ends
    [[ $(cat output) == handled ]] || { echo "the handler wrote something else:"; cat output; exit 1; }
    # SIGABRT ends the program: 128 and 6.
    gives 134 raises-again
    # A handler that returns aborts the program, and doesn't go on after the signal.
    ./app returns && status=0 || status=$?
    ((status > 128)) || { echo "a handler that returns gave $status"; exit 1; }
done
