# bindgen

The `bindgen` command writes Rattle's declarations for a C header (issue
#1157), as bindgen does for Rust: its functions, and the structs, enums,
typedefs and constants that go with them.

```
bindgen zlib.h -o src/zlib.rs
bindgen /usr/include/curl/curl.h --allowlist-file easy.h -o src/curl.rs -- -I/usr/include
```

Then `mod zlib;` makes the module a part of the crate, whose functions are
called in `unsafe` as any other foreign ones
([Calling C and Rust](../../rattle/compiler/backend/abi/ffi/README.md)).

- The C compiler (`$CC`, or `cc`) preprocesses the header. What follows `--`
  goes to it as it is.
- Only what the header itself declares is written, and the types that this
  needs from the headers that it includes. `--allowlist-file FILE` adds the
  declarations of an included file, by the end of its path.
- A C pointer to a function can be null, so it is an `Option`.
- A block, which Apple's headers use, is a `*mut c_void`: it can be passed on, but not called or made.
- An enum is an integer type and a constant for each name, since C may put
  any number in one.
- A macro is a constant if its text is an integer, a float or a string.
- Rattle has no unions, so one is written as its bytes. It can be a field or
  be pointed to, but not be passed by value.
- A struct with a bit-field, a `long double` or an attribute such as `packed`
  is opaque: a pointer to it works.
- A struct that holds itself by value, or holds structs inside structs more than 100 deep, is opaque
  too, and a declarator with more than 100 pointers or array lengths in a row is left out: C refuses the
  first, and no header can make this command loop or run out of stack. A typedef that is written again
  for the type it already is (`typedef A B; typedef B A;`) keeps its first meaning.
- The declarations are written on a thread with a stack of 1 GiB (address space, used as needed), since
  each type is written by recursion through the types it needs: a header of 100,000 structs that point to
  the next one is written.
- A name that Rattle keeps, such as `match`, gets a `_`.

**What can't be said in Rattle is left out**, and is listed with its reason at
the top of the module and on standard error: variadic functions, inline ones,
variables, `va_list`, `long double` and complex numbers.

**The C compiler checks the result** before anything is written. It gets an
assertion for the size and alignment of each struct and union, for the place
and size of each named field, and for each integer constant. If one is false,
the command fails. An array without a length (`char data[]`) has no size in C,
so its place and the size of its element are checked. A function's parameters
have no such check.

It declares what the header says and no more: no contract, and no `safe`. Both
need someone who has read the library's documentation.

Not done yet: C++ headers, systems where `long` has 32 bits (Windows), and the
other direction, a C header for a crate's exported functions.

Build and test: `stack/test.sh bindgen`. The tests need a C compiler, and one
builds and runs a program that calls C through the module. Negative controls:
`stack/controls.py bindgen`.
