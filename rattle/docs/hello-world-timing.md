# Hello world in Rattle, timed against Rust

This note is the first time anyone in this fork built a Rattle program from a built compiler, ran it, and timed it next to the same program in Rust (issue #10). It says what was run, gives every number, and says what the numbers do not show. Read the [caveats](#caveats) before you quote a figure.

## Summary

- A Rattle hello world builds, runs and prints `Hello, world!` on x86-64 Linux, both with `rattle build --unproved` (no proofs) and through Bazel with its proofs (the default, and the only way to get a verdict).
- Compiling the program alone, with the standard library already built, takes about 9 ms without proofs. `rustc` takes about 44 ms, and `cargo build` about 113 ms from an empty target folder, on the same loaded machine.
- That is not the whole cost. Building the standard library's seven crates takes about 4.3 s without proofs (almost all of it Bazel's own start-up, see below) and about 105 s with every proof, on 6 jobs. Rust's standard library comes already built.
- The executable is 79 KB with no proofs and 98 KB with a verdict, linked statically. Rust's debug executable is 4.5 MB (337 KB stripped) and links `libc` and `libgcc_s`.
- The hello world runs in about 1.2 ms in Rattle and about 2.0 ms in Rust, with a spread large enough (load 20 on 32 threads) that only "the same order" is safe to say.
- Upstream's README says Rattle *aims* for debug builds about 10x faster than Rust. This note measured a tiny program and cannot confirm or deny it.

## The compiler is unverified

The compiler used is `rattle-163b03906`, SHA-256 `682959599ae40272a77bc2010ae7ebc8ed98d13584a0aed2c50a296424c87163`. It was produced by the fork's own bootstrap from source at commit `163b03906`, without the upstream seed, and its last two stages (`stage4`, `stage5`) are byte-identical. It is **unverified**: nobody has rechecked its backend proofs with AnTT alone (see [the bootstrap's recheck](../bootstrap/recheck/README.md)), so a program built with it is only as trustworthy as that binary. A first pass of this measurement used the compiler built from the upstream seed (`rattle-seeded-163b03906`, SHA-256 `90e8a727…89266`); it was thrown away when the bootstrapped one arrived, and no number below comes from it.

The libraries and the program were built on 21 December from a branch of this fork that holds `main` as of `0801d6935` (20 December) and [`examples/hello-world-timing/`](../examples/hello-world-timing/), in a checkout where `rattle/build/rattle` was that binary. `main` has moved since; the commands below are the same on a newer commit.

## Machine

| | |
|---|---|
| CPU | AMD Ryzen 9 7950X3D 16-Core Processor, 16 cores, 32 threads, governor `performance` |
| Memory | 62 GiB (60 GiB in `free -g`) |
| Kernel | Linux 7.0.0-48-generic (Ubuntu), x86-64 |
| Rust | `rustc 1.100.1 (20ddd0171 2026-11-25)`, LLVM 23.1.5, `cargo 1.100.1`, stable, host `x86_64-unknown-linux-gnu` |
| C toolchain | `cc` (Ubuntu 15.2.0-16ubuntu1), GNU ld 2.46 |
| Bazel | 9.3.1, `--batch`, under a `flock -o` lock shared with the other Bazel jobs on the machine |
| hyperfine | 1.19.0 |
| Date | 21 December 2026 |

The machine was **shared and busy**: other agents were building and proving at the same time. The one-minute load average read between 8 and 27 for the Rattle rows and between 16 and 25 for the Rust ones (each row of the raw files has its own). No number here comes from an idle machine.

## The programs

Both print one line. The Rust half was timed once, on the machine above. Its numbers stay here as a record; this repository no longer holds or builds it.

[`examples/hello-world-timing/rattle/src/main.rt`](../examples/hello-world-timing/rattle/src/main.rt), in the Rust dialect with no contract:

```rust
#![dialect(Rust)]

fn main() {
    println!("Hello, world!");
}
```

The Rust program that was timed:

```rust
fn main() {
    println!("Hello, world!");
}
```

Rattle's own `tests/programs/hello` (which writes through `std::io::stdout`) uses modules of `std` that have no proofs, so it gets no verdict. A `println!` in the Rust dialect does get one, which is why this note uses it. Because the dialect has no contract, the verdict only says the program is safe; it does not say what it prints.

## How to reproduce

Put the compiler at `rattle/build/rattle` (check its SHA-256), then, from the `rattle/` folder:

```sh
# Build the standard library's code with no proofs, then the program with no proofs.
bazel --batch build --output_groups=code //library/{core,os,access,heap,global,alloc,std}
build/rattle build --unproved --crate-name hello --output /tmp/hello-rattle \
    --library-crates core,os,access,heap,global,alloc,std \
    $(for c in core os access heap global alloc std; do echo $c=bazel-bin/library/$c/$c.rti; done) \
    hello=examples/hello-world-timing/rattle/src/main.rt,core,std
/tmp/hello-rattle

# Build and prove the program and the libraries under it; the executable is the verdict's.
bazel --batch build //examples/hello-world-timing/rattle
bazel-bin/examples/hello-world-timing/rattle/rattle
```

On this machine Bazel runs only under `flock -o …/bazel.lock bazel --batch …`, and the commands above were run that way. [`measure.sh`](../examples/hello-world-timing/measure.sh) does all of the measuring below, one scenario at a time:

```sh
examples/hello-world-timing/measure.sh SCENARIO 5   # scenarios are listed in the script
```

For each run it records the wall clock, the user and system CPU time and the largest process's memory (all from `getrusage`, in [`run_timed.py`](../examples/hello-world-timing/run_timed.py), because `/usr/bin/time` only shows hundredths of a second), and the peak memory of every process of that run together (the `memory.peak` of a transient `systemd-run --user --scope`). Rust was built with a plain `cc` and GNU ld, without the `sccache` wrapper and the mold linker that this machine's `~/.cargo/config.toml` sets, and with `CARGO_HOME` at an empty folder.

The raw numbers are in [`results/measurements-1.tsv`](../examples/hello-world-timing/results/measurements-1.tsv) and [`results/measurements-2.tsv`](../examples/hello-world-timing/results/measurements-2.tsv), one line per run: scenario, run, wall s, user s, sys s, largest process KiB, all processes together KiB, load average.

## Build times

Every row is five runs. "Largest process" is the biggest resident set of any single process of the run, and "all together" is the peak of the whole run's processes at once. The Rattle compiler's peak memory is on the "largest process" column of the rows that run only the compiler.

| What | Wall s, median (min–max) | User s | Sys s | Largest process MB | All together MB | Load |
|---|---|---|---|---|---|---|
| Rattle, program only, no proofs (`rattle build --unproved`), libraries built | 0.0094 (0.0087–0.0184) | 0.0053 | 0.0109 | 35 | 23 | 15.9 |
| Rattle, same with `-O3` | 0.0766 (0.0748–0.0852) | 0.0662 | 0.0701 | 94 | 86 | 15.2 |
| `rustc --edition 2024` (debug) | 0.0441 (0.0335–0.0517) | 0.0233 | 0.0298 | 84 | 37 | 25.2 |
| `rustc -C opt-level=3` | 0.0398 (0.0367–0.0417) | 0.0251 | 0.0321 | 85 | 36 | 25.2 |
| `cargo build`, empty target folder (cold) | 0.1133 (0.1109–0.2714) | 0.0348 | 0.0702 | 98 | 56 | 23.7 |
| `cargo build` after an edit (warm, incremental) | 0.0704 (0.0674–0.0974) | 0.0224 | 0.0327 | 75 | 55 | 23.7 |
| Rattle, seven library crates, no proofs, after `bazel clean` (cold) | 4.30 (4.27–4.35) | 30.9 | 1.97 | 766 | 1056 | 16.4–20.1 |
| Rattle through Bazel, proved, after `bazel clean` (cold: libraries and program) | 105.2 (103.3–112.2) | 1288 | 62.7 | 8807 | 20335 | 13.5–16.5 |
| Rattle through Bazel, proved, after an edit (warm) | 4.46 (4.34–4.51) | 32.3 | 3.49 | 767 | 1348 | 14.3–26.9 |
| Rattle through Bazel, proved, nothing changed | 4.40 (4.35–8.18) | 31.2 | 2.82 | 750 | 798 | 7.8–16.6 |

How to read these.

- **Cold and warm.** "Cold" for Rattle is `bazel clean` (no disk cache) and so also builds the library; "cold" for Rust is an empty target folder, and Rust's standard library is already built, so the two are not the same work. "Warm" for Rattle without proofs is the compile alone, since `rattle build` keeps no state between runs (its `--incremental` mode was not measured); "warm" for Rust is a one-line edit and `cargo build`.
- **Bazel's start-up is the floor of every Bazel row.** The three rows near 4.4 s are the same cost: `--batch` starts a new JVM, loads and analyses 8209 targets, and then finds almost everything cached. A rebuild after an edit (4.46 s) is within the noise of a rebuild with no edit (4.40 s). So the 4.3 s for the libraries without proofs is mostly Bazel, and the real cost of compiling them is not separated here.
- **The program's own proof.** A Bazel profile (`--profile`) of one edit-and-rebuild put the program's theorem step at 1.38 s, its tests' theorem at 0.27 s and its bodies step at 0.05 s, all in parallel with Bazel's other work. That is one run, not five, and it is the only figure here for the cost of proving the program alone.
- **Proving the library is the cost.** Cold, proved, the build takes about 1.8 minutes wall and 21 CPU-minutes on this machine with `--jobs=6`, and one process reaches 8.8 GB. The whole run reached 20 GB at once. The README asks for 16 GiB of memory to build, and 32 GiB to bootstrap.
- **Rattle's compiler memory.** The compiler peaks at 35 MB for the program alone, and 94 MB with `-O3`. Through Bazel, a single compiler process reaches 8.8 GB while proving the library, and 0.77 GB when only the program changed, which is the same as with nothing changed and so is Bazel's own JVM.

## The executables

| Executable | Size | Linking |
|---|---|---|
| Rattle, no proofs | 79,136 bytes | static PIE, no libc |
| Rattle, no proofs, `-O3` | 77,832 bytes | static PIE |
| Rattle, with a verdict (Bazel) | 98,024 bytes | static PIE |
| Rust debug (`rustc`, and the same from `cargo`) | 4,493,120 bytes (337,440 stripped) | dynamic: `libc.so.6`, `libgcc_s.so.1` |
| Rust `-C opt-level=3` | 4,492,320 bytes (337,200 stripped) | dynamic |

## Run time

`hyperfine -N --warmup 20 --runs 300` on the five executables, repeated five times (so 1500 timed runs of each). The table gives the median over the five of each repetition's mean, and the lowest and highest of those means. Load was 19.9 to 24.6.

| Executable | Mean ms, median of five (lowest–highest) |
|---|---|
| Rattle, no proofs | 1.21 (1.05–1.65) |
| Rattle, no proofs, `-O3` | 1.37 (1.15–1.55) |
| Rattle, with a verdict | 1.28 (1.26–1.44) |
| Rust debug | 1.99 (1.45–2.23) |
| Rust `-C opt-level=3` | 2.02 (1.57–2.18) |

The run is a process start and one `write`. Almost all of the 1 to 2 ms is `exec` and the dynamic loader (Rust) or its absence (Rattle), and a loaded machine moves it by a factor of two between repetitions.

## Caveats

- **Unverified compiler.** See [above](#the-compiler-is-unverified). The proofs in the proved rows were checked by this binary, which itself has not been checked.
- **A busy, shared machine.** Load was 8 to 27 on 32 threads throughout, and other jobs held the Bazel lock, which `measure.sh` waits for before it starts the clock. A quiet machine would give smaller and steadier numbers, and the order of the rows may move. The first cold library build after the machine's restart took 118 s, because it waited for the lock and for Bazel's first start-up; it was measured again with the lock taken outside the timer and is not in the tables.
- **The program is tiny.** `println!("Hello, world!")` tests process start-up and the compiler's fixed costs, not its speed on code. The README's "about 10x faster debug builds" is a claim about real programs, and this does not test it. Do not read 9 ms against 44 ms as a ratio for larger programs.
- **The comparison is not like for like.** Rattle's standard library is built (and, in the proved rows, proved) each time; Rust's is shipped prebuilt. Rattle has no `cargo`-style single command here, so the direct compile is compared with `rustc`, and the Bazel run with `cargo`.
- **Memory has two meanings** (largest process, all processes together), and for Bazel rows both include the Bazel JVM and 6 parallel jobs. They are not the compiler's own footprint except in the rows that run only `rattle build`.
- **Only Linux x86-64.** Not run on a Mac, in a VM or on any other machine.
- **No test.** This is a measurement and a script, not a test that fails when a number changes. The checklist row therefore stays open (see [the checklist](../../FUNCTIONALITY-CHECKLIST.yaml)).
- **Not done:** the issue's tutorial pull request, a comment on issue #10, `rattle build --incremental` and `--watch`, `tests/programs/hello` and `tests/programs/cat` through Bazel, and a second machine.
