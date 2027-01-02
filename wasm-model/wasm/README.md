# A core wasm32 model

Step 1 of [RFC 0076](../../rfcs/0076-wasm-target.md) (tracking issue #20): the
single-threaded core wasm32 machine in Lean 4, with binary decoding,
validation, instantiation, and deterministic small-step semantics.

The Lean package in `lean/` is standalone, pinned to
`leanprover/lean4:v4.33.1` in `lean/lean-toolchain`, and has zero external
dependencies beyond Lean core.

## Modules

Paths are under `lean/Wasm/`.

| Module | Contents |
|---|---|
| `Syntax.lean` | Types, values, instructions, and module syntax |
| `Decode.lean` | Strict binary decoding: magic and version, sections 0..11, LEB128, UTF-8, and section ordering |
| `Validate.lean` | Type checking, stack typing, alignment and limit checks, and constant expressions |
| `State.lean` | Runtime state: values, lazy linear memory, tables, globals, function and module instances, store, and configurations |
| `Instantiate.lean` | Linking imports and instantiating modules, including active element and data segments |
| `Step.lean` | Small-step execution, traps, and fuel- and call-depth-bounded invocation |

`lean/Wasm.lean` imports all six modules.

## Tests

`lean/test/WasmTest/` is a kernel-checked test suite, built as the `WasmTest`
library and checked with `by decide` when the package builds:

- `Decode.lean`: headers, strict LEB128 and UTF-8, section ordering, and
  binary round-trip anchors
- `Validate.lean`: type checking, polymorphic stack typing, alignment bounds,
  immutable globals, duplicate exports, and start function signatures
- `Execute.lean`: integer arithmetic, traps, structured control flow, loops,
  recursion, indirect calls, linear memory, globals, and call stack exhaustion

## Spec test runner

`lean/WasmRun.lean` builds the `wasm-run` executable. It reads JSON scripts
produced by `wasm-tools json-from-wast` and reports exact `passed`, `failed`,
and `skipped` counts. Tests touching out-of-scope proposals are recorded as
skipped with their reasons, never counted as passed. An in-scope conversion
failure is reported separately and makes the script exit non-zero.

`scripts/run_spec_tests.py` converts each root `.wast` file of a
`WebAssembly/testsuite` checkout with `wasm-tools json-from-wast` and runs
`wasm-run` on the resulting JSON. It needs `wasm-tools` on `PATH` (or
available at `~/.local/bin/wasm-tools`).

The model does not bound host memory for decoding or instantiation. See
[the resource limits in CLAIM.md](docs/CLAIM.md#main-limits) before running
untrusted inputs.

## Building and testing

Build the model, tests, and `wasm-run` executable:

    (cd lean && lake build)

Run the official spec tests against a `WebAssembly/testsuite` checkout:

    python3 -B scripts/run_spec_tests.py /path/to/testsuite

Run the Python runner's regression tests (no Lean installation required):

    python3 -B -m unittest discover -s scripts -p test_run_spec_tests.py

## Documents

- [`docs/CLAIM.md`](docs/CLAIM.md): what the model claims and assumes
- [`docs/COVERAGE.md`](docs/COVERAGE.md): modeled features, skipped proposals,
  and measured spec test results
