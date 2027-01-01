# Emitted vector add

The launcher must set the y and z dimensions of both grid and block to 1
and launch at most 2³² threads. The kernel reads only x coordinates and its
index arithmetic wraps at 32 bits. The saved-kernel examples exhibit collisions
when the thread count exceeds 2³² and illustrate why equal x coordinates in
different rows would collide.

For a 32-bit length, aligned bases, valid cells and output disjoint from
both inputs, the theorem proves that no turn fails in any finite sequence
of turns within the grid. Different threads cannot access the same cell
if either access is a write. When all threads return, each launched index
below the length has its sum and nothing outside those output cells changes.

`emitted-vector-add-finishes` proves that a schedule giving each thread at
least 45 turns makes every thread return. Under that bound it gives the
output sums directly. An active thread executes all 45 instructions including
`ret`. An inactive thread takes the bounds branch on its 22nd turn and
executes `ret` on its 23rd. The shared schedule proof uses these certified
path lengths to bound each thread's remaining instructions. Extra turns
after `ret` leave the count at zero.
The examples check 44 and 45 turns for an active thread and 22 and 23 for an
inactive one. The theorem concerns interleaved turns with immediate store
visibility.

`emitted/src/Emitted.antt` interprets the instruction forms in the saved `vector_add.ptx`. The table compares its interpreter with `PTXModel/Emitted.lean` at the base of this branch. Section numbers refer to the [PTX ISA 8.0 manual](https://docs.nvidia.com/cuda/archive/12.0.0/parallel-thread-execution/index.html).

| Form | PTX ISA | Comparison with Lean |
| --- | --- | --- |
| `ldParam64` | 5.1.6, 9.7.8.8 | Same numbered parameter load. The AnTT ABI supplies a natural number and takes its remainder modulo 2⁶⁴. The Lean ABI supplies a `BitVec 64`. |
| `ldParam32` | 5.1.6, 9.7.8.8 | Same numbered parameter load with the corresponding 32-bit representation. |
| `movValues` | 9.7.8.3 | Same tagged local address at byte offset zero. |
| `cvtaLocal` | 9.7.8.17 | AnTT preserves the local tag and refuses numeric inputs. Lean copies either representation. The saved instruction always follows a move of the local symbol. |
| `st64` | 9.7.8.11 | Same store from a numerical wide register into an aligned, wholly contained cell of the thread's `values`. Wrong tags and offsets fail. |
| `ld64` | 9.7.8.8 | Same aligned private-cell load into a numerical wide register. Wrong tags and offsets fail. |
| `add64` | 9.7.1.1 | Same modulo-2⁶⁴ addition for numerical addresses, and offset addition without wrap for tagged local addresses. Both refuse a tagged right operand. |
| `add64Imm` | 9.7.1.1 | Same 64-bit immediate conversion and the same two address addition cases. |
| `mulLo64Imm` | 9.7.1.3 | Same low 64 bits of an unsigned product with a 64-bit immediate. Both refuse a local address as an operand. |
| `cvtU64U32` | 9.7.8.18 | Same zero extension. AnTT copies the natural value of the canonical 32-bit register. Lean uses `setWidth 64`. |
| `movSpecial` | 9.7.8.3, 10.1, 10.2, 10.6 | Same x coordinates and width. AnTT converts them to words on the move. Lean converts them when supplying the environment. |
| `mulLo32` | 9.7.1.3 | Same low 32 bits of an unsigned product, using remainder in AnTT. |
| `add32` | 9.7.1.1 | Same low 32 bits of a sum, using remainder in AnTT. |
| `setpLt32` | 9.7.5.2 | Same unsigned comparison into a predicate register. AnTT compares the natural values of the words. |
| `braUnless` | 9.7.11.2, 9.7.11.3 | Same branch to a numerical instruction position when the predicate is false. |
| `ldF32` | 9.7.8.8 | Same numerical address and continuation, which receives an arbitrary value of float type `F`. Both refuse the local address tag. |
| `addF32` | 9.7.3.3 | AnTT uses the supplied `F → F → F` operation. Lean uses its built-in `Float32` addition. |
| `stF32` | 9.7.8.11 | Same numerical address, float operand and next state. Both refuse the local address tag. |
| `ret` | 9.7.11.6 | Same advance of the counter and halt of the entry thread. Later turns produce no accesses. |

### Approximation at the PTX boundary

The theorem works for any float type and a supplied addition. Applying
it to PTX uses the device's `add.rn.f32` with its treatment of signed zero,
subnormals and NaNs. The models give initial values to registers and local
cells. The saved instruction list writes each register before using it and
spills all three pointers before reloading them, so those initial values
never affect kernel results.

The numeric form of a wide register represents global addresses in the
model. Real PTX also has address windows for other state spaces. The modeled
launch supplies global buffers outside those windows. The only local addresses
formed in the saved list come from `values` and use aligned eight-byte cells
at offsets 0, 8 and 16. These facts about the instruction sequence are read
from the same list matched by the guard. [PTX ISA 8.0, generic addressing](https://docs.nvidia.com/cuda/archive/12.0.0/parallel-thread-execution/index.html#generic-addressing)

One turn issues one instruction against shared memory. A store is visible
on later turns. The model checks validity and 4-byte alignment for each
global access. The theorem concerns that model and the saved text.

## Connection to the saved file

A clean `lake build` imports `PTXModel/EmittedVectorAddAnTT.lean`
through the default library root. It renders the 45 constructors and
operands that Lean reads from the saved PTX and compares them with the
AnTT list. It also checks parameter types and the declared size of `values`.
The opcode rules above were compared by hand. The guard relies on the Lean
reader and renderer and compares the saved output of the compiler.

| PTX declaration | What the guard checks |
| --- | --- |
| `.address_size` | The directive is outside the instruction list. Changing the declared address size can pass. |
| `.align` on `values` | The guard checks the region's byte count. The alignment is outside the comparison. |
| `.reg` | Register operands are checked in each instruction. The declarations, their sizes and the register counts are outside the comparison. |
| `.version` | The directive is outside the instruction list. The AnTT rules are documented for PTX ISA 8.0. |
| `.target` | The directive is outside the instruction list. The comparison makes no check of the chosen target. |

The reader compares resolved branch targets and parameter types and numbers.
Label spelling, parameter-name prefixes and other entry points are outside this check.

## Reading guide

Start with `Emitted.antt` for the instruction rules and the laws of `set`,
`EmittedVectorAdd.antt` for the vector-add listing and the shared executor,
and `EmittedVectorAddStatement.antt` for the theorem statements.
The vector-add and elementwise launch functions supply the listing, private
byte count, and launch-specific thread index and environment to that executor.
The Lean guard ties the instruction list to the saved file.
`ElementwiseCheck.antt` proves that a certificate describes both
paths of a thread, and `ElementwiseSchedule.antt` uses that certificate to
prove correctness for any finite in-grid schedule.

`EmittedVectorAddProof.antt` exports `emitted-vector-add-every-order` at type
`EveryOrder` and `emitted-vector-add-finishes` at type `EveryOrderFinishes`.
Both call the specializations in `ElementwiseVectorAdd.antt`, which proves
that the saved listing has the expected certificate.
`omega` generates proof terms that the kernel checks using the native
natural-number extension. The extension's trusted computations are
separate from the report's list of declared axioms.

## Running the checks

CI builds the Lean guard. It has no job that runs AnTT on `ptx-model/antt` or this project.
For local changes to the included text, use a clean build in `ptx-model`
so the guard is re-elaborated. From `ptx-model/antt/emitted`, use the pinned checker and resolved standard-library mounts:

```sh
antt fmt --check src/Elementwise*.antt src/Emitted*.antt src/EmittedVectorAddProof/Arithmetic.antt
antt check --no-cache src
antt report --no-cache src/EmittedVectorAddProof.antt
python3 -B ../check_emitted_controls.py /path/to/antt
```

The control runner uses Lean as pinned by `ptx-model/lean-toolchain` and
checks mutations in temporary copies. The two conflict examples in
`EmittedVectorAddExamples.antt` satisfy the launch hypotheses and compute
their conflicting access logs with `refl`.
