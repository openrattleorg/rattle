# `std::process::Command` on Windows

`src/main.rt` starts itself as its own child (`--echo`, `--exit`, `--fill`, ...), so that what each child received is seen exactly:

- arguments with quotes, spaces, `%`, `^`, `&`, `|`, trailing backslashes, an empty one, a newline and Unicode;
- a zero byte, a missing program, a directory, a file that is no program, a folder that is not there;
- exit codes (0, 3, 255, 256, -1, 1000), the environment (set, removed, cleared, Unicode) and the current folder;
- a variable and a folder of `PATH` with a lone surrogate, which is not valid UTF-16: the child gets the variable as it is, and a program in the folder is found;
- folders and programs with a name that Windows refuses, and a program name that begins with a drive (`C:tool`);
- the three streams, and a megabyte on each of two pipes read without a deadlock;
- `try_wait`, `kill` and `wait`;
- `.bat` and `.cmd` files: Rust passes an argument on to them only if it can quote it, and refuses the others with `InvalidInput`;
- which script runs: a relative name with another folder for the child, a path from `canonicalize`, and folders and script names with `^`, `&`, `%` and `!`;
- a program that is looked up: Rust does not look in the current folder for a name with no folder, and neither must we;
- the list of arguments that Rust's own tests keep for the quoting;
- a child that outlives its parent, and 200 starts in a row (with pipes, a dropped child and a program that is not there) after which the program has as many handles open as before.

`expected.txt` is what Rust's own `std` printed for the same source (rustc 1.99.0-nightly, Windows Server 2025). Run it with an unpacked
Windows package:

    powershell -NoProfile -ExecutionPolicy Bypass -File check.ps1 -Package DIR

It ends with `command: N of M lines as Rust prints them`, and the same for `lists`. A package whose `std` cannot start a program yet fails to build it or prints
`Unsupported` lines.

`lists/main.rt` gives random argument lists to a program (1000) and to a `.cmd` file (690, and 22 written by hand to make `cmd.exe` run
something). They come from fixed seeds. For the program it prints only the lists that did not arrive as they were, for the script every
list, and at the end how many commands an argument could run, which has to be 0. `lists/expected.txt` is from rustc 1.98.1 on
Windows 11. The child is the same program, so a mistake in how `std` writes a command line that its own `std::env::args` undoes would
not show here.
