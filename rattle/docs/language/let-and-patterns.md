# `let` and patterns

A `let` binds the names of a pattern to the parts of a value. The same patterns appear in `match`, `if let`, `while let`, `for` and in function parameters, so this page covers them all. The programs are [one that runs](../../tests/language/reference/let/main.rt) and [a folder of refusals](../../tests/errors/reference), and both are named in the statements.

## Bindings

r[let.bind]
A `let` evaluates its initializer once and binds each name of its pattern to the matching part of the value.

```rattle from=rattle/tests/language/reference/let/main.rt
let (left, right) = (1u8, 2u8);
println!("{} {}", left, right);
```

r[let.shadow]
A later `let` of a name in the same block hides the earlier binding from there on. The new binding may have another type.

r[let.mut]
A binding can be assigned again only if its pattern says `mut`. The compiler refuses any other assignment with ``error[assigned-twice]: a variable that isn't `mut` is assigned twice``.

r[let.late]
A `let` with no initializer can be assigned later, once on each path, and has to be assigned before it is read. A read that some path reaches without an assignment is refused with `error[unassigned-variable]: this variable may not have been assigned`. A second assignment is refused as in `let.mut`.

```rattle from=rattle/tests/language/reference/let/main.rt
let late;
if count > 1 {
    late = 10;
} else {
    late = 20;
}
```

r[let.type]
A type after the name fixes the type of the binding, and the initializer has to have it. Otherwise the compiler says ``expected `u8`, found `&str` ``, with the types of the case.

r[let.irrefutable]
The pattern of a plain `let` has to match every value of its type. Otherwise the compiler says `this pattern may not match`.

r[let.else]
`let PATTERN = value else { .. };` binds the names when the pattern matches, and runs the block when it doesn't. The names are in scope after the statement. The block has to leave, as `return` does. A block that can fall through is refused: ``expected `!`, found `()` ``.

```rattle from=rattle/tests/language/reference/let/main.rt
let Some(first) = text.chars().next() else {
    return -1;
};
```

## Patterns

r[pattern.destructure]
A tuple, array, struct or enum pattern binds the names inside it to the parts of the value, to any depth. In a struct pattern, `field: name` binds `name`, and `field` alone binds a name of the same spelling.

r[pattern.wildcard]
`_` matches anything, binds nothing and moves nothing. After `let _ = kept;` a `String` is still in `kept`, and `let (first, _) = pair;` takes only the first part of `pair`.

r[pattern.rest]
In a slice pattern, `..` stands for any number of elements, and `rest @ ..` binds them as a slice. The pattern's elements may stand at either end, as in `[first, .., last]` and `[_, rest @ ..]`.

```rattle from=rattle/tests/language/reference/let/main.rt
match items {
    [] => 0,
    [only] => *only,
    [first, .., last] => first + last,
}
```

r[pattern.range]
A range pattern matches the values between its ends. `a..=b` includes `b`, `a..b` leaves it out, and `..=b` and `a..` are open on one side. An integer can be matched this way.

r[pattern.alt]
`|` joins patterns, and the arm matches when one of them does. Each alternative has to bind the same names. When they don't, the compiler says ``every alternative has to bind the same names, and agree on which are `mut` ``.

r[pattern.at]
`name @ pattern` binds the whole value to `name` when the inner pattern matches. A guard after the pattern may use `name`.

```rattle from=rattle/tests/language/reference/let/main.rt
match n {
    i32::MIN..=-1 => "negative",
    0 => "zero",
    1 | 2 | 3 => "small",
    big @ 4..=100 if big % 2 == 0 => "even",
    _ => "other",
}
```

r[pattern.ref]
`ref` binds a reference to a part and moves nothing. A pattern that matches through a reference, as `Some(inner)` does against `&opt` or `&mut number`, binds its name as a reference with no `ref` written.

r[pattern.literal]
A literal or a `const` can stand as a pattern, and matches the values equal to it. An integer or a `&str` can be matched this way, and a `const` can hold a tuple.

r[pattern.twice]
Within one alternative of a pattern, a name can be bound once. A second binding is refused with `this name is bound twice`.

r[pattern.linear] differs
A type with no `Drop` has to be used up, and a `_` doesn't use a value up. So `let (_, number) = pair;` leaves the first part of `pair` to be dropped at the end of the function, which its type can't be, and the compiler refuses it with `error[lost-value]: a value that can't be dropped is lost here; pass it on, or give its type `Drop` by a derive or a bound`. The same holds for `let _ = token;`. [The guide to the language](../REFERENCE.md#a-type-is-linear-unless-it-has-drop) says how a type gets `Drop`, and how a pattern that names every field takes a value apart. In a module with `#![dialect(Rust)]` every type can be dropped, and this does not arise.
