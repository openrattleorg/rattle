# Traits and generics

A trait names what a type can do, and a generic function or type works for every type that does it. Traits, bounds, `impl Trait` and associated types work much as in Rust. The Rust dialect accepts [some uses of `dyn Trait`](../../tests/language/reference/traits/differs/main.rt) that rustc refuses. The page lists them with their refusals, and then says what a trait's contract means. [One program](../../tests/language/reference/traits/main.rt) shows the features running, [a proved crate](../../tests/language/reference/traits/proved) the contracts, and [a folder of refusals](../../tests/errors/reference) the errors.

## Traits

r[trait.impl]
`impl Trait for Type` gives the type each method that the trait declares. A method that is missing is refused with ``this impl lacks `app::Shape::sides` ``, and one that the trait doesn't have with `the trait has no such member`. Two impls of one trait that can apply to the same type are refused with ``this impl applies to some of the same types as ...``.

r[trait.default]
A method with a body in the trait is a default, and an impl that doesn't write it gets that body.

r[trait.override]
An impl may write a method of its own where the trait has a default, and the call then runs the impl's.

r[trait.const]
A trait can declare an associated constant, each impl gives it a value, and `Self::SIDES` or `<Square as Shape>::SIDES` reads it.

r[trait.assoc-type]
A trait can declare an associated type, which each impl names. A generic function reaches it as `C::Item`.

r[trait.supertrait]
`trait Greeter: Named` needs `Named` for every type that has `Greeter`, and a default method of `Greeter` may call the methods of `Named`.

r[trait.blanket]
`impl<T: Display> Loud for T` gives the trait to every type that meets the bound.

r[trait.operator]
An operator is a trait of `std::ops`. `impl Add for V2` defines `+` on `V2`, with the result type in `type Output`.

r[trait.dyn]
`Box<dyn Trait>` holds a value of any type that has the trait, and a call picks the method at run time.

r[trait.dyn-generic] differs
In the Rust dialect a method with a type parameter can be [called through `&dyn Trait`](../../tests/language/reference/traits/differs/generic.rt). The proof generator cannot yet handle that call. Rust refuses the trait object (E0038) unless the generic method is excluded from it, for example by `where Self: Sized`. For a call that works in both languages, take `&T` with `T: Trait` instead.

r[trait.dyn-by-value] differs
The Rust dialect lets a `Box<dyn Trait>` call a method that takes `self` by value. Rust permits the trait object but refuses that call (E0161): it cannot move out a value of unknown size.

r[trait.dyn-sized] differs
The Rust dialect accepts `&dyn Trait` even for `trait Trait: Sized`. Rust refuses the trait object (E0038). Put `Self: Sized` only on the methods that need it if the others must work through `dyn` in Rust.

## Generics

r[generic.bound]
`fn f<T: Trait>` accepts the types that have `Trait`, and the body may use only what the bound gives. A call with another type is refused with ``` `Blob` doesn't implement `Shape` ```, and a use that the bound doesn't give, such as `>` on a bare `T`, with ``` `T` doesn't implement `LoosePartialOrd<T>` ```.

```rattle from=rattle/tests/language/reference/traits/main.rt
fn total_area<T: Shape>(items: &[T]) -> u32 {
    let mut sum = 0;
    for s in items {
        sum += s.area();
    }
    sum
}
```

r[generic.where]
`where T: Display` means the same as a bound written in the angle brackets.

r[generic.struct]
A struct can take type parameters, and an `impl<T: Bound>` block gives methods to the instances whose `T` meets the bound.

r[generic.impl-trait]
`impl Trait` as an argument type is a generic parameter that has no name. As a return type, it stands for one type that the function picks and the caller can't name.

r[generic.turbofish]
`zero::<i64>()` gives a type argument by hand, where nothing else decides it.

## Contracts

A contract of a trait method is written after its signature, and a type's impl has to meet it.

r[trait.proof-contract] differs
A method in a trait may carry `ensures`, and several clauses are joined. A clause is part of the trait, and not of one impl.

```rattle from=rattle/tests/language/reference/traits/proved/src/main.rt
trait Dice {
    fn roll(&self) -> u8
        ensures { 1 ≤ result }
        ensures { result ≤ 6 };
}
```

r[trait.proof-impl] differs
Each impl proves that its method meets the trait's clauses, as `Always` does by returning 4.

r[trait.proof-use] differs
A generic function relies on the clauses of the trait that its bound names, and on nothing else about the type. So `two_rolls` below has no overflow goal: each roll is at most 6.

```rattle from=rattle/tests/language/reference/traits/proved/src/main.rt
#[total]
fn two_rolls<D: Dice>(d: &D) -> u8 {
    d.roll() + d.roll()
}
```
