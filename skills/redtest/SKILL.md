---
name: redtest
description: Red-test Open Rattle code. Map every production owner to a named behavioral assertion, prove each important assertion can fail with a negative control, and wire the checks into CI. Use when asked to add, audit or strengthen tests, or to prove a bug cannot come back.
license: Apache-2.0
---

# redtest

This is the testing method the Open Rattle maintainers use, published so your agent can use it too. **You do not need it to contribute.** A plain change written with Claude Opus or a GPT model is welcome; the maintainers audit and fix every pull request before merging. Use this skill when you want to go further: add tests, find gaps, or make sure a bug never returns.

A test runner executes the assertions someone wrote. Red testing shows that a specific failure is *detectable*. Neither proves that no bugs are left, and this skill never claims so.

## Where things are

| What | Where |
|---|---|
| Rattle tests | [Testing](../../rattle/README.md#testing) |
| tests of the libraries | `./test.sh` in [openrattleorg/stack](https://github.com/openrattleorg/stack) |
| Unsafe code | In `rattle/` a contract and its proof; some `antt/` crates still keep a `miri-checked` record, which `devloop.sh` compares with the tree |
| AnTT tests | `FMT_CHECK=1 ./devloop.sh --landing` in `antt/` (Linux): the last part that is not built with Rattle yet |
| CI | `ci-ok` (everything) and `trusted-base` (a trusted-path change must have a `## Soundness` section) |
| Lessons | `MISTAKES.yaml`: each lesson names the check that fails if the mistake returns |
| Open work | `TODO.yaml`, GitHub issues |

## 1. Inventory before claiming coverage

1. Read the area's README, `MISTAKES.yaml`, `TODO.yaml`, existing tests and the CI workflows.
2. List the production functions in scope, in every language, including callbacks and generated code the project owns.
3. List every existing test identity in every harness (Rust unit and integration tests, doctests, shell and Python harnesses, AnTT proof checks). If a harness can't be enumerated, say so and give its count; a census of one language is an incomplete inventory.
4. Map functions to named behavioral tests. Write down the untested paths honestly. Compiling, a passing parent function or a test file name is not proof that a nested path ran.
5. Classify every tracked file exactly once: production, test, tooling, generated, vendored (`third_party/`). An unmodified vendored file may be excluded with its source; a patched one is ours for the patched parts.

A function count is not a test count. Never write one test per function or assertions that mirror the implementation. Map existing exact assertions first, then add tests for specific missing behavior.

## 2. Resolve each unmapped owner by reachability

Read its source and decide which case it is:

| Case | What to do |
|---|---|
| Unreachable on every target and feature set | Refactor it away (compile-time assertion, infallible type), test-first. Never map it to an unrelated test |
| Reachable through real input or faults | Feed the faulty input and observe the refusal |
| Needs a host boundary the tests lack | Build that harness (next section); it is not a "gap" to log and skip |
| Test-only code mis-scoped as production | Fix the census |

## 3. Build the harness the owner needs

Fake only at true platform boundaries, and fake the platform, not the owner: a fake file system, clock, process or network peer. The production owner and everything between it and the boundary run unchanged. Never re-implement the owner inside a fake, never stub the owner, and never let a fake accept a call the real platform would refuse. Write down what each fake cannot represent.

## 4. Red, green, then refactor

1. **Red:** write the invariant against the real production code. For a bug, reproduce the failure before editing the implementation; record the exact failing assertion. An import error or wrong fixture is not behavioral red.
2. Cover valid, malformed, boundary-size, wrong-owner, stale, cancelled, denied and failing cases where they apply. Test outcomes, not implementation expressions.
3. **Green:** fix the owner with the smallest cohesive change. Don't weaken expected outcomes, add sleeps, or exclude code to look covered.
4. **Refactor** with the focused test green, then rerun it.
5. Run the smallest relevant build and the affected consumers, then the area's full gate before committing.
6. Keep code, test and any lesson in the same pull request. If it fixes a mistake, add or cite a `MISTAKES.yaml` lesson and a `Mistake: KEY` trailer.

## 5. Negative controls

For each important assertion, inject a plausible regression (an off-by-one, a swapped condition, a dropped guard, a wrong mapping) and check that **that named assertion** fails. A panic, a deleted body, a build error or a timeout proves only that the code runs; it is not a control. Copy the failing assertion's own message as the evidence, never a `file:line`. Revert the control afterwards.

## 6. Races are explicit scenarios

Use controlled completion and barriers, not sleeps: finish B before A, cancel before and after admission, retry the same acknowledgment, replace an owner while work is pending. Assert that only the current owner publishes and that accepted work settles exactly once. For process-global Rust state, use process isolation. For combinatorial inputs, compare the owner against a small independent reference model, shrink failures, and commit the minimal reproducer. Use Loom only where the real synchronization code can run on its primitives, and record its bounds.

## 7. The runner must prove the intended tests ran

- An unexpectedly empty selection, or a required test that was ignored or filtered out, fails.
- A crash or abort before the summary leaves every unreported test unproved; compare against the runner's own `--list` for the same filters.
- Retries never turn a failure into a clean pass; the first failure stays visible.
- A background run is running only while its exact command line is alive. An exit with empty output and a nonempty error stream is a failed run.

## 8. Catch defects before execution

Every failure class a type or lint could have caught gets a static check in the same fix, strongest first: a type that makes the state impossible, a `cfg` split, a compile-time assertion, and only last a source scan with a fixture that proves it fires. Standing obligations:

- Platform-only calls stay in one boundary module per platform (see the Windows ports in `antt-appendvec` and `antt-process-sys`).
- No panics in code that cannot unwind (`extern "C"`, FFI callbacks, `Drop` during unwinding).
- `include_bytes!` and fixture paths name tracked files.
- Every crate and target builds its tests.
- Paths stay checkout-able on Windows (`.github/scripts/windows_paths.py`).

A static check is not behavioral proof, and a behavioral test does not replace the static check.

## 9. Durable checklist (for larger efforts)

When you map a whole area, keep `REDTEST-CHECKLIST.yaml` in that area following [references/checklist-contract.yaml](references/checklist-contract.yaml): each check has its production owner, exact assertion names, the command that runs it, its negative control and its current evidence. Status is derived, never set by hand: **Fail** for a current failure, then **Not coded**, **Pass** (current receipt and detected control), **Needs device**, **Not tested**. Mapped and tested are separate counts; full mapping is never presented as coverage. Anything that generates the checklist is committed beside it.

## 10. Grow from every escaped bug

When a bug escapes the tests: reproduce it red, fix it green, add the static or behavioral check that would have caught it, and record the lesson in `MISTAKES.yaml` with the gate that enforces it. Then look for the same class elsewhere in the repo and fix those in the same pull request or open an issue for each.

## 11. Finish what you find

Everything a run finds is finished in that run or left as a clear issue: a failing assertion is fixed, a missing check is written and run red then green. A TODO row is tracking, not done. Report the exact tests run, the test count per harness, the gaps that remain, and how CI runs the new checks. Never claim all bugs are caught.

## Specialist audit (optional)

If you add many mappings or controls, ask the strongest model you have, read-only on the checkout, to sample them and report any assertion that doesn't exercise its owner, any control a real regression wouldn't resemble, and any detection that isn't the failing assertion. The maintainers run this audit with Claude Mythos before merging, so you can skip it.
