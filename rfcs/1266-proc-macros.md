- Start date: 2026-12-22
- RFC PR: #1266
- Tracking issue: #226

# Summary

A procedural macro is a Rattle function from tokens to tokens. The compiler runs it in [the interpreter](../rattle/compiler/interpreter) that already computes constants, so it can't open a file, use the network, read the clock or see the environment. It has Rust's three forms and Rust's `proc_macro` names. What it writes is treated like the output of another crate's `macro_rules!`: it is checked and proved like code that you wrote, and it can't hold a contract.

# Motivation

Rattle has `macro_rules!`, and a rule may be a derive (`#[macro_derive]`, see [the macro reference](../rattle/docs/MACROS.md)). That covers a list of fields. It doesn't cover a macro that has to compute something from its input:

| Wanted | Why `macro_rules!` can't |
|---|---|
| `#[serde(rename_all = "camelCase")]` | It can't change the letters of a name |
| `#[derive(Parser)]` with checks between options | It can't compare two fields, or point an error at one of them |
| `sql!("select id from users")`, `html! { .. }`, `route!("/users/{id}")` | It can't look inside a string |
| `#[main]`, `#[test_case(..)]` on any function | A rule that takes a function has to match its whole header |

Crates in Rust lean on such macros, so a `.rs` crate that defines or uses one can't be built by Rattle at all.

# Guide-level explanation

A crate of procedural macros sets `proc_macro = True` in its rule. It may export nothing else, as in Rust:

```rattle
use proc_macro::{Error, Ident, Span, TokenStream, TokenTree};

/// `getter!(name: Type)` writes `fn get_name(&self) -> &Type`.
#[proc_macro]
pub fn getter(input: TokenStream) -> Result<TokenStream, Error> {
    let mut tokens = input.into_iter();
    let Some(TokenTree::Ident(field)) = tokens.next() else {
        return Err(Error::new(Span::call_site(), "expected a field's name"));
    };
    ..
}
```

The other two forms are Rust's:

```rattle
#[proc_macro_derive(Settings, attributes(settings))]
pub fn settings(item: TokenStream) -> Result<TokenStream, Error> { .. }

#[proc_macro_attribute]
pub fn route(arguments: TokenStream, item: TokenStream) -> Result<TokenStream, Error> { .. }
```

Returning a plain `TokenStream` works too, as Rust has it. An `Err` is a compile error at its span. A panic is one at the call, with the panic's message.

A crate that uses them lists that crate in `deps`, imports the macro by its path, and calls it like any other macro. `rattle expand` prints what it wrote.

**What a macro can't do.** It runs in the interpreter, which has no foreign code and gets no system call here. So a macro can't read a schema file, ask a database, or give another result tomorrow. A macro that needs a file's text takes it as an argument, once `include_str!` is expanded before the call (see the unresolved questions).

**Contracts.** A procedural macro can't write a clause, ghost code, or a mark such as `#[total]`. That is today's rule for a `macro_rules!` of another crate: "each contract of a crate is in that crate's source". The functions that it writes are still proved safe in a proved crate, and their goals are answered in `proofs/` under the names that `rattle expand` shows.

# Reference-level explanation

## Where the function comes from

Expansion happens in `resolve`, before any type is known. So a macro's code has to be compiled already, and that is why it lives in a crate of its own.

A dependent already gets a *codegen interface* from each dependency when its rule has `const_eval = True`. That has the MIR of each constant and `const fn` that it reaches, and [`driver/src/evaluate.rt`](../rattle/compiler/driver/src/evaluate.rt) runs it. A crate with `proc_macro = True` writes the same kind of file, with its macro functions as roots and everything that they reach, whether or not it is `const`. This **macro interface** is complete in itself, so the crate's own dependencies needn't be listed by its users.

Bazel gives the file to each step that expands: `interface`, `object`, `prove` and `expand`.

## The `proc_macro` crate

It is a small library crate: `TokenStream`, `TokenTree`, `Group`, `Ident`, `Punct`, `Literal`, `Delimiter`, `Spacing`, `Span` and `Error`. They are plain Rattle data, and there is no bridge to a server as in rustc. A `Span` is a number that means nothing outside of its run. Its methods are `call_site`, `mixed_site`, `join`, `resolved_at` and `located_at`.

`TokenStream`'s `FromStr` needs a lexer. It is written in that crate, and a test compares it with the compiler's own on every source file of the repository.

## One call

1. The site is found as today, by the same path rules. A name that is a procedural macro has a row in the crate's interface: its form, its name, its helper attributes and its function's id.
2. The call's tokens become a `TokenStream` value in the interpreter's memory. A derive gets its item without the derive, and an attribute gets the item without itself.
3. The function runs with a fixed seed, no system calls, and the limits below.
4. The result is read back into tokens. Each has the origin that its `Span` names: `call_site` means the caller's names, and `mixed_site` means what a `macro_rules!` means by its own.
5. From there it is one more expansion: a file of its own, parsed by the same parser, with macros in it expanded by the next round. The checks that refuse a clause or a mark from another crate's macro apply unchanged.

Text is never pasted. An `Ident` or a `Literal` that isn't one token is refused when it is made, so a macro can't hide an item in a name.

## Limits

`--max-macro-steps` counts a rule's steps and isn't the right unit. A new `--max-proc-macro-steps` bounds one call, and `max_interpreted_call_depth` and `max_interpreted_block_bytes` apply as they do to constants. Running out is an error that names the option. It never cuts a result short.

## Building again

[The transcript](../rattle/compiler/resolve/src/macros/transcript.rt) reuses an expansion while the sources and dependencies that it is of stay the same. The macro interface counts as a dependency. Reuse of a single call, keyed by the function's MIR and its input tokens, can come later.

## Rust's crates

A `.rs` macro crate names `proc_macro` from the language and not from the library, so the `proc-macro` rule brings the crate into scope. Code that uses only Rust's stable API then compiles, as far as the rest of the crate does. Whether the common parsing and quoting crates build is a test for step 5 and no promise of this RFC. A macro that reads files or the environment gets an error from the call that tries.

## Steps

| # | PR | Checked by |
|---|---|---|
| 1 | The library crate `proc_macro`, with its lexer and printer | Its own tests, and the comparison of lexers |
| 2 | `proc_macro = True`, the attributes, and the macro interface | Error tests; a crate that defines macros builds and is proved |
| 3 | Function-like macros and errors with spans | Dialect tests that give the same output under rustc |
| 4 | Derives with helper attributes, then attributes | The same, and error tests for clauses and marks |
| 5 | `.rs` macro crates; `cargo rattle` accepts `proc_macro` as a key of a crate | A published macro crate, built unchanged |

The issue's row in the checklist turns to `Yes` after step 4.

# Soundness and the trusted base

**What a macro writes isn't trusted.** A verdict is about the program after expansion. A wrong macro gives a wrong program, whose contracts then fail to prove, or a program that does something else within its contracts. That is so of `macro_rules!` today. It can also declare items in its caller's crate, even `main`, which [the threat model](../rattle/docs/THREAT_MODEL_DETAILS.md#the-adversary) already says of a dependency's macros. Since it can't write a contract, the claim stays in the source that a reader reads. If a macro writes `main`, that has no clause, so the verdict claims no more than safety.

**Every step has to see the same expansion.** This is the one new risk. If `object` and `prove` expanded a call differently, the theorem would be about another program than the one that runs. Two things rule it out:

- *A run has nothing to differ by.* It has no system calls, its seed is fixed, time is simulated, `HashMap`'s default hasher has a fixed seed as well, and the interpreter faults if a pointer is read as a number while computing. Limits end a run with an error and never with another result.
- *The steps compare.* The `interface` step puts a hash of all of a crate's expansions into the crate's interface. Each later step expands again and stops if its own hash differs. So a bug in the first point stops the build, and does not give a false verdict.

**What becomes trusted.** The interpreter is trusted already to compute constants. A mistake in it here gives other tokens, the same ones in each step, so the program is wrong but the theorem is about that program. The code that turns tokens into values and back is part of the front end, which is trusted already.

**What a build may run.** Fetching or building a package still runs no program of its author's on your machine. The macro runs inside our interpreter, which is proved safe. The packages RFC says that Rattle has no procedural macros because Rust's run natively at build time. Its promise that a package is data stays true.

A macro can waste time and memory up to the limits, as a constant can.

# Drawbacks

- Interpreted code is many times slower than native code. A derive on a few hundred types may be felt. Nobody has measured it, so step 3 has to, before derives are built on it.
- Reading a program gets harder, since what a macro does is no longer visible in rules. `rattle expand` helps, and the goals' names come from it.
- The `interface` step of a user waits for the macro crate's MIR, so that edge of the build is no longer parallel.
- Two ways to write a derive.

# Alternatives

- **Run macros natively, as Rust does.** Fast, and existing crates would work. But each package could then run any code during a build and forge a verdict, which the packages RFC exists to prevent.
- **Run native code in a sandbox of the system.** It is fast too, but the sandbox becomes trusted, differs on each system, and doesn't make a run repeatable.
- **Compile macros to WebAssembly and run that.** This needs a WebAssembly backend and an interpreter for it. We have an interpreter for MIR.
- **Extend `macro_rules!`** with functions on names and strings, such as one that joins two names. Each covers one wish, and a query in a string stays out of reach. It could still be done as well.
- **Macros over typed code instead of tokens,** as in Lean's elaborators. They can do more, but Rattle would have to give its syntax tree a stable form, and no Rust macro would work.
- **Let macros write contracts.** Useful for a derive whose methods have an obvious `ensures`. A reader would then have to run a program to learn what is claimed. If this is wanted, it should be its own RFC.
- **Do nothing.** `#[macro_derive]` stays the only derive, and crates with procedural macros stay out.

# Prior art

- **Rust** has the three forms and the API that this follows. Its macros are native libraries that the compiler loads, with the user's rights. Proposals to run them in a sandbox by default have been discussed for years.
- **Zig** runs `comptime` code in the compiler's interpreter, without system calls. Results can be cached, and the cost is speed.
- **Lean 4 and Coq** run macros and tactics inside the prover. What they write is checked by a small kernel, as ours is checked by the type checker and AnTT.
- **Verus and Creusot** use Rust's procedural macros for their own contract syntax. In Rattle that syntax belongs to the language, so macros needn't touch it.

# Unresolved questions

To settle here:

- Should a macro's output be refused if it has `unsafe` that isn't in its input? A `macro_rules!` of another crate may write it today, so this RFC keeps to that.
- Is `Err(..)` as a result worth the difference from Rust, whose stable macros write `compile_error!` instead? Both would work.

Can wait for the implementation:

- Whether `include_str!` and `concat!` in a macro's arguments are expanded first. Rust doesn't do so on stable.
- A cache of single calls.
- Whether a macro crate has to be proved. The interpreter turns undefined behavior into an error, so an unproved one is safe to run.

# Revisions

- 2026-12-22: first draft.
