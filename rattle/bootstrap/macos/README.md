# Rattle on macOS (Apple Silicon `arm64`)

Complete, 100% native, **self-hosted Apple Silicon (`aarch64-apple-darwin`)** community port of Anthropic's **Rattle** compiler, formal **AnTT** prover, AnTT's slow `proved` kernel ([verified through Aeneas by its authors](../../../antt/README.md#trusted-base), not by this port), and a direct ARM64 + Mach-O 64-bit codegen backend.

Every ARM64 Mach-O binary emitted by `rattle` itself (`rattle build`, `rattle verdict`, `rattle arm64-link`, and Stages 2–4 of the compiler) is built and ad-hoc signed directly inside Rattle's own pure-Rattle backend — with **zero C compiler, zero system `ld`, and zero external `codesign` subprocesses**. External Xcode Command Line Tools (`install_name_tool` / `codesign`) are only needed once when building `libantt_facade.dylib` with Cargo (or when signing the initial Stage 0 AnTT bootstrap binary from scratch).

> [!NOTE]
> This is an unofficial Apple Silicon macOS port of [`anthropics/rattle`](https://github.com/anthropics/rattle) under the [Apache License 2.0](../../../LICENSE). Upstream `--target x86_64-linux` ELF cross-compilation remains intact, and `--target aarch64-linux` builds static ARM64 Linux executables. Unlike the upstream x86-64 Linux backend, the ARM64 Mach-O backend itself is not formally verified against a formal ARM64/Darwin processor model — AnTT formal proofs verify programs at the MIR/contract level.

## Optimized Builds

Pass `-O3 --whole-program --no-fallback` with `--target arm64-macos` or `--target aarch64-linux` for optimized programs. The compiler then runs Rattle's MIR passes before native code generation. At every level, the ARM64 emitter uses direct calls, promotes private stack slots to registers, reuses floating-point results and folds redundant branches. Contributed by [bthnmrgz](https://github.com/bthnmrgz). Like the rest of the ARM64 backend, these passes are not formally verified.

A crate that is given already compiled (`NAME=DIR/NAME.rti`) needs its `.rti`, `.rtc` and `.rtb` files beside each other for both ARM64 targets. `rattle bodies` writes the `.rtb`. It is needed at every level, `-O3` included, because the ARM64 backend makes code from a crate's MIR and doesn't read the object files (`.rto`, `.rts`) of other levels.

```sh
# Run the native code generation tests with a compiler
python3 -B rattle/bootstrap/macos/check_native.py build/rattle

# Rebuild after changing compiler sources: three stages, native tests on each,
# and the last two must match byte for byte before `build/rattle` is replaced
python3 -B rattle/bootstrap/macos/rebuild_local.py -j 8
```

`rebuild_local.py` starts from the `rattle` and `libantt_facade.dylib` in `build/`, and needs `antt` (`cargo build --release --manifest-path antt/Cargo.toml`). `prepare_std.py` caches the compiled standard library crates in `build/arm64-library/`, keyed by the compiler and the library sources.

## Self-Hosted Fixed-Point Check

Each stage compiles the next compiler natively on Apple Silicon:

* **Stage 1** is the `bootstrap` compiler, made by Stage 0 in AnTT (`RattleReference` and `RattleMacOS`).
* **Stage 2** is the first full `rattle`, built by Stage 1 together with `libantt_facade.dylib`.
* **Stage 3** is `rattle` built by Stage 2, and **Stage 4** is `rattle` built by Stage 3.

Stages 1 and 2 come from other compilers, so their bytes differ. The fixed point is reached when `rattle` compiles itself: Stages 3 and 4 must be the same bytes, and the build stops if they aren't.

## Showcase: Native Apple Silicon Ray Tracer (`examples/ray_tracer`)

Anthropic's 21-crate physically-based path tracer (8-lane SIMD packets, BVH trees, 256-path Monte Carlo integration per pixel, and multi-threading) compiles directly to a **1.7 MB self-signed `arm64` Mach-O executable in ~8 seconds** and saturates all 10 Apple Silicon cores (~970% CPU):

| `town` (480×270, 59.3s @ 976% CPU) | `stairs` (640×360, 53.5s @ 967% CPU) |
|---|---|
| ![Town scene rendered natively on Apple Silicon](assets/town.png) | ![Stairs scene rendered natively on Apple Silicon](assets/stairs.png) |

These times are from v0.1.1. With v0.1.3 and `-O3 --whole-program --no-fallback`, the program compiles in about 5 seconds (2.3 MB) and renders byte-for-byte the same images in 9.8s (`town`) and 9.9s (`stairs`).

<details>
<summary>Compile and render `examples/ray_tracer/demo` yourself</summary>

```sh
mkdir -p build/ray_tracer
(cd rattle && ../build/rattle build --unproved --target arm64-macos \
  -O3 --whole-program --no-fallback \
  --crate-name demo --output ../build/ray_tracer/demo --threads 8 \
  --library-crates core,os,access,heap,global,alloc,std \
  core=library/core/src/lib.rt \
  os=library/os/src/lib.rt,core \
  global=library/global/src/lib.rt,core \
  access=library/access/src/lib.rt,core,os \
  alloc=library/alloc/src/lib.rt,core,global \
  heap=library/heap/src/lib.rt,core,os,access,alloc \
  std=library/std/src/lib.rt,core,os,access,heap,global,alloc \
  lanes=examples/ray_tracer/lanes/src/lib.rt,core \
  width=examples/ray_tracer/avx2/width/src/lib.rt,core \
  kernel=examples/ray_tracer/kernel/src/lib.rt,core,width,lanes \
  routine=examples/ray_tracer/routine/src/lib.rt,core,kernel,lanes \
  machine=examples/ray_tracer/avx2/machine/src/lib.rt,core,kernel,routine \
  optics=examples/ray_tracer/optics/src/lib.rt,core,std \
  darboux=examples/ray_tracer/darboux/src/lib.rt,core,std \
  lemmas=examples/ray_tracer/lemmas/src/lib.rt,core,optics,std \
  equation=examples/ray_tracer/equation/src/lib.rt,core,darboux,lemmas,optics,std \
  ordinary=examples/ray_tracer/ordinary/src/lib.rt,core,equation,lemmas,optics,std \
  plain=examples/ray_tracer/plain/src/lib.rt,core,lemmas,optics,std \
  fast=examples/ray_tracer/fast/src/lib.rt,core,machine,kernel,lanes,lemmas,optics,std \
  scenes=examples/ray_tracer/scenes/src/lib.rt,core,optics,std \
  demo=examples/ray_tracer/demo/src/main.rt,core,fast,optics,ordinary,plain,scenes,std)

./build/ray_tracer/demo fast town 480 270 > town.ppm
./build/ray_tracer/demo fast stairs 640 360 > stairs.ppm
```

</details>

## What Works Natively on Apple Silicon macOS

| Component | Status | Details |
|---|---|---|
| **Self-Hosted Compiler (`build/rattle`)** | Native `arm64` | Full 210-crate Rattle CLI (`build`, `interface`, `codegen-interface`, `mir`, `shims`, `interpret`, `logic`, `contracts`, `theorem`, `typing`, `verdict`, `arm64-link`). Defaults to `--target arm64-macos` while preserving upstream `--target x86_64-linux` ELF cross-compilation. |
| **ARM64 Linux Target (`--target aarch64-linux`)** | Cross-compiled | Static-PIE ELF with no libc, ARMv8.0-A baseline (Raspberry Pi, AWS Graviton), contributed by [Daniel Morris](https://github.com/danieljohnmorris). Foreign functions are not supported yet, and the compiler itself does not run on Linux. |
| **Pure-Rattle ARM64 Mach-O Backend ([`compiler/backend/arm64/`](../../compiler/backend/arm64/))** | Native `arm64` | A `#![never_panics]` crate, in which only `target.rt` knows the differences between macOS and Linux: direct AArch64 ISA encoding, 8–128-bit & wide/carrying/saturating/atomic/SIMD/float ops, 83 `libSystem.B.dylib` imports, Darwin AAPCS64 FFI adapters, deterministic 16 KiB Mach-O + `LC_DYLD_CHAINED_FIXUPS` + `LC_UUID` + embedded SHA-256 ad-hoc `LC_CODE_SIGNATURE` (`CS_ADHOC \| CS_LINKER_SIGNED`). |
| **Embedded AnTT Formal Prover (`build/libantt_facade.dylib`)** | Native `arm64` | Native `aarch64-apple-darwin` dynamic library exporting all 141 `_rattle_shim_*` symbols (`@loader_path/libantt_facade.dylib`). Checks all 42 formal AnTT logic libraries in ~5s, proves contracts/theorems in <1s, rejects false contracts with counterexamples, and writes signed Mach-O or ELF programs via `verdict`. An ARM64 verdict covers the program at the MIR level; no theorem covers the ARM64 code made from it, and `verdict` prints a note that says so. |
| **Standalone AnTT & its `proved` Kernel (`antt/`)** | Native `arm64` | Builds and runs on macOS with no change from this port. [`raw.rs`](../../../antt/kernels/proved/store/src/raw.rs) already translates Linux's `mmap` flags and `madvise` advice for macOS, and pages it gives back read as zero. |
| **Stage 0 Formal Backend (`RattleMacOS`, [`src/`](src/))** | Not verified as a whole | 19 pure-AnTT modules. The 19 theorems in [`src/Proofs.antt`](src/Proofs.antt) are small facts: the sizes of some code sequences, the encodings of seven instructions, that inverting a condition twice gives it back, and the page layout of the Mach-O file, some of it for one sample. None says that the code made from a program is right. `antt check` checks them in the self-test, and `rattle-macos verify` rechecks one with `antt-core --kernel proved` (no axioms are used). |

> **Other monorepo component (`x86-model/`):** The repository's third top-level directory, [`x86-model/`](../../../x86-model/README.md) (the Lean 4 formal x86-64 processor and Linux process model used by upstream x86-64 proofs — not used by the ARM64 macOS backend), also builds natively on Apple Silicon with Lean 4.33.1 (`lake build` on `@x86`, `@x86-user`, and `@x86-demo`).

### System calls and `std`

Rattle's runtime names 309 Linux system calls ([`calls.rt`](../../compiler/backend/runtime/src/calls.rt)). `lookup_syscall` in [`darwin.rt`](../../compiler/backend/arm64/src/darwin.rt) says what becomes of each of them on a Mac:

* **Mapped**: 99 of them reach `libSystem`.
* **Absent**: 2 of them (`copy_file_range` and `statx`) return "Function not implemented" (`ENOSYS`), and `std` goes on without them.
* **Refused**: a program that can reach one of the other 208 isn't built. The error names each such call and says why. Code that the program can't reach doesn't count.

So a program that uses one of these parts of `std` isn't built for a Mac yet:

* **Sockets**: reading keepalive or buffer sizes, setting or reading linger, and setting or reading IPv6 hop limits.
* **Files**: duplicating a descriptor (`try_clone`), `symlink`, extended metadata, changing the owner, setting times, and asking whether a descriptor is a terminal.
* **`std::os::linux` and signals**: signal descriptors, `io_uring`, `fork`, `execve`, `wait4`, and mapping a file into memory.

macOS applies close-on-exec just after creating an accepted socket, a pipe or a socket pair. A process that another thread starts in between can inherit the descriptors. For `pipe2` and `socketpair`, the supported flags are close-on-exec and non-blocking. Other flags give `EINVAL`.

IPv4 multicast membership takes an interface address. The Linux `ip_mreqn` form with a nonzero interface index gives `EINVAL`. IPv6 membership takes an interface index. Negative socket timeouts give `EINVAL`. On `sendto`, unsupported Linux message flags give `EOPNOTSUPP`. `MSG_DONTWAIT` is one of them, since macOS heeds it only when it receives: make the socket non-blocking.

Receiving into an empty buffer doesn't wait on macOS: it returns 0 at once, also when no datagram has come yet. On Linux it waits for one and uses it up.

`std::env::current_exe` is built, but fails when it runs: it reads `/proc/self/exe`, which a Mac doesn't have.

`cfg` follows the target: for `arm64-macos`, `target_arch` is `"aarch64"`, `target_os` is `"macos"` and `target_vendor` is `"apple"`. `rattle --print cfg --target arm64-macos` shows all of them. The numbers of the system calls don't: on both ARM64 targets, flags, options and errors are those of x86-64 Linux, also where `target_os` says `"macos"` or `target_arch` says `"aarch64"`, and the backend translates them. So a crate that passes such a number itself, for example to `custom_flags`, needs x86-64 Linux's there. The step `theorem` takes no ARM64 target and reads a program as x86-64 Linux does.

### Code that the generator can't make yet

A program that can reach one of these isn't built for ARM64, and the error names it. Nothing else is put in its place.

* Opening the type that a `dyn` value hides, for example to turn a `&dyn Shape` into a `&dyn Named` when `Shape: Named`.
* A `dyn` value whose trait has a generic method.
* One generic function with more than 65,536 sets of types. x86-64 makes types as the program runs, and ARM64 makes a copy of the function for each set. A function that calls itself with two types made from its own can need that many.

No panic unwinds on ARM64 yet: what unwinds goes through the compiler's objects, and those are x86-64 code. So an ARM64 target refuses `--panic unwind`.

The generator also has no code for the SHA-256 instructions, for carry-less multiplication and for the bits that a mask picks, but so far the front end makes none of these for ARM64. `compiler/backend/arm64/tests` checks that they are refused too, as is MIR that means nothing.

A type can have 128 levels, and a type argument 256. A program that gets past that aborts, as on x86-64.

## Quick Usage

> If you downloaded a prebuilt release tarball, unpack `rattle` and `libantt_facade.dylib` into `build/` (and `chmod +x build/rattle`). Otherwise, follow **Building From Scratch** below.

```sh
# Run full self-test (signature, native arm64 & x86_64-linux builds, formal AnTT theorem+verdict, Stage 0 proofs)
# With a prebuilt release, the Stage 0 proofs step is skipped until you build `antt` with Cargo
./rattle/bootstrap/macos/rattle-macos self-test

# Compile a Rattle program directly to a signed native arm64 Mach-O binary (zero C compiler/ld/codesign)
./rattle/bootstrap/macos/rattle-macos build rattle/tests/programs/hello/src/main.rt -o build/hello --profile std
./build/hello

# Cross-compile from macOS to x86_64-linux static-PIE ELF
./rattle/bootstrap/macos/rattle-macos build rattle/tests/programs/operations/src/main.rt -o build/ops.elf --profile core --target x86_64-linux

# Cross-compile from macOS to an ARM64 Linux static-PIE ELF (copy it to the Linux machine and run it there)
./rattle/bootstrap/macos/rattle-macos build rattle/tests/programs/hello/src/main.rt -o build/hello-linux --target aarch64-linux

# Formally prove a Rattle program with AnTT (`logic` -> `theorem` -> `verdict`) and write an arm64 Mach-O.
# The proof covers the program's MIR, not the arm64 code
./rattle/bootstrap/macos/rattle-macos prove rattle/bootstrap/macos/tests/proved_demo/proved_demo.rt \
  -o build/proved_demo \
  --proof Lib.antt=rattle/bootstrap/macos/tests/proved_demo/proofs.antt
./build/proved_demo; echo "exit=$?"   # exit=42, as proved of the program's MIR

# Run the MIR interpreter natively (takes compiled `.mir` units)
./build/rattle interpret --crate-name operations --output build/ops.out \
  build/stage4/core.mir build/verify/operations.mir

# Rebuild Stage 3 -> Stage 4 and re-check byte-for-byte fixed-point self-hosting (~2 min)
./rattle/bootstrap/macos/rattle-macos self-host -j 8
```

## Building From Scratch on Apple Silicon macOS

### Prerequisites
- Apple Silicon Mac (`arm64` macOS)
- Xcode Command Line Tools (`xcode-select --install`) — only needed for building the Rust `libantt_facade.dylib` (`install_name_tool` + `codesign`) and signing the initial Stage 0 `stage1/bootstrap` binary; binaries emitted by `rattle` itself are self-signed in pure Rattle
- Rust toolchain matching [`antt/rust-toolchain.toml`](../../../antt/rust-toolchain.toml) (`rustup` automatically selects `nightly-2026-08-15` inside `antt/`)
- Python 3.9 or later (the `python3` that ships with macOS works)

### Full Bootstrap (Stage 0 → Stage 1 → Stage 2 → Stage 3 == Stage 4)

```sh
# 1. Build native macOS AnTT (`antt` and `antt-core`, which runs the slow `proved` kernel)
cargo build --release --manifest-path antt/Cargo.toml

# 2. Generate AnTT mounts and computed Rattle compiler sources
python3 rattle/bootstrap/macos/generate_mounts.py
python3 rattle/bootstrap/macos/generate_sources.py

# 3. Bootstrap Stage 1 native arm64 bootstrap compiler via Stage 0 AnTT (RattleMacOS)
python3 rattle/bootstrap/macos/build_rattle.py write-manifest compiler/cli/bootstrap build/stage1/bootstrap.crates
python3 rattle/bootstrap/macos/compile.py -j 8 --work build/stage1/bootstrap.work \
  build/stage1/bootstrap.crates build/stage1/bootstrap

# 4. Self-host Stage 2 -> Stage 3 -> Stage 4 and install `build/rattle` + `build/libantt_facade.dylib`
python3 rattle/bootstrap/macos/build_rattle.py self-host build/stage1/bootstrap -j 8

# 5. Verify everything end-to-end
./rattle/bootstrap/macos/rattle-macos self-test
```

## Architecture Highlights

* **Dedicated Registers**: `X0`–`X7` working/args, `X8` indirect return pointer, `X15` internal offset scratch, `X16` call/jump target, `X26` TLS delta (`TLS_REG`), `X27` Mach-O image load base (`BASE_REG`), `X28` stack limit (`LIMIT_REG`), `X29` frame pointer (`FP`), `X30` link register (`LR`). `X26`–`X29` are AAPCS64 callee-saved across `libSystem.B.dylib` and `libantt_facade.dylib` calls.
* **Mach-O 16 KiB Apple Silicon Layout ([`compiler/backend/arm64/src/macho.rt`](../../compiler/backend/arm64/src/macho.rt))**:
  * `__PAGEZERO` (`4 GiB`)
  * `__TEXT`: Mach-O header (`LC_UUID`, `LC_BUILD_VERSION`, `LC_MAIN` 32 MiB stack, `LC_LOAD_DYLIB`s, `LC_DYLD_CHAINED_FIXUPS`, `LC_CODE_SIGNATURE`) + `Pointers` + `Rodata` + `Text`
  * `__DATA`: 16 KiB `__got` (`DYLD_CHAINED_PTR_64_OFFSET`) + `Data` + zerofill `Bss` / `Tables` / `ThreadLocals`
  * `__LINKEDIT`: chained fixups + empty exports trie + strtab + pure-Rattle SHA-256 ad-hoc `LC_CODE_SIGNATURE`
* **Darwin Runtime & Syscalls ([`darwin.rt`](../../compiler/backend/arm64/src/darwin.rt), [`runtime.rt`](../../compiler/backend/arm64/src/runtime.rt))**: Maps Rattle's Linux syscall intrinsics (`read`, `write`, `openat`, `fstat`, `newfstatat`, `getdents64`, `mmap`/`munmap`/`mremap`, `clock_gettime`, `futex` → `os_sync_wait_on_address`/`os_sync_wake_by_address_*`, `clone` → `pthread_create`, etc.) onto `libSystem.B.dylib`, and translates structs, flags and errors. [Not every call is mapped](#system-calls-and-std).
