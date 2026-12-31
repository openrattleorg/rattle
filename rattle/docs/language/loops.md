# `while`, `loop` and `for`

Rattle has the three loops of Rust, with labels, `break` and `continue`. A proof of a loop needs one more thing, an invariant, and the last section says where it goes. [One program](../../tests/language/reference/loops/main.rt) shows the loops, [a proved crate](../../tests/language/reference/loops/proved) shows the invariants, and [a folder of refusals](../../tests/errors/reference) shows what doesn't compile.

## `while`

r[while.test]
A `while` evaluates its condition before each pass and runs the body while it is true. When it is false at the start, the body never runs. The condition has to be a `bool`: ``expected `bool`, found `i32` ``.

```rattle from=rattle/tests/language/reference/loops/main.rt
let mut i = 0;
while i < 3 {
    seen.push(i.to_string());
    i += 1;
}
```

r[while.value]
A `while` has the value `()`, and `break` with a value is refused: ``a `while` or `for` loop has no value``. The compiler doesn't take `while true` for a loop that never ends, so a function that ends in one still needs a value after it: ``expected `i32`, found `()` ``.

r[while.let]
`while let PATTERN = value { .. }` evaluates `value` before each pass, and runs the body, with the names bound, as long as the pattern matches.

## `loop`

r[loop.break-value]
A `loop` runs until a `break`. `break value` gives the loop that value, and `break` alone gives `()`. The value of a `break` has the type that the loop is given, and a value of another type is refused: ``expected `u8`, found `&str` ``.

r[loop.label]
A label before a loop, written `'name: loop`, lets `break 'name` and `continue 'name` reach that loop from inside an inner one. A label that isn't in scope is refused with `there is no such label here`, and a `break` outside every loop with `there is no loop here to jump in`.

```rattle from=rattle/tests/language/reference/loops/main.rt
let value = 'outer: loop {
    let mut k = 0;
    loop {
        k += 1;
        if k == 3 {
            continue 'outer;
        }
        if k == 2 {
            break 'outer k * 10;
        }
    }
};
```

r[loop.continue]
`continue` ends the pass and starts the next one. In a `for` it takes the next item.

r[block.label]
A block with a label, `'name: { .. }`, can be left early by `break 'name value`, and then has that value.

## `for`

r[for.range]
`for x in a..b` visits `a` up to but not including `b`, and `a..=b` includes `b`. `a..b` is empty when `a` is not below `b`, and `a..=b` is empty only when `a` is above `b`, so `3..=3` runs once. `step_by` and `rev` work as in Rust.

r[for.items]
`for` takes any value that can become an iterator. An array gives its items, `&v` gives references to them, `&mut v` gives references that can change them, and an iterator such as `chars().enumerate()` gives what it yields, so the pattern may take a pair apart. A value that is no iterator is refused: ``i32 doesn't implement `IntoIterator` ``.

r[for.once]
The expression after `in` is evaluated once, before the first pass.

r[for.pattern]
The pattern has to match every item. `for 1 in 0..3` is refused with `this pattern may not match`.

r[for.value]
A `for` has the value `()`.

## Invariants

A proof of a loop needs an invariant, a fact that holds at the start of every pass. A loop that has to end also needs a measure, a number that falls with each pass. They are not in the code. They go in `proofs/Invariants.antt`, in a record named after the function.

r[while.invariant] differs
A `while` is named `loop-` and the variable that its body changes, so `loop-i` here. The invariant is `loop-i`, and the measure is `loop-i-measure`. In both, `now.i` is the variable at the start of a pass and `now.args.n` is an argument.

```rattle from=rattle/tests/language/reference/loops/proved/src/main.rt
fn countdown(n: u32) -> u32
    ensures { result ≡ 0 }
{
    let mut i = n;
    while i > 0 {
        i -= 1;
    }
    i
}
```

```antt from=rattle/tests/language/reference/loops/proved/proofs/Invariants.antt
countdown = record {
  loop-i = λ now. now.i ≤ now.args.n;
  loop-i-measure = λ now. now.i;
}
```

The invariant says what the proof may use at the top of a pass, and the measure says why the loop ends. The tactic proves the rest: that `i -= 1` does not underflow, and that `result` is 0 when the condition fails.

r[loop.invariant] differs
A `loop` is named the same way. Its invariant and measure see the variables at the top of the loop, before the first statement of the body.

```antt from=rattle/tests/language/reference/loops/proved/proofs/Invariants.antt
first_multiple = record {
  loop-k = λ now. now.k < now.step * 2;
  loop-k-measure = λ now. now.step * 2 - now.k;
}
```

r[for.invariant] differs
A `for` over a slice is named after its pattern variable, so `loop-x` for `for &x in readings`. The invariant sees `now.x-iterator`, the items that are left, and the proof needs no measure for a slice's iterator.

```antt from=rattle/tests/language/reference/loops/proved/proofs/Invariants.antt
count_above = record {
  loop-x = λ now. (now.count + above now.limit now.x-iterator ≡ above now.limit now.readings.now) × (now.count + length now.x-iterator ≤ length now.readings.now);
}
```

The first half of that invariant gives the function's `ensures` when the iterator is empty, and the second half shows that `count` doesn't overflow. [The guide](../REFERENCE.md#a-loop) has this function in full.
