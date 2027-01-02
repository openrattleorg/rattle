# mutants

Pure, zero-I/O mutation discovery library for `.rt` and `.rs` source files (RFC 5954, Phase 1).

No unsafe code, no filesystem calls, no network calls, no child processes, and depends only on `stack/json` (`json::quote`) for JSON string escaping.

## Phase 1 Scope

- **Tier 1 mutator families (3):**
  - `boundary`: `<` ↔ `<=`, `>` ↔ `>=`
  - `cond_neg`: `&&` ↔ `||`
  - `eq_neg`: `==` ↔ `!=`
- **Syntax-aware skip zones:**
  - line comments (`//`), nested block comments (`/* /* */ */`), strings (`"..."`, `b"..."`, `c"..."`), raw strings (`r#"..."#`, `br#"..."#`, `cr#"..."#`), char/byte literals including escaped quotes (`'\''`, distinguished from lifetimes `'a`), raw identifiers (`r#type`, `r#match`), and Unicode identifiers,
  - crate-level `#![cfg(test)]` (skips the whole file) and module-level `#![cfg(test)]` (skips only that module), plus outer `#[cfg(test)]` items, statements (`let`, expressions), struct/enum fields (including `pub`/`pub(crate)`), and match arms; attribute matching parses only the exact top-level `cfg(test)` form instead of substring matching so `#[doc = "cfg(test)"]` and `#[cfg_attr(..., cfg(test))]` are never skipped (compound forms such as `#[cfg(all(test, unix))]` are not skipped in Phase 1),
  - `#[...]` / `#![...]` attributes (including raw strings and char literals inside attributes), `include_str!` / `include_bytes!`,
  - `use`, `mod name;`, `extern { ... }`, `type`, `const` (not `const [unsafe] [extern ["ABI"]] fn`, `*const`, `&raw const`, or `<const N: usize>`), `static`, `struct`/`enum`/`union` definitions (not `.union(...)` method calls), `trait`/`impl` headers, `fn` signatures and closure contracts (including generics, lifetimes, const-generic braces, `where`, and Rattle's `at_clause` contract clauses: `requires`, `ensures`, `ghost`, `for "label"`, `always`, `canceled`, `panics_only_if`, `spec`, `total_if`), `ghost { ... }` blocks, `let` type annotations (not struct-pattern fields `let S { a: b } = s;`), and `match`-arm patterns before `=>` (match guards before `=>` are also skipped in Phase 1),
  - generic argument lists after `::` (including nested `foo::<Vec < u8 >>()` and const-generic `{ ... }` braces), prefix `&&x` double borrows, `&& let` and `if let`/`while let` chains (including struct patterns `if let S { a } = s && ...` and leading `if a && b && let ...`), zero-arg `||`/`move ||`/`async ||` closures, unspaced `<`/`>` generics,
  - contract directories (`specs/`, `lemmas/`, `proofs/`) via `should_skip_path` / `scan_file` unless `include_contracts` is true,
  - explicit nesting cap (`ScanOptions::max_depth`, default `128`) failing safely with `truncated_depth = true`.
- **Inline suppressions:** `// mutants: ignore FAMILY: REASON` (or `all` as `FAMILY`) placed **on the same line** as the site it suppresses. Missing colon, unknown family, or empty reason records a `SuppressionError` outside skipped zones and does **not** suppress the site.
- **Exact patching, empty-body counter & JSON output:** `apply_patch` verifies byte span boundaries and original text equality before replacing; `ScanReport::empty_fn_bodies` counts function bodies that produced zero active tokens so unexpected skips stand out; `to_json` reuses `json::quote` to produce deterministic JSON (`schema_version: 1`).

Bare `<` and `>` require ASCII whitespace on both sides and a value-producing preceding token (outside turbofish generic lists and not before a lifetime) so generics like `Vec<u32>` and `x<T>` are never mis-mutated. `stack/mutants` keeps its own token-level skip-zone tracker (rather than reusing `stack/no-panic`'s private line-blanking helpers) because mutation discovery needs exact byte spans, contract-clause boundaries, turbofish tracking, and `fn` body scoping without changing `stack/no-panic` in Phase 1.

## Deferred to Later Phases

- Known minor token-scanner edge cases deferred to a follow-up Phase 1 PR (avoiding unbounded ad-hoc parser growth here):
  - `stack/mutants/src/scan.rt`: const-generic braces inside `impl`/`trait`/`struct`/`where` declarations (both top-level with trailing `where`/trait clauses and nested inside a function body) can end header skipping early.
  - `stack/mutants/src/scan.rt`: a comma-free block match arm (`if`/`else`, `match`, `loop`, `for`, or `while`) immediately before a guarded arm does not restore `in_pattern`.
  - `stack/mutants/src/lib.rt`: `ScanReport` JSON (`schema_version: 1`) does not yet distinguish skipped contract/`#![cfg(test)]` files from live zero-site scans with an explicit `status` / `skipped_reason` field (follow-up Phase 1 schema addition).
  - `<=` after a cast (`x as usize <= n` mutated to `x as usize < n`, e.g. `stack/compress/src/deflate.rt:126`), which Rust parses as generic arguments.
- Diff filtering (`--diff` / `--lines` / `--fn`), outcome scorer (`score_bps`, fail-closed thresholds, ratchets), and Markdown reporting (follow-up Phase 1 PRs).
- Mutant schemata (Phase 2, after measuring speedup on pure crates).
- Child-process execution / CLI runner (waits for `std::process::Command` from RFC 1604).
- Remaining Tier 1–3 families and proof-oracle runner wiring (Phases 2–3).
- PR-time CI mutation gating (manual/nightly only until Phase 2 proves net speedup).

```sh
stack/test.sh mutants
```
