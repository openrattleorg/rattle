# wasm-model

The WebAssembly target model for the Open Rattle roadmap: Step 1 of
[RFC 0076](../rfcs/0076-wasm-target.md), tracking issue #20.

| Folder | Contents |
|---|---|
| `wasm/` | The core wasm32 machine: Lean 4 model, tests, and spec test runner |
| `wasm/antt` | Planned Step 2: the AnTT twin of the wasm model (same files and names) |
| `wasi/` | Planned Step 3: the WASI Preview 1 model, with each imported function as an assumption |

Step 1 provides the single-threaded core wasm32 model: binary decoding,
validation, instantiation, and deterministic small-step semantics. The model is
tested against the official `WebAssembly/testsuite`; see
[`wasm/docs/CLAIM.md`](wasm/docs/CLAIM.md) for what it claims and assumes, and
[`wasm/docs/COVERAGE.md`](wasm/docs/COVERAGE.md) for what it covers and what is
deliberately out of scope.

## Building

With Lean installed through [elan](https://github.com/leanprover/elan), build
the standalone package:

    cd wasm/lean && lake build

## Documents

- [`wasm/README.md`](wasm/README.md): package layout, modules, tests, and spec
  runner
- [`wasm/docs/CLAIM.md`](wasm/docs/CLAIM.md): what the model claims and assumes
- [`wasm/docs/COVERAGE.md`](wasm/docs/COVERAGE.md): modeled features, skipped
  proposals, and measured test-suite results
