# What the model claims

This model covers the single-threaded core wasm32 subset described in
`rfcs/0076-wasm-target.md` and listed in [COVERAGE.md](COVERAGE.md). For a
module in that subset, it claims to:

- decode the binary format and reject malformed modules;
- validate modules and reject invalid ones;
- instantiate a valid module against an import environment, reporting link
  errors and instantiation traps;
- execute exported functions with deterministic small-step semantics, producing
  the same results, traps, and linear-memory and global updates as the
  specification for the covered features.

The claim is tested, not proved. The Lean package has no external dependencies
and includes kernel-checked `WasmTest` theorems, and the executable semantics is
run against the official `WebAssembly/testsuite` through
[run_spec_tests.py](../scripts/run_spec_tests.py) and `wasm-tools json-from-wast`.
Passing tests are evidence for the claim, not a proof. Nothing here proves the
model equivalent to the WebAssembly specification in SpecTec, WasmCert, or any
other mechanization, and nothing proves its AnTT twin equivalent to this Lean
model.

## Main limits

- **Tested, not proved.** The suite exercises many modules, operators, and
  invalid cases, but it cannot show that every covered module behaves as
  specified. A skipped test is never counted as passed.
- **Not free of errors.** The model may have bugs or missing cases within the
  features it lists, and the claim is false where one shows.
- **Silent on side channels.** It models no timing, resource use, cache state,
  or speculation. It does not bound execution time beyond fuel and does not
  model host behavior.
- **Bounded execution.** Call depth is bounded by `maxCallDepth` (default 1024),
  and execution is fuel-bounded by `run`. Exhausting either bound produces a
  trap or `outOfFuel`, not a specification result.
- **Not resource-bounded for untrusted input.** The decoder expands local
  declarations into lists, so a small binary can request up to 2^32-1 locals
  in one declaration. Instantiation allocates tables at their declared minimum;
  linear memory grows logically, but a write near the wasm32 address limit can
  allocate nearly 4 GiB of backing storage. Fuel and call depth do not bound
  these allocations or decoding work. This is an executable specification,
  not a hardened Wasm engine. Run only trusted inputs or isolate the process
  with host memory and time limits. Resource exhaustion is not evidence of a
  malformed or invalid Wasm module.
- **Narrow numeric scope.** Floating-point arithmetic, comparisons, and
  conversions are out of scope. Only bit-exact `f32`/`f64` constants, loads,
  stores, `abs`, `neg`, `copysign`, and reinterpretation are modeled.
- **Core subset only.** Post-MVP proposals listed in [COVERAGE.md](COVERAGE.md)
  are skipped, including SIMD, reference types, bulk memory, multiple memories
  or tables, GC, tail calls, exceptions, memory64, threads, and extended
  constant expressions.
- **Host imports are assumptions.** The core model checks import signatures and
  limits and treats imported functions as opaque host calls. Contracts for WASI
  Preview 1 imports are Step 3 of `rfcs/0076-wasm-target.md`; until then, a host
  implementation is outside the model's claim.

The model and its statement follow the same posture as
[the x86 model claim](../../../x86-model/x86/docs/CLAIM.md): the Lean semantics
is tested, the AnTT twin is assumed equivalent when present, and the trusted
base treats the model as an assumption rather than a proved specification.
