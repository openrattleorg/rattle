# Strings and text

Rattle has two string types, `&str` for borrowed text and `String` for owned text, and both hold UTF-8. They work as in Rust, so this page lists what a program may rely on and what the compiler refuses. [One program](../../tests/language/reference/strings/main.rt) shows them running, [one that panics](../../tests/language/reference/strings/boundary) shows a bad slice, and [a folder of refusals](../../tests/errors/reference) shows the errors.

## The types

r[string.types]
A string literal has the type `&'static str`. `String::from(literal)` copies it into a `String`, and `&owned` borrows a `String` as a `&str`. A function that takes a `String` doesn't take a literal: ``expected `String`, found `&str` ``.

```rattle from=rattle/tests/language/reference/strings/main.rt
let literal: &'static str = "héllo";
let owned: String = String::from(literal);
let borrowed: &str = &owned;
```

r[string.utf8]
Text is UTF-8. `len` is the number of bytes, and `chars().count()` the number of characters, so `"héllo"` has length 6 and 5 characters. `as_bytes` shows the bytes.

r[string.escape]
A literal may use the escapes `\t`, `\n`, `\"`, `\\` and `\u{41}`. A raw literal, `r"..."` or `r#"..."#`, has none.

r[string.multiline]
A literal may span lines, and the line break is part of its text. A `\` at the end of a line skips the break and the spaces at the start of the next line.

## Building and changing

r[string.push]
`push_str`, `push`, `+=` and `insert` add text. `pop` removes the last character and returns it as an `Option`, and `clear` empties the `String`. The methods need a `String` that is `mut`.

r[string.concat]
`a + &b` appends `b` to `a` and moves `a`, so `a` can't be used afterwards. The left operand has to be a `String`, and two `&str` can't be added: ``` `&str` doesn't implement `Add<&str>` ```. `format!` builds a new `String` and moves nothing.

r[string.slice]
`&s[a..b]` borrows the bytes from `a` up to `b`. A range has to fall on character boundaries, and one that doesn't panics in the Rust dialect with `range out of bounds, or not on a char boundary`. A number can't index text: `s[0]` is refused.

r[string.slice-panics]
Cutting `"héllo"` at byte 2 falls inside the `é` and panics.

## Reading text

r[string.chars]
`chars` yields the characters, `char_indices` yields each with its byte position, and `bytes` yields the bytes. `char` has methods such as `is_alphabetic`, `is_uppercase` and `is_numeric`.

r[string.search]
`contains`, `starts_with`, `find` and `replace` search text. `find` returns the byte position as an `Option`.

r[string.split]
`split`, `split_whitespace`, `lines` and `split_once` cut text into borrowed pieces. `trim` removes spaces and line breaks at both ends. `split(',')` keeps empty pieces.

r[string.parse]
`parse::<T>()` reads a value and returns a `Result`. `T` has to be known, from `parse::<T>()` or from the type the result is given, and `"5".parse().unwrap()` with nothing to decide it is refused with `this needs a type annotation`.

r[string.compare]
`==` compares the text, also between a `String` and a `&str`, and `<` compares in byte order. `cmp` returns an `Ordering`.

## Formatting

r[string.format]
`{}` prints with `Display` and `{:?}` with `Debug`. A type that has no `Display` is refused with ``` `Plain` doesn't implement `Display` ```. A format has a width, an alignment (`<`, `^`, `>`), a fill of zeros, a sign, a precision, a base (`x`, `b`), `#` for the prefix, a position or a name for an argument, and a width taken from a variable. `{{` and `}}` print braces.

r[string.fn]
A function may take a `&str` and return a `String`, so one function serves a literal and an owned string alike.
