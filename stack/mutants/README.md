# mutants

Pure, zero-I/O mutation discovery library for `.rt` and `.rs` source files (RFC 5954, Phase 1).

No unsafe code, no filesystem calls, no network calls, no child processes, and no external crate dependencies.

## Phase 1 Scope

- **Tier 1 mutator families (3):**
  - `boundary`: `<` ↔ `<=`, `>` ↔ `>=`
  - `cond_neg`: `&&` ↔ `||`
  - `eq_neg`: `==` ↔ `!=`
- **Syntax-aware skip zones:**
  - line comments (`//`), nested block comments (`/* /* */ */`), strings (`"..."`, `b"..."`, `c"..."`), raw strings (`r#"..."#`, `br#"..."#`, `cr#"..."#`), char/byte literals (distinguished from lifetimes `'a`),
  - `#![cfg(test)]` (skips the whole file) and `#[cfg(test)]` items/arms/fields,
  - `#[...]` / `#![...]` attributes, `include_str!` / `include_bytes!`,
  - `use`, `mod name;`, `extern { ... }`, `type`, `const` (not `const fn`), `static`, `struct`/`enum`/`union` definitions, `trait`/`impl` headers, `fn` signatures (including generics/lifetimes/`where`), `let` type annotations, and `match`-arm patterns before `=>`,
  - contract directories (`specs/`, `lemmas/`, `proofs/`) via `should_skip_path` / `scan_file` unless `include_contracts` is true,
  - explicit nesting cap (`ScanOptions::max_depth`, default `128`) failing safely with `truncated_depth = true`.
- **Inline suppressions:** `// mutants: ignore FAMILY: REASON` (or `all` as `FAMILY`). Missing colon, unknown family, or empty reason records a `SuppressionError` and does **not** suppress the site.
- **Exact patching & JSON output:** `apply_patch` verifies byte span boundaries and original text equality before replacing; `to_json` produces deterministic, escaped JSON (`schema_version: 1`).

Bare `<` and `>` require ASCII whitespace on both sides and a value-producing preceding token (and no `::` turbofish or lifetime) so generics like `Vec<u32>` and `x<T>` are never mis-mutated. Prefix `&&x` double borrows and zero-argument closures `|| expr` are skipped by the same preceding-token check.

## Deferred to Later Phases

- Mutant schemata (Phase 2, after measuring speedup on pure crates).
- Child-process execution / CLI runner (waits for `std::process::Command` from RFC 1604).
- Remaining Tier 1–3 families and proof-oracle runner wiring (Phases 2–3).
- PR-time CI mutation gating (manual/nightly only until Phase 2 proves net speedup).

```sh
stack/test.sh mutants
```
