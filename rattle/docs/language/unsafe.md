# `unsafe`

Safe Rattle can't read freed memory, write past a slice, or race on a variable. `unsafe` marks the places where the compiler can't see that, and where the author takes over. The rules of what needs `unsafe` are Rust's. What differs is what a proof does there. [One program](../../tests/language/reference/unsafe/main.rt) shows the features running, [a proved crate](../../tests/language/reference/unsafe/proved) shows an `unsafe fn` with a contract, and [a folder of refusals](../../tests/errors/reference) shows what needs a block.

## What needs `unsafe`

r[unsafe.raw-create]
A raw pointer, `*const T` or `*mut T`, can be made from a reference or from `std::ptr::null()`, and making one is safe. `is_null` tests it, and two pointers compare by address.

r[unsafe.deref]
Reading or writing through a raw pointer needs an `unsafe` block, or the body of an `unsafe fn`. Without either the compiler says `this needs an `unsafe` block`.

r[unsafe.fn]
An `unsafe fn` can be called only inside an `unsafe` block or another `unsafe fn`, and the compiler says the same thing as for a dereference.

r[unsafe.ptr-ops]
`add` moves a raw pointer by items and not by bytes. `read` copies the value out, and `write` stores one without dropping the old one.

r[unsafe.ptr-eq]
Two raw pointers to a sized type are equal when they hold the same address.

r[unsafe.cast]
A reference casts to a raw pointer, and a raw pointer to a raw pointer to another sized type. A raw pointer doesn't cast to a float: ``` `*const i32` can't be cast to `f64` ```.

r[unsafe.static-mut]
A `static mut` can be read and written only inside an `unsafe` block or the body of an `unsafe fn`.

r[unsafe.trait]
An `unsafe trait` is implemented only by an `unsafe impl`, and an `unsafe impl` is written only for an `unsafe trait`, apart from the `Drop` cases that the message names. A mismatch is refused with ``an impl is `unsafe` exactly when its trait is, ...``.

r[unsafe.from-raw-parts]
`std::slice::from_raw_parts(ptr, len)` makes a slice of `len` items that start at `ptr`.

r[unsafe.box-raw]
`Box::into_raw` gives up the box and returns its pointer, and `Box::from_raw` takes the box back.

r[unsafe.transmute]
`std::mem::transmute` reads the bits of one value as another type of the same size.

## Contracts

r[unsafe.proof-clauses] differs
An `unsafe fn` may carry `requires` and `ensures`. The caller owes the `requires` inside the `unsafe` block, and the proof checks it as for any other call. The block does not hide the goal. So `quad` below has to show `x < 128` for the inner call, and says `x < 64` to do so.

```rattle from=rattle/tests/language/reference/unsafe/proved/src/main.rt
#[total]
unsafe fn double(x: u8) -> u8
    requires { x < 128 }
    ensures { result ≡ x + x }
{
    x + x
}
```

A dereference of a raw pointer in a proved build has a goal that the tactic doesn't close. The author writes the proof by hand in `proofs/`. A build with `--unproved` skips it, as the programs of this page do, and the program then has only the checks of a test.
