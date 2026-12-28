# Programs to record

Four Rattle programs that use much of `std` on Windows, and one that calls Windows in ways that the model does not cover.

| Program | What it does |
|---|---|
| `files.rt` | Files, folders, links, locks and times |
| `network.rt` | TCP and UDP on the loopback address, and the name `localhost` |
| `process.rt` | Arguments, environment, folders, clocks, a pipe and standard input. It ends with 3 |
| `threads.rt` | Threads that start, wait, wake and use files at once |
| `wrong.rt` | One mistake for each argument, and `none` for none |

To build them, compile the seven crates of `rattle/library` and each program with `object --baseline --target x86_64-windows`, and link them with `link_windows` (`rattle/compiler/cli/link_windows`). `rattle/tests/windows/build.sh` shows the commands. Name each executable after its source, such as `files.exe`.

Then, on Windows, in the folder above:

    python run_programs.py ../lean/.lake/build/bin/win-trace.exe EXECUTABLES recorded/programs
