# port

Pure helpers for porting components from other languages and libraries (Python first, with Rust and C boundary cues) into Rattle `.rt` crates, built on [`no-panic`](../no-panic/README.md) and [`json`](../json/README.md) alongside [`bindgen`](../bindgen/README.md) and [`cbindgen`](../cbindgen/README.md). Named `port` rather than `migrate` because [`migrate`](../migrate/README.md) owns SQL schema migrations for `db` and `postgres`.

**No RFC yet.** This v0.1 crate adds pure, unproved `.rt` library code under `stack/port/` with no change to the compiler, language, contract semantics, or trusted base, so no RFC is required for this scope (see [`rfcs/README.md`](../../rfcs/README.md)). Its bridge generator follows the accepted v1 design in [`rfcs/0075-python-interop.md`](../../rfcs/0075-python-interop.md) (Rule 2: total boundary with empty `requires`, `#[never_panics]`, caller-allocated `out` buffers, PEP 3118 overlap checks, floating-point control save/reset/restore, `-z nodelete`, and the A1 hypotheses H1-H8). Its reports follow the read-only snapshot posture of [`rfcs/0186-antt-agent-tools.md`](../../rfcs/0186-antt-agent-tools.md). A separate RFC is required before adding live command execution to any MCP server, generating C checks from `requires`, or going beyond the RFC 0075 v1 types.

## Modules

| Module | Role |
|---|---|
| `scan` | Scans Python source for candidate functions and boundary risks (I/O, mutation, `eval`/`exec`, numeric loops, missing annotations), and delegates Rust/Rattle panic-site scanning to `no_panic::sites` |
| `spec` | Typed boundary specification (`PortSpec`) serialized over `json`, enforcing RFC 0075 v1 scalar/slice/out-parameter types and refusing strings, structs, callbacks, returned allocations, and non-empty `requires` |
| `advise` | Deterministic strategy recommendation (`KeepInHost`, `PortPureRattle`, `PortRustDialect`, `BridgeTotalAbi3`) with explicit cliff notes (panics, integer-overflow scalar loop risk #108, GIL/free-threaded H4, single-runtime H7) |
| `bridge` | Generates a total Rattle boundary wrapper skeleton and a thin C `abi3` (`Py_LIMITED_API`) extension module enforcing buffer checks, `&mut` overlap refusal, floating-point environment reset, `-z nodelete`, and A1/H1-H8 documentation |
| `verify` | Compares reference and candidate outcomes (integers, bit-exact `f32`/`f64`, canonical `NaN`, `-0.0` policy, `c_int` status codes, slices) and reports the first mismatch |
| `bench` | Computes `min`, median, `p95`, mean, `CV%`, and speedup from interleaved A/B timings, returning `Inconclusive` when variance or sample count violates the noise policy |
| `mutate` | Generates boundary and condition-negation mutant records, formats them as [`controls.py`](../controls.py) tuples, evaluates kill rates in basis points, and emits JSON, SARIF 2.1.0, and ASCII survivor reports |
| `render` | Produces read-only Markdown/ASCII summaries and the A1/H1-H8 guarantee disclosure card |
| `mcp` | Pure, snapshot-bound read-only JSON-RPC 2.0 MCP reader aligned with RFC 0186 (`summary`, `diagnostics`, `detail`, `advise`, `check_spec`, `mutate_preview`; 16 MiB input cap, 64 KiB response cap, 256-char preview cap, `limit` in `1..=25`) |

## What it keeps

Each claim below has a test in `src/tests.rt`, and key guards have negative controls in [`stack/controls.py`](../controls.py):

- **No I/O and no `unsafe`.** The crate root sets `#![forbid(unsafe_code)]`; it reads no files, spawns no processes, and makes no network calls.
- **Total at the Python boundary (RFC 0075 Rule 2).** `spec` refuses non-empty `requires`, strings, structs, callbacks, `bool` buffers, and returned allocations; `bridge` always emits `#[never_panics]` wrapper stubs returning `c_int`, caller-allocated `out` parameters, scalar integer range checks (`OverflowError`), overflow-free pairwise overlap checks on every writable buffer, buffer size/alignment guards, buffer release on every return path, floating-point state save/restore, and the `-z nodelete` link note.
- **Reuses `no-panic`.** Rust and Rattle source scanning calls `no_panic::sites` directly rather than duplicating a panic-site scanner.
- **Noise-aware benchmarks.** `bench::compare` refuses to report `Faster` or `Slower` when either side has too few samples, exceeds `max_cv_pct`, or falls within `min_gain_pct`.
- **Fail-closed mutation reports.** `mutate::evaluate` reports `meets_threshold = false` when total mutants is zero, any mutant is unviable, or kill rate falls below the requested basis-point threshold.
- **Read-only MCP reader (RFC 0186).** `mcp::handle_frame` binds to one immutable snapshot, accepts no paths/commands/env/URLs, refuses stale handles, bounds page sizes (`1..=25`), caps previews at 256 chars, caps payloads at 64 KiB, and returns no frame for notifications.
- **Deterministic output.** `scan`, `advise`, `bridge`, `verify`, `mutate`, `render`, and `mcp` produce reproducible output for the same inputs.

## Limits of v0.1

- Pure library only: no CLI binary, no subprocess runner, no stdio transport loop, and no live differential test driver yet (planned as follow-up PRs; any live-exec MCP mode waits for a separate RFC per RFC 0186).
- Python scanning is line-oriented (not a full AST parser); verify candidate signatures before porting.
- The generated C `abi3` file is trusted glue (T1 in RFC 0075) and is not compiled or executed by `src/tests.rt`. Compiling and testing an extension with `pytest` and updating `rattle/docs/THREAT_MODEL.md` ("With a host runtime", T1-T4) belongs to the follow-up implementation PR for RFC 0075 steps 2-3.
- Nothing in this crate is proved.

## Tests

```sh
stack/test.sh port
stack/controls.py port
```
