# ptx-model/antt — The AnTT abstraction

This directory contains an AnTT abstraction of the minimal Lean PTX model
proposed in [#888](https://github.com/openrattleorg/rattle/pull/888). Each
`.antt` file has a Lean counterpart of the same name when that companion model
is present. It is not a general semantic twin: Lean uses `UInt32` and `Float32`,
while this model uses natural numbers. The Lean counterparts are in #888 and
are not yet on `main`; this AnTT project is checked independently and does not
require those files to be present.

## Layout

| File | Mirrors | Contents |
|---|---|---|
| `src/Syntax.antt` | `PTXModel/Syntax.lean` | `Reg`, `Value`, `Regs`, `Instr`, `fround`/`fadd` (binary32 rounding) |
| `src/Memory.antt` | `PTXModel/Memory.lean` | Bounded memory, aligned loads and stores |
| `src/Interp.antt` | `PTXModel/Interp.lean` | `State`, `step`, fuel-bounded `run` |
| `src/VectorAdd.antt` | `PTXModel/VectorAdd.lean` | The vector-add kernel and thread composition |
| `src/Tests.antt` | `PTXModel/Tests.lean` | Checked examples |
| `src/VectorAddProof.antt` | | Sequential vector-add correctness |

## Design notes

- **Float representation**: only non-negative, integer-valued floats are
  represented as `ℕ`. `fadd` implements binary32 rounding for integer addition:
  values below 2^24 are exact; above, the result is rounded to the nearest
  multiple of 2^(floor(log2 n) - 23), with ties to even. Fractional, negative,
  NaN and infinite values, and general IEEE-754 equivalence, are not modeled.
- **32-bit arithmetic abstraction**: Lean's `UInt32` operations wrap modulo
  2^32; AnTT natural-number arithmetic does not. The correspondence assumes
  that counts, indices, addresses and intermediate `u32` results stay below
  2^32. Overflow behavior is not claimed or tested.
- **Self-contained**: the project only mounts `std` and `native` from the
  AnTT library. No external IEEE-754 library dependency.

## Building AnTT

From the `antt/` workspace root:

```sh
cargo build --release -p antt
```

The binary is `target/release/antt` (or `target/release/antt.exe` on Windows).

## Checking

From this directory (`ptx-model/antt/`):

```sh
# Check the whole project (no holes allowed)
antt check src

# Check one file
antt check src/Syntax.antt

# Evaluate the vector-add program declared in VectorAdd.antt
antt nf src/VectorAdd.antt vectorAddCode

# Format a file
antt fmt src/Syntax.antt
```

For a verdict on someone else's text, add `--no-cache`:

```sh
antt check --no-cache src
```

## Windows and standard-library pointers

The `antt-project.json` in this checkout keeps relative mounts: `std` points to
`../../antt/lib` and `native` points to `../../antt/lib/native`. No absolute
mounts are stored in the main project.

A Windows checkout with those pointer files unresolved cannot load `std`:
AnTT attempts to parse the pointer text as AnTT source and reports
`Parse: a dot is part of a qualified name`. Validation therefore requires a
copy or checkout in which those links have been resolved; no absolute mounts
are stored in this project.

## Status of the tests

All five tests in `src/Tests.antt` are proved with `refl` and the public
`unfolding` computation bundles:

- `test-load-unaligned` and `test-store-oob` use `MemoryComputes`;
- `test-binary32-rounding` uses `SyntaxComputes`;
- `test-vector-add` and `test-out-of-bounds` use `SyntaxComputes`,
  `MemoryComputes`, `InterpComputes`, and `VectorAddComputes`, including both
  executions at fuel 32.

With the standard-library links resolved, both `antt check src` and
`antt check --no-cache src` pass with 81 declarations admitted, 0 rejected,
and 0 holes.

## Vector-add correctness

`vector-add-correct` checks the sequential interpreter for every covered
length that fits three contiguous vectors in 32-bit byte addresses. The two
inputs and initial output must have the same length. Each in-range index
must occur in the thread list. The theorem allows zero length, repeated
indices, any order of that list, and threads past the end.

`vector-add-grid-correct` derives coverage for the ordered grid. For length
`n` and a positive block width `w`, the grid has `(n + w - 1) / w` blocks.
It runs all their linear thread indices in ascending order. Length zero
gives an empty thread list. Both theorems use 12 steps of fuel per thread,
including the final halt check.

The model's natural-number addresses never wrap, so the proof holds
without the 32-bit bound. The bound restricts the statement to layouts
the real kernel can address without wrapping.

The expected memory contains the original inputs, their pointwise `fadd`
sums, and the original padding. The claim uses the model's nonnegative,
whole-number floats and its natural-number arithmetic. It concerns the
included vector-add program and the sequential interpreter.

## Native computation and semantic limits

The project enables the `nat` native extension. Arithmetic in the `refl`
examples is therefore accepted under the trust assumption of that native
extension; these are checked proof terms, not independent kernel proofs of the
native arithmetic operations.

Two small semantic details are also explicit: a missing register reads as
`u32 0` rather than failing, and `fuel` is a recursion budget rather than an
instruction count (a lone `ret` needs fuel 2 to return a halted state). The
fuel bound is an interpretability device, not a Rattle threat-model assumption
or a PTX hardware guarantee.

## Scope and soundness

This is a small executable reading of a PTX-like subset, not a complete PTX
ISA, concurrent memory model, or general semantic twin of the Lean model. The
vendor PTX compiler, CUDA driver and GPU remain trusted. Hardware execution of
the companion example is tracked in
[#883](https://github.com/openrattleorg/rattle/pull/883); this AnTT abstraction
does not claim equivalence with the Lean model or with a real GPU by itself.
