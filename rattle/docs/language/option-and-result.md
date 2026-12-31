# `Option`, `Result` and `?`

Rattle has no null and no exceptions. A value that may be missing is an `Option`, and an operation that may fail returns a `Result`. Both are ordinary enums of the standard library, and `?` passes a failure up to the caller. They work as in Rust. [One program](../../tests/language/reference/results/main.rt) shows them running, two programs that [panic](../../tests/language/reference/results/unwrap) show what an `unwrap` does, and [a folder of refusals](../../tests/errors/reference) shows the errors.

## `Option`

r[option.variants]
`Option<T>` is `Some(value)` or `None`. A plain value is not an `Option`, and there is no implicit wrapping: `let x: Option<i32> = 5;` is refused with ``expected `Option<i32>`, found `i32` ``. `None` alone has no type, so ``let x = None;`` is refused with `this needs a type annotation` unless later code decides it.

```rattle from=rattle/tests/language/reference/results/main.rt
fn find(items: &[i32], wanted: i32) -> Option<usize> {
    for (i, x) in items.iter().enumerate() {
        if *x == wanted {
            return Some(i);
        }
    }
    None
}
```

r[option.match]
`match` and `if let` take an `Option` apart. A `match` has to cover `Some` and `None`, as [the page on `match`](if-and-match.md) says.

r[option.methods]
`map`, `and_then`, `unwrap_or`, `is_none`, `ok_or` and the other methods of the standard library's `Option` do what they do in Rust.

r[option.niche]
An `Option` of a reference is as large as the reference, since `None` is the null address that a reference never has.

r[option.unwrap-panics]
`unwrap` on a `None` panics. The panic ends the process with the status of an abort, as [the page on integers](integers.md) says of overflow.

## `Result`

r[result.variants]
`Result<T, E>` is `Ok(value)` or `Err(error)`. A function that returns one has to wrap its success in `Ok`, and a bare value is refused with ``expected `Result<i32, String>`, found `i32` ``.

r[result.methods]
`map`, `map_err`, `unwrap_or_default`, `is_ok` and the others work as in Rust.

r[result.collect]
An iterator of `Result` values collects into a `Result` of a `Vec`. One `Err` among the items makes the result an `Err`.

r[result.unwrap-panics]
`expect(message)` on an `Err` panics, and the program stops with the status of a panic.

## The `?` operator

r[question.result]
In a function that returns a `Result`, `value?` on a `Result` gives the `Ok` value, or returns the `Err` from the function at once. In a function that returns `()`, as `main` does, it is refused with ``expected `()`, found `Result<_, _>` ``.

r[question.from]
The `Err` of `?` goes through `From`. So the error type of the function needs a `From` impl for the error type of the operand, and `?` converts with it. When none exists, as for `?` on `text.parse()` in a function that returns `Result<i32, Mine>`, the compiler refuses the line with ``an associated type here isn't the type that is needed``.

```rattle from=rattle/tests/language/reference/results/main.rt
impl From<ParseIntError> for AppError {
    fn from(e: ParseIntError) -> AppError {
        AppError::Parse(e)
    }
}
```

r[question.option]
In a function that returns an `Option`, `value?` on an `Option` gives the `Some` value, or returns `None`. It can't be used on an `Option` in a function that returns a `Result`: ``expected `Result<i32, String>`, found `Option<_>` ``.

## Contracts

r[option.proof] differs
A function that handles the missing case doesn't owe a proof for it. `checked_add` returns `None` where `+` would overflow, so `add3` below has no overflow goal, and the proof needs no `requires`.

```rattle from=rattle/tests/language/reference/results/proved/src/main.rt
#[total]
fn add3(a: u8, b: u8, c: u8) -> Option<u8> {
    let ab = a.checked_add(b)?;
    ab.checked_add(c)
}
```

r[question.proof] differs
A `?` is a branch with an early `return`, and the proof follows both paths, so a `#[total]` function may use it.

```rattle from=rattle/tests/language/reference/results/proved/src/main.rt
#[total]
fn quarter(n: u8) -> Result<u8, u8> {
    let h = half(n)?;
    half(h)
}
```
