# linux

Calls of Linux that Rattle's `std` doesn't have yet. So far: files mapped into memory, the protection of pages, and
reads and writes through `io_uring`.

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

## Reads and writes with `io_uring`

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

Many containers forbid `io_uring`. `Ring::new` then gives `Unsupported`, and the program should use the ordinary calls.
This crate's own tests fail there, since they couldn't check the ring.

## Not here yet

`io_uring` has no operations on sockets yet, no timeouts and no registered buffers. Huge pages, `mremap`, `madvise` and
executable pages are missing too. The crate is empty on other systems.
