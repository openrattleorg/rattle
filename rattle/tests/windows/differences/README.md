# Where `std` on Windows answers otherwise than Rust's

On Windows Rattle's `std` gives the answers that it gives on Linux. Rust's gives Windows' own. `src/main.rt` asks both in 131 lines
about file names, files, renames, TCP, UDP, clocks and waiting:

- `expected.txt` is what it prints when Rattle built it;
- `rust.txt` is what it prints when rustc 1.97.1 did (edition 2024).

    diff rust.txt expected.txt

shows the lines that differ. [The page on Windows](../../../docs/windows.md#where-std-answers-otherwise-than-rusts) says what each of
them means for a program. When a change of `std` moves a line in `expected.txt`, change that page too.

Run it on a Windows machine with an unpacked Windows package. `-Rustc` is optional, and tells whether `rust.txt` still holds:

    powershell -NoProfile -ExecutionPolicy Bypass -File check.ps1 -Package DIR -Rustc rustc

It writes only into a new folder of the temporary folder and into `work`, and connects only to this machine. A line that has a time
in it says `in time`, or how many milliseconds it took.

`std::process::Command` has a test of its own, [`../command`](../command/README.md).
