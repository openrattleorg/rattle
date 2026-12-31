# How the cache tells builds apart on Windows

AnTT's cache stores what one build of `antt` has checked, and an entry is only sound for the build that wrote it. [macos-build-id.md](macos-build-id.md) says why, and how the key is made: a hash of the sources, and the linker's build id of the whole executable. This page argues for the second part on Windows.

## What the build id is

`crates/antt/build.rs` passes `/Brepro` to Microsoft's linker. The linker then writes a hash that it computes from the file's content into the file's debug directory, as the entry of type 16, `IMAGE_DEBUG_TYPE_REPRO` ([PE format, "Debug Type"](https://learn.microsoft.com/en-us/windows/win32/debug/pe-format#debug-type)). With the linker of Visual Studio 2022 it has 32 bytes. `repro_hash_of` in [`artifact.rs`](../crates/antt-elab/src/artifact.rs) reads it.

`rattle.exe` is written by Rattle's own linker. It puts the SHA-256 of the whole file there, with these 32 bytes read as zeros ([`build_id.rt`](../../rattle/compiler/backend/pe/src/build_id.rt)).

## Why not the GUID of the PDB

Every executable that rustc links with Microsoft's linker names its PDB by a GUID and an age, and debuggers match the two by these. They don't tell programs apart. The linker keeps the GUID of a PDB that is there already and adds one to the age, so two folders that began as copies of one another give different programs the same pair. A copied `target/` folder or a restored CI cache is enough.

Measured with link.exe 14.44.35207 and rustc 1.99.0-nightly (2026-08-14): one program was built, its folder was copied twice, and a different program was built in each copy.

| | GUID | Age | Hash with `/Brepro` |
|---|---|---|---|
| Program one | `aa13b006…4c14c7` | 2 | `c2d6144f…0f9e09` |
| Program two | `aa13b006…4c14c7` | 2 | `0cb78e27…bb9089` |

The last column is from links in fresh folders. Program one gave the same hash in two of them. Linked over an older PDB, the same program gets another hash, since the file names that PDB: that costs a cold cache and no more.

## Why the hash can be relied on

- **It is the id of the module that holds antt's code, and of the main program where that is another one.** `rattle.exe` has antt in `rattle_host.dll`. Its own id says nothing of the DLL, so a DLL that was rebuilt alone would take the old one's cache for its own. `own_modules` in `antt-process-sys` asks the loader which module holds a function of antt's (`GetModuleHandleExW`). The id is then the DLL's hash followed by the program's. If one of them has none, there is no id.
- **It is read from the running image, not from the file.** `image_of` in `antt-process-sys` copies bytes from where the loader mapped the module. A rebuild that puts another file at the same path cannot change the id that a running `antt` reports.
- **The parser refuses what doesn't hold together.** It gives nothing for a file that is not a 64-bit PE image, a directory that is not all there, an entry with no hash, a length that is not the hash's, or a hash of zeros. Its unit test `a_build_id_is_read_from_a_repro_entry_and_from_nothing_else` covers each case. The bytes are read with `ReadProcessMemory`, which fails on an address that is not mapped.
- **No id means no cache.** As elsewhere, the stamp is then unique to the process, and `antt` says why.

| Case | Effect | Sound? |
|---|---|---|
| `cargo build` in this workspace | The id is a hash of the file | Yes |
| antt in a DLL (`rattle_host.dll`, whose `.cargo/config.toml` passes `/Brepro`) | The id is the hash of the DLL, then that of the program | Yes |
| The program or the DLL linked without `/Brepro` (test programs, other build systems) | No id. `antt` runs without the cache; `rattle verdict`, whose steps are separate processes, refuses the files of the step before | Yes |
| A linker that leaves the entry empty, as the format allows | The same | Yes |
| Signing afterward | The hash stays; code and data are unchanged | Yes |
| Patching the file without changing the hash | Two executables that differ share a key | **No**, for the reason that [macos-build-id.md](macos-build-id.md#linker-flags-and-later-edits) gives |

Any other DLL is not covered: a host that keeps code of its own in a second DLL has to name that in the plug-in's identity. Neither are the system's DLLs.

`/Brepro` is not in Microsoft's list of linker options. The entry that it writes is in the documented format, and if a linker ignored the option there would be no id, not a wrong one.
