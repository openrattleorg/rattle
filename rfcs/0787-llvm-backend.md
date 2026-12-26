- Start date: 2026-12-20
- RFC PR: #787
- Tracking issue: #779

# Summary

Add a second, unproved backend that writes LLVM IR from Rattle's MIR, so that `rattle` builds for the platforms that none of its own backends serves: iOS, Android and RISC-V. The compiler runs on the developer's machine (Linux, macOS or Windows) and cross-compiles to the device, the way `rustc --target aarch64-apple-ios` does. The proved x86-64 backend stays as it is, and the proved ARM64 plan (#1) goes on beside this one. macOS, Windows, ARM64 Linux and WebAssembly have backends or plans of their own, so this one leaves them alone (see "Targets that this backend leaves alone").

# Motivation

Rattle's proved backend compiles only to x86-64 Linux. Every phone sold now is ARM64, so an app written in Rattle cannot reach one. The proved ARM64 port in #1 is right for the long term, but it is estimated at 150 to 300 person-weeks before it builds hello-world on ARM64 Linux, and iOS and Android come after it.

Rust reached all these platforms through one backend, LLVM, which already knows each processor, each object format and each calling convention. Doing the same for the platforms that Rattle has no backend for gives its users those targets, and lets the stack libraries (`stack/`) and the UI run on phones while the proved backends grow.

# Guide-level explanation

```sh
# On a Mac, build a library for the iPhone and one for the simulator
rattle build --backend llvm --target aarch64-apple-ios     --crate-type staticlib app=src/lib.rt
rattle build --backend llvm --target aarch64-apple-ios-sim --crate-type staticlib app=src/lib.rt

# On Linux, macOS or Windows, build an Android library called through JNI
rattle build --backend llvm --target aarch64-linux-android --crate-type cdylib app=src/lib.rt
```

- `--target` takes Rust's target names, so the names in Rust's platform-support list mean the same here.
- `--backend llvm` writes LLVM IR (`.ll`) and runs the LLVM tools that are installed (`clang`, or `llc` and the platform linker). Rattle links no LLVM code into itself, so the no-outside-crates rule holds: LLVM is an outside tool, like the system linker is for Rust.
- Every output of this backend is **unproved**. `rattle` prints that on each build, the files it writes say so, and a proved build (`proved = True`, or a verdict) with `--backend llvm` is refused.
- For a phone you build a library and call it from Swift or Kotlin over the C ABI, as Rust apps do (an XCFramework on iOS, a `.so` under `jniLibs/` on Android).

# Reference-level explanation

## The emitter

A new crate, `rattle/compiler/backend/llvm/`, reads the same MIR bodies that `rattle object` reads (`compiler/mir`, `compiler/backend/bodies`) and writes one `.ll` module per crate.

- MIR is structured (`Block`, `Loop`, `Exit(n)`, `Cond`, `Switch`), so each statement maps to LLVM basic blocks with no control-flow recovery.
- Layouts come from `compiler/backend/abi`, generalised from x86-64 to a target record (pointer width, alignments, endianness), which #1 stage S1 also needs.
- Calls between Rattle functions use LLVM's default convention; foreign calls use the target's C convention (`ccc`), which LLVM lowers to AAPCS64, Apple's ARM64 convention, RISC-V's or SysV.
- `Abort` kinds become calls into the runtime, as in the x86 runtime.
- Generic code is specialised by the existing dev specializer, so the emitter only sees monomorphic bodies.

## The runtime and the standard library

Rattle's `std` calls Linux system calls directly and links no libc. On Linux targets the LLVM backend keeps that. On iOS the system call ABI is not stable, and Android's seccomp filter blocks some calls, so `library/os` gets one layer per platform that calls the platform's C library: libSystem on iOS, bionic on Android. Such a layer is a set of twin files in `std`, as Windows has.

## Steps, each landing on its own

| Step | Result | Checked by |
|---|---|---|
| L1 | Integer subset: functions, locals, arithmetic, `Cond`, `Loop`, `Switch`, calls, on `x86_64-unknown-linux-gnu`, which is there only to compare with the proved backend | The existing `rattle/tests` programs give the same output as the proved backend (differential run in CI) |
| L2 | Memory, structs, enums, `dyn`, the whole MIR; the stack libraries build | `stack/rattle.sh` with `--backend llvm` passes what it passes with the x86 backend |
| L3 | `riscv64gc-unknown-linux-gnu` | The same tests under QEMU user mode on the free Linux runner |
| L5 | `aarch64-apple-ios` and `-ios-sim`: the libSystem layer of `library/os`, static libraries and an XCFramework | A Swift test app in the iOS simulator on the macOS runner |
| L6 | `aarch64-linux-android` and `x86_64-linux-android`: `.so` through JNI | A Kotlin test app in the Android emulator on the Linux runner |

The steps keep the numbers of the first version, so L4 and L7 to L9 are missing. L1 is paused, and nothing of it is published.

## Targets that this backend leaves alone

| Target | Was | Who serves it |
|---|---|---|
| ARM64 Linux | Half of L3 | The proved ARM64 plan (#1); until then the unproved ARM64 emitter of #998, still open |
| macOS on ARM64 | L4 | The same emitter (#998), and `rfcs/0200-macos-target.md` |
| WebAssembly | L7 | A small emitter of Rattle's own, from the lowered form that the x86-64 backend selects from, which prepares the proved one of `rfcs/0076-wasm-target.md` |
| Windows | L8 | The x86-64 backend with its PE writer and Win32 layer (#294), and `rfcs/0190-windows-target.md` |
| The compiler itself on a Mac or on Windows | L9 | The two backends above for those systems (#998, #291) |

# Soundness and the trusted base

Nothing proved changes. The LLVM backend's output carries no theorem: LLVM, the platform linker, the platform C library and the new `library/os` layers are all trusted, the same trust a Rust user places in them. To keep that from leaking into proved claims:

- A verdict, `proved = True` and `rattle_binary(proved = True)` refuse `--backend llvm`.
- Every object this backend writes carries a marker that the proved linker (`rattle link`) refuses, so LLVM output can never be linked into a proved program by mistake.
- The README's support grid lists LLVM targets as "Runs, unproved", never as proved.

The threat model (`rattle/docs/THREAT_MODEL.md`) gets a section on this backend in the PR that adds L1.

# Drawbacks

- Two backends to keep in step with MIR. The differential test in L1 is what keeps them honest.
- LLVM's version must be pinned, and its text IR changes between releases. The emitter targets one LLVM major version at a time, checked in CI.
- Users may take "it runs on iOS" to mean "it is proved on iOS". The unproved marker and the grid's wording are there for that.

# Alternatives

- **Proved ARM64 only (#1).** Right in the end, but nothing reaches a phone for years.
- **Emit C.** Simpler to write, and every platform has a C compiler, but C's undefined behaviour (signed overflow, aliasing) would have to be avoided by hand in every lowering, and each C compiler adds its own trust.
- **Cranelift.** Fast to compile, but it has no iOS or Android support as complete as LLVM's, and it is a Rust library, which Rattle cannot link.
- **LLVM for every platform**, as the first version of this RFC had it. macOS and Windows would then have two backends each, the browser would need an LLVM on each user's machine, and that path would be thrown away once the proved wasm backend exists.
- **Do nothing.** Rattle does not reach phones or RISC-V, and the mobile rows of the functionality checklist stay No.

# Prior art

- Rust: `rustc_codegen_llvm`, the `--target` triples, Tier 1 to 3 support, `cargo-ndk` for Android and XCFrameworks for iOS.
- Swift, Zig and Kotlin/Native reach the same targets through LLVM.
- Zig shows that a language can carry its own libc-free runtime on Linux and call libSystem on Apple platforms.
- CompCert and CakeML keep a proved backend and add unproved paths for platforms they do not cover; this RFC follows that split.

# Unresolved questions

- Which LLVM major version to pin first; the one in the free runners' images is the easiest start.
- Whether the O3 passes run before the emitter, or LLVM's optimiser alone is enough.

# Revisions

- 2026-12-20: first version, with LLVM for every platform.
- 2026-12-24: LLVM is only for the targets that no other backend serves: iOS, Android and RISC-V. ARM64 Linux, macOS, WebAssembly, Windows and the compiler's own builds for macOS and Windows are taken out. The x86-64 backend already writes Windows programs, and an ARM64 emitter for macOS is under review. That form keeps MIR's structured control flow, which is wasm's too, so a wasm emitter needs no LLVM, no register allocation and no linker, and leaves users nothing to install. With this, `--backend llvm` is not the default for every target other than x86-64; it stays a choice that the user writes.
