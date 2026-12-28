- Start date: 2026-12-24
- RFC PR: #1604
- Tracking issue: #237

# Summary

A proved Rattle program starts another program, waits for it and stops it, as with Rust's `std::process::Command`. A routine of the runtime does the work: the child never runs code that our compiler produced, so the backend's theorem still speaks about one process. MIR gets three requests: start a program, wait for an own child, and kill an own child. The maintainers settled this shape in [#237](https://github.com/openrattleorg/rattle/issues/237#issuecomment-8012520537); this note says what it asks of the logic, the runtime, the proof and `std`.

Much of it comes from [a draft by @simnJS](https://github.com/simnJS/rattle/blob/rfc-process-spawn/rfcs/0000-process-spawn.md), which compares seven designs and argues for this one, with each point cited. What is quoted below without another source is from there.

# Motivation

Build tools, test runners, shells and servers with helpers start programs. `std::process::Command` exists since #976 with Rust's interface, but every start answers `Unsupported` (`rattle/library/std/src/process/spawn.rt`). Ten single tests of `stack/` that pass with rustc fail under Rattle only for that reason (#1571).

It is no gap that an ordinary change to `std` can fill. `left_out` in `rattle/logic/linux/calls/src/Calls.antt` keeps out `fork`, `vfork` and `execve` ("The theorem is about one process that runs one program"), `wait4` and `waitid` ("A program starts no child"), and `kill` ("These can send the process a signal"). A call that is left out has no routine in the runtime, so a program that names one doesn't link.

# Guide-level explanation

A program writes what it writes in Rust:

```rattle
use std::process::{Command, Stdio};

#[unconfined]
fn main() {
    let output = Command::new("/bin/echo").arg("hello").stdout(Stdio::piped()).output().unwrap();
    assert!(output.status.success());
    assert_eq!(output.stdout, b"hello\n");
}
```

What a verdict then says:

| About | It says |
|---|---|
| The program's own process | All that it says today. A start, a wait and a kill are each one request and one reply in the trace, as a `write` is |
| The started program | Nothing. It is a part of the world, like every other process on the machine |
| Which programs are started | An `io` clause can name the path, the arguments and the environment, since they are the request's buffers |
| That no program is started | A `limited_to` that leaves the request out says so, and the verdict checks it |

A started program can do to its parent what any other process of the same user can, such as attach a debugger. The threat model assumes today that none does. That assumption stays, but now the program itself may have started the one that breaks it.

# Reference-level explanation

## The three requests

| Request | Takes | Answers |
|---|---|---|
| `start_program` | Path, arguments, environment, a directory or none, and which descriptors become 0, 1 and 2 | The child's number, or Linux's error |
| `wait_child` | A child's number, and whether to wait or only look | The child's status word, "still running", or the error |
| `kill_child` | A child's number | Nothing, or the error |

They are requests of MIR, not rows of Linux's table, as `report` is today: it "isn't in Linux's table" but has a signature (`Signatures.antt`) and a routine of the runtime (`report.rt`). `fork`, `execve`, `wait4`, `waitid` and `kill` stay in `left_out`, so no program can make them by itself. Unlike `report`, the three count as known calls (`IsKnownCall`), so that a `limited_to` can ban each by name.

Arguments and environment are lists of strings, and a request carries flat buffers. Each list goes as one buffer in which a zero byte ends each string. `Command::check` already refuses a string with a zero inside. The routine needs an array of pointers for `execve`; `std` allocates its room and passes it along, so that the routine allocates nothing.

## Starting

The runtime's routine does what glibc's and musl's `posix_spawn` do:

1. The parent calls `clone` with `CLONE_VM | CLONE_VFORK | SIGCHLD` and a stack for the child. The calling thread sleeps until the child has called `execve` or has ended. Other threads go on.
2. The child runs only the routine. It gives `SIGPIPE` its default action again, since the runtime ignores it (`ignore_broken_pipes` in `thread.rt`) and an ignored signal stays ignored across `execve`. It puts back the signal mask, moves the descriptors with `dup3`, changes the directory and calls `execve`.
3. If a step fails, the child writes the error number into a word on the parent's stack and ends with `exit_group(127)`. The parent reads the word, collects the child with `wait4`, and returns the error. So a program that isn't there is an error and leaves nothing behind.

The child runs no MIR: it takes no lock, allocates nothing and reads no thread local. That is what makes it safe while other threads run, and it is what the proof has to show.

## Waiting

The routine calls `wait4` with the number it is given and no options, or `WNOHANG`. It refuses a number outside 1 to 2³¹ - 1 itself, since 0 and the negative ones mean a group or any child. Linux answers `ECHILD` for a number that is no child of the caller. The machine model has the same rule from the other side: it doesn't allow the answer `ECHILD` while a known child with that number is there (`endWait` in `x86-model/x86-user/lean/X86User/Linux/Wait.lean`). A child is known only if it was made with `SIGCHLD` (`addChild` in `Children.lean`), which is why step 1 uses that signal and not 0.

## Killing

The routine sends `SIGKILL` and nothing else, and only to a child:

1. It asks `waitid` with `WEXITED | WNOHANG | WNOWAIT` about the number. That collects nothing, and answers `ECHILD` for every process that is no child, the program itself included.
2. Only when that gives no error does it call `kill` with 9.

A child's number stays taken until its parent collects it. `Child::wait` and `Child::kill` both take `&mut self`, so with `std` no thread can collect the child between the two steps, and the number can't have gone to another process. A program that makes the requests itself, past `std`, can bring that about. Its `SIGKILL` then reaches a process that it could have hurt in other ways too, or itself, which ends the run as a `SIGKILL` from outside does. The theorem already allows one at any time.

## What changes where

| Where | Change |
|---|---|
| `rattle/logic/semantics` | The three requests. The statement of the theorem names them, so this part is trusted |
| `rattle/logic/linux/signatures` | Their signatures, beside `report`'s |
| `rattle/compiler/backend/runtime` | One routine for each, with its proofs, each linked only into a program that names it |
| `rattle/compiler/backend/refinement` | The child from its `clone` to its `execve`, `wait4`, `waitid` and the `SIGKILL` |
| `rattle/library/std/src/process` | `spawn.rt` and `child.rt` make the requests; `ChildStdin`, `ChildStdout`, `ChildStderr` and `Stdio` from a `File` are new |
| `rattle/docs/THREAT_MODEL.md`, `refinement/DETAILS.md`, `REFERENCE.md` | A started program is another process for every assumption about those |

`Status` in `Behavior.antt` stays as it is: the first process never calls `execve`. The machine model stays as it is too. It already has `clone`, `execve`, the waits and the children, and under `Scope.alone` it says "nothing of the code that a child of `fork` runs", while a child that shares memory "is in the model at least until it gives the address space back" (`x86-model/x86-user/README.md`). That is exactly the time for which our routine runs in the child.

## Steps

1. The requests and their signatures, and the new lines of the threat model. Nothing makes the requests yet.
2. The routine for starting, with its proofs, and the refinement for `clone` with these flags and for the child's `execve`. This is the large step.
3. The routines for waiting and killing, with theirs.
4. `std::process`, with these tests: a program that ends with 0, and one with 1; output read through a pipe while input is written, with more than a pipe holds; a program that isn't there; `env`, `env_clear` and `current_dir`; `kill`, then `wait`; a kill of a number that is no child, which must be refused; two threads that each start and wait. @papaonlegs has offered the cases of [rattle-process](https://github.com/papaonlegs/rattle-process) for the search in `PATH`, the status word and the environment.
5. The tests of `stack/` that wait for this leave the list of known failures in `stack/rattle.sh`, and the row `lib-process-spawn` of `FUNCTIONALITY-CHECKLIST.yaml` changes.

Until step 4 is done, a start goes on answering `Unsupported`, and nothing in between half works. On Windows it answers that until its own model has `CreateProcessW`.

# Soundness and the trusted base

This note changes no code and no proof. What the change makes trusted:

| Trusted | Why |
|---|---|
| The meaning of the three requests | It is part of the theorem's statement, and no proof can tell whether a statement says what we want |
| That a started program is only another process | No proof sees what it does. A program can now bring such a process about |

Nothing stops being trusted. AnTT's kernel doesn't change. Each routine has to be followed in the refinement, or the backend's proof no longer checks; so a mistake in a routine makes a proof fail, not a false one pass.

Four points need the reader's eye:

- **Memory.** The child shares the parent's. The proof has to show that it writes only its own stack and the error word.
- **`SIGCHLD`.** `DETAILS.md` assumes that no signal "from a child" arrives, except one "that Linux drops at once". With the default action and unblocked, Linux drops `SIGCHLD` at once. If whoever started our program left it blocked, it stays pending, and if they left it ignored, Linux collects children by itself and a wait finds none. So before its first `clone`, the routine gives `SIGCHLD` its default action and unblocks it. `std::signal` can't subscribe to it.
- **Descriptors.** `std` opens files, sockets and pipes with `O_CLOEXEC`, but a raw `os::linux::open` need not. The routine leaves such a descriptor open in the child, as Rust does. This can't make the theorem false: what the child does with it is an act of another process.
- **What a verdict no longer implies.** Until now a verdict meant that the program starts no other. After this, only a `limited_to` says that.

# Drawbacks

- The routine for starting would be some of the most delicate code of the runtime, since two processes share one memory for a moment.
- It is a lot of proof. @simnJS compared it with the proofs for starting a thread, about 1,700 lines, and calls their own one to three months "a guess, not a measurement".
- `kill_child` makes two system calls where one would do.

# Alternatives

| Design | Why not |
|---|---|
| `fork` and `execve` as ordinary calls | The child would run MIR that no theorem speaks about, with copies of locks that other threads held |
| `wait4` and `kill` as ordinary calls with a test of the number | No test of a number can tell a child from the program itself or a stranger, and `kill` shall reach only a child |
| A descriptor for the child (`CLONE_PIDFD`) in place of its number | It can't go to a stranger, but `pidfd_open` is allowed, so a descriptor may stand for the program itself. The question to `waitid` would still be needed. It can come later without a change to `std`'s interface |
| Only for programs without a theorem | Then no proved program can use `std::process` |
| libc's `posix_spawn` through foreign code | Works today outside `std`, as `rattle-process` shows, but each import is an axiom, and the backend's theorem doesn't cover the program |
| Do nothing | Then the same |

# Prior art

- Rust's `std` uses `posix_spawn` where it can, and otherwise `fork` with a pipe that carries the error back.
- glibc's and musl's `posix_spawn` share memory and let the parent sleep, as here. glibc hands the error back in that memory, musl through a pipe.
- Go's `syscall.forkExec` on Linux also runs only code written for the child between `clone` and `execve`.

# Unresolved questions

Settled when this was accepted:

- The names are `start_program`, `wait_child` and `kill_child`. `spawn` already means a thread.
- The routine gives `SIGCHLD` its default action and unblocks it for the whole process at the first start. Refusing to start would make a program fail only because of who launched it, and nothing in `std` can subscribe to that signal.

Left for the implementation:

1. Whether the child's small stack comes from `std` with the other room, or from the calling thread's own.
2. Whether `Command::exec`, which replaces the program itself, is wanted. It would need a new `Status`, so it is left out here.

# Revisions

- 2026-12-24: first draft. The design and the comparison follow @simnJS's draft of 2026-12-20. New here: waiting and killing as routines of the runtime that ask Linux whether the number is a child, and the handling of `SIGCHLD`.
- 2026-12-26: accepted. The names and the handling of `SIGCHLD` are settled as proposed.
