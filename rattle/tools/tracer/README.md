# The tracer

This shows what each thread of a Rattle program did, and what it waited for. It adds probes to a copy of the executable, so the program needs no rebuild, and isn't changed. **No theorem covers the copy.**

```sh
tracer instrument build/rattle traced /dev/shm/trace tools/tracer/probes/compiler.txt
chmod +x traced
./traced build ...                    # Each run overwrites /dev/shm/trace.
tracer report /dev/shm/trace
tracer json /dev/shm/trace > trace.json
```

It also [records the system calls](#recording-a-programs-calls) of any Linux program, with the bytes that they moved.

The command is `//tools/tracer`. `report` prints 26 rows of each table, or a number that follows the path. `json` writes the Trace Event Format, for a viewer such as `chrome://tracing`. It leaves out zones under 10 microseconds, or under such a number.

## The report

A run lasts from the program's first instruction to its last event. That leaves out Linux's freeing of its memory at exit, which can be a tenth of a short run.

Time is charged to a thread's innermost *phase*. A thread is *busy* unless it waits, or spins for a lock.

| Column | What it has |
|---|---|
| `wall` | The phase's share of the run. Each moment is split among the busy threads, so serial work stands out. A moment with none is in no phase. |
| `threads` | How many were busy meanwhile. |
| `alone` | The time when no other was. |
| `busy` | The sum over its threads. |
| `cpu` | The time that Linux ran them. If it is less than `busy`, they were preempted, or slept in a system call or a page fault. |
| `kernel` | The part of `busy` in system calls. |
| `locks` | The time spent getting a `Mutex` that another thread had. |
| `faults` | The page faults that read no disk. Most are first touches. |

Next come a timeline for each thread, and *the longest chain*. That goes back from the run's end, and at each wait moves to the thread that ended it. It stays on a thread that waited for a lock, or went straight from one job to another. `from` is when a part first joins it.

A zone's `total` includes the zones in it, and its `own` doesn't. The heap's table has the `blocks` that each phase allocated, and the most that the whole program had `live` meanwhile. That is rough with several threads, since an allocation or a count is dated by its thread's last zone.

## Probes

A list has a line for each, `KIND PATTERN [WORD] [as NAME]`. The pattern is a function's name as `nm` prints it, without the `#` and hash of a copy, and `*` stands for any text. `WORD` is one of the six registers for arguments, from 0, or `result` if the function has a zone. A function gets its zone from the first line that has one for it.

```
phase app::parse as parse
label app::parse 0
zone app::lexer::*
```

| Kind | What each call does |
|---|---|
| `zone` | It is timed. |
| `phase` | It is a zone, and a phase. |
| `label` | The `&str` at `WORD` labels the innermost zone, and those that then start in it. |
| `count`, `sum` | It adds 1, or `WORD`, to a counter. |
| `allocate`, `free` | It takes or frees `WORD` bytes. |
| `offer`, `join` | A zone that joins `WORD`, usually an address, takes the label of the last to offer it. |
| `task` | It is a zone that takes the phase too when it joins. So a pool's work is charged to its caller. |

[Every trace has](src/instrument/always.txt) `main`, threads, waits, locks and system calls. [`heap.txt`](probes/heap.txt) adds allocations, and [`compiler.txt`](probes/compiler.txt) the compiler's phases, crates, queries and pool.

To mark a part of a function, use [the `trace` crate](trace/src/lib.rt). It is proved, so a proved program can keep its marks.

```rattle
let _zone = trace::zone("parse");
trace::label(path);
trace::count("tokens", count);
```

## Costs

We measured these on a server where reading the processor's clock takes 13 ns.

| Probe | Nanoseconds | Bytes |
|---|---|---|
| `zone`, which reads that clock twice | 36 | 16 |
| `sum`, `count`, `allocate` or `free` | 5 | 8 |
| `phase` or `task`, which makes four system calls | 750 | 48 |
| `trace::zone` | 55, or 3 untraced | 48 or more |

## Recording a program's calls

`record` makes a copy of any x86-64 Linux executable, which need not be Rattle's, and may be stripped and dynamically linked. Run in the program's place, the copy writes its system calls to a file, and `calls` prints that file. **No theorem covers the copy.** A copy is made for `record` or for `instrument`, not both.

```sh
tracer record /bin/cat copy /tmp/small.calls
chmod +x copy
./copy < small.in                     # Each run overwrites /tmp/small.calls.
tracer calls /tmp/small.calls > small.strace
```

The file has every call that the program makes from its entry on, in every thread and every child process: the thread's id, the call's number, its six arguments and its result. It also has the bytes that `read` and `pread64` got, the bytes that `write` and `pwrite64` were given, and the path of an `openat`. Other calls have numbers only. The file's order is one order of all the calls.

`calls` prints a line for each call, as `strace -f -xx` does: the thread's id, the call's name, and for those five calls each byte as `\xHH`. A failed call shows a bare negative number, other calls show their arguments as numbers, and a call without a name is `syscall_N`. `exit_group` is followed by `+++ exited with N +++`. `exit` isn't, since it ends one thread. If the file ends inside a record, `calls` prints an error and no line.

The copy asks Linux, 5.11 or later, to hand it each system call as a `SIGSYS` signal, and its handler makes the call and writes the record. Some lines differ from `strace`'s:

- `rt_sigprocmask`, `sigaltstack`, `rt_sigreturn` and an `rt_sigaction` for `SIGSYS` are answered and not made. An `rt_sigprocmask` that Linux refuses, for a set of another size than 8 bytes or a first argument other than 0, 1 or 2, is made and shows Linux's error. `rt_sigreturn` shows the result 0, where `strace` shows `?`.
- `vfork` is made as `fork`, and still shows as `vfork`. So is a `clone` that shares its maker's memory and gives no stack, which Go makes to start a program: it shows with the flags that the program gave.
- A call that makes a process shows twice: in the parent, and in the child with its own id and the result 0. A call that makes a thread shows once, in its maker.
- `execve` and `execveat` show before they are made, with the result 0. One that fails shows again, with its error.

The copy ends with a status of its own in three cases. After the third the file has no exit line.

| Status | When |
|---|---|
| 120 | It can't create the file of calls, or move it to descriptor 1000. It says so on standard error. |
| 121 | Linux won't hand over system calls, as before 5.11. It says so too, unless this is a new child process. |
| 122 | The program would have closed or replaced descriptor 1000, by `close`, `dup2`, `dup3` or `close_range`. That call has a record and isn't made. |

What it doesn't record, or gets wrong:

- **The calls of a program that this one starts with `execve` aren't recorded.** Nothing follows the `execve` line from that process.
- The loader's calls come before the entry of a dynamically linked program, so they aren't recorded. For `cat` they are 33 of about 53 lines. Nor is a call that Linux answers without a system call, such as some reads of the clock, which `strace` misses too.
- A thread needs some free stack for each call, for the frame of a signal and the handler's own: up to 12 KB with the largest registers. The handler uses the alternate stack of a thread that has one, so that stack needs as much more.
- The payload of a call that moved over 2 GiB less a page is cut there. Linux moves no more in one `write` either.
- A program whose entry is over 2 GiB from the end of its addresses is refused.
- A program that needs `SIGSYS` for itself, such as a seccomp sandbox, can't be recorded.
- Don't time the copy: it takes a signal for every call. Use `instrument` for that.
- If the program can't read all of a `write`'s buffer, the record may say that more bytes follow than do. `calls` then fails, or misreads the file from there.
- The signal masks that `ppoll`, `pselect6`, `epoll_pwait` and `rt_sigsuspend` take aren't looked at. One that blocks `SIGSYS` is used as it is.
- A `close_range` over descriptor 1000 ends the program with 122 even with `CLOSE_RANGE_CLOEXEC`, which would have closed nothing.
- A bad address for the set or the old set of `rt_sigprocmask`, the action of `rt_sigaction`, the argument of `clone3` or the path of an `openat` that a seccomp policy refuses ends the program with `SIGSEGV`, where Linux gives `EFAULT`.
- An `rt_sigaction` for signal 31, which is `SIGSYS`, doesn't write the old action.
- A child process that shares its maker's memory and gets a stack of its own, as `posix_spawn` makes it, has no alternate stack for its handlers until it sets one.
- A new thread has its maker's x87 and SSE registers. The upper halves of wider ones are 0.
- A child process that `clone` or `clone3` gives a stack of its own, but not its maker's memory, isn't followed, and neither is a child that `clone3` has share its maker's memory with no stack. Either is likely to crash.
- The program mustn't need descriptor 1000, or a limit on descriptors below 1,001.
- Two runs at once need two copies, with different paths.

## Limits

- **A probe misses the calls that were inlined.** `instrument` says so only if none is left. Add `#[inline(never)]`, or a mark. That goes for the allocator too. `heap.txt` sees all of a baseline build, and most of one at O3 a crate at a time, as the compiler is. Don't use it on others.
- **A wrong `WORD` gives nonsense, and for a `label` it may crash the copy.**
- A mark doesn't ask for `cpu` or `faults`, so those go to the phase around it. A phase that never ends may show 0 for them.
- Foreign code's threads, waits and system calls aren't seen.
- A thread that gets an ended one's stack goes on in its row. There may be 4,095 rows, and 16 GiB.
- Zones that nest over 2,008 deep aren't recorded. A text is cut at 64 bytes, and a word at 48 bits.
- The copy keeps a file descriptor, which the program mustn't close or replace.
- The cores' clocks have to agree, as they do if Linux uses them for its own. If a trace has only a few thousand events, its times may be 1% off.
- Two runs at once need two copies, with different paths.
