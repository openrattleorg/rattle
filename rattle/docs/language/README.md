# The Rattle language reference

This reference says what each construct of Rattle does, what a program may rely on, and what the compiler refuses. A page covers one construct or a few that people learn together. Each sentence that a program may rely on is a statement, and a test backs it. So a person can look a construct up, and someone who writes a second compiler has a list of what it must do.

[The reference by topic](../REFERENCE.md) stays the guide to crates, build rules, contracts and proofs as a workflow, and to what is missing. These pages answer one question: what does this construct do. A fact lives in one of the two places. When a page takes over a passage of the guide, the passage there becomes a link.

## How to read a page

Rattle looks like Rust and adds contracts. A statement holds as in Rust (edition 2024), unless its label ends with the word `differs`. A page spends its words on those.

A statement starts with a label on a line of its own:

```text
r[let.mut]
A binding can be assigned again only if its pattern says `mut`.
```

The label is lower case with dots, from the construct to the detail. A statement may then say what the compiler asks to be proved, and what it refuses, with the message in code. The messages are Rattle's own wording, and a second compiler meets a statement by refusing the program.

Every program in a page was compiled and run by the compiler, and by `rustc` where it is Rust. A block that begins with ` ```rattle from=PATH ` is copied from that test, and the check below keeps the two equal.

Most programs here start with `#![dialect(Rust)]`. In that dialect an overflow or a bad index panics, and no contract is needed. Without the line, the operators carry proof goals instead, as [the page on integers](integers.md) says.

## Where the tests are

A statement names its test by a comment in the test, `// reference: let.mut`, and one comment may name several statements.

| Test | Where |
|---|---|
| A program and its expected output | [`rattle/tests/language/reference`](../../tests/language/reference), one folder for each page |
| A program that proves its contracts | `proved/` in that folder |
| A program that panics, with its exit status | a folder of its own, as in [`integers/overflow`](../../tests/language/reference/integers/overflow). The test compares the exit status and what the program prints, and not the text of the panic, which goes to standard error. The message of a panic on a page is what the program prints, and nothing checks it. The message of a refusal is checked by its `.stderr`. |
| A refusal and the exact message | [`rattle/tests/errors/reference`](../../tests/errors/reference) |

A build that fails because a goal is not proved is not a test that can pass, since the tests of refusals only compile. So a statement about a goal has a program that proves it, and the page shows what the failing build prints without making that a statement.

## The check

```text
python3 .github/scripts/language_reference.py
python3 -B .github/scripts/test_language_reference.py
```

The first fails when a statement has no test, when a test names a statement that no page has, when a label is used twice or is badly written, when a label has no sentence under it, when a `from=` block is not in its source, or when a test has no expected output beside it (a `.stderr`, a `BUILD.bazel` in the folder that builds it, and the `main.stdout` that the `BUILD.bazel` names). It prints one line for each page. The second runs the script's own tests.

## The pages

| Page | Statements |
|---|---|
| [`let` and patterns](let-and-patterns.md) | bindings, shadowing, late assignment, `let else`, the patterns |
| [`if` and `match`](if-and-match.md) | conditions, `if let`, arms, exhaustiveness, guards |
| [Integers and overflow](integers.md) | ranges, the methods that wrap, division, shifts, casts, panics, proofs |
| [Floats](floats.md) | literals, NaN and infinity, comparing and sorting, printing and parsing, rounding, casts |
| [`while`, `loop` and `for`](loops.md) | the three loops, labels, and their invariants in a proof |
| [Functions and contracts](functions.md) | calls, returns, what `main` returns, `requires` and `ensures` |
| [Structs and enums](structs-and-enums.md) | fields, update syntax, methods, variants, discriminants, contracts over fields |
| [Constants, statics and `const fn`](constants.md) | what a use of each is, what can run while compiling, faults, lengths, const parameters |
| [References and borrowing](references.md) | `&`, `&mut`, reborrowing, lifetimes, `old`, `new` and `now` in a contract |
| [`Option`, `Result` and `?`](option-and-result.md) | the two enums, their methods, `?` and `From`, panics of `unwrap` |
| [Traits and generics](traits-and-generics.md) | impls, defaults, bounds, `dyn`, `impl Trait`, contracts of a trait's methods |
| [When a value is dropped](drop.md) | the order at the end of a block, fields, temporaries, `forget`, a panic, what a destructor rules out |
| [Closures](closures.md) | capture, `move`, the three traits, returning closures, contracts |
| [Arrays, slices and `Vec`](slices-and-vectors.md) | indexing, ranges, `get`, the `Vec` methods, panics, bounds in a proof |
| [Maps, sets, queues and heaps](collections.md) | what maps and sets share, the order of an iteration, the seed of a `HashMap`, ranges, `VecDeque`, `BinaryHeap`, `LinkedList` |
| [Strings and text](strings.md) | `&str` and `String`, UTF-8, slicing, searching, parsing, formatting |
| [Modules, paths and visibility](modules.md) | `mod`, files, `pub`, `use`, constants and statics |
| [Crates](crates.md) | paths to a crate, what it keeps private, what it passes on, which crate may write an impl, named impls |
| [`unsafe`](unsafe.md) | raw pointers, `unsafe fn` and `unsafe impl`, `static mut`, contracts of an `unsafe fn` |
| [Iterators](iterators.md) | the trait, adapters, consumers, `collect`, sources |
| [Macros](macros.md) | `macro_rules!`: the rules, repetitions, what a call becomes, hygiene, where a macro can be called, `derive` rules |
| [Threads, locks and channels](threads.md) | `spawn`, `scope`, a panic in a thread, `Send` and `Sync`, `Mutex`, `RwLock`, `Condvar`, `mpsc`, atomics, `Arc`, thread locals |
| [`async` and futures](async.md) | when a future runs and is dropped, `async` blocks and closures, traits, `Send`, pinning, writing a future and an executor |

## Adding a statement

Write the label and the sentence on a page, and the test that shows it in the same pull request. Run both programs through `rustc` if the statement does not differ from Rust, and say so in the pull request. A sentence that cannot be tested is not a statement: write it as prose, with no label.
