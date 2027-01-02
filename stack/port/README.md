# port

Pure helpers for porting components from other languages and libraries (Python first, with Rust and C boundary cues) into Rattle `.rt` crates, built on [`no-panic`](../no-panic/README.md) alongside [`bindgen`](../bindgen/README.md) and [`cbindgen`](../cbindgen/README.md). Named `port` rather than `migrate` because [`migrate`](../migrate/README.md) owns SQL schema migrations for `db` and `postgres`.

**Scope after maintainer review.** This v0.1 crate adds pure, unproved, zero-I/O `.rt` library code under `stack/port/` with no change to the compiler, language, contract semantics, or trusted base. Per the maintainer decisions on `#26` and accepted RFC 5954 (`#5954`):

- Boundary spec/bridge generation (`spec.rt`, `bridge.rt`) is deferred until RFC 0075 step 2 (hand-written C extension tested with `pytest` in CI) lands.
- Mutation planning/reporting (`mutate.rt`) is omitted here so `stack/mutants` (RFC 5954) is the single mutation core in `stack/`.

## Modules

| Module | Role |
|---|---|
| `scan` | Scans Python source for candidate functions and boundary risks (I/O, mutation, `eval`/`exec`, numeric loops, missing annotations), and delegates Rust/Rattle panic-site scanning to `no_panic::sites` |
| `advise` | Deterministic strategy recommendation (`KeepInHost`, `PortPureRattle`, `PortRustDialect`, `BridgeTotalAbi3`) with explicit cliff notes (panics, integer-overflow scalar loop risk #108, GIL/free-threaded H4, single-runtime H7) |
| `verify` | Compares reference and candidate outcomes (integers, bit-exact `f32`/`f64`, canonical `NaN`, `-0.0` policy, `c_int` status codes, slices) and reports the first mismatch |
| `bench` | Computes `min`, median, `p95`, mean, `CV%`, and speedup from interleaved A/B timings, returning `Inconclusive` when variance or sample count violates the noise policy |
| `render` | Produces read-only Markdown/ASCII summaries and the conditional A1/H1-H8 guarantee disclosure card |
| `mcp` | Pure read-only JSON-RPC 2.0 snapshot reader (`summary`, `diagnostics`, `detail`, `advise`) separate from `antt/bench/proofs/reader.py` (RFC 0186, `#128`); marks `observed` as `"unavailable"` when no checker process ran |

## What it keeps

Each claim below has a test in `src/tests.rt`, and key guards have negative controls in [`stack/controls.py`](../controls.py):

- **No I/O and no `unsafe`.** The crate root sets `#![forbid(unsafe_code)]`; it reads no files, spawns no processes, and makes no network calls.
- **Reuses `no-panic`.** Rust and Rattle source scanning calls `no_panic::sites` directly rather than duplicating a panic-site scanner.
- **Python scanning precision.** Masks comments and string/docstring contents across lines, preserves single-quoted state across escaped newlines, advances over full escaped UTF-8 characters, keeps f-string replacement expressions visible while handling format specs like `f"{1:#x}"` without treating `#` as a comment, matches `time.`/`time()`/`import time`/`from time` without flagging plain `time` variables, tracks multiline `for`/`async for`/`while` loop headers without turning comprehensions or inline loops into dangling pending loops, and ignores column-zero lines inside open brackets.
- **Noise-aware benchmarks.** `bench::compare` uses ordered median/`p95` ranks (`min <= median <= p95`), cross-multiplied `min_gain_pct` comparison in `f64` (not exact for integers above `2^53`) with a strictly positive delta requirement so equal medians stay `Inconclusive` when `min_gain_pct` is `0`, and refuses to report `Faster` or `Slower` on non-finite/negative thresholds, too few samples, excessive `cv_pct`, or deltas within `min_gain_pct`.
- **Honest rendering.** `render::disclosure_card` states that guarantee level A1 applies only if the exported Rattle MIR is proved and H1-H8 hold; `render::summary` prints `unavailable` instead of `0.00x` when a zero median prevents computing a speedup ratio.
- **Read-only MCP snapshot reader.** `mcp::handle_frame` binds strictly to one immutable `Snapshot`, enforces 16 MiB input / 64 KiB output / 256-char preview / 25-row page / 32-item batch caps, preserves exact integer request IDs, reports `observed: "unavailable"` when no checker process ran, and rejects stale handles even when a newer snapshot also has entry `0`.
- **Deterministic output.** `scan`, `advise`, `verify`, `bench`, `render`, and `mcp` produce reproducible output for the same inputs.

## Limits of v0.1

- Pure library only: no CLI binary, no subprocess runner, no live differential test driver, and no MCP server.
- Python scanning is line-oriented (not a full AST parser); verify candidate signatures before porting.
- Boundary code generation (`spec`/`bridge`) waits for RFC 0075 step 2 (`#26`).
- Mutation testing waits for `stack/mutants` (RFC 5954).
- Nothing in this crate is proved.

## Tests

```sh
stack/test.sh port
stack/controls.py port
```
