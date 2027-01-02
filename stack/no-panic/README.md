# no-panic

Finds the places in a Rust source file where the code can panic: `.unwrap()`, `.expect(..)`, the macros `panic!`, `unreachable!`, `todo!`, `unimplemented!`, `assert!` (and the `_eq`, `_ne` and `debug_` forms), and indexing or slicing (`x[i]`, `&x[a..b]`, `f()?[i]`). A call in path form, `Option::unwrap(x)`, counts like `x.unwrap()`.

Why: by default a program built with Rattle aborts on a panic: nothing unwinds, and `catch_unwind` compiles and catches nothing. So a request handler that panics ends the whole server. A handler that returns `Err(server::Failure)` through `server::fallible` gets a 500, and the server goes on. This crate checks that a file keeps to that.

```rust
for site in no_panic::sites(include_str!("lib.rt")) {
    println!("line {}: {}", site.line, site.text);
}
```

- Something marked `#[cfg(test)]` is not scanned, but the code after it is: an item up to its `;` or its closing brace, a match arm, a struct-literal field or a variant up to its `,` or to just before the bracket that closes what it sits in. `#![cfg(test)]` skips the whole file. Comments, strings and characters are skipped.
- A line that ends with `// no-panic-ok: WHY` is allowed. Without a reason it is not.
- It does not find integer overflow, a division by zero, a cast, a `RefCell` borrowed twice, running out of memory, a stack overflow, or a panic inside a function that the code calls. It is a lint, not a proof. Under Rattle, a function in a `.rt` file can be marked `#[never_panics]` and proved; a `.rs` file can't carry that mark.

```sh
stack/test.sh no-panic
```
