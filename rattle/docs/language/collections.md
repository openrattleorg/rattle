# Maps, sets, queues and heaps

`std::collections` has the seven collections of Rust. Two maps go from a key to a value, two sets hold keys alone, and a `VecDeque`, a `BinaryHeap` and a `LinkedList` hold items. [One program](../../tests/language/reference/collections/main.rt) shows what they do as in Rust, [another](../../tests/language/reference/collections/differs) shows what they don't, three programs that panic ([a missing key](../../tests/language/reference/collections/missing_key), [a backward range](../../tests/language/reference/collections/backward_range), [an index](../../tests/language/reference/collections/deque_index)) show the bad cases, and [a folder of refusals](../../tests/errors/reference) shows the errors.

The order in which each one gives its items:

| Collection | Order of an iteration |
|---|---|
| `BTreeMap`, `BTreeSet` | rising, by key |
| `VecDeque`, `LinkedList` | from the front to the back |
| `HashMap`, `HashSet` | none that a program may rely on |
| `BinaryHeap` | none that a program may rely on: only `pop` and `into_sorted_vec` go by size |

## What the maps and the sets share

A set is a map without values, so what is said of a key here holds for both.

r[map.key]
A `HashMap` needs keys with `Hash` and `Eq`, and a `BTreeMap` needs keys with `Ord`. An `f64` has neither, so an `insert` with one is refused, with ``error: `f64` doesn't implement `LooseHash` `` or ``error: `f64` doesn't implement `LooseOrd` ``. The names with `Loose` are those that the Rust dialect has for the traits.

r[map.insert]
`insert(key, value)` gives `None` for a new key. For a key that is there, it replaces the value and gives the old one as `Some`.

r[map.get]
`get`, `get_mut` and `remove` give an `Option`, and `contains_key` a `bool`. They take the key by reference, and a map with `String` keys takes a `&str`. `map[&key]` gives the value itself.

r[map.index-panics]
`map[&key]` panics when the key isn't there.

r[map.index-assign]
`map[&key]` can't be assigned to: ``error: this needs an impl of `core::ops::index::IndexMut` ``. `insert` or `get_mut` does that.

r[map.entry]
`entry(key)` is the place of a key, whether it is there or not. `or_insert(value)` fills an empty one and lends the value, and `and_modify` changes a value that is there.

```rattle from=rattle/tests/language/reference/collections/main.rt
let mut letters: BTreeMap<char, u32> = BTreeMap::new();
for c in "hello".chars() {
    *letters.entry(c).or_insert(0) += 1;
}
```

r[map.retain]
`retain` keeps the entries for which its closure gives `true`.

r[map.order]
A `BTreeMap` gives its entries in the order of their keys, whatever the order in which they went in. A `HashMap` gives each entry once, in an order that no program may rely on.

r[map.iterate]
`for (key, value) in &map` lends both, `&mut map` lets the value change and not the key, and `map` alone gives the entries away. `keys` and `values` give one half. No entry can be added or removed during the loop: a `remove` in it is refused with `error[borrow-conflict]`.

r[map.eq]
Two maps are equal when they have the same keys with equal values. The order in which they were filled, or in which a `HashMap` iterates, makes no difference. A `BTreeMap` can also be compared with `<`.

## `HashMap` and `HashSet`

r[hash.seed] differs
In Rust each `HashMap` has a random seed, so two maps with the same keys usually iterate in different orders, and so does one program from run to run. In Rattle the seed is fixed: two maps that are filled the same way iterate the same way. Whoever knows the seed can choose keys that make the map slow.

A small map even looks as if it kept the order in which its entries went in. Today it does so while its capacity is at most 16, if no entry was removed. That is no promise, and a larger map doesn't, nor does one from `with_capacity(17)`.

r[hash.random] differs
`std::hash::RandomState` has a random seed. Use it for keys that come from somebody else, such as the names in a request. It is the default in Rust, and has to be named here. `HashMap::default()` and `collect` make such a map. `new` and `from` don't: ``error: expected `HashMap<u32, u32, RandomState>`, found `HashMap<u32, u32, FoldState>` ``.

```rattle from=rattle/tests/language/reference/collections/differs/main.rt
let mut c: HashMap<u32, u32, RandomState> = HashMap::default();
```

## `BTreeMap` and `BTreeSet`

r[btree.ends]
`first_key_value` and `last_key_value` lend the entry with the smallest and the largest key, and `pop_first` and `pop_last` take it out. All give an `Option`. On a set they are `first`, `last`, `pop_first` and `pop_last`.

r[btree.range]
`range(a..b)` gives the entries from `a` up to but not including `b`, in order, and `..=b` includes it. It can be read from its end with `next_back` or `rev`.

r[btree.range-panics]
A range whose start is above its end panics.

r[btree.range-empty] differs
On an empty map such a range gives nothing. In Rust that holds for a new map, and one that was emptied by `remove` panics.

r[btree.range-borrowed] differs
With `String` keys, `range("b"..)` takes a `&str`, and its type is written `range::<&str, _>`. rustc refuses both. Rust takes a `str` as a pair of bounds, `range::<str, _>((Included("b"), Unbounded))`, and Rattle refuses that: ``error: this has no size, so it has to be behind a reference, or in a type such as `Box` ``. `range("b".to_string()..)` works in both.

## Sets

r[set.insert]
`insert` gives `true` if the item is new, and `remove` gives `true` if it was there.

r[set.operations]
`&a | &b`, `&a & &b`, `&a - &b` and `&a ^ &b` make a new set: the items of either, of both, of `a` alone, and of just one of them. `union`, `intersection`, `difference` and `symmetric_difference` give the same items one by one, and `is_subset` compares two sets.

## `VecDeque`

r[deque.ends]
A `VecDeque` is a queue with two ends. `push_front`, `push_back`, `pop_front` and `pop_back` each work on one, and a `pop` gives an `Option`.

r[deque.index]
`line[i]` counts from the front and can be assigned to, and `get(i)` gives an `Option`. The items may lie in two pieces, so it isn't a slice: `make_contiguous` puts them in one and lends that.

r[deque.index-panics]
An index that is not below the length panics.

## `BinaryHeap`

r[heap.pop]
`pop` takes the largest item out, and `peek` lends it.

r[heap.order]
`iter` gives the items in no order that a program may rely on. `into_sorted_vec` gives them from the smallest to the largest.

r[heap.reverse]
With each item in a `std::cmp::Reverse`, `pop` gives the smallest.

## `LinkedList`

r[list.ends]
A `LinkedList` has the four methods of a `VecDeque` for its ends. `append` moves all items of another list to its end, and `split_off(n)` cuts the list after `n` items. It has no index: ``error: `LinkedList<i32>` can't be indexed``.

## Contracts

These programs are in the Rust dialect, which asks for no proof. In plain Rattle, a contract sees a map or a set as the list of its entries. [The library's README](../../library/std/README.md) says which of their methods have contracts, and what those promise.
