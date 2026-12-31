# Functions and contracts

A function in Rattle is a Rust function that may also carry a contract: `requires` says what a caller has to show, and `ensures` says what the function promises. [One program](../../tests/language/reference/functions/main.rt) shows calls and returns, [a proved crate](../../tests/language/reference/functions/proved/src/main.rt) shows contracts, and [one more](../../tests/language/reference/functions/unproved/main.rt) shows what a build with no proofs does with them.

## Calls

r[fn.arguments]
A call passes as many arguments as the function has parameters, each of the parameter's type. A call with another number is refused, as in `this call takes 2 arguments, but has 1`, and one with another type, as in ``expected `i32`, found `&str` ``.

r[fn.arguments-order]
A call evaluates its arguments from left to right, then runs the function.

```rattle from=rattle/tests/language/reference/functions/main.rt
let total = sum3(noisy("a", 1), noisy("b", 2), noisy("c", 3));
println!("= {}", total);
```

That prints `a b c = 6`.

r[fn.return]
A function's value is its last expression, or the value of a `return`, which ends the function at once. The value has to have the declared type, and a body that ends in a statement has the type `()`: ``expected `i32`, found `()` ``.

r[fn.unit]
A function with no `->` returns `()`.

r[fn.recursion]
A function may call itself. Each call has its own parameters.

r[fn.move-in]
A parameter that is passed by value takes the argument, and unless its type is `Copy` the caller can't use it again. A second use is refused with `error[moved-value]: this value may have been moved`.

r[fn.borrow]
A parameter of the form `&mut T` lends the argument for the call, and the function's changes are the caller's afterwards.

## What `main` returns

A program starts at the `main` of the crate's root. The value that it returns decides the exit status. Four small programs show it: [an `Err`](../../tests/language/reference/functions/main_error/main.rt), [an `ExitCode`](../../tests/language/reference/functions/main_code/main.rt), [a type of its own](../../tests/language/reference/functions/main_own/main.rt) and [a `u8`](../../tests/language/reference/functions/main_byte/main.rt).

r[fn.main-result]
A `main` that returns `()` or `Ok(())` ends with status 0. When it returns an `Err`, its variables are dropped first. Then the program writes `Error: ` and the error's `Debug` form to standard error, and ends with status 1.

```rattle from=rattle/tests/language/reference/functions/main_error/main.rt
fn main() -> Result<(), Failure> {
    let _loud = Loud;
    check("abc")?;
```

The last line of what that program writes is `Error: TooLong { most: 3 }`.

r[fn.main-code]
A `std::process::ExitCode` is the status itself, also inside an `Ok`. `ExitCode::from(9)` gives 9, and `ExitCode::SUCCESS` gives 0.

r[fn.main-type]
Any other type, but for `!` and `u8` (below), needs `std::process::Termination`, which a type of your own can implement. `i32` is refused: ``` `i32` doesn't implement `Termination` ```. The error of a `Result` needs `Debug`: ``` `Result<(), Failure>` doesn't implement `Termination`, since `Failure` doesn't implement `Debug` ```.

r[fn.main-byte] differs
`main` may also return a `u8`, which is the status. The `Ok` of a `Result` can't be one: ``` `Result<u8, String>` doesn't implement `Termination`, since `u8` doesn't implement `Termination` ```.

r[fn.main-not-yet] differs
Two results that Rust takes are refused so far: `impl Termination`, and a `Result` whose `Ok` can't happen, as in `Result<!, String>`.

## Contracts

A contract is written between the signature and the body. Its text in braces is a statement in AnTT about mathematical values, not code, and it is never run. A `u8` is a natural number in it, and `result` is the returned value.

r[fn.requires] differs
`requires { P }` is what each caller has to prove. The function's own body may assume `P`.

r[fn.ensures] differs
`ensures { Q }` is what the function proves about its result, in terms of its arguments. `Q` holds whenever the function returns.

```rattle from=rattle/tests/language/reference/functions/proved/src/main.rt
fn double(x: u8) -> u8
    requires { x < 128 }
    ensures { result ≡ x + x }
{
    x + x
}
```

r[fn.call-ensures] differs
A caller may rely on the `ensures` of what it calls, once it has shown the `requires`. Here `quadruple` is proved from the contract of `double`, without looking inside it.

```rattle from=rattle/tests/language/reference/functions/proved/src/main.rt
fn quadruple(x: u8) -> u8
    requires { x < 64 }
    ensures { result ≡ x + x + x + x }
{
    double(double(x))
}
```

r[fn.ensures-mut] differs
For a `&mut` parameter, `x.old` is the value at the call and `x.new` the value when the borrow ends.

```rattle from=rattle/tests/language/reference/functions/proved/src/main.rt
fn bump(x: &mut u8)
    requires { x.old < 255 }
    ensures { x.new ≡ x.old + 1 }
{
    *x += 1;
}
```

r[fn.ensures-ref] differs
For a `&` parameter, `x.now` is what it points to.

r[fn.total] differs
`#[total]` says that the function does not panic and that it ends. The proof then has a goal for each place that could panic, such as an index or an operator, and each loop needs a measure. In the crate below, `first_or_zero` checks `is_empty` before it indexes, and so that goal is proved.

r[fn.never-panics] differs
`#[never_panics]` says that the function does not panic.

r[fn.clauses-not-run] differs
A build that checks no proof, as `cargo-rattle build` and `run` do, ignores a `requires`. A call that breaks one then still runs.

```rattle from=rattle/tests/language/reference/functions/unproved/main.rt
fn half(x: u8) -> u8
    requires { x < 100 }
    ensures { result ≡ x / 2 }
{
    x / 2
}
```

Here `half(200)` prints 100.

[The guide](../REFERENCE.md#contracts) has the table of what each mark allows.
