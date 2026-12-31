# Integers and overflow

The integer types are `i8`, `i16`, `i32`, `i64`, `i128`, `isize` and `u8` to `usize`. What an operator does when the result doesn't fit is where Rattle departs from Rust, and it depends on the module. In one with `#![dialect(Rust)]` the operation panics. In any other the operation has a proof goal. [One program](../../tests/language/reference/integers/main.rt) shows what the types do, a folder for each panic shows the panics, and [a proved crate](../../tests/language/reference/integers/proved/src/main.rt) shows the goals.

## Values

r[int.range]
Each type has the range of its width, and `MIN`, `MAX` and `BITS` say so. `usize` and `isize` are 64 bits wide on both targets.

r[int.literal]
A literal that doesn't fit the type that it is given is refused, as in ``this number doesn't fit in `u8` ``.

r[int.methods]
The methods that name what happens at the edge do that, as in Rust. `wrapping_add` drops the high bits, `checked_add` gives `None`, `saturating_add` stops at the end of the range, and `overflowing_add` gives the wrapped value and whether it wrapped. Versions with these prefixes exist for `mul`, `neg`, `abs` and `pow`, as `wrapping_mul` and `checked_pow` show, and `unsigned_abs` gives the absolute value as an unsigned integer.

```rattle from=rattle/tests/language/reference/integers/main.rt
println!("{} {:?} {:?}", id(200u8).wrapping_add(100), id(200u8).checked_add(100), id(200u8).checked_add(10));
println!("{} {:?}", id(200u8).saturating_add(100), id(200u8).overflowing_add(100));
```

That prints `44 None Some(210)` and `255 (44, true)`.

r[int.division]
`/` rounds toward zero, and `%` has the sign of its left side, so `-7 / 2` is `-3` and `-7 % 2` is `-1`. `rem_euclid` gives a remainder that is never negative, and `div_euclid` is the quotient that goes with it.

r[int.shift]
`>>` on a signed integer copies the sign bit, and on an unsigned one fills with zeros. `wrapping_shl` takes the amount modulo the width, and `checked_shl` gives `None` for an amount that is the width or more.

## Casts

r[int.cast]
In a module with `#![dialect(Rust)]`, `as` to an integer type that is as wide or narrower keeps the low bits, and `as` to a wider one repeats the sign bit when the type it comes from is signed, and fills with zeros when it isn't, so `-1i8 as i32` is -1 and `-1i8 as u32` is 4294967295. [The guide](../REFERENCE.md#a-crate) says the same of any build that checks no proof. For example `300u32 as u8` is 44, `-1i32 as u32` is 4294967295, and `255u8 as i8` is -1. A `bool` or a `char` casts to an integer, and a `u8` casts to a `char`.

r[int.cast.float]
A float cast to an integer rounds toward zero and saturates at the ends of the range, and a NaN becomes 0.

## Overflow in a module with `#![dialect(Rust)]`

A panic ends the process with status 132 on Linux, and [the guide](../REFERENCE.md#a-panic-aborts) says what it prints. Nothing unwinds.

r[int.overflow] differs
`+`, `-` and `*` panic when the result doesn't fit its type. Rust checks only when debug assertions are on.

r[int.neg-overflow] differs
`-x` panics for `i32::MIN`, the smallest value of that signed type.

r[int.shift-overflow] differs
`<<` and `>>` panic when the amount is the width of the type or more, as `1u8 << 8` and `1u8 >> 8` do.

r[int.shift-negative] differs
A negative amount panics too, as for `1u8 << -1i32`.

r[int.div-zero]
`/` and `%` by zero panic.

r[int.div-overflow]
`/` and `%` of the smallest signed value by `-1` panic: `attempt to divide with overflow`, and `attempt to calculate the remainder with overflow`.

## Overflow in other modules

r[int.proof] differs
In a module with no dialect line, an operator that could overflow doesn't panic. It gives the proof one goal, and the build fails until the goal is proved.

| You write | You prove |
|---|---|
| `a + b`, `a - b`, `a * b`, `-a` | The result fits the type. |
| `a / b`, `a % b` | `b` isn't zero, and for a signed type the quotient fits. |
| `a << n`, `a >> n` | `n` isn't negative, and is less than the width of `a`. |
| `n as u8` | `n` fits in a `u8`. |

A function says in its `requires` what it assumes, and then its operators are proved from that.

```rattle from=rattle/tests/language/reference/integers/proved/src/main.rt
fn add(a: u8, b: u8) -> u8
    requires { a + b < 256 }
    ensures { result ≡ a + b }
{
    a + b
}
```

Without the `requires`, `cargo-rattle prove` stops, and names the goal and a value that breaks it:

```text
error: `add` has goals that its tactic doesn't prove
    goal overflow_add-result, line 3 : (args.a + args.b) < (2 ^ 8)
      -- The hypotheses hold, and the goal fails, where it asks for [..], at `known.args.a` = `255`
      -- `known.args.b` = `1`
```

The `wrapping_` methods have no goal. A build that checks no proof ignores the goals and the contracts, so a call that breaks a `requires` still runs, as [the page on functions](functions.md) shows.
