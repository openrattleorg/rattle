# When a value is dropped

A value that nobody has moved away is dropped where its variable ends: its destructor runs, and then those of its parts. The order is Rust's (edition 2024, and a `.rs` file of an older edition keeps the older one), so a guard, a file or a lock is let go at the same place in both. [One program](../../tests/language/reference/drop/main.rt) prints a line for each drop, and rustc gives the same output. [A second](../../tests/language/reference/drop/differs/main.rt) shows what Rust refuses. Two more end by [a panic](../../tests/language/reference/drop/panics/main.rt) and by [`exit`](../../tests/language/reference/drop/exits/main.rt), and [a folder of refusals](../../tests/errors/reference) shows what doesn't compile.

This page is about types that have `Drop`. In a module with `#![dialect(Rust)]` a type has it without asking. Elsewhere it needs a derive or an impl, and [the guide](../REFERENCE.md#a-type-is-linear-unless-it-has-drop) says what a type with neither has to do.

## At the end of a scope

r[drop.scope]
The variables of a block are dropped at its end, the last one declared first.

r[drop.shadow]
A variable that a later `let` hides is still there, and is dropped at the end of its block like the others.

r[drop.parameter]
A function's parameters are dropped after its variables, the last one first. One whose pattern is `_` is kept until then too.

r[drop.leave]
`return`, `break` and `continue` drop the variables of each block that they leave, in the same order.

```rattle from=rattle/tests/language/reference/drop/main.rt
let _a = Loud("a");
let _b = Loud("b");
{
    let _c = Loud("c");
    println!("end of block");
}
```

That prints `end of block`, then `drop c`, and at the end of the function `drop b` and `drop a`.

## The parts of a value

r[drop.fields]
A value's own `drop` runs first, and then its fields are dropped in the order that the type declares them, whatever the order of the struct literal. The parts of a tuple and the items of a `Vec` go from first to last.

r[drop.moved]
What was moved away isn't dropped again. If one path of the code moves a variable and another doesn't, it is dropped at the end of its block only where it is still there. If one field was moved out, the others are still dropped.

## Sooner than the end of the block

r[drop.assign]
An assignment drops the old value, once the new one is there.

r[drop.wildcard]
`let _ = make();` keeps nothing, so the value is dropped at the end of that statement. A name that starts with `_`, as in `let _guard = make();`, is a variable, and keeps it to the end of the block. The value of a statement such as `make();` is dropped at once.

r[drop.temporary]
A temporary is dropped at the end of its statement. In `match make().0.len() { .. }` that is after the arm has run. `let x = &make();` keeps the temporary as long as `x`. One in the condition of an `if` or a `while`, in the guard of an arm, or on either side of `&&` or `||` is dropped as soon as that part is computed, before the body runs.

r[drop.temporary-2024]
Two more go sooner, as in edition 2024. One in the condition of an `if let` is dropped before the `else` block runs. One in the last expression of a block is dropped before the block's variables.

```rattle from=rattle/tests/language/reference/drop/main.rt
if let Some('x') = make("condition").0.chars().next() {
    println!("then");
} else {
    println!("else");
}
```

That prints `drop condition`, and then `else`.

r[drop.called]
`drop(value)` moves the value and drops it there. The method can't be called: `value.drop()` and `Drop::drop(&mut value)` are refused with ``only the compiler calls `Drop::drop`; use `drop(value)` ``.

## Not at all

r[drop.forget]
`std::mem::forget(value)` moves the value and never drops it, and a `ManuallyDrop` doesn't drop what it holds.

r[drop.exit]
`std::process::exit` ends the program at once, and nothing that is still there is dropped.

r[drop.panic] differs
A panic drops nothing either, as in Rust with `panic = "abort"`, unless a program with no verdict is built with [`--panic unwind`](../REFERENCE.md). By default Rust unwinds, and drops each variable on the way.

## What a destructor rules out

r[drop.whole]
A type with a destructor has to stay whole. A field can't be moved out of it: ``this type has a written `Drop`, so a field can't be moved by itself; if `drop` has no body, use a pattern that names every field``. Nor can a pattern move its fields: `this type has a destructor, so a pattern can't take it apart`. Take what you need with `std::mem::take`, or hold it in an `Option`.

r[drop.no-copy]
It can't be `Copy`: ``a type with a written `Drop` can't be `Copy` ``.

r[drop.borrow]
A `drop` that you write may read what its value borrows, so that has to live longer than the value. If it is declared after it, the compiler says `error[short-lived-value]: a value is dropped while it is borrowed`. A `Vec`, a `Box` or a map of plain references may be declared before what they borrow, as in Rust.

r[drop.no-body] differs
`fn drop(&mut self);`, with no body, drops the fields and does nothing else. So a pattern that names every field can still take the value apart. Rust has no such form.

```rattle from=rattle/tests/language/reference/drop/differs/main.rt
impl Drop for Label {
    fn drop(&mut self);
}
```

r[drop.some-instances] differs
An `impl Drop` may be for some instances of a generic type, as `impl Drop for Counted<u8>` is. The others can't be dropped then, in the Rust dialect too: ``` `Counted<u16>` doesn't implement `Drop` ```. If one is just left at the end of its block, the compiler says `error[lost-value]: a value that can't be dropped is lost here`. Rust refuses such an impl.
