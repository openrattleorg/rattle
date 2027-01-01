# How the cache tells builds apart on macOS

AnTT's cache stores what one build of `antt` has checked. A cache entry is only sound for the build that wrote it: if a changed `antt` reads an older build's entries, it can accept something it would have refused. Stale caches are the first hole the [threat model](../../rattle/docs/THREAT_MODEL.md) lists. So the cache key must tell apart any two `antt` executables that could judge differently.

This page argues that the key does this on macOS. Open Rattle added macOS support in commit 25eb98022; upstream supports Linux only.

## What the key is

`build_stamp()` in [`artifact.rs`](../crates/antt-elab/src/artifact.rs) joins two parts:

| Part | What it covers | Where it comes from |
|---|---|---|
| `src-<hash>` | The sources of `antt-elab` and the workspace crates it depends on by path | `build.rs`, at compile time |
| `bid-<uuid>` | The whole linked executable | The linker's build id, read at run time |

On Linux the build id is the GNU build-id note, read through `/proc/self/exe`. macOS has no `/proc`, so there it is the UUID that Apple's linker writes into the executable's `LC_UUID` load command.

## Why the UUID tells builds apart

- **Apple's linker derives the UUID from the output.** By default `ld` hashes the file it writes and stores that hash as the UUID. Different code, a different compiler, different flags or a different dependency gives different bytes, and so a different UUID. The same bytes give the same UUID, which is correct: those are the same build.
- **It is read from the running image, not from the file.** `own_load_commands()` in `antt-process-sys` returns the load commands of image 0, the main executable as dyld mapped it (`_dyld_get_image_header(0)`). It checks the 64-bit magic and `MH_EXECUTE` first. A rebuild that replaces the file at the same path while `antt` runs cannot change the id it reports. Linux gets the same property from `/proc/self/exe`.
- **The parser refuses what doesn't hold together.** `uuid_among` returns nothing for a truncated command list, a command size under 8 or past the end, a short `LC_UUID`, or an all-zero UUID. Its unit test `a_build_id_is_read_from_an_lc_uuid_command_and_from_nothing_else` covers each case.
- **No id means no cache.** If there is no readable UUID, the stamp becomes unique to the process (`unidentified-<pid>-<time>`). Nothing is shared between runs, so a missing id cannot cause a stale hit. Verdicts stay the same; the run is only slower.
- **The source part does not depend on the OS.** `build.rs` counts the macOS-only dependency (`antt-process-sys`) in the source hash only when the target is macOS. Linux and Bazel stamps are unchanged.

## Linker flags and later edits

| Case | Effect | Sound? |
|---|---|---|
| Default link | UUID is a hash of the output | Yes |
| `-no_uuid` | No `LC_UUID`; `antt` runs without the cache and says why | Yes, only slower |
| `-random_uuid` | A new UUID on every link, even for the same bytes | Yes; equal builds stop sharing the cache |
| `strip`, `codesign` after linking | The UUID stays; code and data are unchanged | Yes |
| Patching code or data after linking without changing `LC_UUID` | Two executables that differ share a key | **No.** This is outside the threat model, the same as editing the Linux build-id note: whoever can rewrite the checker can make it say anything |
| Setting a fixed UUID by hand | Same as the row above | **No**, for the same reason |

## What this does not cover

- Dynamic libraries such as `libSystem` are not in the UUID, just as `libc` is not in the GNU build id. A changed system library is trusted, like the rest of the toolchain.
- Native extensions are loaded separately and have their own rules ([native-extensions.md](native-extensions.md)).

## How it was checked

On Apple silicon, the id `antt report lib` prints equals `dwarfdump --uuid target/release/antt`, and a second `antt check lib` loads every module from the cache.

The linker's behavior was measured with `ld-27200` (Xcode's current linker): linking the same C file twice gave the same UUID; a file differing in one constant gave a different one; `-random_uuid` gave a new one each time.

To check a key change before trusting it, follow the advice in the [README](../README.md#trusted-base): run with a fresh `ANTT_CACHE_DIR` and the slow kernel.
