# Crates

A crate is what the compiler builds at once: a root file and the modules below it. A program is one crate and the crates that it depends on. Paths, privacy across crates and the rule of which crate may write an impl follow Rust's, and the messages are Rattle's. These differ: an impl with a name may be in any crate, a `Pin<Box<_>>` of one's own type isn't one's own, `main` has to be written in the root, and a `.rt` file refuses some crate attributes, such as `#![no_std]`. [One program](../../tests/language/reference/crates/main.rt) uses [a crate](../../tests/language/reference/crates/geometry/src/lib.rt) that uses [another](../../tests/language/reference/crates/lengths/src/lib.rt), [a second one](../../tests/language/reference/crates/differs/main.rt) shows what is only in Rattle, and [a folder of refusals](../../tests/errors/reference) shows the errors.

How a crate is laid out in files and built is in [the guide](../REFERENCE.md#a-crate). Packages, with their versions and what they depend on, are in [the README of `cargo rattle`](../../../stack/cargo-rattle/README.md).

## The name of a crate

r[crate.path]
A crate that this one depends on has a name, and a path may start with it in any module, with no `use`. A crate that isn't there is refused with ``nothing named `absent` is in scope``. The name isn't an item of the root. So `crate::geometry` is refused in the same words, unless the root brings the name in, as `use geometry;` and `extern crate geometry;` do.

```rattle from=rattle/tests/language/reference/crates/main.rt
mod inner {
    pub fn sides() -> u32 {
        geometry::SIDES + geometry::nested::deep()
    }
}
```

r[crate.own-name]
A module of one's own with the name of a crate hides the crate in the module that declares it. A path that starts with `::` starts at the crates, and still finds it there. A module that doesn't have it in scope finds the crate by that name as before.

r[crate.rename]
`extern crate geometry as shapes;` gives a crate another name in the module that says so, as `use geometry as shapes;` does. In the root it gives that name to every module, which a `use` doesn't: there `shapes` is refused as a crate that isn't there. `extern crate self as me;` names the crate itself. An `extern crate` of a crate that isn't there is refused as a path is.

The standard library is seven crates: `core`, `os`, `access`, `heap`, `global`, `alloc` and `std`. A program that depends on `std` is linked with them all, so none of its own crates can have one of those names. With a crate called `heap`, the build stops with ``two crates are named `heap` ``.

A program starts in the `main` of its root, which takes no parameters. In Rust a `use` may bring that `main` from another module. Here the build refuses it: ``` `app::main` must be defined in the crate's root, with no parameters and no `async` ```.

## What a crate shows

r[crate.private]
On a path into another crate each module has to be `pub`, and so does the item, or the `pub use` of it, at the end. The variants of a `pub` enum, the items of a `pub` trait and a macro with `#[macro_export]` are seen without the word. An item that is private or `pub(crate)` is not found at all: ``nothing named `checked` is in scope``. For a private method the message is ``` `Square` has no method `secret` in scope ``` after a dot, and ``this type or trait has no member `secret` `` in a path. A private field is refused with ``` `Square` has no visible field `side` ```, in a read or in a struct literal, and a tuple struct with a private field can't be called: `expected a value`.

r[crate.reexport]
`pub use` passes on an item of a third crate. It is the same item: a `geometry::Metres` is a `lengths::Metres`.

r[crate.static]
A `static` of a crate is one place in the whole program, whichever crates use it. So the two counts here are of the same counter.

```rattle from=rattle/tests/language/reference/crates/main.rt
    let before = geometry::made();
    let square = geometry::Square::new(3);
    let side: geometry::Metres = square.side();
    let same: lengths::Metres = side;
    lengths::measured(5);
    println!("{same:?} {} {}", geometry::made() - before, lengths::made() - before);
```

r[crate.macro]
A macro that a crate marks with `#[macro_export]` is called as `geometry::square!(5)`, or by its name after `use geometry::square;`. Where nothing brings the bare name in, it is refused with ``no macro named `square` is in scope``. [The page on macros](macros.md) says what `$crate` in it means.

r[crate.non-exhaustive]
`#[non_exhaustive]` says that a type may gain fields or variants. In other crates a `match` on such an enum needs an arm for the rest, or it is refused with ``this `match` has no arm for some values``. Such a struct with named fields can't be built there, and a pattern for it needs `..`. The message for both is ``this type has private fields, or may gain more``.

## Which crate may write an impl

r[crate.trait-in-scope]
A method of a trait can be called with a dot on a type like `Square` only where the trait is in scope, so its user writes `use geometry::Area;`. A `T: geometry::Area` and a `dyn geometry::Area` have the trait's methods without that. Where a `Square` needs it and it isn't there, the message is ``` `Square` has no method `area` in scope ```.

r[crate.impl-owner] differs
An impl with no name belongs in the crate of the trait or in the crate of the type. So a crate may give its own type somebody's trait, or somebody's type its own trait. A type of one's own as the trait's argument can be enough too, as in `impl From<Field> for geometry::Square`. It isn't in `impl<T> From<Mine> for T`, where a bare parameter comes before it. A `Box` of one's own type counts as one's own in an impl of a trait like `geometry::Area`. In Rust the `Pin` of such a `Box` does too, and here it doesn't.

With nothing of one's own in it, such an impl is refused, also a `Drop` for a type of another crate: ``an impl has to be in the crate of its type or its trait``. If a type of one's own is in it, but not where it counts, as in an impl for `Vec<Mine>` or `Pin<Box<Mine>>`, the message is ``neither the trait nor the type is from this crate``. For `str`, a slice or a `dyn`, an impl of another crate's trait is refused as `not supported yet`.

r[crate.impl-inherent]
An impl with no trait goes in the crate of its type. Elsewhere it is refused with ``an impl with no trait has to be in its type's crate``.

r[crate.impl-overlap]
An impl with no name may not fit a type that such an impl of another crate fits already. The message names the other one: ``this impl applies to some of the same types as `geometry::impl-Show-for-T` ``.

r[crate.named-impl] differs
An impl with a name, such as `Squared` below, may be in any crate, whoever has the trait and the type. The exception is a trait with a private supertrait: ``this trait has a private supertrait, so only its own crate can give it a named impl``. A named impl is used by its name, and gives the type no default impl. So in a module that doesn't import the name, `3u8.area()` is still refused with ``` `u8` has no method `area` in scope ```.

Some traits take no names: those that are `unsafe`, and some that the compiler uses by itself, such as `Drop`, `Clone`, `Copy`, `Deref` and `Index`. The message is ``a type has only one impl of this trait, so it can't have a name``.

```rattle from=rattle/tests/language/reference/crates/differs/main.rt
impl Area for u8 as Squared {
    fn area(&self) -> u32 {
        u32::from(*self) * u32::from(*self)
    }
}
```

[Named impls](../../tests/programs/orders/README.md) has the rest of their rules, also what an import of the name does and which traits take names only in their own crate.

## Attributes of a crate

r[crate.attributes] differs
In a `.rt` file, `#![no_std]`, `#![feature(..)]` and `#![crate_type = ".."]` are refused with `unknown attribute`.

A `.rs` file may say the first. The build says what a crate depends on and what is made of it.
