# parallel

Map, filter, stably sort, and sum borrowed slices with no stack dependencies.
This is part of [#2328](https://github.com/openrattleorg/rattle/issues/2328).

```rust
use parallel::Parallel;

let plan = Parallel::new(4, 2).unwrap();
let values = [1, 2, 3, 4, 5, 6, 7];
assert_eq!(plan.map(&values, |n| n * n), [1, 4, 9, 16, 25, 36, 49]);
assert_eq!(plan.filter(&values, |n| n % 2 == 0), [2, 4, 6]);
let input = [(2, "one"), (1, "two"), (1, "three"), (3, "four")];
assert_eq!(plan.sort_by(&input, |a, b| a.0.cmp(&b.0)), [
    (1, "two"), (1, "three"), (2, "one"), (3, "four"),
]);
assert_eq!(plan.sort(&[3, 1, 2, 1]), [1, 1, 2, 3]);
assert_eq!(plan.checked_sum(&[1, -2, 3, 4, 5]), Some(11));
assert_eq!(plan.checked_sum(&[0, i64::MAX, 1, -1]), None);
assert_eq!(plan.checked_sum_by(&["ab", "", "xyz"], |word| word.len() as i64), Some(5));
```

`Parallel::new` takes a maximum worker count and a chunk size, both greater
than zero. Choose the worker count to fit your machine and make each chunk big
relative to the cost of starting threads and moving the results. Each call
starts no more workers than it has chunks. An empty slice runs no callback;
with only one worker or chunk, the caller does the work without a new thread.

Each worker starts with a range of chunk numbers. When it finishes its own,
it takes an untaken chunk from another worker's range. These workers finish
before the call returns; there is no pool to keep alive between calls.
Callbacks can run in any order and overlap. Map and filter return items in
input order, including duplicates, like their sequential forms.

`sort` uses the items' order. `sort_by` takes a comparator that must give a
consistent total order. Workers clone and stably sort the chunks, then the
caller merges adjacent sorted runs. Equal items keep their original order
even when they came from different chunks. Neither method rearranges the
input. With one worker or one chunk, a local stable sort skips the merge.
For small inputs, starting threads and merging may cost more than sorting
sequentially.

`checked_sum` adds `i64` values and `checked_sum_by` first maps each item to
an `i64`. The workers compute wide integer summaries and the caller combines
them in slice order. The result is the same as starting at zero and using
`checked_add` for each value: `Some(0)` for an empty slice, and `None` if any
intermediate sum is out of range, even if later values would bring it back.
An overflow does not stop mapping early. For a small slice the work of
starting threads may cost more than summing on the caller. This is not a
float sum or a general-purpose fold.

A callback panic does not return a partial result. By default it aborts a
program built with Rattle, with the panic message. In one built with
`--panic unwind`, as the tests here are, the call panics.

This crate does not yet provide lazy iterator adapters or a persistent
pool. It is tested, not proved. Run `stack/test.sh parallel` and
`python3 -B stack/controls.py parallel` with the stack's pinned compiler.
