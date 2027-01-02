---
name: optimize
description: Review Open Rattle code for structure, performance and latent races, rule on each module (keep, split or simplify), and land the justified changes with tests. Use when asked to optimize, refactor, modularize, simplify or speed up part of the repository.
license: Apache-2.0
---

# optimize

This is the structural review the Open Rattle maintainers use, published so your agent can use it too. **You do not need it to contribute.** The maintainers review every pull request; use this skill when you want to improve the structure or speed of an area yourself.

A review is not a promise of no lag and not a release approval. Structural improvement can justify a refactor without a speed gain, but a latency, throughput or memory claim needs a measurement.

## 1. Scope and inventory

The scope is what you were asked to review: a crate, a folder, or the whole repository. Inventory every module in it first (production code, scripts, workflows, build files and tests), then rule on each one in risk order. A large scope continues across sessions; list any module left unruled by name, and never present a partial pass as a review of the whole.

Read first:

| File | Why |
|---|---|
| `OPTIMIZE.yaml` | Earlier rulings. A recorded ruling is settled unless you bring new evidence; open ones come before new work |
| `MISTAKES.yaml` | Past mistakes and the checks that stop them |
| `TODO.yaml`, `ROADMAP.yaml` | Planned work the structure must allow |
| `reviews/` | Full reports earlier rulings cite |
| The area's README and tests | Current contracts |

## 2. Rule on cohesion, module by module

A module raises the cohesion question when its structure mixes responsibilities: an entry point that declares modules and also does work; one module mixing two of UI, policy, storage, networking, platform adapters and background tasks; more than one mutable state authority, platform or direction in one module; a test that can't name its single owner; an opening doc comment that can't state one responsibility. Line count neither raises nor answers the question: a long module with one job stays whole, a short one with two is still ruled.

Give each such module one verdict:

| Verdict | What it must say |
|---|---|
| Split | Every new module with its contents, owner, consumers, dependency order and test home. The split must partition cleanly and widen no visibility beyond the old boundary |
| Keep | Why it is cohesive, and what change would reopen the question. Put this in the module's opening doc comment |
| Simplify | When the length is in a few huge functions (next section) |

Target layout: pure logic lowest in the dependency order with no I/O; one adapter per platform behind one cross-platform facade (as the Windows ports in `antt-appendvec` and `antt-process-sys` do); background work as units that receive shared state rather than redeclaring it; entry points reduced to declarations and wiring; tests beside their owner. One authority per piece of shared state. No cosmetic facades.

## 3. Simplify

On every module in scope, preserving behavior, interfaces and error meanings:

- Clear, explicit code over compression; no nested ternaries or abstractions that hide ownership.
- Remove dead branches, duplicate helpers, obsolete compatibility paths and comments that restate code. Where a removal prevents a known regression, leave a comment stating the rule.
- Break huge functions into named steps; flatten deep nesting; rename unclear names.
- Bound caches, queues, retries and background work.
- No legacy: code runs the current commit only, with no frozen copies of the project's own history.

Commit simplification apart from moves and behavior changes. Run the focused tests and `tools/check.py`; in `antt/` also its `devloop.sh`.

## 4. Measure before claiming speed

Define each metric's start and end, unit, aggregation and direction before comparing. Measure the real production path with a profiler, recording commit, machine, build profile, workload, sample count and warm or cold state. Compare baseline and candidate under the same harness, interleaving samples when drift is plausible. A result within noise is inconclusive, not an improvement. Turn operation counts and resource bounds into deterministic regression tests; keep wall-clock budgets as profiling evidence with a noise policy. Never loosen a budget to accept a regression.

Builds and benchmarks are heavy: run one at a time and size parallel jobs by memory, not core count.

## 5. Check the checks

A check that reruns everything on any change can cost more than the code it guards. Flag a CI job or gate that does whole-repository work for a one-crate change, and a failure in one module that aborts unrelated work. Each such finding gets a fix and a `MISTAKES.yaml` lesson whose enforcement names the gate that now stops it.

## 6. Repair

- Before a large refactor, write the target structure, affected consumers, preserved contracts and the steps in the pull request description.
- Do a split as one pure-move commit per module: call sites change nothing (re-export from the module root), the item set is equal before and after, no lock scope is cut, and the lint passes on every `cfg` target the module splits on. A move that needs wider visibility has the wrong seam: stop and rethink it.
- For behavior-preserving changes, add characterization tests first. For corrected behavior, see the failing assertion first (the redtest skill describes how).
- Remove the displaced implementation once its replacement is proven; never leave two authorities.
- Reject a change that hides cost in another phase, keeps unbounded memory, drops events or reduces correctness.

When comparing with an upstream project (Rust, Linux and others), read its current source at a pinned revision, separate what you saw from what you infer, and check the license before adapting code.

## 7. Record the rulings

Record every finding in `OPTIMIZE.yaml` with exactly one status: `implemented` (committed with its test passing), `kept` or `rejected`, each with its reason, evidence (or `unmeasured`) and a `revisit_when`. There is no deferred or partial status. Don't record a ruling as implemented until its code and test have landed.

## Specialist review (optional)

For a large refactor, ask the strongest model you have, read-only on the checkout, for an adversarial review: "find every defect, unmet goal, path that still does whole-scope work, failure that aborts unrelated work, and test that would pass a broken change." Give it the scope and the goal as testable behavior, never your conclusion. The maintainers run this with Claude Mythos before merging, so you can skip it.
