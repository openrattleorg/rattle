# pe

Writes a PE32+ executable (a Windows `.exe`) for x86-64: the counterpart of the ELF writer in `../link`, for step 3 of `rfcs/0190-windows-target.md`. [The Windows backend](../windows/src/image.rt) calls `src/mapped.rt` for the image that it writes. Only the programs of `hello/` and `sample/` call `write`.

| Part | What it does |
|---|---|
| `src/lib.rt` | `Layout::new` gives each section's address from its size, `write` gives the file |
| `src/headers.rt` | DOS stub, signature, COFF and optional headers, section table; the bytes of the debug directory |
| `src/build_id.rt` | the build id: `seal` finds the hash's place in the finished file and has it filled in |
| `pe_hash/` | a crate of its own, which is proved: SHA-256, and `put_own_hash`, which puts a file's hash into the file |
| `src/imports.rt` | the `.idata` section: DLL names, function names, and the import address table (IAT) that code calls through |
| `src/relocations.rt` | the `.reloc` section: one block of `IMAGE_REL_BASED_DIR64` entries for each page that holds an address |
| `src/mapped.rt` | the headers and import tables of an image whose sections lie at the same offsets in the file as in memory, on pages: the form in which the linker writes its one layout as a PE, called by [the Windows backend](../windows/src/image.rt) |
| `src/tests.rt` | `#[test]`s that read the output back at the offsets of the specification |
| `specs/` | every byte that the writer makes, as functions in AnTT: see below |
| `check/` | `check.sh`, `planted.sh` and the reader |
| `hello/` | `write_hello PATH` writes a `hello.exe` that prints a line and exits with 7 |
| `sample/` | `write_sample FOLDER` writes fixed samples, two DLLs and the `mapped` layout among them, which `check.sh` compares with `specs/` |

Every header field names the section of Microsoft's "PE Format" specification that it follows. The output is the same on every run: time stamp 0, checksum 0, no Rich header.

## The specification

| File in `specs/` | Defines |
|---|---|
| `Lib.antt` | the headers of `pe::write`, the base relocation table, the debug directory |
| `Imports.antt` | the `.idata` section of `imports::write`, its size, where the address tables are, and each entry's offset |
| `Mapped.antt` | `mapped::tables` and `mapped::write_headers`, and the places in the tables (`slot`, `slots_bytes`, the relocation table, the debug directory) |
| `Image.antt` | the whole file of `pe::write` |

The inputs are lists of bytes and numbers. The build id is a parameter (in the `mapped` tables, which are written before `seal`, it is zero): what it has to be is in `pe_hash/specs`. No definition says what `seal` does to a file as a whole.

The definitions hold for what the writer is meant for, and do not say so as preconditions: each number fits its field, and a `mapped` image has at most 92 sections. With more, the section table does not fit in the page: `write_headers` cuts the page off, and `Mapped.headers` is longer than a page.

## The build id

Every image has a debug directory (data directory 6) with one entry of type 16, `IMAGE_DEBUG_TYPE_REPRO`. It is where Microsoft's linker puts the hash of the file under `/Brepro`, and where antt looks for the build id of the program it runs in (`repro_hash_of` in `antt/crates/antt-elab/src/artifact.rs`). Without it, each process of a Rattle-built antt names itself differently and they cannot read each other's files. The ELF writer does the same with its GNU build id.

- The directory, its 28-byte entry and the 36 bytes of data (a length word, 32, and the hash) are in a section, since Microsoft's `dumpbin` fails with an internal error on a directory that is in none. `write` puts them at the end of `.rdata` (so `.rdata` is always there), and `mapped::tables` after its relocation table, in the last section.
- The entry's `Characteristics`, `TimeDateStamp` and version fields are 0, as in the COFF header: the file has no date.
- The hash is the SHA-256 of the file, with the hash's own 32 bytes read as zeros. The same input gives the same bytes. antt's cache trusts it, so every byte has to count (the DLL that holds antt has an id of its own, which antt adds). `FoldHasher` is faster, but where eight bytes at a certain place are its own multiplier, it forgets all that it has read before, and that number is in every program that uses it. The ELF writer hashes with it in pieces of 32 KiB, so there it can forget no more than the piece that it is in.
- `write` seals the file itself. For an image that `mapped` lays out, the caller joins the pieces and calls `seal(&mut file)`: the hash covers the headers, the sections and the tables, so it needs the whole file. `seal` also fills in the entry's `PointerToRawData`, which only the section table can say.

## What is checked, and what is not

Checked by running, with no Bazel: `check/check.sh COMPILER [OUT]` takes any `rattle` binary and builds everything with its `--unproved` steps. It prints one line for each step and exits with 0 only if all pass. With `ANTT` set to an `antt` binary it also runs the last step.

- The crate's `#[test]`s (`src/tests.rt`), each in a process of its own, as `rattle_test` runs them. They read the output back at the offsets of the specification.
- `check/check_image.rt`, a second reader of `hello.exe`, written in Rattle from the specification using only `std` and its own SHA-256 implementation. It reads the debug directory and recomputes the build id. `objdump -p -h -d` and Windows' `dumpbin /headers /imports /relocations` read the same file.
- `specs/` is accepted by `antt`, and what it defines equals, byte for byte: the headers, import section, relocation table and debug directory of `hello.exe`; all of `sample.exe`; and all of the `mapped` headers and tables of `sample/`, with the slots and places that the code reports. The build ids are read as zeros. These are samples, not every input.
- `check/planted.sh COMPILER` plants bugs (`SizeOfImage`, an import name, a missing relocation block, and for the build id: the entry's type, the length word, the bytes that are hashed, a step of the hash, the directory's size, the data's address, and a file that is never sealed), each in a copy of the crate, and requires that `check.sh` fails with the named tests and the named rule of the reader. Three more bugs (the import section, the `mapped` tables and the `mapped` headers) have to make the comparison with `specs/` fail; they need `ANTT`. `planted.sh COMPILER NAME...` plants only the named ones.
- `hello.exe` runs on Windows x86-64 at a random base address, prints its line and exits with 7: `cmd /v:on /c "hello.exe & echo exit=!errorlevel!"`.

Proved, in the crate `pe_hash`, by `bazel test //compiler/backend/pe/pe_hash:pe_hash_test`, with no axiom:

- `hash` gives the SHA-256 of its argument, as `pe_hash/specs/Lib.antt` transcribes it from FIPS 180-4. For 2^61 bytes or more, where the standard has no hash, the length counts modulo 2^64.
- `put_own_hash(file, at)` changes only the 32 bytes from `at`, and what it puts there is the SHA-256 of the file with these bytes as zeros.
- Both end, and neither panics nor overflows. A caller has to show that `at + 32` is within the file: `seal` isn't proved, so it asserts that.
- `pe_hash/proofs/Vectors.antt` runs the transcription itself on three of the messages whose hashes are known ("abc", the empty one, and one of 56 bytes).

This proof is about the hashing, and would not have caught the fault that made SHA-256 necessary. The build id was four `FoldHasher`s, whose code did what it was meant to, but which forget all that came before certain eight bytes. A proof that code computes a given hash doesn't say that the hash is a good one. The test `build_id_changes_with_a_byte_before_the_multiplier_of_fold_hasher` catches that fault. That nobody finds two files with one SHA-256 is an assumption, not a theorem.

The crate `crypto` of [openrattleorg/stack](https://github.com/openrattleorg/stack) has a proved SHA-256 too, against a specification of its own. The compiler can't use it: that crate is only for Linux, and it is in a package that depends on Rattle, which would then depend on itself.

A build of the compiler checks none of this, and a test of `pe` doesn't either: only that test does. It is about the source: the compiler that translates it for Windows isn't covered.

Not proved: no function of `pe` itself has a contract, and the crate does not say `#![total]`. Its build file says `proved = False`, so no proved crate or program can use it, and a `theorem_test` comes with the first contract. That `seal` finds the right place is tested only. The ELF writer's contracts name the model's ELF parser (`WhenLoaded`); Windows has no loader model, so nothing here says what a loader makes of the file. What a proof would have to cover, in order: `put_u16s`/`put_u32s`/`put_u64s` (as in `link/src/elf/format.rt`); `Layout` (addresses are aligned, sections do not overlap, sizes fit in 32 bits); `headers::write` equals `Lib.antt`'s `headers`; `relocations::write` equals `relocation_table`; `imports::write` equals `Imports.idata`; and `write` equals `Image.image` with the hash that `seal` puts in. For `mapped`: `tables` equals `Mapped.tables` and `write_headers` equals `Mapped.headers`. The definitions say which bytes there are, not that they are a good image: that each directory entry points at what it names would be a lemma about them.
