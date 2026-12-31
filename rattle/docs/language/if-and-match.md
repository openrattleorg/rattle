# `if` and `match`

`if` chooses between blocks by a `bool`, and `match` chooses between arms by a pattern. Both are expressions. The patterns are those of [`let` and patterns](let-and-patterns.md). [One program](../../tests/language/reference/if_match/main.rt) shows what runs, and [a folder of refusals](../../tests/errors/reference) shows what doesn't compile.

## `if`

r[if.value]
An `if` is an expression, and its value is that of the branch taken. All branches have one type. A branch of another type is refused, as in ``expected `i32`, found `&str` ``.

```rattle from=rattle/tests/language/reference/if_match/main.rt
let word = if n > 5 { "big" } else if n > 2 { "mid" } else { "small" };
```

r[if.unit]
An `if` with no `else` has the type `()`, so its block has to have that type too. `let y = if x > 1 { 1 };` is refused: ``expected `i32`, found `()` ``.

r[if.condition]
The condition has to be a `bool`. A number is no condition: ``expected `bool`, found `i32` ``.

r[if.let]
`if let PATTERN = value { .. } else { .. }` runs the first block, with the names bound, when the pattern matches. When it doesn't, the `else` block runs, if there is one.

r[if.let-chain]
A condition can join `let` patterns and `bool`s with `&&`. The block runs only when every part holds, and the names of a `let` are in scope in the parts after it and in the block.

```rattle from=rattle/tests/language/reference/if_match/main.rt
if let Some(x) = a && let Some(y) = b && x < y {
    y - x
} else {
    0
}
```

## `match`

r[match.arms]
A `match` evaluates its scrutinee once. It takes the first arm whose pattern matches and whose guard, if it has one, holds.

r[match.exhaustive]
The arms have to cover every value of the scrutinee's type. The compiler counts integer ranges by their ends, so `0..=127` and `128..=255` cover a `u8`, and `i32::MIN..=-1`, `0` and `1..=i32::MAX` cover an `i32`. Otherwise it refuses the `match` with ``this `match` has no arm for some values``, and for an enum it names a variant that no arm covers, as in ``this `match` doesn't cover `Option::None` ``.

```rattle from=rattle/tests/language/reference/if_match/main.rt
match byte {
    0..=127 => "low",
    128..=255 => "high",
}
```

r[match.value]
Every arm has the type of the `match`. An arm of another type is refused, as in ``expected `i32`, found `&str` ``.

r[match.binding]
A bare name as a pattern, one that is no `const`, unit struct or variant, matches every value and binds it.

r[match.guard]
A guard, written `if condition` after the pattern, decides whether the arm is taken. The pattern's names are in scope in it. When the guard is false, the next arm is tried.

```rattle from=rattle/tests/language/reference/if_match/main.rt
match shape {
    Shape::Line(length) if *length > 10 => "long line",
    Shape::Line(_) => "short line",
    Shape::Rect { width, height } if width == height => "square",
    _ => "other",
}
```

r[match.guard-changes]
A guard can't assign to what the `match` applies to, as `slot = None` does in a guard on `match slot`. The compiler refuses it with `error[guard-changes]: a guard or an index can't change what it applies to`.

r[match.guard-or] differs
For now a guard is refused on a pattern that has two separate `|` alternatives which could each match in two ways, as in `((a, _) | (_, a), (b, _) | (_, b)) if a == b`. The message is `a guard isn't supported where two separate `|`s may each match twice`. Rust accepts it.
