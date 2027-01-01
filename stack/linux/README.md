# linux

Calls of Linux that Rattle's `std` doesn't have yet. So far: files mapped into memory and the protection of pages.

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

## Not here yet

`io_uring` is the next step of [#239](https://github.com/openrattleorg/rattle/issues/239). Huge pages, `mremap`, `madvise` and
executable pages are missing too. The crate is empty on other systems.
