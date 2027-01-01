# Arrays, slices and `Vec`

An array has a fixed length, a slice borrows a run of items, and a `Vec` owns a growing run. They work as in Rust, so the page lists what a program can rely on, the refusals, and the one place where Rattle asks for more: an index needs a proof. [One program](../../tests/language/reference/vectors/main.rt) shows them running, three programs that panic ([index](../../tests/language/reference/vectors/index), [range](../../tests/language/reference/vectors/range), [remove](../../tests/language/reference/vectors/remove)) show the out-of-range cases, [a proved crate](../../tests/language/reference/vectors/proved) shows the contracts, and [a folder of refusals](../../tests/errors/reference) shows the errors.

## Arrays

r[array.fixed]
`[1, 2, 3]` is an array whose length is part of its type, `[i32; 3]`, and `[0u8; 4]` repeats one value. An array of another length is another type: `let a: [i32; 3] = [1, 2];` is refused with ``expected `[i32; 3]`, found `[i32; 2]` ``.

r[array.index]
`a[i]` reads the item at `i`, counting from 0. A single index has to be a `usize`, and an `i32` is refused with ``expected `usize`, found `i32` ``.

r[array.index-panics]
In the Rust dialect, an index into a slice that is not below the length panics with a message such as `index out of bounds: the len is 3 but the index is 3`. Without it, the index has a goal to prove, as [the guide](../REFERENCE.md#operators-need-a-proof) says.

## Slices

r[slice.borrow]
`&v` of a `Vec` or an array, and `&v[a..b]`, give a `&[T]`. A function that takes `&[T]` takes all of them.

r[slice.range]
`a..b` excludes `b`, `a..=b` includes it, and either end may be left out. `&v[..0]` is an empty slice.

r[slice.range-panics]
A range that ends past the length panics in the Rust dialect. The message is `range out of bounds, or not on a char boundary`, which is shorter than rustc's.

r[slice.mut]
`&mut v[2..]` lends a part for writing, and the rest stays untouched. A `&mut` of a variable that isn't `mut` is refused with ``error[immutable-place]: this place can't be borrowed as mutable``.

r[slice.get]
`get(i)` and `get(a..b)` return an `Option` and never panic. `first` and `last` do the same for the ends.

r[slice.split]
`split_at`, `windows` and `chunks` cut a slice into slices without copying.

## `Vec`

r[vec.push-pop]
`push` adds an item at the end, and `pop` takes the last item out, as an `Option`. `pop` on an empty `Vec` gives `None`. A pushed value has to have the element type: ``expected `i32`, found `&str` ``.

r[vec.insert-remove]
`insert(i, x)` and `remove(i)` shift the items after `i`. `truncate` shortens a `Vec` and `extend` adds items at its end.

r[vec.insert-remove-panics]
`remove(i)` with `i` not below the length panics with a message such as ``removal index (is 3) should be < len (is 3)``.

r[vec.capacity]
`with_capacity(n)` makes an empty `Vec` that has room for at least `n` items, and the capacity grows as needed.

r[vec.sort]
`sort`, `sort_by`, `reverse` and `binary_search` work as in Rust.

r[vec.iterate]
`for x in &v` borrows each item, and `for x in v` takes the items out and moves the `Vec`, so a later use of it is refused with `error[moved-value]`. A `push` inside a `for x in &v` is refused with `error[borrow-conflict]`.

r[vec.eq]
Two `Vec`s, or a `Vec` and an array, are equal when their items are equal in order, and two `Vec`s compare in lexicographic order.

r[vec.2d]
`vec![vec![0; 3]; 2]` makes a `Vec` of two separate rows.

## Contracts

In a clause, `length items.now` is the number of items of a `&[T]`, and `length v.old` and `length v.new` are those of a `&mut Vec<T>` before and after the call.

r[slice.proof-index] differs
In a proved build without the Rust dialect, `items[i]` has the goal `in_bounds`, which a `requires` of the function or a test before the index closes.

```rattle from=rattle/tests/language/reference/vectors/proved/src/main.rt
#[total]
fn at(items: &[u8], i: usize) -> u8
    requires { i < length items.now }
{
    items[i]
}
```

r[slice.proof-checked] differs
A test in front of the index closes the goal on its own path, so the function needs no `requires`, and no caller owes a proof.

```rattle from=rattle/tests/language/reference/vectors/proved/src/main.rt
#[total]
fn at_or_zero(items: &[u8], i: usize) -> u8 {
    if i < items.len() {
        items[i]
    } else {
        0
    }
}
```

r[vec.proof-push] differs
`push` adds one item, so a function that pushes can say in `ensures` how the length changed. The length can't overflow, so no `requires` is needed for room.

```rattle from=rattle/tests/language/reference/vectors/proved/src/main.rt
#[total]
fn push_twice(v: &mut Vec<u8>, a: u8)
    ensures { length v.new ≡ length v.old + 2 }
{
    v.push(a);
    v.push(a);
}
```
