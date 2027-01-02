# Iterators

An iterator gives its items one at a time, and the adapters build a longer pipeline from a shorter one. The `Iterator` trait and the adapters of the standard library work as in Rust, so this page lists what a program may rely on and what the compiler refuses. How a proof speaks of a `for` loop over an iterator is on [the page on loops](loops.md#invariants). [One program](../../tests/language/reference/iterators/main.rt) shows the iterators running, and [a folder of refusals](../../tests/errors/reference) shows the errors.

## The trait

r[iter.trait]
A type is an iterator if it has `impl Iterator for Type` with `type Item` and a `next` method. A missing `Item` is refused with `an associated type of this trait isn't given`. Every method of `Iterator` then works on it.

r[iter.next]
`next` returns `Some(item)` until the iterator is done, and then `None`. The iterator of a slice keeps giving `None`, but a type's own `next` may give `Some` again, and `fuse` makes any iterator keep giving `None`. `next` needs `&mut`, so calling it on a variable that isn't `mut` is refused with `error[immutable-place]: this place can't be borrowed as mutable`.

r[iter.lazy]
An adapter does no work until an item is asked for. `(1..).map(f).take(3).collect()` ends, since the endless range gives only the three items that are asked for. `into_iter` of a `Vec` moves it, so a later use of the `Vec` is refused with `error[moved-value]`.

r[iter.for-loop]
`for x in value` calls `into_iter` on the value, and then `next` until `None`. A type that has no `IntoIterator` is refused with ``` `Bag` doesn't implement `IntoIterator` ```.

## Adapters and consumers

r[iter.adapters]
`filter`, `map`, `skip`, `take`, `step_by`, `rev`, `chain`, `zip`, `enumerate`, `flatten`, `flat_map`, `take_while`, `skip_while` and `windows` give a new iterator, and each does what it does in Rust.

r[iter.consumers]
`sum`, `product`, `max`, `min`, `max_by_key`, `fold`, `reduce`, `count` and `last` use up the iterator and return a value. `any`, `all`, `position`, `find` and `nth` take `&mut self` and stop at the item that decides, so the rest can still be read: after `any` has found its item, `find` goes on from the next one. `sum` has to be given a type that can add the items, and ``` `i32` doesn't implement `Sum<String>` ``` is the refusal when it can't.

r[iter.collect]
`collect` builds a collection from the items: a `Vec`, a `String`, or a `HashMap` of pairs. `partition` and `unzip` build two. The type of the result has to be known, and ``let doubled = ....collect();`` alone is refused with `this needs a type annotation`.

r[iter.sources]
`repeat`, `once`, `empty`, `successors` and `from_fn` make an iterator out of nothing.

r[iter.peekable]
`peekable` gives an iterator with `peek`, which shows the next item and keeps it for `next`.

r[iter.double-ended]
An integer range and a slice's iterator can be taken from both ends with `next_back`, and `len` gives what is left of an `ExactSizeIterator` such as `1..5`.
