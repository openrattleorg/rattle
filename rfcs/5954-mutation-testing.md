- Start date: 2026-12-30
- RFC PR: #5954
- Tracking issue: (none; #5954 is the place)

# Summary

Add a pure, zero-I/O Rattle leaf crate (`stack/mutants`, written in `.rt`) that discovers single-site mutations in `.rt`/`.rs` source, filters safe skip zones and diff hunks, emits both single-mutant source patches (for proof oracles) and 1-compile mutant-schemata switches (for unproved test oracles), classifies outcomes fail-closed under Rattle's panic/abort test protocol, and produces deterministic JSON reports with score ratchets. Existing runners ([`stack/controls.py`](https://github.com/openrattleorg/stack/blob/main/controls.py) and [`stack/orm/proof_controls.py`](https://github.com/openrattleorg/stack/blob/main/orm/proof_controls.py)) execute the generated mutants first; no new Python or shell runner is added, and no child-process execution is added until [`rfcs/1604-process-spawn.md`](1604-process-spawn.md) lands.

# Motivation

Open Rattle already enforces strong negative controls, but maintaining and running them by hand is hitting real limits:

- **Scale and CI cost of hand-written controls.** [`stack/controls.py`](https://github.com/openrattleorg/stack/blob/main/controls.py) holds about 4,700 hand-written controls across 66 crates (over 17,600 lines; largest crates include `tls`, `http3`, `ui-primitives`, `server`, `x509`, `ui-state`, and `crypto`). In [`.github/workflows/antt.yml`](../.github/workflows/antt.yml), CI shards one runner per 300 controls (~16 runner jobs for a full `main-whole` run), with each part taking 9–17 minutes in December 2026 (`timeout-minutes: 35`, `max-parallel: 2`). Every control mutates one file in a copy of `stack/` and rebuilds the crate and its dependents; there is no 1-compile mutant schemata mode.
- **Unproved surface and checklist gaps.** Almost all of `stack/` (over 1,100 `.rt`/`.rs` files) is currently unproved ([`stack/README.md`](https://github.com/openrattleorg/stack/blob/main/README.md)), and the compiler front end is unproved ([`rattle/docs/THREAT_MODEL.md`](../rattle/docs/THREAT_MODEL.md)). [`REDTEST-CHECKLIST.yaml`](../REDTEST-CHECKLIST.yaml) still marks mutation testing as `"not yet"` on `antt-landing-gate`, `antt-release-macos`, `rattle-bootstrap-weekly`, `windows-model-functions`, `repo-checks`, and `first-proof-tutorial`.
- **Weak-contract detection for proved code.** [`stack/orm/proof_controls.py`](https://github.com/openrattleorg/stack/blob/main/orm/proof_controls.py) plants 13 hand-written bugs in `orm/src/sql.rt` to ensure proofs reject them, guarding against the "misleading contracts" hole in [`rattle/docs/THREAT_MODEL.md`](../rattle/docs/THREAT_MODEL.md). Extending this systematically to `crypto`, `http::head`, and future proved crates needs automated discovery rather than only hand-picked edits.
- **Reuse of the existing test harness.** Open Rattle already isolates each `#[test]` in its own process via [`rattle/bazel/harness/protocol.rt`](../rattle/bazel/harness/protocol.rt) (`PASSED = 50`, `RETURNED_AN_ERROR = 51`, `NO_SUCH_TEST = 52`), documented in [`rattle/tests/runner/README.md`](../rattle/tests/runner/README.md). A mutation layer can sit directly on top of that protocol without building a second test framework.

Why an RFC is needed before implementation:

1. Adding `stack/mutants` requires adding a word to [`NAMING.yaml`](../NAMING.yaml) (`mutants` is not listed today) and registering the crate in [`stack/test.sh`](https://github.com/openrattleorg/stack/blob/main/test.sh), which is an owned path in [`.github/CODEOWNERS`](../.github/CODEOWNERS).
2. Changing how CI runs negative controls touches [`.github/CODEOWNERS`](../.github/CODEOWNERS) paths (`stack/controls.py`, `stack/rattle.sh`, `stack/test.sh`) and free-runner budget ([`DECISIONS.yaml`](../DECISIONS.yaml)).
3. [`HIGHER-MODEL-OPINION.yaml`](../HIGHER-MODEL-OPINION.yaml) (`2026-12-23-look-around`) requires a design note before adding code that starts a child process.
4. Draft PR [#4406](https://github.com/openrattleorg/rattle/pull/4406) (`stack/port`) includes a minimal v0.1 2-family line-oriented `mutate.rt`. Settling the shared crate design avoids duplicating mutation logic across crates.

# Guide-level explanation

Following the pure-leaf pattern of [`stack/no-panic`](https://github.com/openrattleorg/stack/blob/main/no-panic/README.md), `stack/mutants` is a standard-library-only `.rt` crate (`#![forbid(unsafe_code)]`, zero I/O, zero subprocesses, depends only on `json` or std).

Given `.rt` or `.rs` source text (and optionally a unified diff, line filter, function filter, or operator-family preset), it produces deterministic mutant records:

- **Discovery (`scan`):** returns `Vec<MutantSite>` with stable ID, mutator family, 1-based line/column, exact byte span, original slice, replacement slice, enclosing function name, and whether the site is safe for mutant schemata.
- **Patching (`apply_patch`):** replaces one exact byte span for single-mutant runs — used by proof oracles (`proof_controls.py`) and exact-mapping controls (`controls.py`).
- **Schemata emission (`emit_schemata`):** wraps schemata-safe expression sites in a single-compile selector (reading one active-mutant ID supplied via environment variable or hook) so an unproved crate compiles **once** instead of once per mutant.
- **Outcome evaluation (`score`):** computes kill rate in basis points (`score_bps` in `0..=10000`), enforces fail-closed thresholds (`min_score_bps`, `max_survivors`, `max_unviable_rate_bps`, optional baseline `max_drop_bps`), and fails when `total == 0`, when the unmodified baseline fails, when stale build artifacts are detected, or when all mutants are unviable.
- **Reporting (`to_json` / `to_markdown`):** emits deterministic JSON (schema versioned, strict keys) and concise Markdown survivor summaries with triage context.

Contributors still write high-precision exact-mapping controls in `stack/controls.py` for critical invariants (`crypto`, `tls`, `http3`, `x509`). `stack/mutants` **complements** `controls.py` rather than deleting it: it flags unguarded branches introduced in PR diffs, suggests candidate controls/tests, and (if Phase 2 benchmarks confirm a net speedup) runs bulk mutation sweeps via 1-compile schemata.

# Reference-level explanation

## Architecture and separation of concerns

1. **Pure leaf core (`stack/mutants`, `.rt`):**
   - Contains no filesystem calls, no network calls, no `unsafe`, and no child processes.
   - Complies with [`.github/scripts/source_language.py`](../.github/scripts/source_language.py) (`.rt` only; no new `.rs`, `Cargo.toml`, Python, or shell files).
   - Follows [`NAMING.yaml`](../NAMING.yaml): uses the Rust-aligned plain word `mutants` (as in Rust's `cargo-mutants`), avoiding any invented name, brand, or nickname.
   - Adds a standalone unit test suite in `src/tests.rt` plus negative controls in `stack/controls.py`.
2. **Execution layer (existing runners first):**
   - **Phase 1–2** reuse existing [`stack/controls.py`](https://github.com/openrattleorg/stack/blob/main/controls.py) and [`stack/orm/proof_controls.py`](https://github.com/openrattleorg/stack/blob/main/orm/proof_controls.py) to consume exported mutant lists — no new Python/shell scripts are introduced.
   - A native Rattle CLI runner spawning the compiler or test harness waits for `std::process::Command` from [`rfcs/1604-process-spawn.md`](1604-process-spawn.md) (and stays explicitly scoped out of this crate's v0.1).

## Syntax-aware lexer and safe skip zones

Unlike S-expression mutation tools, `.rt` and `.rs` require a syntax-aware scanner (extending the comment/string/`#[cfg(test)]` handling already proven in [`stack/no-panic`](https://github.com/openrattleorg/stack/blob/main/no-panic/README.md)):

- Never mutate inside line/block comments, string/raw-string/char literals, attributes, `use`/`mod`/`extern`/`const`/`static` declarations, type signatures, generics `<T>`, lifetime annotations, match-arm patterns, or `include_str!`/`include_bytes!`.
- Skip `#[cfg(test)]` items, `#![cfg(test)]` files, `specs/`, `lemmas/`, and `proofs/` unless a caller explicitly opts into contract mutation.
- Honor anchored suppression comments (`// mutants: ignore` / `// mutants: ignore <family>: <reason>`) requiring a non-empty reason, mirroring `// no-panic-ok: WHY`.
- Track enclosing function name and brace depth with an explicit recursion/depth cap so malformed or deeply nested inputs fail safely without overflowing the stack.

## Mutator families (staged rollout)

Start with the lowest-noise families and expand only when measured unviable rates stay low:

- **Tier 1 (`fast`):** `boundary` (`<`/`<=`, `>`/`>=`), `cond_neg` (`<`/`>=`, `>`/`<=`, `&&`/`||`), `eq_neg` (`==`/`!=`, unary `!` removal), `bool_const` (`true`/`false`), `branch` (force `if` condition to `true`/`false`), `arith` (binary `+`/`-`, `*`/`/`).
- **Tier 2 (`standard`, after measuring Tier 1):** `bitwise`, `const_num` (`0`/`1`/`-1`), `incr_decr`, `negate_arith`, `return_val`, `arg_swap` (pure non-commutative binary ops).
- **Tier 3 (`strong`, opt-in):** `float_const`, `str_const` (excluding I/O/error/FFI strings), `cond_drop`.

## Rattle-specific kill classification

Because Rattle defaults to `--panic abort` (status `132` via `SIGILL`, per [`rattle/bazel/run_tests.sh`](../rattle/bazel/run_tests.sh) and [`rfcs/2080-unwinding.md`](2080-unwinding.md)) and `--unproved` builds have no memory-safety guarantee ([`rattle/docs/THREAT_MODEL.md`](../rattle/docs/THREAT_MODEL.md)), classifying raw exit codes in isolation is wrong for two reasons:

1. **Expectation matters (`#[should_panic]`).** In [`rattle/bazel/run_tests.sh`](../rattle/bazel/run_tests.sh), status `50` (`PASSED` in [`protocol.rt`](../rattle/bazel/harness/protocol.rt)) is a *pass* for a normal test but a *failure* (`"didn't panic"`) for a `#[should_panic]` test; status `132` with a matching message is a *pass* for `#[should_panic]`.
2. **A failing `assert!` ends with `132`, never `51`.** `protocol.rt` exits `51` only when a test *returns* a failure (`Err` or non-zero `u8`). Most tests in `stack/` fail via `assert!`, which panics with `132` — and outside unconfined crates a failed assertion prints no message ([`rattle/tests/runner/README.md`](../rattle/tests/runner/README.md), Limits).

Therefore, classification starts from the **runner's own verdict** (comparing against the unmodified baseline where every selected test passed), then records *how* it failed — mirroring `HOW_A_TEST_FAILS` (`{"panicked", "returned an error", "did not panic"}`) in [`stack/controls.py`](https://github.com/openrattleorg/stack/blob/main/controls.py). For `stack/` (Phases 1–2), [`stack/rattle.sh`](https://github.com/openrattleorg/stack/blob/main/rattle.sh) (`run_test`) is the verdict oracle; note that it differs from [`rattle/bazel/run_tests.sh`](../rattle/bazel/run_tests.sh) on `#[should_panic(expected = "...")]` because `stack/rattle.sh` matches the expected text anywhere in the combined output (`grep -qF`), whereas `run_tests.sh` extracts only the panic message (`has_message`). A shared panic-message check is required before comparing `#[should_panic]` mutation scores across the two runners:

| Runner observation (after baseline passed) | Failure kind / Status | Counts as killed? |
|---|---|---|
| Clean compile/build fails | `unviable` | No (tracked in `unviable_rate_bps`) |
| Test passes under the active runner (`:50`, or `panics:132` matching expected text) | `survived` | No |
| Test fails with `51` (`"returned an error"`) | `killed_error_return` | Yes |
| `#[should_panic]` test exits `50` (`"didn't panic"`) | `killed_did_not_panic` | Yes |
| `#[should_panic]` test exits `132` without matching expected message | `killed_panic` (`message_mismatch`) | Yes by default (tracked separately; see Unresolved questions) |
| Normal test exits `132` (`"panicked"`, `SIGILL`) | `killed_panic` (`ambiguous_sigill` if no panic-hook/assertion evidence) | Yes in default mode (most `assert!` failures end with `132`); in opt-in strict mode, ambiguous `132` without panic evidence is reclassified as `crashed` |
| Unwinding panic exits `101` (`--panic unwind`, [`rfcs/2080-unwinding.md`](2080-unwinding.md)) on a non-`should_panic` test | `killed_panic` (distinct exit code from `SIGILL`) | Yes |
| Test exits `133` (`"ran out of room"`, `SIGTRAP` — stack or heap exhaustion) | `resource_exhausted` | No (no verdict, matching `stack/controls.py`) |
| Test exits `124` (`"timed out"`) | `timeout` | No (tracked separately, never hidden as pass) |
| Both plain and I/O harnesses return `52` (`NO_SUCH_TEST`) — or the single `stack/rattle.sh` harness returns `52` | `error` (fail-closed) | Run fails with error (an initial `52` from the plain harness before trying the I/O harness is normal in `run_tests.sh`) |
| Any other signal/exit status (e.g. `SIGSEGV`, `SIGABRT`, unexpected code) | `crashed` | No by default (prevents UB traps inflating score) |

Status `132` is ambiguous in `--unproved` builds because Rattle panics raise `SIGILL`: a named-test match alone does **not** prove the trap came from an assertion rather than an illegal instruction. Recording `ambiguous_sigill` separately (and reclassifying it as `crashed` in opt-in strict mode) keeps default scores accurate for `assert!`-based tests without hiding `--unproved` signal ambiguity. As [`skills/redtest/SKILL.md`](../skills/redtest/SKILL.md) notes, build errors, resource exhaustion, timeouts, and crashes are not valid controls.

Runners must also fail closed on: missing target file, path escape or symlink escape, failing unmodified baseline, mutated source left dirty on exit, and stale build artifacts (verifying the target crate was actually rebuilt for the active mutant or schemata binary).

## Dual oracle modes: test vs proof

- **Unproved test oracle (Schemata allowed):** 1-compile mutant schemata may be used for pure/unproved `stack/` crates to avoid rebuilding per mutant. Each mutant runs against the isolated test harness; baseline run with an inactive ID must pass 100% before scoring.
- **Proof oracle (single-mutant patch only):** Mutant schemata **must not** be used on proved crates (`crypto`, `http::head`, `orm::sql`), because injected branches and environment reads alter purity and break proofs. Proof mutation always uses single-mutant source patching (like [`stack/orm/proof_controls.py`](https://github.com/openrattleorg/stack/blob/main/orm/proof_controls.py)) to confirm the prover refuses weakened implementations and catch overly weak contracts.

## Incremental execution and CI budget

To stay within GitHub free runners ([`DECISIONS.yaml`](../DECISIONS.yaml)):

- Filter mutant discovery by unified diff hunks (`--diff` / `--lines` / `--fn`), with optional caller expansion.
- Support deterministic sharding (`K/N`) and content-hash history caching (keyed on target source hash, mutator ID, and test suite hash) so unchanged mutants are not re-run.
- Enforce baseline ratchet (`score_bps` drop capped by `max_drop_bps`) so suites tighten monotonically without forcing 100% scores over equivalent mutants.

## Phased rollout and exit criteria

1. **Phase 0 (this RFC):** settle crate name, scope, kill semantics, proof-vs-test split, and relationship to `stack/port`'s draft `mutate.rt` ([#4406](https://github.com/openrattleorg/rattle/pull/4406)).
2. **Phase 1 (pure leaf discovery + PR-diff report):** add `mutants` to [`NAMING.yaml`](../NAMING.yaml) and `stack/mutants/` (Tier 1 families, lexer/skip zones, single-mutant patcher, scorer, JSON report, unit tests, and controls). Validate discovery against existing `stack/controls.py` tuples on sample crates. No CI slowdown: offline/advisory only.
3. **Phase 2 (pilot mutant schemata on 1–2 pure crates):** benchmark schemata vs `controls.py` rebuild-per-control on a pure non-I/O crate (e.g., `json`, `csv`, or `ui`). Measure `score_bps`, `unviable_rate_bps`, false-kill rate from crashes, and wall-clock CI time.
   - **Stop/pivot gate:** if schemata slows Rattle compilation enough that net CI time does not improve, or if `unviable_rate_bps` / crash noise is too high, keep `stack/mutants` strictly as an offline/PR-diff generator suggesting tests and `controls.py` entries rather than replacing any CI control execution.
4. **Phase 3 (proof-oracle integration and checklist gaps):** wire single-mutant discovery into [`stack/orm/proof_controls.py`](https://github.com/openrattleorg/stack/blob/main/orm/proof_controls.py) (and future proved crates like `crypto` / `http::head`), then evaluate filling `"not yet"` mutation gaps in [`REDTEST-CHECKLIST.yaml`](../REDTEST-CHECKLIST.yaml).
5. **Alignment with `stack/port` ([#4406](https://github.com/openrattleorg/rattle/pull/4406)):** once `stack/mutants` lands, replace or delegate `stack/port`'s minimal 2-family `mutate.rt` to `stack/mutants` so there is one mutation core in `stack/`.

# Soundness and the trusted base

- **No expansion of the trusted base for proving.** `stack/mutants` is an unproved, zero-I/O testing library in `stack/`. It adds no axioms, no compiler flags, no MIR instructions, no foreign calls, and no proof tactics.
- **No false proofs possible.** Proof-oracle mutation runs on a temporary copy of a proved crate and requires the existing unmodified prover (Rattle + AnTT) to reject the mutant; it never edits trusted checker code or skips verification.
- **Unproved schemata never ships.** Mutant schemata binaries are built solely in temporary test directories with `--unproved` and never linked into production artifacts or shipped crates (matching how `rattle_test` erases `#[test]` items).
- **No weakened existing gates.** All existing exact-mapping controls in [`stack/controls.py`](https://github.com/openrattleorg/stack/blob/main/controls.py) remain intact unless a future PR shows equivalent or stronger coverage on measured data.
- **Owned-path changes are explicit.** Implementation PRs touching [`stack/test.sh`](https://github.com/openrattleorg/stack/blob/main/test.sh), [`stack/controls.py`](https://github.com/openrattleorg/stack/blob/main/controls.py), or [`stack/rattle.sh`](https://github.com/openrattleorg/stack/blob/main/rattle.sh) will carry a `## Soundness` section and wait for maintainer review per [`.github/CODEOWNERS`](../.github/CODEOWNERS).
- **Child processes remain gated.** Because the leaf crate performs zero I/O and spawns no processes, it complies with [`HIGHER-MODEL-OPINION.yaml`](../HIGHER-MODEL-OPINION.yaml) (`2026-12-23-look-around`). Any future native CLI runner must wait for [`rfcs/1604-process-spawn.md`](1604-process-spawn.md).
- **Threat model update:** none required for Phase 1–2 (test-only tool); if a future phase alters what CI treats as trusted proof evidence, update [`rattle/docs/THREAT_MODEL.md`](../rattle/docs/THREAT_MODEL.md) in that PR.

# Drawbacks

- **Not on `PLAN.yaml` today.** Competes for review attention with active priorities (`#1194`, `#640`, `#1162`, `#226`, `#234`, `#235`). Phasing keeps Phase 1 small and isolated.
- **Equivalent mutants and noise.** Automated mutation produces equivalent mutants (e.g., dead capacity hints or redundant bounds checks). Without disciplined suppression reasons and baseline ratchets, teams waste time triaging noise.
- **Scanner maintenance.** Because Rattle lacks a public reusable AST crate for `stack/` today, a syntax-aware lexer can lag behind new syntax features (e.g., proc macros in `#226`). Unrecognized constructs must fail closed (skip safely rather than mis-mutate).
- **Schemata overhead.** Injecting dynamic branch guards can slow down compilation or change register allocation/stack usage in `--unproved` builds, which is why Phase 2 has an explicit stop/pivot gate.

# Alternatives

1. **Do nothing (keep hand-written `stack/controls.py` only).** Exact-mapping controls remain high-precision, but file size (over 17,600 lines), CI runner usage (~16 shards × 9–17 min per full run), and blind spots between hand-picked lines continue to grow linearly with every new crate.
2. **Write an external Python mutation harness.** Rejected because [`.github/scripts/source_language.py`](../.github/scripts/source_language.py) refuses new Python/shell scripts outside `KEPT`, and an external script cannot be reused as a Rattle library by other crates or tests.
3. **Use an existing S-expression mutation tool directly.** Does not parse `.rt` or `.rs` syntax safely and cannot share code inside `stack/`.
4. **Keep mutation logic inside `stack/port` ([#4406](https://github.com/openrattleorg/rattle/pull/4406)).** Mutation testing is useful across all 66+ crates and proof controls, not only for porting external libraries; coupling it to `stack/port` would force unrelated crates to depend on porting helpers.
5. **Replace `stack/controls.py` wholesale.** Rejected: `controls.py` enforces 1-to-1 links between a specific regression and a specific named test, which generic "any test killed it" mutation scores do not guarantee.

# Prior art

- **PITest (Java):** popularized fast bytecode-level mutation families, kill-rate thresholds, equivalent-mutant triage, and incremental history caching.
- **`cargo-mutants` (Rust):** demonstrates practical Rust-ecosystem naming (`mutants`), source-level skipping, diff-focused CI sweeps, and honest separation between missed, caught, unviable, and timeout outcomes.
- **Mutant schemata (Untch, Offutt, Harrold):** compiling all mutants into one guarded artifact switched by a runtime ID to eliminate per-mutant compilation overhead.
- **Open Rattle itself:** [`stack/no-panic`](https://github.com/openrattleorg/stack/blob/main/no-panic/README.md) (pure leaf `.rt` scanner with `#[cfg(test)]` skipping and justified inline suppressions), [`stack/controls.py`](https://github.com/openrattleorg/stack/blob/main/controls.py) (exact-mapping negative controls), [`stack/orm/proof_controls.py`](https://github.com/openrattleorg/stack/blob/main/orm/proof_controls.py) (proof-rejection controls), and [`rattle/tests/runner/README.md`](../rattle/tests/runner/README.md) (process-isolated `50/51/52` harness).

# Unresolved questions

- **Crate placement:** should the pure core live at `stack/mutants/` (reusable by `stack/port` and other crates, requiring `mutants` in `NAMING.yaml` and a line in `stack/test.sh`) or under `rattle/tools/mutants/`?
- **Disambiguating status `132` (`SIGILL`) without panic messages:** outside unconfined crates, failed assertions print no message ([`rattle/tests/runner/README.md`](../rattle/tests/runner/README.md), Limits). Should `stack/mutants` rely on default-mode `run_tests.sh` verdicts (marking `132` with `ambiguous_sigill`) until panic output or unwinding (`101`) is more widely available, or introduce a separate signal/hook marker in the test harness?
- **`#[should_panic(expected = "...")]` message-mismatch policy:** when a mutant changes the panic message of a `#[should_panic]` test (`"panicked without the expected message"`), should it count identically to `killed_panic` or be bucketed separately so message-text sensitivity doesn't mask missing logic assertions? Also decide whether to align `stack/rattle.sh`'s full-output `grep -qF` match with `run_tests.sh`'s panic-message-only `has_message` check so a test printing the expected text before a different panic cannot diverge between runners.
- **Schemata switch mechanism:** environment variable read once per test process (matching `rattle_test`'s one-process-per-test model) vs an explicit test-harness argument/global hook?
- **Equivalence suppression syntax:** should inline suppressions use `// mutants: ignore <family>: <reason>` (parallel to `// no-panic-ok: WHY`) or an external allowlist file reviewed in PRs?
- **Relationship to `#4406` (`stack/port`):** should `#4406` drop/slim its `mutate.rt` once `stack/mutants` lands, or keep its minimal interface re-exporting from `stack/mutants`?
- **CI integration policy:** should Phase 2 run only on `workflow_dispatch`/nightly until runner-time savings are proven on real `stack/` crates, keeping PR checks unchanged in the meantime?

# What was decided when this was accepted

The numbers follow the questions above. A later pull request may change an answer with a measurement that speaks against it.

1. **Placement:** `stack/mutants`, with `mutants` in `NAMING.yaml`.
2. **Status `132`:** the default mode, with the runner's verdict and `ambiguous_sigill` counted apart. No new signal in the test harness.
3. **`#[should_panic(expected = ...)]`:** another message counts as killed, in a bucket of its own. That `stack/rattle.sh` reads the message as `run_tests.sh` does is a pull request of its own, before any score is compared across the two runners.
4. **Schemata switch:** Phase 2 decides it with its measurement. Phase 1 has no schemata.
5. **Suppressions:** inline, `// mutants: ignore FAMILY: REASON`, and an empty reason is an error.
6. **`stack/port` (#4406):** it leaves its `mutate.rt` out and uses `stack/mutants` when that is there, so there is never a second mutation core.
7. **CI:** nothing on pull requests until Phase 2 has shown that a run gets shorter. Until then only by hand or at night, within the free runners, and no control of `stack/controls.py` is removed for it.

Phase 1 is wanted now. Phase 2 starts when Phase 1 has been used on at least two crates and its report found a line that no test guarded.

# Revisions

- 2026-12-30: first draft.
- 2026-12-30: revised outcome classification after review on #5954 (CodeRabbit, `@qsaiwolf`, `@papaonlegs`): start from `run_tests.sh`'s verdict to honor `#[should_panic]` expectations, distinguish `51` (error return) from `132` (how failing `assert!` ends via `SIGILL`) with explicit `ambiguous_sigill` tracking and strict-mode reclassification (without treating a named-test match alone as proof of panic), add explicit rows for `101` (unwinding panic leaving `main`), `133` (`SIGTRAP` / out of room), and `124` (timeout), add `#[should_panic]` message-mismatch open question, update `stack/controls.py` and `stack/` counts to approximate figures verified against `main` (~4,700 controls, 66 crates, >17,600 lines, >1,100 `.rt`/`.rs` files), and fill in RFC PR `#5954`.
- 2026-12-30: follow-up on #5954 (CodeRabbit, `@papaonlegs`): name `stack/rattle.sh` as the verdict oracle for `stack/` and note its `#[should_panic]` full-output `grep -qF` difference vs `run_tests.sh`'s panic-message-only `has_message` check (requiring a shared check before comparing scores across runners), and clarify that status `52` (`NO_SUCH_TEST`) is an error only after every harness misses the test (an initial `52` from the plain harness before the I/O harness is normal).
