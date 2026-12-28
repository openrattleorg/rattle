- Start date: 2026-12-27
- RFC PR: #2080
- Tracking issue: #1162

# Summary

A program that is built without a proof may choose `--panic unwind`. A panic then runs the destructors of what is alive, and `std::panic::catch_unwind` catches it, as in Rust. The compiler does it by returning: after each call that may panic it tests one word of the thread, and if a panic is under way it leaves the function as an early `return` at that point would. A proved build doesn't change: there a panic still ends the process, and nothing unwinds.

# Motivation

Three groups of programs need it.

- **AnTT itself.** We want the Rattle compiler to build the proof checker, so that no other compiler is needed (#2077). Both of its kernels unwind on purpose: `antt-values/src/limit.rs` ends a task that has met a limit with `resume_unwind`, and `kernels/judge/src/door.rs` catches it and answers "limit". Tactics do the same around each trial, about 110 times in all. If a panic ends the process, the first trial that meets a limit ends the checker.
- **Servers** (#1162). `stack/server` catches a handler's panic, answers 500 and goes on. Built with Rattle, one bad index in one handler ends the server for every client.
- **Tests.** 26 rows of `stack/rattle.sh` list tests that can't pass because a panic ends the process.

Functions marked `#[never_panics]`, and handlers that return an error, stay the first defence. They don't help with a panic that nobody foresaw.

# Guide-level explanation

The option goes to every step that compiles a crate, beside `--unproved` at the link:

```sh
rattle ... --panic unwind
```

```rust
let answer = std::panic::catch_unwind(|| handler(&request));
match answer {
    Ok(response) => send(response),
    Err(_) => send(Response::status(500)),
}
```

| | `--panic abort` (the default, and the only choice in a proved build) | `--panic unwind` |
|---|---|---|
| A panic | Runs the hook, ends the process with status 132 | Runs the hook, then the destructors up to the nearest `catch_unwind` or the end of the thread |
| `catch_unwind` | Always `Ok` | `Err(payload)` after a panic |
| `resume_unwind`, `panic_any` | End the process | Unwind with that payload; `resume_unwind` doesn't run the hook |
| `JoinHandle::join` | Always `Ok` | `Err(payload)` if the thread panicked |
| A `Mutex` whose holder panicked | Can't be seen | Poisoned |
| A `Once` whose closure panicked | Can't be seen | Poisoned |
| `thread::panicking()` | `false` | `true` in a destructor that a panic runs |
| `cfg!(panic = "unwind")` | `false` | `true` |
| A panic at the top of `main` | Status 132 | Status 101, after the destructors |
| A panic leaves a destructor | Status 132 | Status 132, and the message names the type. Rust unwinds, unless a panic runs the destructor |
| A full stack or heap | Status 133 | Status 133, not caught |

All of a program's crates are built with the same choice. Linking refuses a mixture.

# Reference-level explanation

## Leaving by return

Each thread has a word that says whether a panic is on its way out. `panic!` runs the hook, stores the payload, sets the word and returns, although its type is `!`. After each call the caller tests the word:

```text
result = callee(arguments)
if unwinding() {
    begin_cleanup()     // the word is cleared, so that destructors run as usual
    drop everything an early return would drop here, but not result
    end_cleanup()       // the word is set again
    return              // with no meaningful value
}
```

`catch_unwind` calls the closure, and if the word is set, clears it and gives the payload. If nothing has to be dropped, the function only returns.

There are no tables and no unwinder, so it is the same on Linux, macOS, Windows and WebAssembly, and each of them gets it at once. No calling convention changes.

## Where it goes in the compiler

`rattle/compiler/elaborate` already plans what an early `return` drops: which places are full, which need a flag, and which releases several exits can share. It is the last step that knows scopes. So the test and the return are added there, to the draft, where a call is written, before drops are planned. The planned drops are then those of the existing code, and none are written by hand. An `await` already does something close: what it encloses runs if the coroutine is cancelled there.

Four things are new in it:

1. **The result is empty.** On this way out the call has written nothing, so its destination counts as empty there, not as full.
2. **A call of type `!`** is followed by the same return, not by "unreachable".
3. **Checks in place.** Arithmetic that overflows, a bad index and a failed `unwrap` in the compiler's own code abort today. In this mode each is a branch to the library's panic function, which is a call like any other.
4. **A return with no value.** It has to pass every later step for every type, since nobody reads it.

A call gets no test if the callee is an intrinsic or a foreign function. A pass over all the code then removes each test after a call that can't leave the word set. It computes which calls those are, and doesn't trust `#[never_panics]`. What is left isn't counted as work when the optimizer decides whether to inline a function. The value that nobody reads is a zero.

## Where it stops

- **A panic that would leave a destructor** ends the process with status 132 and a message that names the type. Rust does so only if a panic runs the destructor. Here it is always so: the code that drops a value tests nothing after it, so a value half dropped is never met again. A panic that the destructor catches itself is as any other.
- **A panic that would leave an `extern "C"` function** ends the process in the same way, since its caller doesn't test the word.
- **`main` and a thread's first function** are where the word is looked at last. `main` ends with 101, as in Rust. A thread hands the payload to `join`.
- **An `async` function** that a panic leaves is finished: polling it again panics.

## The library

`core`, `alloc` and `std` are built a second time from the same source, for this mode only. Where the source differs, in `panic`, `thread`, `rt` and the locks, a file `NAME.unwind.rt` stands in for `NAME.rt`, so that the proved source stays as it is.

The hard part is unsafe code that calls something the user wrote: a comparison in a sort, a closure in `Vec::retain`, a `Clone` that fills an array. It was written for a world where nothing comes back from a panic, and a value could be dropped twice or never. Each such place has to hold when that call panics. They are found by listing the functions with an `unsafe` block that call through a type parameter, and each gets a test in which the call panics at every turn and each value counts its drops. Until a function has that test, it ends the process if the call panics. That is safe, and it is what happens today.

## Steps

1. The option, `cfg(panic)`, the refusal of mixtures and of `--panic unwind` in a proved build. Programs that are refused, as tests.
2. The word, `panic!`, `catch_unwind` and the return after a call. Programs in `rattle/tests/dialect/unwinding/` print each drop, and must print what the same program prints in Rust. Those outputs are written down once and kept.
3. Checks in place, `extern "C"`, a panic while unwinding, `async`.
4. `thread`, the locks, `resume_unwind`, `panic_any`.
5. The library's unsafe code, a module at a time.
6. The rows of `stack/rattle.sh` go, and `lang-panic-unwind` in `FUNCTIONALITY-CHECKLIST.yaml` says what holds.

# Soundness and the trusted base

Nothing becomes trusted in a proved build. `--panic unwind` is refused there, so no proof is checked against code that unwinds, and "nothing unwinds", which the borrow checker's proof uses, stays true of every function that has one. The two kinds of object can't be linked together, so a proved crate's object never runs in a program that unwinds.

A program built with `--unproved` promises nothing today and promises nothing afterwards. But AnTT would be such a program, and a destructor that runs twice in it is memory corruption inside a proof checker. That is why drops are planned by the code that plans them now, why the library's unsafe code ends the process until it is tested, and why AnTT built this way is compared with today's build on every verdict, refusal and limit before it replaces it.

# Drawbacks

- A load and a branch after most calls, and more code: a way out at each call. Exits that drop the same things share them already. The cost has to be measured on AnTT before it is used there.
- Two builds of the library, and tests in both modes.
- Unsafe code in the library must think about panics from now on, also in changes that come from upstream.
- Two behaviours of one program. A proved server still ends at a panic.

# Alternatives

| | What it costs | Why not |
|---|---|---|
| Tables and an unwinder, as in Rust | Call frame tables from the backend, a personality routine and an unwinder for each system | The fast path is free, but it is far more work, four times over. It can replace this later without a change to any program |
| Results in place of panics, in AnTT | About 215 places and every function between them | It rewrites upstream's code, and each sync would conflict |
| A process or a thread for each trial or request | Starting programs (#237) | A trial shares its memory with the session that goes on after it |
| A supervisor that starts a server again | Starting programs (#237) | It loses the other requests and gives no 500. It remains the answer for a *proved* server, and for a full stack or heap |
| Nothing | | AnTT needs another compiler for ever, and one bad index ends a server |

# Prior art

- Rust has both modes, with these names. Its `panic = "abort"` is what we do now. A panic while unwinding, or out of an `extern "C"` function, ends the process there too.
- Swift passes errors by return: a thrown error is in a register that the caller tests after the call.
- Go unwinds with `recover` in a deferred function, and its web server uses that for each request.
- Lean and Coq are built by compilers that unwind, and end a tactic that runs out of time by an exception.

# Unresolved questions

To settle here:

1. Should `--unproved` unwind by default, as Rust does? This text says no, so that a program behaves the same with and without its proof.

Can wait for the implementation:

2. How a return with no value is written in MIR: a new operand, or a zero of the right size.
3. Whether the word is tested in memory or the callee also returns it in a register, once the cost is known.
4. The exact list of the library's functions that end the process at first.
5. Whether a panic may leave a destructor that no panic runs, as in Rust. It needs a test after each drop.

# Revisions

- 2026-12-27: first draft.
- 2026-12-27: a panic that leaves `main` in an unwinding build ends with status 101 and not 132, since programs that start others look for Rust's status.
- 2026-12-27: a panic that leaves a destructor always ends the process. The first draft said so only of one that a panic runs, and the compiler did more than that.
- 2026-12-27: tests that can never find a panic are removed by a pass, and the marks of functions are not used for it.
