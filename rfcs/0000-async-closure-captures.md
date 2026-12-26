- Start date: 2026-12-24
- RFC PR: (fill in after opening)
- Tracking issue: #225

# Summary

Let an `async` closure lend what it captured to the future of each call. Then one that changes a capture, or that owns a `String` and only reads it, can be called more than once. For that, `AsyncFnMut` and `AsyncFn` stop being short for an `FnMut` or `Fn` that gives a future. They get methods of their own, whose future may borrow from the closure. Code that relies on `AsyncFn` giving `Fn` stops compiling, as it does in Rust.

# Motivation

`AsyncFn`, `AsyncFnMut` and `AsyncFnOnce` bounds work today, and [this program](../rattle/tests/dialect/async_bounds/src/main.rs) uses them. But the usual reason to write `AsyncFnMut` is a closure that changes something, and that is what can't be passed:

```rust
async fn each(items: &[u8], mut f: impl AsyncFnMut(u8)) {
    for &item in items {
        f(item).await;
    }
}

let mut total = 0;
each(&[1, 2, 3], async |x| total += x).await;
```

The error is "this `async` closure can't lend what it captures to its future yet, so it is only `FnOnce`". The same goes for `async move || name.len()` with a `String`: it can't be called twice, though it changes nothing. What people write instead is a `Cell`, a `clone` for each call, or a `Mutex`.

The reason is in the type of a call. `FnMut::call_mut(&mut self, arguments) -> Self::Output` has one `Output` for every call, so that type can't mention the loan of `self` that each call makes. No change to closures alone gets around this. So the traits have to change first, and that is a decision about the language.

# Guide-level explanation

An `async` closure is called like any other, and its future may use what the closure captured.

```rust
let mut total = 0;
let mut add = async |x: u8| total += x;
add(1).await;
add(2).await;
assert_eq!(total, 3);
```

The future of a call that changes a capture borrows the closure until it ends, so only one can be alive at a time:

```rust
let first = add(1);
let second = add(2); // error: `add` is still borrowed by `first`
first.await;
```

If the closure only reads, any number may be alive. If a future is dropped before it is ready, the closure keeps the changes that its body had made by then.

Which traits an `async` closure has depends on its body:

| The body | Async traits | Plain traits |
|---|---|---|
| Moves a capture out | `AsyncFnOnce` | `FnOnce` |
| Changes a capture | `AsyncFnMut`, `AsyncFnOnce` | `FnOnce` |
| Reads what the closure owns | All three | `FnOnce` |
| Reads through references, or trivial copies | All three | `Fn`, `FnMut`, `FnOnce` |

Any plain function or closure that gives a future still has the async trait for its kind, so `async fn` names and `|x| async move { .. }` pass as they do now.

One thing that compiles today stops compiling:

```rust
fn start<R, F: Fn(u8) -> R>(f: F) { /* .. */ }

fn pass<F: AsyncFn(u8) -> u8>(f: F) {
    start(f); // error: `F` doesn't implement `Fn`
}
```

Rust refuses this too. The way out is to ask for `Fn` in `pass`.

# Reference-level explanation

## The traits

In `rattle/library/core/src/ops/async_calls.rt`, leaving out the ghost members:

```rattle
pub trait AsyncFnOnce<level m, Arguments> {
    type Output;
    type CallOnceFuture: Future<Output = Self::Output> + Drop;

    fn async_call_once(self, arguments: Arguments) -> Self::CallOnceFuture;
}

pub trait AsyncFnMut<level m, Arguments>: AsyncFnOnce<m, Arguments> {
    type CallRefFuture<'a>: Future<Output = <Self as AsyncFnOnce<m, Arguments>>::Output> + Drop
    where
        Self: 'a;

    fn async_call_mut(&mut self, arguments: Arguments) -> Self::CallRefFuture<'_>;
}

pub trait AsyncFn<level m, Arguments>: AsyncFnMut<m, Arguments> {
    fn async_call(&self, arguments: Arguments) -> Self::CallRefFuture<'_>;
}
```

These are Rust's traits, with two differences. `Drop` is written out, since a `.rt` caller that keeps a future across an `await` has to be able to drop it, and can't ask that of `CallRefFuture<'a>` for every `'a` by itself. And the names of the associated types stay out of reach of user code, as in Rust, so that they can change.

Three blanket impls take the place of today's: `AsyncFnOnce` for each `FnOnce` that gives a future that can be dropped, `AsyncFnMut` for each such `FnMut`, and `AsyncFn` for each such `Fn`. In the last two, `CallRefFuture<'a>` is the same type for each `'a`.

## Overlap

`&mut F` has to be `AsyncFnMut` if `F` is, and `&F` has to be `AsyncFn`, for `f(&mut callback).await` in a loop or a recursion. An impl for `&mut F` overlaps the blanket one, and is refused. The same problem exists for `FnMut`, where it is solved: `fn_mut_for_fn` is a fallback, which `rattle/compiler/traits/src/impls.rt` uses only for a type with no impl of its own. The three blanket impls become fallbacks in the same list. That takes three new lang items.

## What the compiler makes of a closure

Today it makes a struct of the captures, and an impl of one `Fn` trait whose method gives an `async` block that takes the captures. That stays for a closure that moves a capture out, and for one that lends nothing.

A closure that lends gets these:

1. An `async` block that captures `&'a mut` or `&'a` references to the closure's fields, or reborrows of the references that it holds. This is `CallRefFuture<'a>`.
2. An impl of `AsyncFnMut`, and one of `AsyncFn` if it changes nothing.
3. An impl of `FnOnce` whose future owns the closure and awaits one lending call: `async move { closure.async_call_mut(arguments).await }`. So code that passes such a closure as `FnOnce` today keeps working, and `AsyncFnOnce` follows from the blanket impl.

Rust compiles the body twice, once for each kind of future. With item 3 there is one body, and so one proof of it. The cost is one more future around it. The captures are then dropped when the outer future ends, after the body's variables.

## Checking

- **Calls.** `f(x)` on an `F: AsyncFnMut` means `async_call_mut`, and likewise for the other two. If `F` also has a plain `Fn` bound, the plain one is used.
- **Kinds.** `check_lending` in `rattle/compiler/elaborate/src/walk/functions.rt` forces `FnOnce` when a capture is lent. It has to give the kind that the body needs, and `check_given` goes away with its error `AsyncClosureOwns`.
- **Expectations.** A closure passed where `FnMut() -> R` is asked, if it lends, gets the present error with "yet" taken out. It should name `AsyncFnMut` as what to ask for.
- **Borrows.** No new rule is expected. A call is a method that returns a type with the lifetime of `self`.

## Contracts

The async traits get `pre` and `post` in the form that the `Fn` traits have. For `AsyncFnMut`:

```rattle
fn async_call_mut(&mut self, arguments: Arguments) -> Self::CallRefFuture<'_>
    requires { pre self.old arguments }
    ensures { post self.old arguments result self.new };
```

`self.new` is what the closure is once the loan ends, which is when the future is finished or dropped. An `async fn` with a `&mut` parameter already works this way: its `ensures` speaks of `target.new` if it was ready, and its `canceled` clause if it was dropped. So the `post` of a lending closure says only that each lent capture's last value is the one in `self.new`. What that value is comes from the future's own `finished` and `reaches`.

Clauses on an `async` closure stay refused, and its future promises nothing about its output, as now. So the first version runs, and proves that it is safe, but a caller learns no value from it. That is for a later change.

## Steps

1. A crate that writes the traits by hand, with a hand-written lending type and a generic caller, and its proof. It decides whether the proofs can carry the design, before the compiler changes. See the first decision below.
2. The traits, the fallback impls and the lang items, and calls through the async bounds. No closure lends yet. This is the step that takes away `Fn` from `AsyncFn`.
3. Lending closures, in the compiler and the borrow checker's tests, with programs for a counter, an owned `String`, a nested closure, a future that is dropped half-way, and two that are alive at once.
4. The prover's side of step 3, with an example under `proof-terms/tests/examples/closures`.
5. `REFERENCE.md`, `GUIDE.md` and the checklist row `lang-async-closure-captures`.

# What was tried

The traits above were written by hand in small programs, and built with `rattle build --unproved` for macOS on ARM64. Nothing was proved.

| Program | Result |
|---|---|
| A hand-written counter that lends itself to each future, in a generic caller that awaits two calls and then `async_call_once` | Runs, with the right sums |
| Two calls of it alive at once | Refused: "this is borrowed while it is mutably borrowed" |
| The three traits with their blanket impls, a closure that changes a capture and gives a plain future, and an `async` closure called twice at once | Runs, if `Drop` is a bound on the futures. In `.rt` it is refused without |
| A type that owns a `String`, lent to two futures alive at once through `AsyncFn` | Runs |
| An `async move` block that owns the counter and awaits one lending call (item 3) | Runs, also if it is dropped unpolled |
| An impl for `&mut F` beside the blanket one | Refused: it "applies to some of the same types" |

# Soundness and the trusted base

Nothing new should be trusted. The traits are ordinary library code, and what a lending closure becomes is a struct, impls and an `async` block, which are all proved today. The borrow checker isn't trusted for a proved program, since the logic checks what it says. The one exception that `rattle/docs/THREAT_MODEL_DETAILS.md` names, for the lifetimes in a returned closure's contract, would hold for a lending closure too, so step 4 has to have a test of a returned one.

The new lang items change `rattle/compiler/types`, whose specs and proofs list each one. A wrong entry there breaks a proof or refuses a program.

The risk is a contract that says too much. If `post` promised the closure's state at the end of the call, and not at the end of the loan, it would be false for a future that is still pending. It is an `ensures` like any other, so the closure's proof would fail, and no false theorem would pass. No change to the threat model is expected.

# Drawbacks

- Programs that use an `AsyncFn` as an `Fn` have to change. In this repository nothing outside the tests has such a bound yet, so it is cheapest now.
- Three more fallback impls and lang items.
- A second path through closures in the compiler, beside the one that gives the captures away.

# Alternatives

| Design | Why not |
|---|---|
| Do nothing | The commonest use of `AsyncFnMut` stays refused |
| A lifetime on the `Output` of `FnMut` and `Fn` | Every closure, bound and proof in the library names that type. Rust code that writes `F::Output` would change meaning |
| Keep today's traits, and add a second set for closures that lend | No Rust code asks for the second set, so nothing ports |
| `AsyncFnMut` with an `async` method in place of the named type | Shorter, but such a method can't have clauses in a trait without a body |
| Let the future hold a raw pointer to the closure | Needs `unsafe` in what the compiler makes, and lets two futures change one capture |
| Compile the body twice, as Rust does | Two proofs of one body, and its goals would have two names. It saves one layer of future |

# Prior art

- Rust has had these traits since 1.85, from its RFC 3668. There too an `AsyncFn` bound doesn't give `Fn`, a closure that lends is a plain `FnOnce` only, and the names of the associated types are unstable. The compiler makes a second body for `AsyncFnOnce`.
- Before that, Rust libraries asked for `F: FnMut(A) -> Fut`, which has exactly the limit described here, or boxed each future with a `for<'a>` bound.

# Decisions

1. **A proof by hand comes first.** Two known limits in `rattle/compiler/proving` are close: a trait's method that returns a generic `async fn`'s future at a type that borrows for the call has no proof, and nor has passing some impls whose associated type borrows. So step 1 is done before the compiler changes, and if it fails, this RFC is amended before any more work.
2. **An `AsyncFn` bound no longer gives `Fn`**, as in Rust. An `AsyncFn` that lends can't be an `Fn`, so to keep it the bound would have to refuse those closures.
3. **One body serves both kinds of call.** `AsyncFnOnce` gets a future around it, and no second body.

# Unresolved questions

These can wait for the implementation:

1. Clauses on an `async` closure, and an inferred contract for its output.
2. Calling a `dyn AsyncFn`, which Rust doesn't allow either, and returning an `impl AsyncFn`.
3. A way to ask that the future of each call is `Send`. Rust has no stable one.

# Revisions

- 2026-12-24: first draft.
- 2026-12-24: the three open questions of the draft are decided, each as proposed.
