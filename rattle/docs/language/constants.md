# Constants, statics and `const fn`

The compiler runs a constant's expression while it compiles, and the program holds only the result. [One program](../../tests/language/reference/constants/main.rt) shows what can be computed, and rustc gives the same output. [A second](../../tests/language/reference/constants/differs/main.rt) shows what stable Rust refuses, and [a folder of refusals](../../tests/errors/reference) shows what doesn't compile. A crate whose constants call the library, as `AtomicU32::new(5)` does, needs `const_eval = True` in its Bazel rule, and [the guide](../REFERENCE.md#a-crate) says so.

## `const` and `static`

r[const.item]
`const NAME: TYPE = value;` names a value. The value may be a number, a reference to an array, a function, or a block with variables, loops and `&mut`.

r[const.copies]
Each use of a `const` makes a new value. So a `const` of a type with a destructor is dropped once for each use, and a change to a `const` atomic is lost: the next use has the old value.

r[const.static]
A `static` is one place, and a change to an atomic in it stays. It is never dropped. Its value can't be moved out: ``can't move from behind a reference or a pointer, or out of a static or an array``.

```rattle from=rattle/tests/language/reference/constants/main.rt
CALLS.fetch_add(1, Ordering::Relaxed);
FRESH.fetch_add(1, Ordering::Relaxed);
println!("{} {}", CALLS.load(Ordering::Relaxed), FRESH.load(Ordering::Relaxed));
```

`CALLS` is a `static` and `FRESH` a `const`, and both start at 5. That prints `6 5`.

r[const.cycle]
A constant can't need itself, even through another one: `this constant's value depends on itself`.

## What can run while compiling

r[const.fn]
A constant can call a `const fn`, which the program can also call as it runs. Any other function is refused: ``only a `const fn` can be called here, and no thread local can be used``. `String::from` is one of those, so a constant that holds text is a `&str`.

r[const.fn-for] differs
A `for` over `a..b` with integers, written in the `for` itself, works in a `const fn`. One over a variable that holds such a range, over `a..=b`, an array or an adapter such as `rev` is refused there, as any call of a function that isn't `const`. Stable Rust refuses them all, and code for both uses a `while`.

r[const.block]
`const { .. }` in a function is computed while compiling too, and is an expression.

r[const.fault]
What would panic as the program runs is an error here, also in a constant that nothing uses: `computing this constant faulted: Overflow` for `200 + 100` as a `u8`, and `computing this constant faulted: IndexOutOfRange` for an index past the end.

r[const.assert]
So `const _: () = assert!(..);` checks a fact while compiling. When it is false, the error is `computing this constant panics or allocates`. It doesn't show the text of the `assert!`.

## Lengths and const parameters

r[const.length]
An array's length is a constant, and may call a `const fn`. A variable can't be one: ``nothing named `count` is in scope``.

r[const.param]
A struct, an impl or a function can take a constant, as `Buffer<const N: usize>` does. A struct's may have a default. An argument that isn't a plain value stands in braces, as in `show::<{ 1 > 2 }, { 2 * 3 }>()`.

r[const.param-wide] differs
A const parameter is a `bool`, a `char` or an integer of up to 64 bits. A `u128` is refused, and Rust takes it: ``not supported yet: const parameters other than `bool`, `char` and integers of up to 64 bits``.

r[const.param-char] differs
Code that reads a `char` parameter compiles and runs as in Rust, [as here](../../tests/language/reference/constants/char_param/main.rt), but Rattle can't write its proof yet: ``no proof can be generated yet for a `char` that is computed from anything but a `u8` ``.

r[const.generic] differs
A constant can't compute with a generic parameter. `const TWICE: usize = N * 2;` in an `impl<const N: usize>` and `const { N + 1 }` are both refused with ``a constant can't depend on a generic parameter, except to forward a bound's constant, or its impl's const parameter (a `usize` in a trait's impl)``. The same holds for `size_of::<T>()`, and for a trait's default such as `const B: usize = Self::A + 1;`. Write a function instead, as `fn twice(&self) -> usize { N * 2 }`.

r[const.forward]
An impl's constant may be the constant of a type that it is generic over, as in `const SIDES: usize = T::SIDES;`.
