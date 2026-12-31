# Structs and enums

A struct groups named or numbered fields, and an enum is one of several shapes. Both work as in Rust, and the page says so once and then spends its words on contracts. [One program](../../tests/language/reference/structs/main.rt) shows them running, [a proved crate](../../tests/language/reference/structs/proved) shows their fields in contracts, and [a folder of refusals](../../tests/errors/reference) shows what the compiler turns away.

## Structs

r[struct.fields]
A struct has named fields, numbered fields (`Meters(f64)`), or none (`struct Marker;`). A value of a named struct gives every field once, in any order. A missing field is refused with ``some fields are missing: `y` ``, and reading `p.z`, which is not a field, with `` `Point` has no visible field `z` ``.

```rattle from=rattle/tests/language/reference/structs/main.rt
let p = Point { y: 2, x: 1 };
println!("{} {}", p.x, p.y);
let m = Meters(2.5);
println!("{}", m.0);
```

r[struct.shorthand]
`Point { x, y }` takes each field from the variable of the same name.

r[struct.update]
`Struct { a: 1, ..base }` takes every field that it doesn't name from `base`. A field that is moved leaves `base` partly moved, and a read of such a field afterwards is refused with `error[moved-value]`. A `Copy` field is copied and leaves `base` whole, and so does taking the fields from a clone, as in `..base.clone()`.

r[struct.mutable]
A field of a variable that isn't `mut` can't be assigned. The compiler says `error[immutable-place]: this place isn't mutable`.

r[struct.method]
An `impl` block gives a struct associated functions and constants, and methods that take `self`, `&self` or `&mut self`. A method that needs `&mut self` is refused on a variable that isn't `mut`, with `error[immutable-place]: this place can't be borrowed as mutable`.

```rattle from=rattle/tests/language/reference/structs/main.rt
fn norm1(&self) -> i32 {
    self.x.abs() + self.y.abs()
}
```

r[struct.destructure]
A pattern can take a struct apart: `let Point { x: px, y: py } = value;`. [The page on patterns](let-and-patterns.md) has the rest.

r[struct.eq]
`#[derive(PartialEq)]`, `Debug` and `Clone` work as in Rust, and `==` on a struct compares the fields.

## Enums

r[enum.variants]
An enum value is one of its variants, which have no data, numbered fields, or named fields. A name that isn't a variant is refused with ``this type or trait has no member `Square` ``. A `match` has to cover every variant, as [the page on `match`](if-and-match.md) says.

r[enum.discriminant]
A variant of an enum whose variants all have no data casts to an integer with `as`. Its number is the one given with `=`, or the one after the variant before it, or 0 for the first.

r[enum.copy]
An enum is `Copy` only if it derives `Clone, Copy` or has an `impl Copy`. Then an assignment copies it, and the old name stays valid.

r[enum.empty]
An enum with no variants has no value. A `match` on one needs no arm: `match e {}`.

## Contracts

r[struct.proof] differs
A contract can speak of a field as `value.field`. For a struct that a function changes through a `&mut`, `c.old.count` is the field at the call and `c.new.count` the field when the borrow ends. A type in a proved crate can say `#[derive(Drop)]`, as `Counter` does.

```rattle from=rattle/tests/language/reference/structs/proved/src/main.rt
#[total]
fn tick(c: &mut Counter)
    requires { c.old.count + c.old.step ≤ 255 }
    ensures { c.new.count ≡ c.old.count + c.old.step }
{
    c.count += c.step;
}
```

r[enum.proof] differs
A proof can follow a `match` on an enum. Each arm has its own goal.

```rattle from=rattle/tests/language/reference/structs/proved/src/main.rt
#[total]
fn fill(s: Slot, value: u8) -> u8
    ensures { result ≡ value }
{
    match s {
        Slot::Empty => value,
        Slot::Full(_) => value,
    }
}
```
