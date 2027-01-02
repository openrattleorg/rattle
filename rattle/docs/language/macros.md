# Macros

`macro_rules!` works as in Rust: a macro is a list of rules, a call becomes what the first matching rule writes, and names keep apart. What differs is mostly what Rattle lets through where Rust says no, so one that was only tried here may be refused by `rustc`. A few macros that work in Rust are refused here. [One program](../../tests/language/reference/macros/main.rt) shows what holds as in Rust, [another](../../tests/language/reference/macros/differs) shows what doesn't, and [a folder of refusals](../../tests/errors/reference) shows the errors.

A macro may also write contracts, which has rules of its own. [Contracts in macros](../MACROS.md) has them, and they are provisional. There are no procedural macros.

## Where Rust does otherwise

These describe the compiler of today. Where Rattle accepts more than Rust, that is no promise that it always will.

r[macro.order] differs
In Rust a call by a plain name needs the macro above it, unless a `use` or `#[macro_export]` gives the macro a path. Here a function, or another item, may call one that is defined further down, if it is the only macro of that name in scope. With two of them, a call above both is refused with ``error: no macro named `late` is in scope``. So is a statement that calls a macro defined later in the same body.

```rattle from=rattle/tests/language/reference/macros/differs/main.rt
fn early() -> i32 {
    late!()
}
```

r[macro.follow] differs
Rust limits what may stand after a fragment in a rule: after `$a:expr`, only `=>`, `,` or `;`. Rattle has no such limit, so this rule works. The fragment still takes all that it can. After `$array:expr [ $index:expr ]`, the call `at!([1, 2, 3] [1])` is refused, since `[1, 2, 3] [1]` is one expression.

```rattle from=rattle/tests/language/reference/macros/differs/main.rt
macro_rules! subtract {
    ($a:expr minus $b:expr) => { $a - $b };
}
```

r[macro.semicolon] differs
A rule that writes `3;` can be called where a value is needed, and gives 3. In Rust a lint refuses that unless it is turned off.

r[macro.limit] differs
The attribute `#![recursion_limit = "8"]` is accepted and does nothing. The limit is 128 calls inside each other, as it is in Rust without the attribute. A deeper one, or one that never ends, is refused with ``error: macros here nest more deeply, or take more rounds to expand, than `--max-macro-depth` allows``, which names the compiler's option that raises it.

r[macro.compile-error] differs
A `compile_error!` that a rule writes refuses the program, but its text isn't shown. The error is ``error: this expands to a `compile_error!` `` and points at the call.

r[macro.derive] differs
A rule that starts with `derive()` makes the macro usable in `#[derive(..)]`. It is given the type and writes items beside it. Rust has this only as an unstable feature.

```rattle from=rattle/tests/language/reference/macros/differs/main.rt
macro_rules! FieldNames {
    derive() (struct $name:ident { $($field:ident: $type:ty),* $(,)? }) => {
        impl $name {
            fn field_names() -> &'static [&'static str] {
                &[$(stringify!($field)),*]
            }
        }
    };
}
```

r[macro.tokens] differs
Some arguments that Rust takes are refused with `error: a macro can't handle these tokens yet`, and no other rule is tried. With a first rule `($type:ty)`, that is so for `A + B` and for `Option<u8>(x)`, and with `$($s:stmt;)*` for a statement that has an attribute.

r[macro.literal-minus] differs
A `literal` that begins with a minus sign and isn't one, as in `-x`, doesn't match, and the next rule is tried. Rust refuses the call.

## Rules and fragments

r[macro.first-rule]
The rules are tried from the top, and the first that matches is used. If none does, the call is refused with `error: no rule of the macro matches these arguments`.

```rattle from=rattle/tests/language/reference/macros/main.rt
macro_rules! kind {
    (stop) => { "the word stop" };
    ($value:expr) => { "an expression" };
    ($($token:tt)*) => { "tokens" };
}
```

r[macro.no-retry]
A fragment that has started has to end well, except a `literal` (above). `kind!(struct A)` gives `tokens`, since no expression starts with `struct`, and so does `kind!(1, 2)`, where a whole expression is followed by more. But `kind!(1 +)` starts as an expression and doesn't end as one, so it is refused with `error: this macro's arguments or its expansion have a syntax error`, and the last rule isn't tried.

r[macro.fragments]
The fragments are `block`, `expr`, `expr_2021`, `ident`, `item`, `lifetime`, `literal`, `meta`, `pat`, `pat_param`, `path`, `stmt`, `tt`, `ty` and `vis`. A `literal` may have a minus sign, and a `vis` may be empty if a word follows it. As in edition 2024, `expr` takes `_` and `const { 1 }`, and `expr_2021` doesn't. `pat` takes `1 | 2`, and `pat_param` doesn't. A rule with an unknown fragment is refused, even if nothing calls the macro.

r[macro.opaque]
A macro that passes its `$value:expr` on to another passes a finished expression. It no longer matches a `5` that is written out in a rule, though it still matches `$n:literal`. A `tt` or an `ident` is passed on as it was.

```rattle from=rattle/tests/language/reference/macros/main.rt
macro_rules! by_expr { ($value:expr) => { is_five!($value) }; }
macro_rules! by_tt { ($value:tt) => { is_five!($value) }; }
```

r[macro.ambiguous]
A rule has to be clear without looking ahead. `$($name:ident)* $last:ident` can't tell where the repetition ends, and a call such as `last!(a b c)` is refused with `error: a rule of the macro matches in more than one way`.

## Repetition

r[macro.repeat]
`$(..)*` repeats any number of times, `$(..)+` at least once, and `$(..)?` at most once. A separator such as `,` stands before the `*` or the `+`, and goes between the parts only. So `sum!(1, 2,)` needs a rule with `$(,)?` at its end, and is refused without it.

```rattle from=rattle/tests/language/reference/macros/main.rt
macro_rules! sum {
    ($($value:expr),* $(,)?) => { 0 $(+ $value)* };
}
```

r[macro.repeat-together]
Variables that stand in one repetition of the body advance together, and one from outside it is the same each time. If two of them have different lengths, the call is refused with `error: the macro's variables don't repeat as its body needs`.

r[macro.recursion]
A rule may call its own macro, which is how to take tokens one at a time. A group in brackets is one `tt`.

```rattle from=rattle/tests/language/reference/macros/main.rt
macro_rules! count {
    () => { 0 };
    ($first:tt $($rest:tt)*) => { 1 + count!($($rest)*) };
}
```

## What a call becomes

r[macro.grouping]
An `expr` argument stays one operand, and so does the result of a call: `double!(1 + 2)` is 6, and `add!(1, 2) * 10` is 30. Arguments taken as `tt` are only tokens, so `double_tokens!(1 + 2)` is `1 + 2 * 2`, which is 5.

r[macro.argument-twice]
An argument runs each time that the program comes to a place where the rule wrote it. `square!(next(&mut n))` calls `next` twice, and under an `if` whose condition is false an argument doesn't run at all. A `let` in the rule makes it once.

```rattle from=rattle/tests/language/reference/macros/main.rt
macro_rules! square_once {
    ($value:expr) => {{
        let value = $value;
        value * value
    }};
}
```

r[macro.places]
A call can stand for an expression, a pattern, a type, statements, items, or the members of an `impl`. It can't stand for a field of a struct, and is refused there with ``error: expected `:` ``.

## Names

r[macro.hygiene]
A variable that the rule names itself is another one than the caller's of the same name. The caller can't see it, and the rule can't see the caller's: both are refused with ``error: nothing named `hidden` is in scope``, with the name in question. A name that the caller passes in is the caller's. A macro that is defined in a body can use the variables above it there.

```rattle from=rattle/tests/language/reference/macros/main.rt
macro_rules! set { ($name:ident) => { let $name = 7; }; }
```

r[macro.hygiene-items]
That holds for variables and labels, and not for items. A function that a macro writes can be called by its name.

r[macro.self]
A rule can't use the `self` of the method that calls the macro: `error: expected a value`. The caller can pass it, for example as an `ident`. A rule that writes a whole method may use that one's `self`, and so may a macro that is defined inside the method.

## Where a macro can be called

r[macro.scope]
A macro can be called in its own module and in the modules inside it. Outside, its plain name isn't in scope, unless the module has `#[macro_use]`, which opens it to the module around. One that is defined in a body ends with its block.

r[macro.shadow]
A macro may be defined again, and a call means the last definition above it. The same goes for a name of the standard library: a `vec!` above your own `vec` is the usual one.

r[macro.path]
`pub(crate) use name;` below the macro gives it a path, as in `closed::from_closed!()`. Without that line, the path is refused with ``error: no macro named `inner` is in scope``.

```rattle from=rattle/tests/language/reference/macros/main.rt
mod closed {
    macro_rules! from_closed { () => { 4 }; }
    pub(crate) use from_closed;
}
```

r[macro.export]
`#[macro_export]` puts the macro at the root of its crate, whatever its module, also for other crates. A plain `pub use` doesn't export one: ``error: `inner` is private``. In a rule, `$crate` is the crate of the macro, so a path that starts with it means the same wherever the macro is called.

```rattle from=rattle/tests/language/reference/macros/main.rt
macro_rules! shared { () => { $crate::exported::helper() }; }
```

r[macro.namespace]
A macro and a function may have the same name, since a call of a macro has its `!`.
