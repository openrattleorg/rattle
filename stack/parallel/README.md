# parallel

Apply a function to a borrowed slice, or keep copies of the items that match a
predicate, with no stack dependencies. This is the first part of [#2328](https://github.com/openrattleorg/rattle/issues/2328).

```rust
use parallel::Parallel;

let plan = Parallel::new(4, 2).unwrap();
let values = [1, 2, 3, 4, 5, 6, 7];
assert_eq!(plan.map(&values, |n| n * n), [1, 4, 9, 16, 25, 36, 49]);
assert_eq!(plan.filter(&values, |n| n % 2 == 0), [2, 4, 6]);
```

`Parallel::new` takes a maximum worker count and a chunk size, both greater
than zero. Choose the worker count to fit your machine and make each chunk big
relative to the cost of starting threads and moving the results. Each call
starts no more workers than it has chunks. An empty slice runs no callback;
with only one worker or chunk, the caller does the work without a new thread.

Each worker starts with a range of chunk numbers. When it finishes its own,
it takes an untaken chunk from another worker's range. These workers finish
before the call returns; there is no pool to keep alive between calls.
Callbacks can run in any order and overlap. The returned items are in the
original slice order (including duplicates), as with sequential `map` or
`filter`. A callback panic does not return a partial result. In the stack's
Rattle build, it aborts the process with the panic message.

This crate does not yet provide `sum`, `sort`, lazy iterator adapters or a
persistent pool. It is tested, not proved. Run `stack/test.sh parallel` and
`python3 -B stack/controls.py parallel` with the stack's pinned compiler.
