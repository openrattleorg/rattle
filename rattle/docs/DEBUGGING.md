# Debugging a Rattle program with gdb

`rattle build --unproved -g` (or `--debug-info`) writes DWARF 5 line tables and unwind tables into the executable. gdb, lldb, `addr2line` and `perf` read them. This page says what that gives you today, and what is still missing.

**You can't step through a function yet: `next` and `step` inside a body are not supported, and no line inside a body can hold a breakpoint.** There is one row for each function, at its first instruction.

## What works

- A breakpoint on a function (`break app::square`) or on the line of its `fn` (`break app.rt:92`). gdb wants the full name, `crate::name`: `break square` finds nothing.
- A backtrace that names each function with its file and ends at `_start`. **The line that it shows is the line of the `fn`, not of the call.**
- `finish`, which returns to the caller.

## Levels

`-g` with no level builds with the baseline generator and says so:

```text
note: -g builds with the baseline generator, so that a debugger can unwind
```

Only a function that begins as the baseline generator begins one gets an unwind entry. At `-O3` or with `--fuel` you get line tables, but optimized and inlined code gets no entry, and the build says `note: at this level some code has no unwind tables, so a backtrace may stop early`. A wrong entry would give a wrong backtrace, so there is none at all. (`--fuel 0` inlines nothing in the crate, whose functions then have entries.) A `-g` build is for debugging: ship the build without `-g`.

## What does not work yet

- `next` and `step` inside a body, and a breakpoint on a line inside a body: gdb finds no code for it, or puts it at the next function below.
- Names and values of arguments and locals: the tables have the types that each function takes and gives, but no variable, so `info locals` and `print x` have nothing to show.
- A crate that is given already built (the standard library of a package) has no positions. Crates compiled from source in the same `build` do.
- An inlined function shows under its caller. With `--baseline` nothing is inlined.
- `--incremental`, `--watch`, `--image` and Windows refuse `-g`, and so does a proved build.

## A session

Copied from a run of `gdb.sh` with the gdb of Ubuntu 24.04 on x86-64, on `rattle/tests/debug_info/app.rt`. Line 15 is `fn bump`, line 92 `fn square`, line 102 `fn main`, and line 106 is `counter.bump(i);` inside `main`.

```console
$ rattle build --unproved -g --crate-name app --output app core=std/core.rti app=app.rt,core
note: -g builds with the baseline generator, so that a debugger can unwind
note: this build checks no proof, so no theorem covers it
$ gdb -q -batch -nx -ex 'break app::square' -ex run -ex bt -ex finish -ex finish \
      -ex 'info line app.rt:106' -ex 'break app.rt:106' ./app
Breakpoint 1 at 0x6210: file app.rt, line 92.

Breakpoint 1, app::square () at app.rt:92
92	fn square(x: u64) -> u64 {
#0  app::square () at app.rt:92
#1  0x00007fffe7e05e0f in app::impl-Counter::bump () at app.rt:15
#2  0x00007fffe7e065fe in app::main () at app.rt:102
#3  0x00007fffe7e0722e in _start ()
0x00007fffe7e05e0f in app::impl-Counter::bump () at app.rt:15
15	    fn bump(&mut self, value: u64) {
Value returned is $1 = 0
0x00007fffe7e065fe in app::main () at app.rt:102
102	fn main() -> u8 {
Line number 106 is out of range for "app.rt".
No line 106 in file "app.rt".
Make breakpoint pending on future shared library load? (y or [n]) [answered N; input not from terminal]
```

`main` calls `bump` on line 106, and `bump` calls `square` on line 16. The backtrace says 102 and 15: the lines of their `fn`s. `finish` shows what `square` gave, since the tables say which types a function takes and gives.

## Without `-g`

Nothing that is loaded changes, with `-g` or without it, for the same level (`rattle/tests/debug_info/lines.sh`). Every executable has a fourth empty section header, so the ELF header counts 20 sections and the file is 64 bytes longer than before.

## Checking

`rattle/tests/debug_info/gdb.sh` drives gdb over `app.rt` and checks what this page says. `gdb_planted.sh` first runs the check on an intact program, then renames `.debug_frame` and requires the backtrace to lose a caller. Both need gdb, so they are `manual` for Bazel; the program tests on GitHub (`rattle-programs.yml`) install it and run them.

## VS Code

`lsp/editor/package.json` of [openrattleorg/stack](https://github.com/openrattleorg/stack) lets you set breakpoints in `.rt` files. Set them on the line of a `fn`. Copy `lsp/editor/launch.example.json` to `.vscode/launch.json`; it uses the C/C++ extension's `cppdbg` with gdb. It has not been run inside VS Code.
