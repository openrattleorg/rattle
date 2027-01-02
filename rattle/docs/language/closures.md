# Closures

A closure is a function written inline that can use the variables around it. Closures work as in Rust, including edition 2024's rule that a closure captures only the fields that it names. [One program](../../tests/language/reference/closures/main.rt) shows them running, [a proved crate](../../tests/language/reference/closures/proved) shows their contracts, and [a folder of refusals](../../tests/errors/reference) shows the errors.

## Writing and capturing

r[closure.syntax]
`|a: i32, b: i32| a + b` is a closure with two parameters. The types may be left out when later code decides them, and the body may be a block. A closure has one type for each parameter, so `|x| x` can't take an `i32` and then a `&str`: the second call is refused with ``expected `i32`, found `&str` ``. A call with the wrong number of arguments is refused with `this call takes 2 arguments, but has 1`.

```rattle from=rattle/tests/language/reference/closures/main.rt
let add = |a: i32, b: i32| a + b;
let double = |x| x * 2;
```

r[closure.capture-ref]
A closure that only reads a variable borrows it, and the variable is still readable beside the closure.

r[closure.capture-mut]
A closure that changes a variable borrows it mutably, and the variable can't be used until the closure's last use. A read in between is refused with ``error[borrow-conflict]: this is borrowed while it is mutably borrowed``.

r[closure.capture-disjoint]
A closure captures the fields that it uses and not the whole variable, so another field of the same struct stays usable.

r[closure.move]
`move` takes the captured variables into the closure. A variable that isn't `Copy` is then moved, and the use of it afterwards is refused with `error[moved-value]`.

r[closure.copy]
A closure is `Copy` when everything that it holds is `Copy`, and then an assignment copies it.

## The three traits

r[closure.fn-traits]
Every closure has `FnOnce`. It has `FnMut` if it doesn't move a captured value out, and `Fn` if it also doesn't change one. A function name, as `pointer` in the program, can stand where `Fn` is needed. A closure that changes its captures, passed where `Fn` is needed, is refused with ``this closure changes what it captures, so it isn't `Fn` ``.

r[closure.fn-once]
A closure that moves a captured value out can be called once. A second call is refused with `error[moved-value]`.

## Passing and returning

r[closure.return]
A function returns a closure as `impl Fn(i32) -> i32`, which names one type that the function picks, or as `Box<dyn Fn(i32) -> i32>`, which can hold a different closure on each path.

r[closure.iterators]
The methods of iterators take closures: `filter`, `map`, `fold` and `sort_by_key` do what they do in Rust.

## Contracts

A closure's clauses follow its result type, and its body is then a block. [The guide](../REFERENCE.md#contracts) lists where each clause word starts a clause.

r[closure.proof-ensures] differs
A closure may have `requires` and `ensures`, as a function has. A caller that knows the closure, as `run` does here, proves the closure's `requires` at each call and may use its `ensures`.

```rattle from=rattle/tests/language/reference/closures/proved/src/main.rt
let step = |x: u8| -> u8
    requires { x < 200 }
    ensures { result ≡ x + 1 }
{ x + 1 };
```

r[closure.proof-unconditional] differs
A function that calls an unknown `F: Fn(u8) -> u8` can't know the `requires` of that closure. A bound `+ Unconditional` says that the closure has no `requires`, so the call needs no goal for it.

```rattle from=rattle/tests/language/reference/closures/proved/src/main.rt
fn apply_any<F: Fn(u8) -> u8 + Unconditional>(f: &F, x: u8) -> u8 {
    f(x)
}
```

r[closure.proof-capture] differs
A closure's body is proved for every value of what it captures. A body that handles the failure of an addition, as `checked_add` does, has no overflow goal.

```rattle from=rattle/tests/language/reference/closures/proved/src/main.rt
let add = move |x: u8| x.checked_add(base);
```
