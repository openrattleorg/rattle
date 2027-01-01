# Tests of the language

Most of these programs have `proved = False`, so they get no verdict. [The proof generator's README](../../compiler/proving/proof-terms/README.md) lists what proofs don't support yet.

Outside the Rust dialect, a range's bounds are preconditions. So in a crate with no proofs a bad range is undefined, and doesn't panic.

## A `dyn`'s hidden type

If a method is `final`, names `Self` again, takes it by value, or names an associated type that the `dyn` leaves open, the call gives the hidden type a name that can't be written:

```
let copy = shape.clone();                       // on the stack, at its real size
let kept: Box<dyn Shape + 'a> = Box::new(copy); // a `dyn` again
```

That type meets the `dyn`'s bounds. It exists from the call to the end of that branch or body, so it leaves only as a `dyn`.

Each call has its own, except that one body's calls by `&self` on its own immutable `&dyn` or `Box<dyn>` variable share one. So `a.eq(&a.clone())` is fine, and `a.eq(&b.clone())` is a type error. That type can also exist earlier, from any point after the variable gets its value. So `let copy = if wanted { Some(a.clone()) } else { None };` is fine too, and the stack has room for `copy` in both arms. If `a` is a `&&dyn` or a `&Box<dyn>`, `*a` is then read on the arm without the call too, so unsafe code has to keep it alive.

An `async` body has no stack to keep the type on. There a call that gives a future boxes it, as a `Pin<Box<dyn Future>>`, so an `async` method can be awaited through a `dyn`. The future has to be `Drop`, so outside the dialect its trait declares `-> impl Future<Output = T> + Drop`. Any other value of the type is an error. A constant can't make such a call. The `dyn`'s arguments have to be known by then, and hold no closure. A function with such a call is left to the baseline generator in every build, so keep hot loops out of it.

## Const parameters

A const parameter is a `bool`, a `char` or an integer of up to 64 bits. Past type checking its argument is only a `usize` that holds the value's bits. A clause sees an `ℤ` for a signed one and a `Bool` for a `bool`, and can't name an `isize` one yet. No proof is generated for reading a `char`, or for an argument of more than 32 bits, such as a negative `i64`, in a field, an impl's header, a closure or a static.

## Constants

The compiler computes a constant by running its MIR in the interpreter, for x86-64. A fault or an abort is a compile error. So is writing to a static, reading a pointer as a number, or keeping a pointer to a temporary. A `const` block whose value isn't `Copy` may keep one to a temporary with no bytes. Only a static may read another that holds a cell, even a plain field of it, and not in a `const` block, a length or a const argument. That goes by the other's first value, so it misses a cell that unsafe code puts in a `MaybeUninit` later. It also misses `thread_local!`'s `const`, which runs at first use, and so can see a later write. Taking a static's address doesn't need its value, so statics can point to each other.

A computed constant owes no goals, so it may break a `const fn`'s `requires`. Proofs learn nothing from that function's `ensures` either.

It can drop a value, unless that runs a `drop` with a body.

If computing it runs another crate's `const fn` or `drop`, or needs the layout of another crate's type, the crate's rule needs `const_eval = True`. All of its steps then wait for its dependencies' codegen interfaces, and rerun when one changes. Without it, a constant that needs only a layout still works, unless it is a scalar, follows a raw pointer or calls a `drop`.

A borrowed constant moves to a static if its function needs that to pass borrow checking, or if the expression around the borrow gives a raw pointer or a `NonNull`, as `TABLE.as_ptr()` does. Otherwise it may be a temporary, which needs no `const_eval` and is easier to prove. In a module of the Rust dialect, most borrows of literals and constants also move to a static if any type in the function is a raw pointer or a `NonNull`, or shows one in a field. If computing one then lacks a codegen interface, only the borrows that need a static move. A borrowed `&str` constant in such a function may need a proof by hand. [The threat model](../../docs/THREAT_MODEL_DETAILS.md) lists those that don't. Elsewhere, a pointer can dangle if the value applies an operator or a cast, or if the borrow goes through a variable first, or is passed to a function that keeps the pointer in a struct or elsewhere. In both, so can one that comes through a `Deref`, as `M.as_ptr()` does on a `ManuallyDrop<[u8; 4]>`, or through a `ref` binding. It also dangles if the constant can't be borrowed as `'static` at all, as with a cell, a destructor, a generic parameter, or a computed divisor like that of `&(10 / (1 + 1))`. Writing the borrow's type as `&'static T` gives a static or an error. In a `const` block, a borrowed constant moves to a static if the block makes a raw pointer, and so does a borrow with operators that is written directly in its value. One with a call is still a temporary.

When a borrow is written directly in a constant's or a static's value, as in `&[Vec::new()]`, what it borrows gets a read-only static and is never dropped. That value's type can't hold a cell, a returned `impl Trait` or an `extern "Rattle"` type, nor an associated type in a struct whose private fields are another crate's. Under a field access or in a repetition, it can't have a destructor or another crate's private fields either, unless it is `Copy`. In a branch or a call's argument, after a statement or under an index, a borrow lasts only if it would in a function, and has no operator or cast. Otherwise give it a constant of its own.

In a function, a borrow of literals and constants can be `'static`. Each constant has to be `Copy`, or else have no cell, no destructor and no private field of another crate. Nor can its function pointer name a lifetime that it doesn't bind, as `fn() -> &'static str` does; write `const { &C }` there. The value can't name a generic parameter, as `&[N, 1]` and `&None::<T>` do. The type of a closure, an `async` block or a function's name counts as one, if any of those in its function uses one. A value that holds a slice or `dyn` constant, or a borrow of a constant's part, needs a `const` block, as in `const { &[A, B] }` or `const { &[&K.0] }`. Moving `S::<I::Item>::K` to a static, as `as_ptr()` does, is refused with an error about a type that is too large. So is moving one whose impl needs a supertrait of a parameter's bound.
