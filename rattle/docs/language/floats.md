# Floats

`f32` and `f64` are the usual floats of 32 and 64 bits (IEEE 754), and in a module with `#![dialect(Rust)]` they do what Rust's do. [One program](../../tests/language/reference/floats/main.rt) shows it, and rustc gives the same output. [A small one](../../tests/language/reference/floats/clamps/main.rt) panics. [A folder of refusals](../../tests/errors/reference) shows what doesn't compile. In any other module an operator on floats needs a proof that its result isn't a NaN, and [the guide](../REFERENCE.md#operators-need-a-proof) has that, with `MaybeNan` for a float that may be one.

## Values

r[float.literal]
`1.5`, `1e3`, `2.` and `2f64` are floats, and `_` may stand between digits. A literal with no suffix is an `f64` if nothing asks for an `f32`.

r[float.mix]
Nothing turns into a float by itself. An integer and a float don't add or multiply, nor do an `f32` and an `f64`, and a `1` isn't a float: ``expected `f64`, found `i32` ``. Write `1.0`, or cast.

r[float.arithmetic]
A result is rounded to the nearest float, so `0.1 + 0.2` prints `0.30000000000000004` as an `f64`. `%` has the sign of its left side, and `rem_euclid` is never negative.

r[float.infinite]
No operator on floats panics. A result that is too large is `inf`, and so is `1.0 / 0.0`. `0.0 / 0.0` and the root of a negative number are NaN.

## Comparing

r[float.nan]
A NaN isn't equal to itself, and `<` is false for it. `is_nan` finds one. `-0.0 == 0.0` is true, though it prints as `-0`.

r[float.order]
`partial_cmp` gives an `Option`, which is `None` for a NaN. `total_cmp` puts all floats in one order, with `-0.0` before `0.0`, so it can sort them.

```rattle from=rattle/tests/language/reference/floats/main.rt
let mut found = vec![2.5, -1.0, 1e9];
found.sort_by(|a: &f64, b| a.total_cmp(b));
println!("{:?}", found);
```

That prints `[-1.0, 2.5, 1000000000.0]`.

r[float.no-ord]
So a float has no `Ord` or `Eq`, and `sort`, an iterator's `max` and a `derive(Eq)` over one are refused. The messages use Rattle's names for these traits in the Rust dialect: `` `f64` doesn't implement `LooseOrd` ``, and ``the field `x` of `Point` doesn't implement `LooseEq` ``.

r[float.min-max]
`max` and `min` on two floats leave out a NaN and give the other one. Of `0.0` and `-0.0` they may give either, as Rust's documentation says, and here it is not always the one that rustc's build gives. `clamp` keeps a float between two others. It panics when the lower one is above the upper one, or when one of those two is a NaN.

r[float.pattern]
A float literal and a range of floats can be patterns. A NaN matches neither.

## Text

r[float.print]
`{}` writes as few digits as give the same float back, with no exponent, and `1.0` as `1`. `{:?}` writes `1.0`, and an exponent for a very large or a very small number, as in `1e21` and `1e-7`. `{:.2}` rounds to two decimals, and `{:e}` always writes an exponent.

r[float.parse]
`parse` takes `1e3`, `-.5`, `inf` and `NaN`, and gives an `Err` for `1,5`.

## Rounding and casts

r[float.round]
`round` takes a half away from zero, and `round_ties_even` to the even neighbour. `trunc` goes toward zero, `floor` down and `ceil` up.

r[float.cast]
`as` from an integer, or from an `f64` to an `f32`, gives the nearest float. One that is too large for an `f32` becomes `inf`. An `i32` always fits an `f64`, but not an `f32`: `16_777_217i32 as f32` is 16777216. [The page on integers](integers.md#casts) has the casts the other way.

r[float.from]
`f64::from` takes only what always fits, such as an `i32` or an `f32`. For an `i64`: `` `f64` doesn't implement `From<i64>` ``.

r[float.bits]
`to_bits` gives the bits of a float as an integer, and `from_bits` goes back.
