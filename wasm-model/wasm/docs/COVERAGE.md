# What the model covers

This file lists what the core wasm32 model implements, what it deliberately
skips, and the measured results against the official spec test suite. The claim
and its assumptions are in [CLAIM.md](CLAIM.md).

## Modeled features

| Area | Covered |
|---|---|
| Binary format | Sections 0 through 11, including custom sections, type, import, function, table, memory, global, export, start, element, code, and data sections |
| Binary encodings | Strict LEB128 (unsigned and signed, with length and unused-bit checks) and strict UTF-8 for names |
| Memory | Single linear memory with 64 KiB pages, up to 65536 pages (4 GiB), bounds-checked loads, stores, and `memory.size`/`memory.grow` |
| Tables | Single `funcref` table, active element segments, and `call_indirect` type and bounds checks |
| Control flow | `block`, `loop`, `if`/`else`, `br`, `br_if`, `br_table`, `return`, `call`, `unreachable`, `nop`, with multi-value block types |
| Integer operations | `i32` and `i64` MVP arithmetic, bitwise, shift, rotate, division, remainder, comparisons, integer wrap/extend conversions, and sign-extension operators `0xC0` through `0xC4` |
| Floating-point storage | Bit-exact `f32`/`f64` constants, loads, stores, `abs`, `neg`, `copysign`, and reinterpretation |
| Locals and globals | Locals, mutable and immutable globals, and constant initializers using constants or previously imported globals |
| Instantiation | Import matching, export resolution, sequential Wasm 2.0 active element and data initialization, and start functions |
| Imports and exports | Function, table, memory, and global imports and exports, with limits matching and type checks |

The executable semantics is deterministic and single-threaded. Instantiation
applies active element and data segments in order and persists earlier writes
when a later segment or the start function traps.

## Deliberately out of scope

| Proposal or feature | Reason it is skipped |
|---|---|
| IEEE-754 floating-point arithmetic, comparisons, and conversions | The model keeps only bit-exact float storage and bit operations; numeric float semantics are outside this cut |
| SIMD (`v128`) and relaxed SIMD | Post-MVP proposals and vector types are outside the core subset |
| Reference types, `externref`, and `table.*` | Post-MVP reference-type operations are outside the single-`funcref`-table core model |
| Bulk memory (`0xFC` prefix) | `memory.copy`, `memory.fill`, `memory.init`, and related operations are a post-MVP proposal |
| Multiple memories and multiple tables | The model covers one memory and one table, as used by the first wasm32 target |
| GC, typed function references, subtyping, and table initializers | Post-MVP type-system proposals are outside this cut |
| Tail calls | Post-MVP proposal |
| Exception handling | Post-MVP proposal |
| Memory64 and table64 | The model is wasm32 only |
| Threads and shared memory | Single-threaded first; shared memory has its own memory model and is out of scope |
| Extended constant expressions | Post-MVP proposal |
| Non-imported `global.get` in constant expressions | The model accepts only constants and imported globals in initializers |
| WAT text-format `assert_malformed` | The model decodes binary modules, not the WAT text lexer |

Any test that touches one of these features or another post-MVP script command
is recorded as skipped with a reason by the harness, and is never counted as
passed.

## Measured `WebAssembly/testsuite` results

Measured against `WebAssembly/testsuite` at commit
`8e2554a5363cfc97c12b99604cde12bd04c4e11c`, converted with `wasm-tools 1.264.0`,
using [run_spec_tests.py](../scripts/run_spec_tests.py) and the Lean `wasm-run`
executable.

| Metric | Count |
|---|---|
| `files_run` | 106 |
| Files with passing assertions | 65 |
| Files with all assertions skipped | 41 |
| `files_conv_failed` | 0 |
| `invalid_at_decode` | 8 |
| `files_skipped` | 153 |
| `passed` | 6069 |
| `failed` | 0 |
| `skipped` | 8739 |

Skipped assertions are reported separately and are not included in `passed`.
The `assert_trap`, `assert_exhaustion`, and `assert_uninstantiable` checks verify
expected trap-message prefixes and reject `outOfFuel` and internal errors.

### Key per-file results

Each row gives the number of assertions passed in that file. Files not shown
here are included in the totals above.

| File | Passed |
|---|---:|
| `const.wast` | 702 |
| `names.wast` | 490 |
| `i32.wast` | 455 |
| `i64.wast` | 414 |
| `f32_bitwise.wast` | 364 |
| `f64_bitwise.wast` | 364 |
| `address.wast` | 259 |
| `memory_trap.wast` | 182 |
| `utf8-custom-section-id.wast` | 176 |
| `utf8-import-field.wast` | 176 |
| `utf8-import-module.wast` | 176 |
| `block.wast` | 155 |
| `func.wast` | 145 |
| `imports.wast` | 131 |
| `unreached-invalid.wast` | 118 |
| `align.wast` | 116 |
| `binary.wast` | 114 |
| `int_exprs.wast` | 108 |
| `linking.wast` | 96 |
| `exports.wast` | 94 |
| `if.wast` | 91 |
| `memory.wast` | 85 |
| `binary-leb128.wast` | 83 |
| `endianness.wast` | 69 |
| `elem.wast` | 61 |
| `store.wast` | 59 |
| `local_set.wast` | 51 |
| `data.wast` | 50 |
| `unwind.wast` | 50 |
| `load.wast` | 45 |
| `global.wast` | 44 |
| `memory_size.wast` | 42 |
| `local_tee.wast` | 40 |
| `local_get.wast` | 35 |
| `int_literals.wast` | 31 |
| `br_if.wast` | 29 |
| `labels.wast` | 29 |
| `switch.wast` | 28 |
| `traps.wast` | 28 |
| `loop.wast` | 27 |
| `select.wast` | 25 |
| `br_table.wast` | 24 |
| `token.wast` | 20 |
| `br.wast` | 19 |
| `call.wast` | 19 |
| `return.wast` | 19 |
| `start.wast` | 19 |
| `call_indirect.wast` | 17 |
| `table.wast` | 14 |
| `func_ptrs.wast` | 12 |
| `skip-stack-guard-page.wast` | 11 |
| `custom.wast` | 10 |
| `fac.wast` | 8 |
| `memory_redundancy.wast` | 8 |
| `stack.wast` | 7 |
| `forward.wast` | 5 |
| `data0.wast` | 5 |
| `annotations.wast` | 4 |
| `nop.wast` | 4 |
| `unreached-valid.wast` | 3 |
| `data1.wast` | 1 |
| `id.wast` | 1 |
| `inline-module.wast` | 1 |
| `type.wast` | 1 |
