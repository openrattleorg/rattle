# ptx-model/antt — The AnTT abstraction

This directory contains an AnTT abstraction of the minimal Lean PTX model
proposed in [#888](https://github.com/openrattleorg/rattle/pull/888). The Lean
model in [`PTXModel/`](../PTXModel) uses `UInt32` and `Float32`. This AnTT
project uses natural numbers and is checked independently.

## Layout

| File | Mirrors | Contents |
|---|---|---|
| `src/Syntax.antt` | `PTXModel/Syntax.lean` | `Reg`, `Value`, `Regs`, `Instr`, `fround`/`fadd` (binary32 rounding) |
| `src/Memory.antt` | `PTXModel/Memory.lean` | Bounded memory, aligned loads and stores |
| `src/Interp.antt` | `PTXModel/Interp.lean` | `State`, `step`, fuel-bounded `run` |
| `src/VectorAdd.antt` | `PTXModel/VectorAdd.lean` | The vector-add kernel and thread composition |
| `src/Tests.antt` | `PTXModel/Tests.lean` | Checked examples |
| `src/VectorAddProof.antt` | | Sequential vector-add correctness |
| `src/Interleaving.antt` | | Shared memory, thread turns and access logs |
| `src/InterleavingExamples.antt` | | Checked interleavings and a repeated-index conflict |
| `src/VectorAddProof/Interleaved.antt` | | Correctness, completion and conflict freedom under interleaved turns |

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

## AnTT executable

Put an installed `antt` executable on `PATH` before running the checks.
Use an executable that supports this checkout's AnTT library and `nat`
extension.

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
`antt check --no-cache src` pass with 150 declarations admitted, 0 rejected,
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

## Vector add under interleaved turns

`vector-add-grid-every-order` uses the ordered grid with a ceiling-rounded
block count. It proves that every valid schedule runs without a failed turn
or conflicting memory accesses. When all threads halt, the output holds the
pointwise sums and the inputs and padding are unchanged. The three arrays
lie one after another from address 0 and addresses never wrap. No other
placement is covered.

`vector-add-enough-turns` proves that every valid schedule with at least
11 turns for each thread position finishes. The input and output arrays
must have equal lengths. Completion needs no address bounds or index
coverage. An in-range thread needs 11
turns and a thread past the end needs seven. Later turns of a halted
thread leave it halted. `vector-add-enough-turns-result` gives the pointwise
sums when the usual address and coverage hypotheses hold. `SequentialFinishes`
states that some schedule finishes and agrees with the sequential run.
Its proof builds the schedule by finishing one thread at a time.

Each instruction is indivisible, and all threads see each write at once.
PTX's weaker memory ordering needs a separate proof. The AnTT theorems apply
to the vector-add program in this model. The Lean proof for the saved
`emit_ptx` text requires at least 45 turns for each thread in the launch
grid. The turns can arrive in any order. It proves the result, not the
absence of conflicts. See
[EmittedVectorAddProof.lean](../PTXModel/EmittedVectorAddProof.lean).

The separate emitted AnTT project proves completion and the output sums
for the saved vector-add instructions when each grid thread gets at least
45 turns. Inactive threads return after 23 turns. The proof uses interleaved
instructions with immediate store visibility. [Emitted vector add](EMITTED.md)

## Checking an elementwise listing

`ElementwiseCheck.check` takes decoded instructions and an ABI declaring the
pointer slots, the length slot and the size of the private frame. It follows
the two forward paths from the unsigned index guard. Later guards that repeat
this comparison take the same side, and every read comes before the store.
It recognizes the flat
grid index and addresses of the form base plus four times that index. The
certificate records the input slots in load order, the output slot, its
stored expression and program counter, and both path lengths including `ret`.

`check-sound` gives a one-thread replay for either outcome of the guard. Each
step is an action of the existing interpreter. The replay evaluates loads and
the stored expression against a supplied snapshot of memory.
`ElementwiseVectorAdd.vector-add-accepted` computes the certificate for the
saved vector-add listing, with 45 active turns and 23 inactive turns.

`trace-shape` gives the reads, stores and turn counts of the two replays.
`ElementwiseLaunch` connects the guard and addresses to the existing
one-dimensional grid arithmetic and runs the decoded code with a supplied ABI.

`vector_add_again` is a hand-written PTX fixture for the accompanying Rattle
source. It stores `(a[i] + b[i]) + a[i]` with 22 active turns and 12 inactive
turns. The emitter inserts `mov.f32` for that source, which is outside this
AnTT subset. Lean's listing guards compare decoded instructions, parameter
types and private frame size with the two saved AnTT listings.

From `emitted/`, run `antt check --no-cache src/ElementwiseExamples.antt`
for the second listing, an equivalent recomputation of the store index, a
store into an input array, and the seven refused listings. The examples reject a lane-only store index,
a reversed guard, repeated or pre-guard stores, an uninitialized register,
a backward branch and a read after the store.

`schedules` proves that every finite in-grid schedule runs without failed
turns or conflicting accesses, records each output write once at most and
preserves cells outside the launched output. It requires at most 2³² threads,
a 32-bit length and aligned and mapped cells. No thread may write a cell that
another thread reads, so an output array is one of the inputs or shares no
cell with them. Input buffers may coincide. `schedules-no-wrap` also requires
each accessed buffer's cells to fit in the 64-bit address space.

`schedules-by-path` ensures that all threads return if each gets at least its
own path's certified turn count. The larger of the two counts suffices for
every thread. Once all threads return, launched indices below the length hold
the certified expression on the initial inputs. `full-coverage` gives the
result at every index below the length when the grid covers the whole length.

`ElementwiseVectorAdd.antt` specializes the shared schedule proof for the
original modular-address statements. The public theorems in
`EmittedVectorAddProof.antt` call those specializations. The
`vector_add_again` examples check a paused thread with a common input buffer,
an untouched sentinel and an overlap ruled out by `Separate`.

`ElementwiseSaxpy.antt` does the same for the saved `saxpy`, which reads
`y[i]` and then writes `a * x[i] + y[i]` over it. `saxpy-every-order` allows
`x` and `y` to be one array or to share no cell, and 50 turns for each thread
suffice. Its last example shifts `y` by one cell, where the result depends on
the order. The two float operations and `a` come from `Floats`, and the
theorem holds for any choice of them. How `mul.rn.f32` and `add.rn.f32` round
is not part of it.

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
