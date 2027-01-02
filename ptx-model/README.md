# ptx-model

A deliberately small Lean model for a PTX-like f32 vector-add kernel. It is an
executable model and a set of checked examples, not a complete PTX ISA model.

## Included subset

- global f32 loads and stores with 4-byte alignment and bounds checks;
- f32 addition and unsigned 32-bit address arithmetic with `UInt32` wrapping;
- an unsigned comparison and a conditional branch;
- private registers, a program counter, and a finite shared global memory;
- sequential execution of threads with fuel-bounded interpretation;
- 1D grid/block launch structures, overflow-free launch validation and ceiling division matching RFC #74 (`PTXModel/Grid.lean`);
- traced sequential grid execution (`runGridTraced`) and data-race / bounds checking (`PTXModel/RaceCheck.lean`);
- an executable co-simulation driver (`ptx-cosim` in `PTXModel/Main.lean`) and Python CUDA Driver API harness (`cosim/run_cosim.py`);
- a CTA-level model (`PTXModel/Barrier.lean`, checked tests in `PTXModel/BarrierTests.lean`) with `.shared` and `.global` address spaces (`MemSpace`), explicit `AtomMem` (`List UInt32`) atomic counter cells, phase-locked `bar.sync` execution (`runCtaPhased`), barrier-divergence detection (early `ret` vs `bar.sync`, mismatched barrier IDs), phase-scoped data-race detection (`checkPhaseRaceFree`, with pure proofs `ctaConflicts_symm` and `ctaConflicts_irrefl`), scoped atomics on 32-bit integers (`cta` | `gpu` | `sys`) and launches of several CTAs (`runCtas`) that check whether the scopes fit, and generic power-of-two tree reduction (`reduceSumCtaCode`).

The vector-add example stores three contiguous vectors in one memory allocation.
The tests check the result, out-of-bounds threads, sentinel cells beyond `count`,
invalid and overflowing launch configurations, invalid addresses, binary32
rounding, signed zeros, synthetic traces, and a deliberately racy kernel.
The CTA barrier/atomic tests check 1-, 4-, and 8-thread `.shared` tree
reductions, divergent barrier exit, mismatched barrier IDs, missing-barrier
shared-memory races (uniform barriers with a phase-0 race), CTA-scoped
`atom.add.u32`, mixed atomic/non-atomic conflicts, cross-space and cross-phase
isolation, `shr.u32` shifts `>= 32`, `-0.0` preservation, and binary32
tree-reduction order (`2^24 + 1`).

## Warp votes and shuffles

The CTA interpreter groups consecutive threads into 32-lane warps. A final
partial warp participates with just its launched lanes. Each operation uses
the full member mask and requires all non-exited lanes of that warp to meet
at the same instruction. A vote or shuffle does not end a memory race-check
phase. Only `bar.sync` does.

- `.vote .all dst src` and `.vote .any dst src` model
  [vote.sync](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#parallel-synchronization-and-communication-instructions-vote-sync).
  They write the same Boolean to every live lane. A lane that returned
  earlier contributes nothing and receives no result.
- `.shfl mode dst src b c` models
  [shfl.sync.b32](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#data-movement-and-conversion-instructions-shfl-sync)
  with immediate offset/index `b` and packed segment mask and clamp `c`.
  Modes are `.up`, `.down`, `.bfly`, and `.idx`. A clamped lane reads its
  own original register. Reading an absent or exited lane is undefined in
  PTX, so the model traps. Exiting never renumbers the remaining lanes.

See `PTXModel/BarrierTests.lean` for executable examples. Partial member
masks, predicated execution, and the optional shuffle predicate output are
outside this subset.

## Build and check

From this directory, with Lean 4.33.1 installed through elan:

```sh
elan toolchain install leanprover/lean4:v4.33.1
elan run leanprover/lean4:v4.33.1 lake build
elan run leanprover/lean4:v4.33.1 lake build PTXModel
elan run leanprover/lean4:v4.33.1 lake exe ptx-cosim --self-test
elan run leanprover/lean4:v4.33.1 lake exe ptx-cosim --reduce 4 3f800000,40000000,40400000,40800000
```

`lakefile.lean` (owned by `@noler-projects` in `.github/CODEOWNERS`) adds the
`ptx-cosim` executable target rooted at `PTXModel.Main` and sets `PTXModel`'s
`globs` to `#[.one `PTXModel]` so `lake build PTXModel` stays library-clean.
No `lakefile.lean` changes are needed to add `Barrier.lean` and
`BarrierTests.lean` because both are imported by `PTXModel.lean`.

## Atomic operations

On a 32-bit integer cell the CTA model has `atom.add.u32`, `atom.exch.b32`, `atom.min` and `atom.max` for `.u32` and
`.s32`, `atom.and.b32`, `atom.or.b32`, `atom.xor.b32` (`CtaInstr.atomU32`) and `atom.cas.b32` (`CtaInstr.atomCasU32`).
Each gives back what the cell held before. An operation of 64 bits or on floats is not modeled.

`AtomOp.apply_right_comm` proves that the order of two threads does not change what they leave in a cell, for each of
them but `exch`. The proof says nothing about compare-and-exchange, nor about the values that the threads get back: both
depend on the order, and the model runs one order only.

## Scopes of atomics

An atomic names the threads that it is atomic for: `cta` the threads of its own CTA, `gpu` those of its device, `sys` all.
Two atomics on one cell are free of a race only if **both** scopes include the other thread. That is the rule for
"morally strong" operations of the
[PTX memory consistency model](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#memory-consistency-model).

| Four CTAs add to one global counter | Verdict of `checkPhaseRaceFree` |
|---|---|
| all with `gpu` or `sys` scope | free of a race |
| all with `cta` scope | a race between two CTAs |
| CTA 0 with `cta`, the others with `gpu` | a race: one side does not include the other |

Inside one CTA every scope fits (`ctaConflicts_same_cta`). `bar.sync` orders the threads of one CTA only, so between two
CTAs the phases do not count, and `.shared` memory is never common to two CTAs.

## Hardware co-simulation (#22, #297)

GPU compute in Rattle is a research item at assurance level **A1**: the vendor's
PTX compiler (`ptxas` / driver JIT), CUDA driver, firmware, and GPU hardware are
trusted. `cosim/run_cosim.py` uses only the Python standard library (`ctypes`
against `nvcuda.dll` on Windows or `libcuda.so.1` on Linux) and compares every
output 32-bit IEEE-754 word bit-for-bit between `ptx-cosim` and the GPU:

- `vector_add` (8 cases): checks `race_free == true`, `oob_writes == 0`, and untouched sentinel padding.
- `reduce_sum` (9 cases, `.shared` + `bar.sync 0` tree reduction): checks `uniform == true`, `race_free == true`, exact phase count (`log2(blockX) + 2`), and bit-exact IEEE-754 output matching the tree order `s[tid] += s[tid + stride]`.

```sh
# CPU-only CI check (no GPU required)
python cosim/run_cosim.py --lean-only

# Require a live CUDA GPU (skips with exit 0 if --require-gpu is omitted)
python cosim/run_cosim.py --require-gpu
```

### Tested hardware output

On **NVIDIA GeForce RTX 5070** (`sm_120`, driver API version `13040`, `ptxas`
V13.3.33):

- `lake exe ptx-cosim --self-test`: `{"ok":true,"self_test":"passed"}` (covers `vector_add` multi-block, `count=0`, `2^24 + 1`, racy store, hex codec, plus CTA reduction, divergent barrier, mismatched barrier ID, missing-barrier race, scoped `atom.add.u32`, and mixed atomic/non-atomic conflict).
- `lake exe ptx-cosim --reduce 4 3f800000,40000000,40400000,40800000`: `{"ok":true,"uniform":true,"race_free":true,"phases":4,"out":"41200000"}`
- `python -B cosim/run_cosim.py --lean-only`: `lean-only PASSED (17/17 cases: 8 vector_add + 9 reduce)`
- `python -B cosim/run_cosim.py --require-gpu`:
  - `ptxas` note: CUDA 13.3 removed offline `-arch sm_70`, so PTX 8.0 / `.target sm_70` is validated offline with `-arch sm_120` and JIT-loaded directly by the driver.
  - `vector_add`: PTX 8.0 / `.target sm_70` (`-arch sm_120`, 5712 bytes) and PTX 9.0 / `.target sm_120` (5712 bytes).
  - `reduce_sum`: PTX 8.0 / `.target sm_70` (`-arch sm_120`, 6296 bytes) and PTX 9.0 / `.target sm_120` (6296 bytes).
  - `PASSED: 17 cases (8 vector_add + 9 reduce) x 2 PTX target(s) = 34/34 bit-exact matches (Lean <-> NVIDIA GeForce RTX 5070)`
  - `vector_add` matrix (8 cases): `count=0` (`1x4`, sentinel-only), `count=1` (`1x32`), `count=3` (`1x4`, PR #888), `count=5` (`2x4` with sentinels), `count=7` (`2x4`), `count=33` (`2x32`), `count=300` (`2x256`, matching PR #883), and 15 IEEE-754 binary32 edge pairs (`2^24 + 1`, ties-to-even `2^24 + 2` / `+ 3`, negatives, cancellation to `+0.0`, `-0.0 + -0.0`, `-0.0 + +0.0`, `0.1f + 0.2f`, subnormal preservation/carry, and `±inf + 1`).
  - `reduce_sum` matrix (9 cases): `blockX=4` integers (`0x41200000`), negatives (`0xc0300000`), all `-0.0` (`0x80000000`), fractional `0.1f + 0.2f` (`0x3e99999a`), tree-order `2^24 + 1` (`0x4b800001`), `blockX=8` mixed rounding (`0x4b800001`), `blockX=8` `-0.0` + subnormal preservation (`0x00000004`), `blockX=32` integers 1..32 (`0x44040000`), and `blockX=32` edge mix (`0x4b800001`).

## The PTX that `emit_ptx` writes

The models above are of kernels written by hand. `emitted/vector_add.ptx` is what `emit_ptx` (#297) wrote for the
`vector_add` of `rattle/tests/ptx/kernels/lib.rt`, and the theorem `vector_add` of `PTXModel/EmittedVectorAddProof.lean`
is about that text:

> For every memory and every launch whose three arrays start at multiples of 4 and whose result is apart from its
> inputs, and for every order of the threads' instructions that gives each thread 45 turns or more: nothing but the
> three arrays is touched, every thread returns, the result has `a[i] + b[i]` at each `i` below `n` that the grid
> covers, and no cell outside the result changes.

- `PTXModel/Emitted.lean` has the instructions of that file, what each does to one thread, and a reader of the text.
- `PTXModel/EmittedVectorAdd.lean` has the kernel's instructions, the size of its `values` and the types of its
  parameters, each with a `#guard` that it is what the reader gets from the file.
- `PTXModel/EmittedVectorAddTests.lean` runs a small launch in the model.

`emitted/saxpy.ptx` is what it wrote for `saxpy`, which reads the number it then writes, so doing an item twice would
give another result. The theorem `saxpy` of `PTXModel/EmittedSaxpyProof.lean`:

> For every memory and every launch of at most 2³² threads, on arrays `x` and `y` that start at multiples of 4 and are
> the same or share no cell, and for every order of the threads' instructions that gives each thread 50 turns or more:
> nothing but the two arrays is touched, every thread returns, `y[i]` becomes `a * x[i] + y[i]` at each `i` below `n`
> that the grid covers, and no other cell changes.

`PTXModel/Elementwise.lean` has what does not depend on the kernel: a kernel whose thread `i` reads at `i` and writes
one number at `i` only has to show what one thread does alone, and `Elementwise.runs` says what the launch does under
every interleaving. `EmittedSaxpy.lean` and `EmittedSaxpyTests.lean` are as for `vector_add`.

Neither kernel has a data race. `PTXModel/EmittedRaceProof.lean` has a theorem for each, `vector_add_no_conflicts` and
`saxpy_no_conflicts`:

> For every launch as above of at most 2³² threads, and for every order of the threads' instructions, finished or not: no
> turn fails, and no two threads touch the same byte when one of them writes it.

`EmittedAccessTrace.lean` says what counts as a conflict and records the loads and stores of a run without changing the
run. `EmittedConflictTests.lean` and `EmittedRaceTests.lean` have examples of both.

The proof for `emitted/matmul.ptx` covers launches of at most 2³² blocks of at most 2³² threads, packed row-major
matrices with inner dimension three, aligned and valid buffers within the 64-bit address space, an output disjoint from
both inputs, and right-hand and output indices that fit the kernel's 32-bit arithmetic.
Any covering launch whose schedule gives its threads enough turns returns every thread, writes each dot product in the
modeled `Float32` operation order, and preserves the inputs and all other memory.
Every finite instruction order of such a launch is free of conflicting global accesses in the model, whose arithmetic result carries
no separate rounding claim or GPU hardware guarantee.

`emitted/matmul_any.ptx` multiplies matrices of any inner size, with fewer threads than columns if need be. The theorem
`matmul_any` of `PTXModel/EmittedMatmulAnyThread.lean` says of it:

> Under `Fits`, every finite schedule runs without a failed turn, preserves all cells outside the output, and has no
> conflicting accesses to the same byte by different threads. Once every thread has had its required number of turns,
> every thread has returned and each output cell holds its left-to-right FP32 dot product. An empty dot product yields
> positive zero.

`Fits` in `EmittedMatmulAnyMemory.lean` requires a covering grid, a positive block width, and 32-bit bounds on
indices, cell counts and the column stride increment. It also requires aligned, valid buffers within the 64-bit
address space and an output disjoint from the inputs. `EmittedMatmulAnyTests.lean` covers three rectangular launches,
including one with an empty inner dimension.

### Kernels whose threads work together

`emitted/group.ptx` has nine kernels of `rattle/tests/ptx/kernels/lib.rt` as `emit_ptx` wrote them, cut out of the
module with its first lines: `block_sums` adds up each block's numbers in shared memory with `bar.sync`, `atomics_u32`
has every thread change the same six cells, and `exchanges_u32` counts with compare-and-exchange and passes numbers on
with exchange. The last two are there for `i32`, `u64` and `i64` too. `PTXModel/EmittedGroup.lean` reads such a text
and runs it. The threads of all blocks take turns of a chosen length, from either end, and a launch with a data race is
refused, by the rules of `Barrier.lean`. `PTXModel/EmittedGroupTests.lean` compares the results with plain sums and
folds, and has launches that must be refused: a missing barrier, a load and a store in place of an atomic operation,
and too little shared memory.

`block_sums` has a theorem too, of the same name in `PTXModel/EmittedBlockSumsProof.lean`:

> For every memory, every launch whose blocks have a power of two of threads and whose two arrays start at multiples of
> 4, end below 4 GiB and are apart, and every order of the threads' instructions that the barriers allow: no thread
> faults, the launch is never stuck and ends after a bounded number of steps, no two accesses are a data race, and once
> every thread has returned the result has the sum of each block's numbers, wrapping, and no other cell has changed.

`PTXModel/EmittedGroupSteps.lean` says which orders those are: any thread that neither waits nor has returned may do its
next instruction, and a block goes on when all its threads wait at one barrier. What an instruction does and what a data
race is are those of the runs. `PTXModel/EmittedBlockSums.lean` has the kernel's instructions, with a `#guard` that they
are what the reader gets from the file. The theorem is about these steps, not about the program that does the runs.

In `exchanges_u32` each thread with a number below `n` adds one to a counter with compare-and-exchange, in a loop until it succeeds, and then
exchanges its number, from 1, with what `last` holds and keeps that. The theorem `exchanges` of
`PTXModel/EmittedExchangesProof.lean`:

> For every memory, every launch of at most 2³² threads whose two cells and array start at multiples of 4, end below
> 4 GiB and are apart, and every order of the threads' instructions: no thread faults, the launch ends after a bounded
> number of steps, and no two accesses are a data race. Once every thread has returned, the counter is higher by the
> number of threads that count, wrapping. These threads have an order in which each has kept the number of the one before
> it, the first what `last` held at the start, and `last` holds the number of the final one. No other cell has changed.

No order has to be a fair one for the loop to end. A thread's first try takes the counter to be 0, so it may fail for
that alone. A later one fails only if another thread has counted since the last look, and each counts once.

`emitted/reductions.ptx` has eight more from the same place. They bring a whole array to one number: `sum_u32`,
`sum_f32`, and `least_…` and `greatest_…` for `u32`, `i32` and `f32`. Each works like `block_sums` for an array of any
length when the block size is a power of two. At other block sizes the halving loop can omit values. A block size of
one works for a single launch, but reducing multiple values takes blocks of at least two threads to make progress.
The tests launch again on the blocks' results until one is left, including for partial blocks and empty inputs.

The tests check that a float sum does not depend on the threads' turns. PTX leaves open which NaN an addition gives.
Float minimum and maximum use `setp`, whose ordered comparisons are false on NaNs and whose unordered `neu`
comparison is true on NaNs. PTX leaves the operand selection to this instruction sequence. These kernels copy the
right operand when both are NaNs and keep the selected operand's bits, including for signaling NaNs.

For the counted integer reductions, `EmittedBlockSumsProof.lean` states that in the interleaving model every
maximal schedule for a covering grid of power-of-two blocks finishes without a race, reduces each block's slice,
and preserves the input and other global cells under the stated buffer and index bounds. Repeating with the
tests' block count and feeding back each completed launch's outputs gives the whole-array reduction, including
the operation's identity for an empty input. This covers signed and unsigned minimum, maximum, and wrapping
sum. The stack uses the `sum_u32` entry for both integer sums. Each covered entry has an instruction check
against `emitted/reductions.ptx`. The float reductions have runs, not theorems.

The model is stricter than PTX in two places. A thread that ends while
others of its block wait at a barrier is an error, and so is reading shared memory that no thread of the block wrote.
It is also simpler: memory has one order for all threads, so it can't judge a kernel that uses an atomic operation to
tell another thread that other cells are ready. An atomic operation without a scope in its name has the scope `.gpu`,
as the PTX manual says. Two atomic operations of which one has 32 bits and the other 64 are a data race when they have
a byte in common: PTX lets them fit only when they overlap completely.

`lake` doesn't watch the `.ptx` file, so build from clean after changing it. Nothing yet checks that the files are still
what `emit_ptx` writes: those kernels are not on `main`.

What the theorems do not say:

- Each is about its file, not about `emit_ptx`: another kernel, or another output for this one, needs its own proof.
- What each instruction does is written by hand. `add.rn.f32` and `mul.rn.f32` are taken to be Lean's addition and
  multiplication of `Float32`.
- Memory is one cell of 4 bytes after another, and one instruction happens at a time. PTX's weaker order of memory is
  not modeled. In `vector_add` and `saxpy` no thread reads a cell that another writes. In `block_sums` a barrier is
  always between the two, and is taken to make every write before it visible after it. In `exchanges_u32` threads share
  two cells, both used by atomic operations alone, and nothing is concluded from one cell about another.
- The addresses of a thread's own memory are taken to be apart from every global address.
- `ptxas`, the driver, the firmware and the GPU are trusted, as above.

### Run a saved entry on the CPU

```sh
lake exe ptx-cosim --emitted emitted/vector_add.ptx vector_add 2 2 500 \
  u64:256,u64:512,u64:768,u32:3 \
  256:3f800000,40000000,40400000 512:41200000,41a00000,41f00000 768:0,0,0,bf800000
```

After the file and entry name, give the 1D block count, threads per block,
total instruction budget and ordered comma-separated ABI arguments. Unsigned
arguments and buffer bases use decimal byte addresses or scalar values.
`f32` arguments and buffer cells use hexadecimal binary32 words. Use `-` for
an empty argument list or an empty buffer's cells. Each buffer is a view of
one global memory. Overlapping views must supply identical initial bits for
their shared cells and both show any writes to those cells.

The reader accepts a single `emit_ptx`-formatted PTX 8.0 entry for
`sm_70` with 64-bit addresses and the instruction subset in
`PTXModel/Emitted.lean`. An entry name can itself contain `_param_` or end
in `_param`. For example, entry `vector_param` declares `vector_param_param_0`.
Each parameter load must name a parameter declared for that entry, with
the matching type and a canonical decimal index in its `_param_<index>` suffix.
Global accesses are ordinary aligned four-byte
loads and stores. The limits are 1024 threads per block, 4096 threads
total and 100000 instructions per launch. Each refusal exits nonzero.
A race refusal names the byte address, both `(block,thread)` pairs and their
operations. Success prints “this launch of this kernel showed no race in the
model”, the number of recorded global accesses and the final buffer words
in argument order. The example's final output buffer contains 11, 22, 33
and the untouched sentinel −1.

The model runs the threads one after another, each to its `ret`, and records
every global access. One such run is enough: in this subset a loaded float
reaches neither an address nor a branch condition, so another order of the
threads makes the same accesses. A race is two threads at one cell with at
least one write. The reader refuses every other instruction, barriers and
atomics among them.

The verdict is about this launch, with these arguments, in this model. It says
nothing about other sizes or addresses. The model starts every register at
zero, which a GPU does not promise: a kernel that reads a register before
writing it can behave differently there.

### Run freshly compiled entries on the CPU

Build `ptx-cosim` with `lake build ptx-cosim` and have matching `rattle` and
`emit_ptx` executables ready. From this directory, run:

```sh
python3 -B cosim/fresh_emitted.py --rattle /path/to/rattle --emit-ptx /path/to/emit_ptx
```

The driver compiles two Rattle sources in a temporary directory and submits
each generated PTX module unchanged to `ptx-cosim --emitted`. The model expects
the emitter's `vector_add_param_0` through `vector_add_param_3` names, in order,
with types `u64`, `u64`, `u64` and `u32`. The command passes when the correct
kernel returns 11, 22 and 33 with the sentinel intact and the racy kernel is
refused with both writers identified. The planted store uses the lane's index
within its block, so threads `(0,0)` and `(1,0)` both write the first output
cell. Run with `clean` or `race` to get the model's exit status for just that
launch. `--core` and `--model` can point to a different copy of the core source
or the built model.

Each run covers two blocks of two threads, a count of three and the buffers
supplied by the driver. The model refuses unsupported instructions and ABI
mismatches. Neither refusal counts as a race. The check covers the NVIDIA
Rattle-to-PTX step of `compute-race-check` for these launches. The checklist
still calls for the corresponding emission and model checks for other GPU
vendors. Device execution and other launch dimensions are outside this check.

### Run a freshly compiled matrix product on the CPU

The reference is a program of [openrattleorg/stack](https://github.com/openrattleorg/stack):
clone it into the folder `stack/` of this repository. From the repository root, build
the reference with it and `ptx-cosim` with Lean. Use matching `rattle` and `emit_ptx` executables.

```sh
STACK_OUT="$PWD/out" STACK_PROGRAMS=$'gpu_matmul_reference\tgpu-core/src/shapes/matmul_fixture.rt' \
  bash stack/test.sh gpu-core
(cd ptx-model && lake build ptx-cosim)
python3 -B ptx-model/cosim/fresh_emitted.py matmul --reference out/asked/gpu_matmul_reference \
  --rattle /path/to/rattle --emit-ptx /path/to/emit_ptx
python3 -B ptx-model/cosim/fresh_emitted.py matmul_any --rattle /path/to/rattle --emit-ptx /path/to/emit_ptx
```

One block selects an output row and one lane selects a column. Each active
thread writes a three-term FP32 dot product. Both rectangular launches use
`GemmShape` and the shape tests' FP64 reference. The driver compares every
output word, both input buffers, the output sentinel and the global access
count. A swapped store index must produce a distinct transpose. An overlapping
store must identify both writers, and a short output buffer must identify the
first unmapped address. A physical NVIDIA run is pending.

The `matmul_any` command uses its own FP32 reference fixtures for inner sizes
zero, one and five, including a 1,025-column product on 256 lanes. It checks
the same three faults as `matmul`.

## Limits

The companion AnTT abstraction is in `antt/` (#915). It uses natural numbers,
so it does not reproduce `UInt32` overflow or the full `Float32` value set and
is not a general semantic twin.

`PTXModel/Barrier.lean` is a lockstep, phase-locked CTA model rather than the
full axiomatic PTX weak memory-consistency model (Lustig et al.):

- In each round, threads run in `tid` order up to the next collective or return. The model does not enumerate all concurrent interleavings, weak reorderings, or fence/acquire-release visibility edges.
- Two atomic accesses to one cell are free of a race when the scope of each includes the thread of the other (`atomicsFit`). `cluster` scope, proxies, fences and acquire/release order are not modeled. So two CTAs that are ordered only by a fence or by acquire/release are reported as a race, and a race through different proxies is not found.
- `runCtas` runs the CTAs of one device one after another. The check takes no order between them for granted, but it only sees the accesses of that one run: another order could take another branch. Two devices can be compared in a written trace, not launched.
- `runCtas` refuses a kernel with an atomic on `.shared` memory, because `atomMem` is one memory for the whole launch.
- `atomMem` (`List UInt32`) is stored separately from `globalMem`/`sharedMem` (`List Float32`) so integer atomic counters and exact binary32 cells do not alias silently; non-atomic vs atomic conflicts are still caught when `space` and `address` match in the same phase.
- Warp ballots, independent thread scheduling and inter-CTA barriers are not modeled.
- NaN payload bits are intentionally omitted from the cross-hardware bit-exact matrix.
- `cosim/run_cosim.py` tests self-contained `vector_add` and `reduce_sum` PTX kernels through the CUDA driver API; it does not prove the vendor compiler, driver, firmware, or GPU.
- `phaseFuel` bounds each thread's run to a collective or return. Each round
  of warp operations also consumes a `maxPhases` iteration without advancing
  the CTA phase counter. These budgets bound the interpreter only.
