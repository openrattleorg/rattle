# References and borrowing

A reference lends a value without giving it away. The rules for `&` and `&mut` are Rust's, and the compiler enforces them as Rust does, so this page lists them in short and puts its weight on what a contract can say about a borrow. [One program](../../tests/language/reference/borrowing/main.rt) shows the references running, [a proved crate](../../tests/language/reference/borrowing/proved) shows the contracts, and [a folder of refusals](../../tests/errors/reference) shows the errors.

## Shared and mutable references

r[ref.shared]
`&x` lends `x` for reading. Any number of shared references to a place can be alive at once, and none of them can assign through it: `*x = 5` on a `&i32` is refused with `error[immutable-place]: this place isn't mutable`.

```rattle from=rattle/tests/language/reference/borrowing/main.rt
let v = vec![1, 2, 3];
let a = &v;
let b = &v;
println!("{} {} {}", total(a), total(b), v.len());
```

r[ref.mut]
`&mut x` lends `x` for reading and writing, and no other reference to it can be alive then. A second `&mut` borrow while the first is still used is refused with ``error[borrow-conflict]: this is mutably borrowed while it is already borrowed``, and the note points at the first borrow.

r[ref.deref]
`*r` is the place that `r` points to. It can be read, and it can be assigned if `r` is a `&mut`. `**r` goes through two references.

r[ref.auto-deref]
A method call follows references as far as it needs to, so `rs.len()` works on a `&String` and `to_uppercase` on a `&&&String`.

r[ref.reborrow]
A method call through a `&mut` variable lends it again for the call, and the variable is usable after the call. So a function may call methods on its `&mut` argument twice.

```rattle from=rattle/tests/language/reference/borrowing/main.rt
fn bump_through(c: &mut Counter) -> u32 {
    let first = c.bump();
    let second = c.bump();
    first + second
}
```

r[ref.after-last-use]
A borrow lasts until the reference is used for the last time, not until the end of its block. So `data.push(3)` is fine after the last use of `head`, and it is refused with the same `borrow-conflict` if `head` is used after the push.

r[ref.move-borrowed]
A value can't be moved while a reference to it is alive. The compiler says ``error[borrow-conflict]: this is moved while it is borrowed``.

## Lifetimes

r[ref.lifetime]
A reference can't outlive the value it points to, and the compiler says ``error[short-lived-value]: a borrowed value doesn't live long enough`` when it can. A function that returns a reference has to say from which argument it comes when more than one can be the source, with a lifetime parameter as `fn longest<'a>(a: &'a str, b: &'a str) -> &'a str`. Without it the compiler says `a lifetime has to be written here`.

## Comparing and slicing

r[ref.equality]
`==` on two references compares what they point to, and `std::ptr::eq` compares where they point.

r[ref.slice]
`&a[i..j]` borrows a part of an array, and the `&[T]` that results knows its length.

r[ref.swap]
`std::mem::swap(&mut a, &mut b)` exchanges two places through their borrows.

## Contracts

A contract speaks of a borrow through three names. `x.now` is what a `&x` points to. For a `&mut`, `x.old` is the value at the call and `x.new` the value when the borrow ends. [The page on functions](functions.md) has the first examples, and the statements here are the ones that need more than a single call.

r[ref.proof-mut] differs
A function that writes through a `&mut` says in `ensures` what the place holds afterwards, and in `requires` what it needs from the value that is there when it is called.

```rattle from=rattle/tests/language/reference/borrowing/proved/src/main.rt
#[total]
fn bump(x: &mut u8)
    requires { x.old < 255 }
    ensures { x.new ≡ x.old + 1 }
{
    *x += 1;
}
```

r[ref.proof-reborrow] differs
A call that reborrows takes its `requires` from the value that the first call left. So two calls compose: the `ensures` of the first is the `requires` of the second.

```rattle from=rattle/tests/language/reference/borrowing/proved/src/main.rt
#[total]
fn bump_twice(x: &mut u8)
    requires { x.old < 254 }
    ensures { x.new ≡ x.old + 2 }
{
    bump(x);
    bump(x);
}
```

r[ref.proof-swap] differs
Two `&mut` arguments are two places that can't overlap, so `a.new` and `b.new` can be said of each other without a case for aliasing.

r[ref.proof-shared] differs
A `&` argument is the same before and after the call, so `b.now` stands for one value in both `requires` and `ensures`.
