# alloc

`Vec` and `Box`, for code that has no `std`. Such a crate lists `//library/alloc` in its `deps` and imports them, since this crate has no prelude. `std` has the same types, so [its README](../std/README.md) lists their limits.

```rattle
let mut numbers = Vec::new_in(&*arena);
let Ok(()) = numbers.try_push(7) else { return };
```

`Vec::new_in` stores the allocator without calling it. Constructing an empty vector, borrowing its slice and indexing it all finish even if the allocator's methods might not. An out-of-bounds index still panics. The [arena example](../arena/tests/vector/src/main.rt) proves what an indexed read returns and which element an indexed write replaces.

When the allocator is full, a `try_` method returns an error instead of aborting. With `Vec`'s and `Box`'s, code can prove that it never aborts for lack of heap, as `tests/programs/allowing/fallible` does. `Vec`'s `try_push`, `try_insert`, `try_extend_from_slice`, `try_extend_from_copies` and `try_resize` are additions, as are `String`'s `try_push` and `try_push_str`. Other collections' `try_reserve` may still abort by contract. [An `arena`](../arena/README.md) can start from a block that it is given.

`Global` has no default here, so a program that reaches it marks a static `#[global_allocator]`.

## Lemmas

The files in `specs/Lemmas/`, for other crates' proofs.

| File | What it has |
|---|---|
| `Allocators` | The proofs of the functions that `global_allocator!` writes, for any allocator |
| `Blocks` | What an owner of heap memory may know of the right to free it |
| `Boxed` | Dropping a `Box<T>` ends and panics just as dropping its value does, since `Global` is total |
| `Buffers` | A vector's buffer, for code that has taken the vector apart |
| `Clearing` | A loop that drops a list's elements from the front |
| `Collecting` | A `default_tactic` for code that collects, extends or counts |
| `Draining` | A drain has as many items as it has left |
| `EmptyVec` | A vector or a block of slots in a static starts with no room |
| `Global` | `Global` always ends and never panics, so a vector's clauses about its allocator ask nothing of it |
| `Lists` | Lists of models, and what a clause sees of them |
| `Objects` | A boxed trait object is one of the logic's pointers |
| `Rules` | What the tactic needs to know of lists, for the methods that cut, join or filter vectors |
| `ScalarDrops` | The drop of an `Atomic` or an `UnsafeCell` of a scalar, as a derived `Drop` calls it |
| `Threadless` | For the goals of `Send` and `Sync`: one lemma for each formula that is shut or defined by cases |
