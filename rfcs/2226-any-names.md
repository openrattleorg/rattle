- Start date: 2026-12-28
- RFC PR: #2226
- Tracking issue: [#238](https://github.com/openrattleorg/rattle/issues/238)

# Summary

In a proof, `T: Any` holds only for scalars, for `&'static str` and for types with no arguments. The logic already has a table, one for the whole program, that can make other types `Any`: the field `any` of `Markers`. The compiler never fills it. This RFC connects it, with one entry: `String` in `Global`. Then `String` can take an allocator and still be the message of a panic.

# Motivation

[#238](https://github.com/openrattleorg/rattle/issues/238) gives `String` an allocator. `String` then has an argument, so it is no longer `Any` in a proof. `rt::panic` and `panic::panic_any` use a `String` as a `dyn Any`, and both lose their proof. A proof that uses `downcast_ref::<String>()` is lost too.

A `TypeId` shows only that two types are the same in MIR. So the logic needs one name for each MIR type. Today `plain_name` in [`Any.antt`](../rattle/logic/descriptions/src/Generics/Any.antt) computes it from the MIR type alone. For `String<Global>` that is not possible: its name also has the ghost members of `Global`'s `Allocator` impl, `heap` and `Extra`. They are in the library, and the logic cannot name them.

# Guide-level explanation

Nothing changes in the source of a program. `String` means `String<Global>`, and it can go into a `dyn Any` and out again, as today.

A `String` in another allocator is not `Any` in a proof. The compiler refuses it with the message that it gives for a `Vec<u8>` today: "`Any` for a type that its `TypeId` doesn't determine in the logic".

The crate that defines a type can give an entry for it. In this RFC only `std` has one.

# Reference-level explanation

## What is there already

- `Markers.any` in `rattle/logic/specs/src/Markers.antt`: "By the id of a MIR type, its one name that is `Any`, given its arguments' names." Its type is `ℕ → Option (List Name → Name)`.
- `canonical` and `IsAny` in `rattle/logic/contracts/src/Markers.antt`: the name that the table gives for a MIR type, and the fact that this is the name of `T`.
- `are_coherent`, in the same file, refuses two crates with an entry for one id.
- The logic's tests prove a downcast with it (`Types/Traits/Library.antt` and `LibraryProof.antt` in `rattle/logic/contracts/tests/src`). They also prove that of two types that differ only in a ghost argument, at most one is `Any` (`one_brand` in `Refusals.antt`).

The compiler and the library use `plain_name` instead, and `marker_impls` in `rattle/logic/statements/src/Linking/Closing.antt` has `any = []`.

## What changes

**One function for both.** `any_name K c` looks for an entry for the id of `c`. With no entry, it gives `plain_name c`. So each type that is `Any` today stays `Any`, with the same name.

```antt
any_name K (instance_of id arguments) =
    by_entry (K.any id) (canonical_each K arguments) (instance_of id arguments)
any_name K c = plain_name c
```

**The entry.** `std` lists `(id of String, λ _. the name of String<Global>)`. The function ignores the arguments' names. For a `String` in another allocator the table then gives the name of `String<Global>`, which is another type, so that one is not `Any`.

**A crate's theorem.** `Contents` gets a list `any`, beside `copies`. A proof that needs an entry has a use for it, as it has for a `Copy` impl today (`copy_impl` in `rattle/logic/descriptions/src/Use.antt`). The use says that the program's table has this entry at this id. So a theorem takes the table as given and lists what it needs.

**The verdict.** It joins the lists of all crates into the one table, and shows each use for that table.

**The two definitions that read the table.** `ref_definition` and `mut_definition` in `rattle/library/core/specs/Objects/Any.antt` call `plain_name`, and they need `any_name K`. Today a definition is a function of the `Declarations` only. I propose a second list in `Contents` for definitions that take the table too, with only `UnknownRef` and `UnknownMut` in it. The names in the table do not depend on any definition, so there is no cycle. The logic's own test does the same: `library_exports K` has definitions that read `K`.

## The points of the review

These are the four points of [the review on #238](https://github.com/openrattleorg/rattle/issues/238#issuecomment-8138011057).

1. **One table for each program.** As above. The verdict refuses two entries for one id: `distinct_ids` in `Closing.antt` gets the new list, and does this for `copies` already. A crate that needs another name than the table has cannot be linked, because its use does not hold.
2. **Each entry is checked.** For each entry, its crate proves that for all arguments the name is of a type with this id. For an entry such as `String`'s, this is `refl`. This check gives an early and clear error. Soundness does not need it, as the next section shows.
3. **What stays refused.** See the tests below.
4. **An attribute instead.** See the alternatives.

## Tests

- Two crates with different entries for one id: the verdict refuses the program.
- An entry whose name is of another type: its crate has no proof.
- A `String` in an arena, used as `Any`: refused.
- A claim that a downcast from a `Vec<u8>` or an `i32` to `String` gives `Some`: refused.
- A `String` that goes into a `dyn Any` and comes out: proved, and the program runs.

## Steps

1. The logic: `any_name`, the list, the use, the check for two entries, and the second list of definitions. No crate has an entry yet.
2. `library/core/proofs/Unsafe/Any.antt`, for any table.
3. The compiler: `is_plain` in `compiler/proving/proof-terms/src/callees/bounds.rt` looks for an entry and lists the use.
4. `String<A: Allocator = Global>` with its entry. The change to `String` is written, and all else in `std` is proved with it.

# Soundness and the trusted base

**What becomes trusted:** `any_name` in the place of `plain_name`, the new list and its use, and the second list of definitions. `Markers.any`, `canonical_each` and the comparison of names (`SameName`) are in the trusted base today.

**Why a false proof cannot pass.** The proofs about `dyn Any` use `plain_name` only as a function from a MIR type to a name.

- A cast has to show that the table's name for the MIR type of `T` is `T`.
- A downcast to `U` compares two ids. If they are equal, the two MIR types are equal, and the table gives one name for both. That name is both `T` and `U`, so `T` is `U`.

This holds for each table, also for one with a wrong entry. A wrong entry can only make a type not `Any`. What matters is that the whole program uses one table, and a program has one `Markers`.

I checked this part in AnTT, as one more file in the logic's tests, with `any_name` as above and any function in the place of `plain_name`. It proves:

| Statement | For |
|---|---|
| Two types that are both `Any` and have one MIR type are the same type | each table |
| A type with no entry keeps the name that it has today | each table |
| A type with arguments and an entry, as `String<Global>`, is `Any` | a table with that entry |
| The same type with another allocator is not `Any` | a table with that entry |
| The same MIR type with another ghost member is not `Any` | a table with that entry |

I also checked the name of the real `String<Global>`, on a branch where `String` has an allocator. The name can be compared with itself, which an entry needs. It is also the same for all `Declarations`, so an entry can hold it.

# Drawbacks

- Two types have definitions of another form than all others.
- A type with arguments is `Any` in a proof only if its own crate has an entry for it. A user cannot add `Vec<u8>`.

# Alternatives

- **An attribute on the type's definition,** which could cover all types with default arguments. It can say that `String` with its defaults is `Any`. It cannot say which name that is, because the ghost members come from an impl in another crate. The compiler would have to write an entry of this table for it. So an attribute can be a good way to write entries, but it does not replace the table. For one entry it is not worth its cost now.
- **All arguments, as `canonical` does it.** An entry for `Vec` could build its name from the names of its arguments, and `Vec<u8>` would be `Any` too. But a MIR type also has the witnesses of impls as arguments, and the table has no name for these. It needs a second table, from an impl to its ghost members. The entry of `String` can move to that later, without a change to a program.
- **A fixed id in the logic,** as `text_id` for `&'static str`. The logic cannot name the ghost members.
- **Do nothing.** Then `String` takes no allocator, or a panic with a `String` has no proof.

# Prior art

**Rust** gives each `'static` type a `TypeId`, and no two types share one. It has no ghost arguments, so the question does not come up. Its rule that only the crate of a type or of a trait writes an impl is the model for who may give an entry.

A short search for `Any` or `TypeId` in the work on Verus, Creusot and RustBelt found nothing on this case.

# Unresolved questions

- Is a second list of definitions right, or should every definition take the table? The second list changes less. One form for all is easier to read, but it changes the generated text of every crate.
- Steps 1 to 3 are not tried in the real logic. Only what "Soundness" lists is checked.

# Revisions

- 2026-12-28: first draft.
