- Start date: 2026-12-22
- RFC PR: #1302
- Tracking issue: #230 (`asm!` and `core::arch`) and #301 (portable SIMD)

# Summary

Rattle already has portable SIMD (`core::simd`) and inline assembly that is proved (`asm fn`), both on x86-64. This note proposes how to get the rest of what Rust has: `core::arch` as an ordinary library over `Simd`, with new machine operations only through `asm fn`; no `asm!`; and NEON in the arm64 backend as a change of speed alone. The first step is a small `core::arch::x86_64` module in plain Rattle. It needs no compiler change and trusts nothing new.

# Motivation

Issue #230 says that SIMD and GPU work want `core::arch`, and #301 that portable SIMD is missing for lack of it. The second is out of date: `Simd<T, N>` is in `rattle/library/core/src/simd`, with contracts for each lane and tests in `rattle/tests/library/simd`. The checklist has it twice, as `lib-simd` (Yes) and `compute-simd` (No).

What can't be done today:

| Who | What is missing |
|---|---|
| Someone who ports a Rust crate that uses `_mm256_shuffle_epi8` or `vaddq_u32` | The names. Most of these are one `Simd` operation |
| Someone who writes a CRC, AES or SHA kernel | The instructions. `asm fn` has none of them, and neither has `Simd` |
| Someone who builds for ARM64 (#998) | Speed. `Simd` works there one lane at a time, and the code of an `asm fn` is for x86-64, so its reference runs |
| Someone who wants `asm!` for a system register | Any way to write it but foreign code |

# Where things stand

| | x86-64 | ARM64 |
|---|---|---|
| `Simd` in MIR (`VectorOp`, `compiler/mir/src/rvalue.rt`) | O3 uses SSE and AVX2 for the common operations, and leaves the rest to the baseline generator, which works a lane at a time or, for bytes, eight | A lane at a time in general registers (`emit_vector`, `backend/arm64/src/emit.rt`) |
| Proof of that code | Yes, down to the bytes, with a few operations left out | None. No theorem covers this backend |
| `asm fn` | Its code runs in a proved program. An unproved build runs the reference | The reference runs |
| Processor assumed | x86-64-v3, or v4 with VBMI2, VNNI and VPOPCNTDQ by `--processor` | armv8.0-a, or armv8.1-lse by `--cpu` |
| Processor model in the repository | `x86-model`, with vectors, AES, SHA and carryless products | `arm64-model`, 64-bit integers only |
| `cfg(target_arch)` | `"x86_64"` | Also `"x86_64"` (`compiler/syntax/expand/src/conditions.rt`) |

The last row matters for this note: a crate can't choose code by its processor yet.

# Guide-level explanation

**Use `Simd` first.** It is portable, needs no `unsafe` and no proof, and its contracts say what each lane is.

**`core::arch` has Rust's names for what a processor does.** `core::arch::x86_64::_mm256_add_epi32(a, b)` is a function like any other. Its body is `Simd` code and its contract is the same as that code's. So it can be proved, interpreted and run on every target; only its speed depends on the processor.

```rattle
/// Adds 32-bit lanes, and wraps.
#[inline]
pub fn _mm256_add_epi32(a: __m256i, b: __m256i) -> __m256i {
    __m256i::from_i32x8(a.as_i32x8() + b.as_i32x8())
}
```

**An instruction that `Simd` can't say is an `asm fn`.** Its reference is written in Rattle, its machine code is proved to give the same answer, and it is called like any function.

**There is no `asm!`.** The compiler should refuse it with a message that names `asm fn`, and foreign code for what only an operating system or a driver does.

# Reference-level explanation

## `core::arch`

- **Types.** `__m128i`, `__m256i` and their float forms are structs around a `Simd` of bytes or floats, with `Simd::from` both ways. Rust's have 16 or 32 bytes of alignment, and so have these through their field.
- **Functions.** One for each Rust name, in the order in which ported crates need them. Each is one or a few `Simd` operations: arithmetic, logic, comparisons, shifts, shuffles with constant indices, `movemask`, blends, loads and stores.
- **`unsafe`.** Rust makes a function with `#[target_feature]` `unsafe` to call where the feature isn't known to be there. Here x86-64-v3 is assumed of every program, so those of SSE to AVX2, FMA and BMI are safe, except for loads and stores through raw pointers. In Rust, too, such a call is safe in code that enables the feature.
- **No detection.** `is_x86_feature_detected!` answers at build time from the processor that the build assumes. A real check at run time needs `CPUID` in the logic's machine, and isn't part of this note.
- **AVX-512** stays with `asm fn` and `--processor`. A `core::arch` name for it would work, but as code for narrower vectors.

What this can't give is one instruction for each call. O3 picks instructions for the `Simd` code that it sees, so a function that needs three operations may become three instructions. That is a question of speed, and a benchmark should decide which of them deserve better.

## What x86-64 needs

1. **For the names: nothing in the compiler.** The code is a library.
2. **For CRC-32, AES, carryless products and SHA: rows in `logic/assembly`.** Each instruction needs its operation in `Scalar` or `Vector`, its bytes in `Forms` and `Encoding`, its name in `Mnemonics`, and the proof in `compiler/backend/refinement/assembly` that the x86 model does the same. CRC-32 is in x86-64-v3. AES, carryless products and SHA are not, so they also need a new name for `--processor`, as AVX-512 has.
3. **Not a new MIR operation for each.** MIR has two such, `Sha256Rounds` and `Sha256Schedule`. About 50 files name them, among them the semantics, the passes with their proofs, and the interpreter; and no source can reach them. An `asm fn` needs none of that.

An `asm fn` is never inlined, and takes no vector by value. So it suits a kernel over a slice, and not a single instruction. A CRC of a buffer is right; one `_mm_crc32_u64` as a call is slower than it looks, and its documentation has to say so.

## What ARM64 needs

1. **`target_arch` has to say `"aarch64"`** in a build for ARM64, and `target_os` what it is. The expander has to be told the target, and the change must come with a look at each `cfg` in `core`, `os` and `std`, some of which may rest on today's answer.
2. **NEON for the common lane operations.** Both systems' ABIs have the 128-bit registers on every processor, so this needs no option. `EachLane` of an addition, subtraction, logic operation, comparison, minimum, maximum or plain copy, and `Select`, take whole registers where the vector has 16 bytes or more, and stay a lane at a time elsewhere. `v8` to `v15` have halves that a callee must keep, so the first version should use only `v0` to `v7` and `v16` to `v31`, within one statement.
3. **A build error for what it can't do.** Today `emit_vector` emits a trap for an operation that it doesn't have, and a zero for an unknown operation inside `EachLane`. We found no source that reaches either, since `core` makes no such MIR. But a zero is a wrong answer, and it should be an error before anything is built on it.
4. **`core::arch::aarch64`** after that, as a library over `Simd`, like the other.
5. **No `asm fn` yet.** It would need a second machine in `logic/assembly`, with NEON in `arm64-model` and a proof between them. That belongs after the integer backend of #1 has a proof.

## Why not `asm!`

- **Its text has no meaning here.** `asm fn`'s code is a list of instructions that AnTT evaluates. `asm!` takes a string, operands and options that say what the code does to memory, flags and the stack. A proof would need all of that as a contract, and an assembler for the text.
- **It could only be trusted.** Each `asm!` would be an axiom about the machine in the middle of a function, where a foreign function's axiom is at its boundary, has a contract and is listed by the verdict.
- **It has replacements.** A kernel is an `asm fn`. A call to an operating system is in `os::linux`. Anything else can be a foreign function in an unproved build or a verdict with axioms.

If someone needs it for a device driver or a boot loader, that is a use without a proof, and deserves its own note.

## Plan in reviewable steps

| Step | What | New trust | Shown by |
|---|---|---|---|
| First | `core::arch::x86_64`: `__m128i`, `__m256i` and about 30 integer functions of SSE2 to AVX2, in plain Rattle | None | A test of each against a loop over its lanes, in the interpreter and at each level |
| Second | `emit_vector` refuses what it doesn't have, at build time | None | The simd tests on a Mac, and a test for the error |
| Third | `target_arch` and `target_os` follow `--target` | None in a verdict for x86-64 | Tests for each target |
| Fourth | NEON for `EachLane` and `Select` | None: the backend has no theorem | The simd tests, and a benchmark before and after |
| Fifth | CRC-32 in `logic/assembly`, and a proved kernel over a slice | The operation's definition and bytes, which the backend's proof checks against the x86 model | A verdict and a benchmark |
| Later | AES, carryless products and SHA with a `--processor` name; `core::arch::aarch64`; float functions | As the fifth | As the fifth |

The first step is useful by itself: a crate that uses those names compiles. It doesn't make the rows `lang-inline-asm` or `compute-simd` a Yes. We suggest that `compute-simd` keep its No until `Simd` uses vector registers on ARM64 too, and that its reason say so.

# Soundness and the trusted base

- **The first step adds nothing.** Its functions are proved like any library, or are unproved like any code without a contract. A wrong body is a wrong library function, which only its tests can find, and no theorem says otherwise.
- **Contracts belong on them only when proved.** No intrinsic should get an `ensures` as an axiom, even though its vendor's manual states it.
- **`asm fn` keeps its rule.** Its trusted part is what `logic/assembly` says of an instruction and its bytes, and [the threat model](../rattle/docs/THREAT_MODEL_DETAILS.md) says that the backend's proof checks this against the x86 model. A new instruction adds one definition of each kind. A wrong one makes that proof fail, unless the model has the same mistake.
- **A new `--processor` name is an assumption about the machine.** Nothing checks it when the program starts, as for AVX-512 today. The verdict has to print it.
- **ARM64 stays outside.** No theorem covers that backend, and `verdict` prints this. NEON makes the unproved part larger and faster, and not less proved.
- **Changing `target_arch`** decides which code a verdict is about. A verdict for x86-64 sees the same value as before. For ARM64, the verdict is about the MIR that the crate has under the new value, which is also what runs.

# Drawbacks

- `core::arch` functions look like single instructions, and people will expect that speed.
- The list of names is long. We would add them as someone needs them, so a port may stop at a missing one.
- Without `asm!`, some Rust crates can't be ported as they are.

# Alternatives

- **Each intrinsic as a compiler intrinsic or a MIR operation.** It gives one instruction for each call. But the semantics, the passes, both generators and their proofs all have to know each one, as for the two of SHA-256.
- **`asm fn` that is inlined and takes vectors by value.** This would make a proved `_mm_aesenc_si128` worth having. It is the best long-term answer for single instructions. But it changes the convention in `logic/assembly`, the linker's view of such code and its proof, so it needs its own note.
- **`asm!` in unproved builds only.** It is what Rust users know. But it needs an assembler for each processor's text, and code that uses it could never move into the proved subset.
- **Only `Simd`, with no `core::arch`.** It is the least work, and keeps every port waiting on a rewrite.
- **Do nothing.** `Simd` and `asm fn` remain, and ARM64 stays a lane at a time.

# Prior art

- **Rust** has `core::arch` as thin functions over compiler intrinsics, many of them over the same generic `simd_` operations that `std::simd` uses. This note takes that split and stops at the generic half.
- **Rust's `asm!`** is outside what its tools for undefined behavior can check: Miri doesn't run it.
- **Vale and Jasmin** prove assembly against a model of the processor, as `asm fn` does. Both work on whole routines, mostly cryptography.
- **CompCert** takes inline assembly as an external function that is assumed to behave.

# Unresolved questions

To settle here:

- Is `asm!` refused for good, or only until someone brings a use for it?
- Should `core::arch` functions that are safe here be `unsafe` anyway, so that a file compiles unchanged under both compilers? An `unsafe` block around a safe call is at most a warning, which speaks for safe ones.

For the work itself:

- Whether an unproved build could run an `asm fn`'s machine code. It runs the reference today, so a kernel is fast only in a proved program.
- Which 30 functions come first. Those that `memchr`, `hashbrown` and similar crates use are a good guess, and we haven't counted.
- Whether O3's choice of instructions is good enough for `movemask` and byte shuffles.

# Revisions

- 2026-12-22: first draft.
