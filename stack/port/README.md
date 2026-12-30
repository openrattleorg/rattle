# port

Pure helpers for porting components from other languages and libraries (Python first, with Rust and C boundary cues) into Rattle `.rt` crates, built on [`no-panic`](../no-panic/README.md) and [`json`](../json/README.md) alongside [`bindgen`](../bindgen/README.md) and [`cbindgen`](../cbindgen/README.md). Named `port` rather than `migrate` because [`migrate`](../migrate/README.md) owns SQL schema migrations for `db` and `postgres`.

**No RFC yet.** This v0.1 crate adds pure, unproved `.rt` library code under `stack/port/` with no change to the compiler, language, contract semantics, or trusted base, so no RFC is required for this scope (see [`rfcs/README.md`](../../rfcs/README.md)). Its bridge generator follows the accepted v1 design in [`rfcs/0075-python-interop.md`](../../rfcs/0075-python-interop.md) (Rule 2: total boundary with empty `requires`, `#[never_panics]`, caller-allocated `out` buffers, PEP 3118 overlap checks, floating-point control save/reset/restore, `-z nodelete`, and the A1 hypotheses H1-H8). Its reports follow the read-only snapshot posture of [`rfcs/0186-antt-agent-tools.md`](../../rfcs/0186-antt-agent-tools.md). A separate RFC is required before adding live command execution to any MCP server, generating C checks from `requires`, or going beyond the RFC 0075 v1 types.

## Modules

| Module | Role |
|---|---|
| `scan` | Scans Python source for candidate functions and boundary risks (I/O, mutation, `eval`/`exec`, numeric loops, missing annotations), and delegates Rust/Rattle panic-site scanning to `no_panic::sites` |
| `spec` | Typed boundary specification (`PortSpec`) serialized over `json`, enforcing RFC 0075 v1 scalar/slice/out-parameter types and refusing strings, structs, callbacks, returned allocations, and non-empty `requires` |
| `advise` | Deterministic strategy recommendation (`KeepInHost`, `PortPureRattle`, `PortRustDialect`, `BridgeTotalAbi3`) with explicit cliff notes (panics, integer-overflow scalar loop risk #108, GIL/free-threaded H4, single-runtime H7) |
| `bridge` | Generates an experimental total Rattle boundary wrapper skeleton (`use core::ffi::c_int;`) and a thin C `abi3` (`Py_LIMITED_API` `0x030B0000`, Python 3.11+ minimum for PEP 3118) extension module with module-qualified `port_rt_<module>_<fn>` export symbols, strict `bool` checks, buffer alignment/size/format checks, non-null empty slices, `&mut` overlap refusal, floating-point environment save/reset after callback-capable argument conversions (and again after `f32` narrowing), a `-z nodelete` link note (which the builder must pass as a build requirement; it is not enforced by the generator), and the shared H1-H8 disclosure from `render::HYPOTHESES` |
| `verify` | Compares reference and candidate outcomes (integers, bit-exact `f32`/`f64`, canonical `NaN`, `-0.0` policy, `c_int` status codes, slices) and reports the first mismatch |
| `bench` | Computes `min`, median, `p95`, mean, `CV%`, and speedup from interleaved A/B timings, returning `Inconclusive` when variance or sample count violates the noise policy |
| `mutate` | Generates boundary and condition-negation mutant records, formats them as [`controls.py`](../controls.py) tuples, evaluates kill rates in basis points, and emits JSON, SARIF 2.1.0, and ASCII survivor reports |
| `render` | Produces read-only Markdown/ASCII summaries and the A1/H1-H8 guarantee disclosure card |
| `mcp` | Pure, snapshot-bound read-only JSON-RPC 2.0 MCP reader for `stack/port` snapshots (distinct from `antt/bench/proofs/reader.py`, which reads saved AnTT proof reports; `summary`, `diagnostics`, `detail`, `advise`, `check_spec`, `mutate_preview`, plus `ping` and JSON-RPC batch arrays; 16 MiB single-request frame cap, 64 KiB structured-payload budget, 256-char preview cap, `limit` in `1..=25`) |

## What it keeps

Each claim below has a test in `src/tests.rt`, and key guards have negative controls in [`stack/controls.py`](../controls.py):

- **No I/O and no `unsafe`.** The crate root sets `#![forbid(unsafe_code)]`; it reads no files, spawns no processes, and makes no network calls.
- **Total at the Python boundary (RFC 0075 Rule 2, Python 3.11+ for buffer bridges).** `spec` refuses non-empty `requires`, Rattle/C keywords, C helper/wrapper collisions, embedded NUL bytes in error messages, strings, structs, callbacks, `bool` buffers, and returned allocations, namespaces exported symbols as `port_rt_<module>_<fn>` (preserving Python method names and avoiding C header or wrapper-local collisions), and maps `bool` to C `bool` (matching `stack/cbindgen`). `bridge` emits `use core::ffi::c_int;`, `#[never_panics]` wrapper stubs returning `c_int`, caller-allocated `out` parameters, strict `PyBool_Check` checks, scalar integer range checks (`OverflowError`), native PEP 3118 format matching (`l`/`L`/`n`/`N` where `itemsize` matches), buffer size and `_Alignof` alignment guards, non-null unique pointers for empty slices, overflow-free pairwise overlap checks on every writable buffer, buffer release on every return path, floating-point state save/reset/restore after callback-capable conversions (before `f32` narrowing, reset again after narrowing, and restored on every return path), trigraph- and UTF-8-safe C string escaping, and a `-z nodelete` link note (the builder must pass `-z nodelete` when linking).
- **Reuses `no-panic`.** Rust and Rattle source scanning calls `no_panic::sites` directly rather than duplicating a panic-site scanner.
- **Noise-aware benchmarks.** `bench::compare` uses ordered median/`p95` ranks (`min <= median <= p95`), cross-multiplied `min_gain_pct` comparison in `f64` (not exact for integers above 2^53) with a strictly positive delta requirement so equal medians stay `Inconclusive` when `min_gain_pct` is `0`, and refuses to report `Faster` or `Slower` on non-finite/negative thresholds, too few samples, excessive `cv_pct`, or deltas within `min_gain_pct`.
- **Fail-closed mutation reports.** `mutate::generate_mutants` masks comments and string/char literals and expands duplicate anchors for uniqueness; `mutate::format_control_tuple` uses JSON string escaping for Python compatibility; `mutate::evaluate` excludes timeouts from `killed` and reports `meets_threshold = false` when total mutants is zero, any mutant is unviable or timed out, or kill rate falls below the requested basis-point threshold.
- **Read-only port-snapshot MCP reader (RFC 0186 posture).** `mcp::handle_frame` binds to one immutable `stack/port` snapshot (separate from `antt/bench/proofs/reader.py`), accepts no paths/commands/env/URLs, validates string-or-integer request IDs without `f64` rounding (MCP 2025-03-26, bounded at 256 bytes, including oversized numeric IDs), rejects scalar/null `params` with `-32600`, validates complete batch JSON before dispatching elements (returning one `-32700` on invalid batch JSON), supports `ping` and bounded batch arrays (`<= 32`), returns `-32602` for unknown tools, refuses stale handles across `diagnostics`/`detail`/`advise`/`mutate_preview` and `offset > len`, bounds page sizes (`1..=25`) across `diagnostics`/`advise`/`mutate_preview`, caps preview fields (`kind`/`code`/`location`/`message`, `advise` function/reasons/notes, and `mutate_preview` `original`/`replacement`) at 256 chars with `truncated: true` so one long entry never blocks its page, caps single structured tool payloads at 64 KiB (even after double JSON escaping, returning `isError: true` rather than `-32603`), returns compact per-request `-32603` errors preserving each request's original `id` when a combined batch response exceeds 64 KiB, caps `check_spec` input at 256 KiB, and returns no frame for notifications.
- **Deterministic output.** `scan`, `advise`, `bridge`, `verify`, `mutate`, `render`, and `mcp` produce reproducible output for the same inputs.

## Limits of v0.1

- Pure library only: no CLI binary, no subprocess runner, no stdio transport loop, and no live differential test driver yet (planned as follow-up PRs; any live-exec MCP mode waits for a separate RFC per RFC 0186).
- Python scanning is line-oriented (not a full AST parser); verify candidate signatures before porting.
- The generated C `abi3` file is trusted glue (T1 in RFC 0075, targeting Python 3.11+ `0x030B0000`) and is not compiled against `<Python.h>` or executed by `src/tests.rt`. Per RFC 0075 steps 2-3, a hand-written extension tested with `pytest` and updating `rattle/docs/THREAT_MODEL.md` ("With a host runtime", T1-T4) belongs to the follow-up implementation PR.
- `spec` and `bridge` are experimental v0.1 helpers reading a standalone JSON manifest rather than crate signatures directly; confirm long-term scope on `#26` before relying on them outside prototyping.
- `mcp` reads `stack/port` snapshots (distinct from `antt/bench/proofs/reader.py`, which already serves RFC 0186's three tools over saved AnTT reports); confirm on `#128` whether a separate port-snapshot reader is wanted long term.
- Nothing in this crate is proved.

## Tests

```sh
stack/test.sh port
stack/controls.py port
```
