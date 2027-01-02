# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

# What ../std/compare.py needs to know to compare the programs of tests/programs and tests/library with their Linux results.

# A program that panics runs `ud2`, which ends a Linux process with SIGILL (shell status 132), and a Windows process with the exception
# STATUS_ILLEGAL_INSTRUCTION. An overflow's `int3` ends with SIGTRAP (133) there, and STATUS_BREAKPOINT here.
STATUS = {132: -1073741795, 133: -2147483645}

# A program that prints something else on Windows, for a reason of Windows, and what it prints there.
DIFFERENT = {
    # The default time to live of a socket is 64 on Linux and 128 on Windows (the system's setting: `netsh interface ipv4 show
    # global`). The test prints it first.
    "library_net__options": (0, lambda text: text.replace(b"64 1\n", b"128 1\n", 1)),
}

# A program that ends differently on Windows. Each entry may be a structured dict:
#   {"category": ..., "why": ..., "status": ..., "output": b"..." | "transform": fn, "build_failed": "build_failed" | "link_failed"}
# so that ../std/compare.py accepts only that exact difference (optional fields default to the Linux/DIFFERENT expectation, and
# `build_failed` is accepted only when explicitly declared). Legacy `(category, why)` tuples are still accepted only for non-fatal,
# non-empty output differences: build/link failures, timeouts, unexpected crashes, and unexpected empty output always fail.
#
# Four entries below carry exact outputs/transforms recorded on Windows 11 (build 26300, x86_64-windows, baseline build). The two
# `library_paths__*` entries remain legacy tuples because creating symbolic links requires Developer Mode or
# `SeCreateSymbolicLinkPrivilege`; without it they stop earlier at `symlink(...)` with `EPERM`, so their full Windows output (reaching
# `chown` and `fs::copy("target", "target")`) must be recorded on a Windows run that allows symbolic links.
#
# A program that has none of these is in `skipped.json` (it has no meaning on Windows) or passes. The categories:
#   by design   `os/windows` says in its own documentation that Windows cannot do it as Linux does.
#   missing     a Linux call that still answers -38 (ENOSYS) or another error on Windows, and that a program may need.
#   test        the test depends on a detail of Linux that Windows does not share.
KNOWN = {
    "programs_linux_options__options": {
        "category": "by design",
        "why": ("raw `setsockopt` of options that Windows has no counterpart of (`reuseport`, `quickack`, "
                "`user_timeout`, `rto_max_ms`, `rto_min_us`): ENOPROTOOPT (-92), see os/windows/net/options.rt; "
                "defaults also differ (`keepintvl` 1, `keepcnt` 10, `unicast_hops` 128, `v6only` 1), and a buffer of 0 stays 0 (`sndbuf`/`rcvbuf` 0)"),
        "status": 0,
        "output": (
            b"(0, 8, 0)\n"
            b"(0, 4, 7200) 0 (0, 4, 3)\n"
            b"(0, 4, 1) 0 (0, 4, 3)\n"
            b"(0, 4, 10) 0 (0, 4, 3)\n"
            b"(0, 4, 128) 0 (0, 4, 3)\n"
            b"(0, 4, 0) (0, 4, 0)\n"
            b"(0, 4, 1) 0 (0, 4, 3)\n"
            b"(-92, 128, 0) -92 (-92, 128, 0)\n"
            b"(0, 4, 1) 0 (0, 4, 1)\n"
            b"(0, 4, 1) 0 (0, 4, 1)\n"
            b"0 -98\n"
            b"(-92, 128, 0) -92 (-92, 128, 0)\n"
            b"-98 true\n"
        ),
    },
    "programs_linux_tcp__tcp": {
        "category": "by design, and missing",
        "why": ("raw `tcp_info`, `user_timeout`, `quickack`, `rto_max_ms`, `rto_min_us`: ENOPROTOOPT (-92), "
                "see os/windows/net/options.rt (by design); `ioctl_tiocoutq` in os/linux.windows.rt and both `prctl` calls "
                "still answer ENOSYS (-38, missing), and `has_queued_bytes` turns that -38 into `WouldBlock false`"),
        "status": 0,
        "output": (
            b"(-92, 0) -92 (-92, 0)\n"
            b"(-92, 0) -92 (-92, 0)\n"
            b"(-92, 0) -92 (-92, 0)\n"
            b"(-92, 0) -92 (-92, 0)\n"
            b"(-92, 0) -92 (-92, 0)\n"
            b"-92 state 0, received 0, whole false\n"
            b"false\n"
            b"WouldBlock false\n"
            b"0 ConnectionReset\n"
            b"0 0\n"
            b"-38 -38 false\n"
        ),
    },
    "library_io__vectored": {
        "category": "by design",
        "why": ("`read_vectored` of a pipe stops after the first buffer that gave bytes (4 bytes on Linux, 2 here, leaving "
                "`[99, 100]` for the next read): os/windows/files/vectored.rt gives the reason, a second `read` could wait for ever"),
        "status": -1073741795,
        "transform": lambda text: (
            text.replace(
                b"a pipe gave 4: [[], [97, 98], [99, 100]]\n",
                b"a pipe gave 2: [[], [97, 98], [0, 0]]\n",
                1,
            ).replace(
                b"a file gave 4: [[], [10, 97], [98, 99]]\n",
                b"a file gave 2: [[], [99, 100], [0, 0]]\n",
                1,
            )
        ),
    },
    "library_net__sockets": {
        "category": "by design",
        "why": ("its last line writes to an `AF_UNIX` socket whose peer is closed: Linux says `EPIPE` at once, Winsock takes "
                "the first write (`Ok(1)`) and says `ECONNRESET` to the next (`UnixStream::pair`, documented in os/windows/net/pair.rt); "
                "every line before it is equal once `UdpSocket::send` without a peer gives `EDESTADDRREQ`"),
        "status": 0,
        "transform": lambda text: text.replace(
            b'closed: Err(Os { code: 32, kind: BrokenPipe, message: "Broken pipe" })\n',
            b"closed: Ok(1)\n",
            1,
        ),
    },
    "library_paths__attributes": ("missing, and the test", "`chown` and `fchown` answer EPERM, since Windows has no users to give a file to. Its first four lines also differ: a file time has steps of "
                                  "100 ns on Windows, and the test sets 999,999,999 ns; and the length of a symlink is 0 here, 5 on Linux"),
    "library_paths__copies": ("test", "its last copy is `fs::copy(\"target\", \"target\")`, which on Linux opens the file for writing, cuts it and gives 0; "
                              "`CopyFileExW` of a file onto itself is `ERROR_SHARING_VIOLATION` (`EBUSY`) and changes nothing, as Rust's `std` on Windows does "
                              "(documented in os/windows/files/copying.rt); every line before it is equal"),
}
