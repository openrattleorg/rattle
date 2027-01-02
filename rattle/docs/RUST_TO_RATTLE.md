# Rattle for Rust programmers: a cheat sheet

The [guide](GUIDE.md) teaches Rattle in order and the
[reference](REFERENCE.md) states the rules. This page is for the moment in
between: you know Rust, you have a `.rt` file open, and you want to know
what is different, what a clause means, and why a proof is stuck. The
guide and the reference explain every row properly.

## The one-sentence version

Rattle is Rust's syntax, ownership and standard library, except that
wherever Rust would check at run time, panic, or trust you, Rattle asks
for a proof — and the same machinery then proves functional correctness,
in contracts written in [AnTT](../../antt/README.md), a proof assistant
similar to Agda or Lean.

## Starting from Rust code

| You want | You write | What you get |
|---|---|---|
| Ordinary Rust, checked for safety | `#![dialect(Rust)]` as the first line, or a `.rs` file | Overflows and bad indices panic, floats may be NaN, every declared type can be dropped. The verdict says only that the program is safe: it may panic, run forever or print anything. See [the guide](GUIDE.md#starting-without-proofs) and [`tests/first_programs`](../tests/first_programs). |
| Proofs, gradually | Plain Rattle, one crate at a time | The two dialects can call each other, so a crate can gain contracts while its neighbours stay in the dialect. |
| A fast edit–check loop | `bazel run //PACKAGE:NAME.dev`, plus `-- --only PREFIX` | Only what changed is rechecked. A normal `bazel build` is still what verifies the whole program. |
| No proofs at all, for now | `proved = False` in the rule, or `rattle build --unproved` | No guarantees, even for safe code, and a verified crate cannot depend on it. Never a way to make a proof pass. |

A crate is `src/` (`.rt` code and contracts), `specs/` (the AnTT
definitions contracts use), `proofs/` (the AnTT proofs), `lemmas/` and a
`BUILD.bazel` with a `rattle_library` or `rattle_binary` rule. To learn
what a crate promises, read its contracts, its `specs/` and its Bazel
file; AnTT checks the proofs for you.

## Reading a contract

```rattle
#[total]
pub fn max(x: u8, y: u8) -> u8
    ensures { result ≡ specs.larger x y }
{
    if x < y { y } else { x }
}
```

The braces hold an AnTT proposition, which never runs. AnTT applies
functions without parentheses, so `specs.larger x y` is `specs::larger(x,
y)`, and the clause reads "the result equals the larger of `x` and `y`".

| Syntax | Meaning |
|---|---|
| *(no contract)* | No undefined behaviour, and no IO except through arguments or a static — but it may panic or never return. |
| `requires { P }` | Each verified caller must prove `P`. Nothing checks it at run time. |
| `ensures { Q }` | `Q` holds if the function returns. `result` is the return value. |
| `#[never_panics]` | It does not panic. |
| `#[total]` | It does not panic and it terminates if no thread is starved. A system call may block, so total code does no IO. |
| `#[unconfined]` | It may exit and do any IO, such as `println!` — so a `main` that prints is unconfined and can promise nothing. Put the contract on a function it calls. |
| `#![total]`, `#![never_panics]` | The same, as a crate default. `#[partial]` opts one function out of `#![total]`. |
| `prove! { P };` | States `P` once in a body, for later goals to use as `known.prove`. Not part of the contract, and never runs. |
| `ghost` | Exists only in proofs: a field that states a type's invariant, or a trait member that contracts cite. |

Names in scope in a clause: the parameters under their own names,
`result`, `specs` (your crate's `specs/`), `types` (the AnTT definitions
generated for your types and constants), a prelude of common definitions,
and whatever `ghost { from .. use .. };` imports. Clauses cannot call
Rattle functions — that is what `specs/` is for.

### How values look inside a clause

| Code | In a clause or spec |
|---|---|
| `u8` … `u64`, `usize` | `ℕ`, where `-` stops at 0 |
| `i32` and friends | `ℤ`, with its own operators: `x <ℤ pos 100` |
| `bool` | `Bool`, which is not a proposition: write `b ≡ true` |
| `Vec<T>`, `[T; N]`, `&[T]` | `List T`; `xs.len()` is `length xs.now` |
| `&str`, `String`, `char` | The list of its bytes, and `ℕ` |
| `x: &T` | `x.now`, the value it points to |
| `x: &mut T` | `x.old` before the call, `x.new` when the borrow ends |
| `Box<T>` | Just `T` |
| `≡`, `×`, `⊎`, `→` | Equals, and, or, implies |
| `λ n. n` | A closure, like `\|n\| n` |

So `ensures { self.new ≡ self.old ++ [ value ] }` says a `push` appends
exactly one element. A contract never rules out running out of stack, and
only a special limit rules out running out of heap.

## Where Rust habits break

| Rust habit | In Rattle |
|---|---|
| `a + b` wraps in release, panics in debug | Every operator is a proof obligation: no overflow, no division by zero, shift counts in range, indices in bounds, casts that fit, float results that are not NaN. Nothing is checked at run time. Use `wrapping_add` for wrapping and `MaybeNan<f64>` to allow NaNs. |
| A value goes out of scope and drops | Types are **linear** by default: a value must be consumed exactly once. `#[derive(Drop)]` gives Rust's usual affine behaviour, `Copy` allows duplication. Type parameters are linear too, so generic code that drops a `T` needs `T: Drop`. |
| `panic!` unwinds | There is no unwinding. A panic kills the process with `SIGILL` and runs no destructors; a stack overflow is `SIGTRAP`. |
| Generics monomorphize | The compiler may compile a generic function once and pass sizes and methods at run time, as Swift does. It is verified once for every type that satisfies its bounds. A type that is too large or nests too deeply may compile and then abort at run time. |
| `str`, `[T]`, `dyn Trait` are unsized types | They are not types. `&[T]` and `Box<dyn Trait>` are two-word library structs, and a generic item accepts them only if it explicitly supports them. Every type has a size. |
| `lock().unwrap()`, `join().unwrap()` | No `unwrap()` needed. A plain `Mutex` may deadlock; `Mutex<T, Leveled>` gives each lock a level so deadlock-freedom can be proved, and only a `#[total]` `main` gets that claim. Dropping a `JoinHandle` detaches the thread. |
| `Pin<&mut T>` wraps a reference | Pinning is in the language: futures are polled through `&pin mut`, and a `pin` field of a pinned value is pinned. The `Pin` spellings are aliases. |
| SIMD lanes panic or wrap like scalars | `Simd<T, N>` operators need no proofs: integer lanes wrap, float lanes may be NaN, integer division panics on a zero divisor. Contracts see a vector as the list of its lanes. |
| One `impl Ord` per type | Named impls: any crate can add `impl Ord for Point as ByX`. A handwritten `PartialEq` or `Ord` must prove it is lawful. |
| Closures are just values | Closures have contracts, so calling an `F: Fn(u8)` means proving its `requires`. `F: Unconditional` accepts only closures that can always be called. |
| `unsafe` means "trust me" | `unsafe` marks where the borrow checker is not enough, so safety is proved in the logic instead — by hand, in separation logic, which is much more work. Prefer indices, `split_at_mut`, `Simd` or the library's collections. |

Missing entirely: `asm!`, `core::arch`, procedural macros, build scripts
and a package manager with an index. The library has most usual types but lacks
rarer methods, cannot start a process, and most of it has no functional
contracts yet — you cannot prove anything that depends on what some
iterators yield. See [what is missing](GUIDE.md#what-is-missing).

## Proving, in practice

1. Write the spec, the code and its contracts. Put the default tactic's
   line in `proofs/Lib.antt`:
   `pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic`.
2. Run `bazel run //PACKAGE:NAME.dev` after each edit. The output names
   each open goal, the facts it may use, and the text to paste. Never
   guess a name; copy it.
3. Give every loop its invariant first, in `proofs/Invariants.antt`, then
   see what the tactic leaves. A loop keeps only what its invariant says,
   so include bounds, lengths that stay the same, and sortedness. A
   `while` in total code also needs a measure, a number that falls every
   iteration.
4. For each goal left, ask whether it is true from the printed facts. If
   not, strengthen an invariant or a callee's `ensures` — a caller never
   sees a body. If so, add a lemma to the tactic's rule set, or answer
   that one goal. Tactics do no induction: prove the fact about your spec
   as a lemma, by cases and a recursive call.
5. You are done when `bazel build` exits with 0. `.dev` gives no verdict.

Open goals are normal, and `?` stands for any unfinished part of a proof.
What is not normal is a pass bought by weakening a contract,
strengthening a `requires`, or adding `proved = False`, `unproved` or
axioms. A contract can also be too weak and still prove: cover each case
of the result and the new state, then break the body on purpose and check
that the build refuses it.

An axiom is assumed without proof, and proofs cannot use any by default.
Classical mathematics is available by listing `Prim.Axiom.lem` and
`Prim.Axiom.ac` in the crate's Bazel file; every dependent crate must list
the same ones, and verifying a program prints each axiom's name and type.

## What a verdict does and does not say

- It is about the program's MIR meeting `main`'s contract, and the
  backend's theorem carries that to the executable on the model of x86-64
  and Linux. The surface language has no defined semantics yet, so the
  frontend's compilation to MIR is trusted.
- `ensures` holds if `main` returns or exits; without a mark it may still
  panic or run forever. A claim to end holds only of fair runs, and any
  system call may block, so a program that does IO has no such claim.
- Nothing is claimed, not even memory safety, once a program opens a
  special file such as `/proc/self/mem`. A program that takes paths from
  others needs a sandbox.
- Any program may abort for lack of heap, stack or room for tables, and
  even an executable that aborts at once meets the backend's theorem.
- Calling C takes its declared contract as an axiom, and no theorem
  covers the resulting executable.

The [threat model](THREAT_MODEL.md) enumerates the trusted base and the
known holes. Rattle is a research preview, is not security audited, and
should not be used for deployment or for verifying untrusted code.

## Where to copy from

| Task | Start from |
|---|---|
| A first proved function | [`tests/programs/separate/a`](../tests/programs/separate/a), the guide's `max` |
| A loop over a slice | The `sift` crate in [`skills/rattle/SKILL.md`](../../skills/rattle/SKILL.md) |
| Claims about standard input and output | [`tests/programs/cat`](../tests/programs/cat); `cp` and `save` beside it for files |
| Recursive enums, parsers, compilers | [`examples/exprc`](../examples/exprc), [`tests/programs/set`](../tests/programs/set) |
| A type with an invariant and a model | [`tests/programs/set`](../tests/programs/set) |
| Searching and sorting in place | `library/core/src/slice` and its proofs |
| Threads and locks | [`tests/programs/counter`](../tests/programs/counter), [`tests/programs/forks`](../tests/programs/forks) |
| Trait laws | [`tests/programs/orders`](../tests/programs/orders) |
| Raw pointers | [Proofs by hand](BY_HAND.md), then the nearest folder of `tests/programs/by_hand` |
| Existing Rust code | [`tests/dialect`](../tests/dialect) and [`tests/first_programs`](../tests/first_programs) |
| Working with an AI model | The two skills in [`skills/`](../../skills), which state the proof loop and the Rust habits that fail |
