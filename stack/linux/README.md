# linux

Calls of Linux that Rattle's `std` doesn't have yet. So far: files mapped into memory, the protection of pages, and
operations on files and sockets through `io_uring`.

The crate calls the C library, so a program that uses it links one and is built with `--unproved`. `library/mapped` has
proofs and gives a program plain memory in pages of its own.

| Item | What |
|---|---|
| `Mapping::file` | A range of a file, from any offset and of any length above 0. `Share::Shared` writes to the file, `Share::Private` to copies of its own |
| `Mapping::anonymous` | New pages of zeros |
| `read`, `write` | Copy bytes out of the mapping and into it. They refuse a range outside it, and a page whose access doesn't allow them |
| `protect` | Changes the access of every page that holds a byte of the range: `None`, `Read` or `ReadWrite`. No page is ever executable |
| `flush` | Waits until what was written to a shared mapping is on the disk |
| `as_slice`, `as_ptr`, `as_mut_ptr` | The bytes without a copy. `as_slice` is `unsafe`, because another process may change or shorten the file |
| `Ring::new` | A pair of queues shared with Linux. `Unsupported` where the system doesn't allow them |
| `Ring::read`, `write`, `fsync` | Ask for an operation at an offset of a file and give a `Ticket`. A full ring gives the buffer back |
| `Ring::accept`, `receive`, `send` | The same for TCP: the next connection of a listener, which comes in `Done::accepted`, and bytes of a connection |
| `Ring::timer`, `cancel` | An answer after some time, and giving up a request. Its answer still comes, with the error `ECANCELED` (on Linux 5.6 also `Interrupted`) or with what was done by then |
| `Ring::submit`, `take`, `wait` | Hand the requests over, take an answer that is there, or wait for the next one |

```rust
use linux::{Access, Mapping, Share};

let file = std::fs::File::open("names.txt")?;
let size = file.metadata()?.len() as usize;
let names = Mapping::file(&file, 0, size, Access::Read, Share::Shared)?;
let mut start = [0; 16];
names.read(0, &mut start)?;
```

## A file that gets shorter

The range has to be in the file when it is mapped. If someone shortens the file afterwards, the rest of its last page
reads as zeros, and touching a later page ends the program with `SIGBUS`. No check can prevent that, since the file can
change right after it. Map only files that nobody shortens, or a copy.

## Files and connections with `io_uring`

```rust
use linux::Ring;
use std::sync::Arc;

let file = Arc::new(std::fs::File::open("names.txt")?);
let mut ring = Ring::new(8)?;
for block in 0..8 {
    ring.read(&file, block * 4096, vec![0; 4096]).expect("there is room for 8");
}
while ring.under_way() > 0 {
    let done = ring.wait()?;
    println!("{} bytes", done.result?);
}
```

Linux uses a buffer until the answer is there, so the ring owns it for that time and `Done` gives it back. Answers come
in any order. A read or write can move fewer bytes than asked, as in `std`. Dropping a ring cancels what is still
waiting, throws away what was never submitted, and returns once Linux has let go of every buffer. That can take a
while if a disk is slow.

To give up on a connection that stays silent, ask for a timer together with the bytes:

```rust
let bytes = ring.receive(&stream, vec![0; 4096]).expect("there is room");
let late = ring.timer(std::time::Duration::from_secs(10)).expect("there is room");
let first = ring.wait()?;
if first.ticket == late {
    ring.cancel(bytes)?;
    // This hands the cancelling to Linux and gives the buffer back, with what may have come in the meantime.
    let given_up = ring.wait()?;
} else {
    // The bytes came in time and are in `first`. Take the timer's answer as well, or a later `wait` returns it.
    ring.cancel(late)?;
    ring.wait()?;
}
```

Two requests on the same connection or file can be carried out in any order. So wait for the answer before sending more.

Many containers forbid `io_uring`, and systems older than Linux 5.6 lack what a ring needs. `Ring::new` then gives `Unsupported`, and the program should use the ordinary calls.
This crate's own tests fail there, since they couldn't check the ring.

## Not here yet

`io_uring` has no `connect`, no UDP or Unix sockets and no registered buffers yet. Huge pages, `mremap`, `madvise` and
executable pages are missing too. The crate is empty on other systems.
