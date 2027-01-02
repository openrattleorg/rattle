- Start date: 2026-12-30
- RFC PR: #8991
- Tracking issue: #1612

# Summary

This RFC narrows soundness class `C116` (`antt/docs/soundness-record.md:18,412`) in three layers: (1) forbidding tactics, `unfold … in`, and every synthesized instance lookup directly inside `axiom` signatures and their `unfolding` guards (preserving explicit instances, binders, and structural implicit inference without lookup); (2) enforcing unconditional fail-closed propagation of kernel and elaborator resource limits (`⊥`) across conversion, batched clause checks, and tactic proof checks so a limit can never trigger a fallback branch or degrade into a taint mark; and (3) tracking transitive `type_choice_sensitive` and `body_choice_sensitive` taint bits under the §4.14 guard rule so that any `axiom` whose signature or actually unfolded cone depends on a budget- or order-sensitive elaboration choice is rejected with a deterministic provenance witness. Host-supplied file/library ordering remains outside this RFC.

# Motivation

In AnTT, an `axiom` is part of what a project explicitly trusts (`--allow-axioms`, `antt-project.json`). For that trust boundary to mean what the author wrote, the term the kernel receives for an allowed `axiom` must not silently shift across runs, caches, unfolding orders, step limits, or interfaces vs. sources.

`C116` records that today what AnTT fills in — **in or beneath** an allowed axiom's statement — can depend on:

1. **Direct synthesis in `axiom` signatures:** `antt/crates/antt-refiner/src/decl.rs` currently rejects only pretypes, holes, and hidden names inside an `axiom` type. Tactics (`grind`, `simp`, `first_of`, …), `unfold … in`, and synthesized instance lookups are still accepted directly inside an `axiom` statement or its `unfolding` guard.
2. **Limit-dropping fallbacks in the elaborator:** resource limits hit during conversion, batched checks, or tactic proof verification must fail closed unconditionally instead of being coerced into a negative answer or fallback branch. *(Per `#1612`, specific live limit-drop sites identified in the `5c81bddb7` audit were reported privately via GitHub Security Advisories and are intentionally omitted from this public RFC.)*
3. **Definitions *beneath* axioms (unfolded cones):** even when direct `axiom` signatures are clean — and our census at `5c81bddb7` shows all 6 non-test `axiom` declarations across 4 files (`Axiom.antt`, `prim.core.antt`, `coded/src/Choice.antt`, `tools/translate/base/src/Base/Choice.antt`) are already free of tactics, `unfold … in`, and synthesized instances — a definition whose body is actually unfolded beneath an allowed axiom can invoke `grind`, `grind_qf`, `simp`, `first_of`, etc. at a data position. `soundness-record.md:18` notes that `⊥` has already been derived at default limits in roughly ten made-up shapes this way.

The census of `41,644` tracked `.antt` files at `5c81bddb7` establishes **0 non-test declarations** affected among the 6 surveyed direct `axiom` signatures (**Layer 1**). That census does **not** establish the migration cost of changing `ResourceLimit` handling across all declarations (**Layer 2**); any existing suite or library that depends on retries or fallbacks after a `ResourceLimit` is treated as migration work. Layer 3 needs a settled contract in this RFC: what counts as a choice-sensitive elaboration, how §4.14 guards govern propagation, when enforcement becomes authoritative across `.oantt` / `.iantt` artifacts, and what authors see when an axiom is refused.

# Guide-level explanation

Once this RFC lands, three rules govern `axiom` declarations and resource limits:

1. **Keep `axiom` statements direct.** Write an `axiom`'s type using explicit definitions, universe `{ℓ}` binders, explicit instance arguments, and structural implicits. Calling a tactic (`grind`, `simp`, `first_of`, …), writing `unfold … in`, or triggering any synthesized instance lookup directly inside an `axiom` signature or its `unfolding` guard is rejected with an error naming the construct and its exact source span:

   ```text
   error[TacticInAxiomStatement]: `grind` cannot appear in an `axiom` statement
    --> src/Foo.antt:4:18
     |
   4 | axiom bad : Eq (grind) zero
     |                  ^^^^^
   note: lift the term into a definition if needed, or state the axiom directly
   ```

   Passing an explicit instance argument, binding an instance-implicit parameter *inside an axiom or record type* (such as `Eps.pick : (α : Type ℓ) ⦃c : Coded α⦄ → ∥ α ∥₁ → α`), or relying on plain structural implicit inference without instance lookup remains allowed.

2. **A limit always fails — it never falls through.** Whenever the kernel or elaborator hits a step, memory, stack, byte, nesting, or body limit inside a comparison, batched clause check, or tactic proof check, the declaration fails unconditionally with `ResourceLimit` rather than treating the question as `false`, trying another clause or `first_of` branch, or converting the limit into a taint mark.

3. **No choice-sensitive definitions unfolded beneath an `axiom`.** If a definition's type or body uses a construct whose elaborated term may depend on heuristic cutoffs, unfolding order, or search counts (for example `grind` / `grind_qf` choosing a value at data, `simp` / `rw` / `search` choosing among lemmas or places past a bound, `first_of` passing over a capped candidate, or a tactic-filled `unfold … in`), the checker marks that part **choice-sensitive** — and propagates the mark under AnTT's §4.14 guard rule. Normal theorems and functions may freely use such definitions. Only an `axiom` is refused if its signature or actually unfolded cone touches one:

   ```text
   error[ChoiceSensitiveAxiomCone]: axiom `Foo.bad` rests on a choice-sensitive definition
    --> src/Foo.antt:12:7
     |
   12 | axiom bad : P helper
      |       ^^^
   note: provenance:
     `Foo.bad` references `Foo.helper` (in its type, guard ∅)
     `Foo.helper` (abbrev, guard ∅) unfolds `Foo.pick` (abbrev, guard ∅)
     `Foo.pick` used `grind` at a data position (src/Foo.antt:5:12)
   help: replace the tactic in `Foo.pick` with an explicit term, or make `Foo.pick` abstract (remove `abbrev`) so `guard(Foo.pick) = {Foo.pick}` is not entailed by ∅
   ```

# Reference-level explanation

## Layer 1 — Direct `axiom` signature restriction

Layer 1 has no dependency on Layer 3's open questions and can ship now as a separate PR while keeping `C116` open.

- **Scope:** Any declaration with `sealing.axiom == true` in `antt/crates/antt-refiner/src/decl.rs`.
- **Mechanism:** Set a dedicated read-mode flag `in_axiom_statement = true` (separate from the existing signature-reading mode used for hole-standing assumed signatures) while checking both the axiom's signature (`self.signature(...)`, `decl.rs:287`) and its `unfolding` guard (`self.guard(sealing.unfolding)`, `decl.rs:280`; `antt/crates/antt-refiner/src/seal.rs:238`).
- **Rejected directly in `axiom` statements and their `unfolding` guards (v1):**
  1. Any tactic call (including `grind`, `grind_qf`, `simp`, `rw`, `rw⁻¹`, `grw`, `cc`, `omega`, `search`, `hlevel`, `assumption`, `reify`, `first_of`, and plug-in tactics).
  2. Any `unfold … in` expression (`Text::Unfold`).
  3. **Every** synthesized instance lookup (v1 rejects all synthesized instance lookups directly inside an `axiom` signature or its `unfolding` guard, not only those flagged as budget-sensitive).
- **Explicitly allowed (positive controls):**
  - Universe binders `{ℓ}` and explicit universe instantiation `{ℓ, ℓ'}`.
  - Explicit instance arguments (supplied directly in the text without synthesis).
  - Implicit parameter *binders* (`{x : A}` and `⦃c : C⦄` in `axiom` or referenced `record`/`data` types).
  - Plain structural implicit inference forced directly by unification without instance lookup or tactics (if a structural implicit unfolds a choice-sensitive definition, Layer 3 catches it).
  - Clean `unfolding` guards containing no tactics, `unfold … in`, or synthesized instance lookups (though per §4.14 an `axiom` has no body to read under that guard).
- **Diagnostics and test coverage:** One dedicated error variant per class naming the exact construct and source span (`TacticInAxiomStatement`, `UnfoldInAxiomStatement`, `InstanceSearchInAxiomStatement`). Tests must cover each rejection (in both the signature and the `unfolding` guard) asserting diagnostic code and span, alongside positive controls for explicit instances, binders, and structural implicit inference without lookup.

## Layer 2 — Unconditional fail-closed limit propagation (`⊥`)

**Invariant (unconditional):** For every call to the kernel or elaborator evaluator made during checking, unification, clause confirmation, or tactic execution, a `ResourceLimit` result (`Stopped::Limit`, `Answer::Limit`, `Said::Limit`, or `at_a_limit()`) must propagate as failure (`⊥`) and must **never** be coerced into `false`, `Differs`, `TypeMismatch`, `IllTyped`, `None`, or a Layer 3 taint mark to trigger another branch.

Implementation requirements (tracked and patched privately per `#1612` before public disclosure):

1. Every unification/constraint entry point propagates `ResourceLimit` immediately and never overwrites an existing failure.
2. Every clause-confirmation / batched kernel check propagates `ResourceLimit`, declined, and internal errors unconditionally instead of falling back to per-clause execution. If existing suites depend on retries or per-clause fallback after a limit, updating those suites is migration work — never a reason to relax the invariant.
3. Every tactic proof-check boundary distinguishes kernel resource limits from ill-typed proof terms so a limit always aborts rather than triggering backtracking or `first_of`.
4. Lookup paths distinguish suggestion-only fallbacks from committed elaborations, keeping committed lookups fail-closed.

**Distinguishing Layer 3 heuristic cutoffs from `ResourceLimit`:**

- A **heuristic cutoff** is an internal tactic budget, search depth, candidate count, or cut (`chose-data`, `met_a_bound`, or `first_of` skipping a candidate that stopped at its own soft cutoff without hitting a kernel/elaborator limit). Checking still succeeds with a chosen term, and Layer 3 marks the enclosing type or body choice-sensitive.
- A **`ResourceLimit`** is a kernel or elaborator step, memory, stack, byte, nesting, or body limit. It is **never** a heuristic cutoff: it must end checking immediately with `⊥` and may never be caught to fall through or merely record a taint bit.

## Layer 3 — Definitions beneath axioms (choice-sensitivity tainting)

### What counts as choice-sensitive (`C`)

Because an `unfolding` line can open a definition that is otherwise sealed (`f.@unfolding`, see `antt/crates/antt-elab/src/by_need.rs:13,125-138`), each declaration `d` carries **two separate bits** — **`type_choice_sensitive(d)`** and **`body_choice_sensitive(d)`** — plus a **required** provenance witness `(kind, span, optional_dep)` whenever either bit is `true`:

1. **Direct trigger during elaboration of `d`'s type (`type_choice_sensitive`) or body (`body_choice_sensitive`):**
   - A tactic filled a goal or premise where a **data** value or unforced instance was chosen (`grind`, `grind_qf`, `search`, `simp`, `rw`, `rw⁻¹`, `grw`, `cc`, `omega`, `hlevel`, `assumption`, `reify`, or a plug-in tactic). Under the v1 default, this applies to all tactic-filled terms including purely propositional (`IsProp`) proofs that hit no bound; see Unresolved Question #1 for a possible future exemption.
   - A tactic hit a **heuristic cutoff** (an internal bound/count/cut that changed which branch or lemma was tried, such as `chose-data`, `first_of` passing over a call that stopped at a tactic cutoff or left an argument blank, or `met_a_bound`). Hard `ResourceLimit`s are handled by Layer 2 and never reach tainting.
   - An `unfold … in` occurred whose constant choice depends on free/idle variables or comparison size.
   - An instance lookup selected among multiple candidates by import/line order or fell back after a refusal.
2. **Transitive propagation (§4.14 guard rule):**
   Following `antt/docs/elaborator/s4-bidirectional-rules.md` §4.14 (`R4.14.1`–`R4.14.5`, `R4.14.9`) and §4.15 (`unfold ḡ in e`), every definition `e` has a guard `guard(e)`:
   - an **abstract** definition (the default) has guard `@{e}` (its own symbol, which entails its `unfolding` line's guards);
   - an `abbrev` **with** an `unfolding` line has guard `ψ′` (its line's reduced guards);
   - a plain `abbrev` (no `unfolding` line) has the **empty guard** `∅` (unfolds everywhere);
   - an `unfolding` bundle `K = (f, g)` has guard `@{K}`.

   Elaborating a section of `d` runs under an ambient guard `ψ`:
   - for `d`'s **type**: `ψ = ∅` (R4.14.4: signatures are read with nothing unfolded), extended inside any `unfold ḡ in e` subexpression (§4.15) by the guards of `ḡ` (R4.14.3);
   - for `d`'s **body**: `ψ = ψ′` (the reduced guards from `d`'s `unfolding` line, R4.14.3–R4.14.4), extended inside any `unfold ḡ in e` subexpression (§4.15) by the guards of `ḡ`.

   The same propagation rule applies to **both** `type_choice_sensitive(d)` and `body_choice_sensitive(d)` under `ψ`:
   - **Type mark:** if the section references `e` and `type_choice_sensitive(e)` is `true`, propagate to the section's mark (`type_choice_sensitive(d)` or `body_choice_sensitive(d)`).
   - **Body mark:** propagate `body_choice_sensitive(e)` **only** when `ψ` entails `guard(e)` (R4.14.1–R4.14.2) **and** `e`'s body is actually opened/unfolded while elaborating that section.
   - **Permission to unfold alone does not propagate a body mark:** naming `e` on an `unfolding` line, or holding an ambient guard `ψ` that entails `guard(e)`, does **not** set `body_choice_sensitive(d)` if `e`'s body is never unfolded while elaborating `d` (for example, an unused or idle `unfolding` entry, or a stuck mention whose guard is not entailed).
   - Consequently, a sealed (abstract) theorem or lemma whose **type** is clean (`type_choice_sensitive = false`) and whose **proof body** uses `grind`/`simp`/`first_of` (`body_choice_sensitive = true`) does **not** taint an `axiom` unless a section read beneath that `axiom` actually unfolds its body under a guard entailing `@{e}`.

### Aligned sealing advice

Diagnostics must match §4.14 so authors are never told to seal an already abstract definition:

- If `body_choice_sensitive(e)` reaches an `axiom` `d`: (1) replace the choice-sensitive tactic in `e` with an explicit term; (2) if `e` is a plain `abbrev` (guard `∅`), make `e` abstract (remove `abbrev`) so `guard(e) = @{e}` is no longer entailed by `∅`; or (3) if `e`'s body was opened through an intermediate `abbrev` or `unfold … in` whose guard entails `guard(e)`, make that intermediate abstract or remove the `unfolding` entry / `unfold … in` that opens `e`'s body.
- If `type_choice_sensitive(e)` reaches an `axiom` `d`: sealing `e` does not clear it — `e`'s signature itself must be cleaned.

### How the checker records and persists it

- Add two compact per-item flags (`type_choice_sensitive`, `body_choice_sensitive`) to declaration rows (`Declared` in `antt-tree`/`antt-elab`), defaulting to clean (`false`) for core `.core.antt` primitives, with a **required** provenance record for each flag that is `true` (clean declarations carry no provenance entry).
- Persist both bits — and the required provenance record for every `true` mark — in `.oantt` module artifacts and `.iantt` interface files (`antt-formats` envelope bump from the current `FORMAT: u32 = 98` in `antt/crates/antt-formats/src/envelope.rs:12`, per `antt/docs/packaging.md` §4.3a), and in the `judged` / `judged-with-holes` records and record packs.
- **Missing mark fails closed (format version bump + row validation):** an artifact or interface written before these marks existed — or produced by a tool that does not record them — is **refused by its format version**. In addition, readers **must validate every applicable declaration row** even when `FORMAT` matches, refusing the artifact or interface if either `type_choice_sensitive` or `body_choice_sensitive` is absent or if a `true` mark lacks its provenance record (never reading a missing field as clean).
- **Cache reuse must depend on taint reads:** every `type_choice_sensitive` and `body_choice_sensitive` mark consulted during checking — including marks reached transitively through actually unfolded cones — must be recorded in the checker's reuse reads alongside the elaborated type/body terms. A mark-only edit (even when the elaborated term is unchanged) must invalidate every dependent cached record and force a recheck so a cached `axiom` can never skip `ChoiceSensitiveAxiomCone`; when all recorded marks and terms are unchanged, cache reuse remains allowed.
- When `antt print --standalone` or `antt report` runs on a project, include both flags in the trust/axiom diagnostics when an axiom is inspected or rejected.

### When enforcement becomes authoritative across modules and how to rebuild

- **Layer 3a** (in-memory, single-crate) is transitional and **not** authoritative across prebuilt `.oantt` artifacts or `.iantt` interfaces; cross-module `C116` narrowing is not claimed until Layer 3b lands.
- **Layer 3b** makes enforcement **authoritative across modules**: the `FORMAT` bump in `antt/crates/antt-formats/src/envelope.rs` (included in `--@ kernel`), persisted dual marks with required provenance, per-row validation, and taint-read tracking in cache reuse all ship together.
- **Rebuilding old artifacts and regenerating interfaces:**
  - Upgrading to the Layer 3b binary automatically invalidates older `.oantt` files and cache records via `FORMAT` inside `--@ kernel`. Running `antt check DIR` (or a normal Bazel rebuild) re-elaborates stale modules and writes fresh artifacts.
  - Pre-bump `.iantt` interfaces passed via `--interfaces` or `--recheck-links` fail closed with a format-version refusal. Users regenerate them from source with `antt interface DIR FILE` (or the build system's interface step), or run `antt check --no-cache` for one-shot verification from source.
- **Required four-way parity (including mark-only edits):** for any `axiom` and its transitive dependencies, checking must yield the same accept/reject decision (and deterministic witness when rejected) across all four paths:
  1. source (`--no-cache`);
  2. linked `.iantt` interfaces (`--interfaces` / `--recheck-links`);
  3. cold cache;
  4. warm cache — **including mark-only edits**, where a dependency's `type_choice_sensitive` / `body_choice_sensitive` bit or provenance changes without altering its elaborated kernel term.

### When the checker refuses

- **Only at `axiom` admission** (not when defining helper lemmas or functions): after `d`'s signature (and its group's `unfolding` line, if any) is elaborated, check every referenced item `e` in `d`'s type and actually unfolded cone under the §4.14 rule above. If `type_choice_sensitive(e)` is `true` — or `body_choice_sensitive(e)` is `true` for any `e` whose body was actually unfolded under a guard entailing `guard(e)` — reject `d` with `ChoiceSensitiveAxiomCone` and print a **deterministic provenance witness** from `d` to the originating construct and source span (chosen by stable, sorted dependency order so output does not vary across hash-map or run order; shortest-path diagnostics are optional, not required).
- **No silent downgrade:** an `axiom` that depends on a choice-sensitive definition cannot be allowed by `--allow-axioms` unless an explicit, separate flag is introduced (see Unresolved Question #3; default is **hard refusal**).

## Implementation plan (reviewable PRs)

1. **PR (Layer 1 — can land now, keeping `C116` open):** Add `in_axiom_statement` guard in `decl.rs` / `seal.rs` rejecting tactics, `unfold … in`, and every synthesized instance lookup in `axiom` signatures and their `unfolding` guards, with rejection tests (diagnostic + span) and positive controls (explicit instances, binders, structural implicit inference without lookup).
2. **Private fixes (Layer 2):** Fix the live limit-drop sites coordinated privately via GitHub Security Advisories, each with a failing regression test; migrate any existing suite that relied on retries after `ResourceLimit`.
3. **PR (Layer 3a — single-crate, transitional):** Add `type_choice_sensitive` / `body_choice_sensitive` taint flags + provenance tracking in `antt-refiner` / `antt-tactics` following the §4.14 guard rule, and enforce them at `axiom` declarations (in-memory, single-crate).
4. **PR (Layer 3b — authoritative cross-module enforcement):** Bump `FORMAT` in `antt/crates/antt-formats/src/envelope.rs`, persist both marks and required provenance in `.oantt` / `.iantt` artifacts and cache records, validate every row, record taint reads in cache reuse dependencies, and add four-way parity tests (source, `.iantt`, cold cache, warm cache) including mark-only edits.
5. **PR (Docs):** Update `antt/docs/soundness-record.md` (`C116`), `rattle/docs/THREAT_MODEL.md`, and `antt/docs/elaborator/codes/`.

# Soundness and the trusted base

- **What stops being trusted:** Implicit assumptions that kernel limits inside unification/clause batching are harmlessly retried, and that definitions unfolded beneath an `axiom` contain only deterministic, limit-independent terms.
- **What becomes trusted:** Nothing new enters the kernel's trusted base (`kernels/judge` and `kernels/proved` are unchanged). The taint flags live in the elaborator and artifact envelope (already trusted for elaborating surface syntax to kernel terms and for cache integrity per `antt/docs/what-accepted-says.md`).
- **Why this cannot make a false proof pass:** Every layer strictly *rejects* inputs that were previously accepted (monotonic restriction). It adds no admission path, weakens no kernel rule, and never skips a kernel check.
- **Threat model update:** Update `rattle/docs/THREAT_MODEL.md` alongside Layers 1 and 3b to record the narrowed `C116` surface (noting remaining host-level ordering items outside this RFC, such as lent files/libraries in another order).

# Drawbacks

- **Artifact format bump:** Persisting `type_choice_sensitive` / `body_choice_sensitive` in `.oantt` / `.iantt` requires a one-time `FORMAT` bump and regeneration of old artifacts and interfaces.
- **Potential false positives in Layer 3:** A plain `abbrev` (or an `abbrev` opened by a guard) that uses a deterministic proof tactic (for instance, `rw` proving an irrelevant `IsProp` field inside a record constructor) could taint an `axiom` that unfolds it unless `IsProp` erasure or a narrow allowlist is supported.
- **Does not by itself solve host ordering:** As `soundness-record.md:18` notes, lent files/libraries supplied in different orders by a host remain a separate front-end/host concern.

# Alternatives

1. **Full limit/order monotonicity checking (`E(w) ∈ {R(w), ⊥}`):**
   - *Pros:* Accepts strictly more programs (any tactic that happens to produce the same term under all limits/orders passes).
   - *Cons:* Hard to decide statically, expensive to verify dynamically (requires replay under altered limits/orders), and brittle as new tactics or memo tables are added. Tainting under §4.14 guards is sound, cheap (`O(1)` per dependency edge), compositional across `.iantt` interfaces, and gives deterministic diagnostics.
2. **Blanket syntactic ban on all tactics in any `abbrev` / `unfoldable` body:**
   - *Pros:* Simpler than tainting.
   - *Cons:* Breaks legitimate non-axiom libraries that use `simp`/`grind`/`rw` inside `abbrev`/`unfoldable` helpers without ever unfolding them beneath an `axiom`.
3. **Do nothing:**
   - Leaves `C116` open as an `F` (false-statement) soundness class where `⊥` can be accepted at default limits under allowed axioms.

# Prior art

- **Lean 4:** Forbids `sorry`/tactics directly inside `axiom` declarations (axioms have only a type, never a proof body), and tracks axiom usage transitively via kernel constants (`#print axioms`). However, Lean still allows tactics inside type expressions and `abbrev`s via `by`, which can produce limit- or order-sensitive definitions beneath an axiom — the exact gap Layer 3 closes.
- **Agda:** Restricts `postulate` to type signatures (no clauses), while still allowing instance search (`{{...}}`) and reflection macros inside types; `--safe` restricts unsafe features transitively across modules via interface flags (closely analogous to Layer 3's persisted `type_choice_sensitive` / `body_choice_sensitive` bits).
- **Coq / Rocq:** `Axiom` / `Parameter` declarations take types without proof scripts, and the kernel checks terms independently of `Ltac`, though `Ltac` terms/typeclass resolution inside a definition unfolded by an `Axiom` type can similarly shift meaning across resolution order.
- **F* / Verus:** Distinguish pure spec/ghost contexts from SMT-dependent proofs and track effect/totality qualifiers transitively across module interfaces — the same compositional design pattern used in Layer 3.

# Unresolved questions

1. **Should `IsProp` proof fields inside unfolded bodies avoid tainting?** Safe default for v1: taint *all* tactic-filled terms that are actually unfolded beneath an `axiom`, and only exempt `IsProp` if real libraries hit false positives.
2. **Do any existing suites need migration once Layer 2's unconditional `ResourceLimit` propagation lands?** The invariant itself is not open: a `ResourceLimit` always fails closed and never falls through. This question tracks only whether a dedicated migration issue is needed for suites that previously relied on retries.
3. **Should there be an escape hatch flag (e.g., `--allow-choice-sensitive-axioms`) for fuzzers or legacy experiments?** Recommended default: **no** for production checking (keep the trust boundary crisp).
4. **How should tactic memo collisions and plug-in tactics interact with tainting?** Recommended default: conservatively mark any plug-in tactic output as choice-sensitive (`type_choice_sensitive` or `body_choice_sensitive` according to where it ran) unless the plug-in explicitly certifies determinism.
5. **Exact diagnostic codes and wording:** Confirm `TacticInAxiomStatement`, `UnfoldInAxiomStatement`, `InstanceSearchInAxiomStatement`, and `ChoiceSensitiveAxiomCone` against `antt/docs/elaborator/codes/` conventions and RFC `0184` (diagnostic index).

# Revisions

- 2026-12-30: first draft, informed by the `5c81bddb7` audit of `#1612`.
- 2026-12-31: redacted live limit-drop file/line details from the public RFC text per `@manelsen` on `#1612` (reported privately via GitHub Security Advisories).
- 2026-12-31: narrowed summary wording from "closes" to "narrows" `C116` (host ordering remains outside scope), filled in `RFC PR: #8991`, split Layer 3 taint into `type_choice_sensitive` and `body_choice_sensitive` (since `unfolding` can open a sealed definition via `f.@unfolding`), and specified that artifacts missing these marks are refused by format version bump.
- 2026-12-31: aligned the v1 `IsProp` proof-body wording with Unresolved Question #1 (all tactic-filled terms are marked in v1 by default), required provenance persistence whenever a mark is `true`, and required per-row validation that both marks are present even when the format version matches.
- 2026-12-31: required cache reuse reads to include every `type_choice_sensitive` / `body_choice_sensitive` mark read directly or transitively through `unfolding` cones so a taint-only edit invalidates cached dependent axioms (while unchanged marks still allow reuse).
- 2026-12-31: aligned remaining single-flag wording (`type_choice_sensitive` / `body_choice_sensitive`) and normalized `antt/docs/packaging.md` and `by_need.rs:13,125-138` citations.
- 2026-12-31: addressed `@manelsen`'s review on `#8991`: made Layer 1 consistently reject every synthesized instance lookup in both the signature and its `unfolding` guard (with explicit-instance, binder, and structural-inference positive controls); kept Layer 2's `ResourceLimit` invariant unconditional and distinguished Layer 3 heuristic cutoffs from `ResourceLimit` (`at_a_limit()`); unified Layer 3 propagation under §4.14's guard rule (permission to unfold alone does not propagate a body mark) and aligned sealing advice; defined Layer 3b as authoritative cross-module enforcement with artifact/interface regeneration guidance (`FORMAT: u32 = 98` in `envelope.rs:12`) and four-way parity (source, `.iantt`, cold/warm cache, including mark-only edits); scoped the zero-impact census strictly to the 6 surveyed direct `axiom` signatures; and relaxed shortest-path diagnostics to a deterministic provenance witness.
