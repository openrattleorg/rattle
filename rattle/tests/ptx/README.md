# Tests of `emit_ptx`

`emit_ptx` writes a crate's kernels as PTX for NVIDIA GPUs, and no theorem covers it. So these tests run what it writes on a GPU, and compare every result with one that was computed without it.

| Test | What it runs | What it compares with |
|---|---|---|
| `build_check.sh` | Nothing: it compiles the kernels, and checks that `emit_ptx` refuses the crates of `refused/`. It needs no GPU | |
| `run.py` | Each operation, for edge cases and random numbers (`kernels/`, `operations/`) | The same functions on the CPU, or Python |
| `programs.py` | Whole programs: SHA-256, the game of life, a bitonic sort, prefix sums and a matrix product (`programs/`) | Python |
| `random_kernels.py` | Random kernels, which mix loops, branches, casts, calls, arrays and structs | The same functions on the CPU, compiled with `--baseline`, which skips the MIR optimizer |
| `narrow.rt` | FP16 and BF16 conversions, arithmetic, comparisons, and native ops on `sm_80` or newer (`kernels/narrow.rt`) | Pure-CPU reference in `narrow_ref.rt` (`narrow_ref_test` checks fixed CPython golden vectors) |
| `driver_faults.py` | Two kernels that NVIDIA's own compiler gets wrong (`driver/`) | The right result |

## Find a kernel in Nsight Systems and CUDA-GDB

Saved bodies keep the kernel name but have no source positions. To put the file and line of each kernel declaration in PTX, pass the dependencies' bodies first, then `--from-source` and the options and source file you would give `rattle bodies` for the kernel crate. For example, in the output directory of `build_check.sh`, with `KERNELS` set to the absolute path of `kernels/lib.rt`:

```sh
emit_ptx --crate-name kernels --output lines.ptx operations.bodies core.bodies \
    --from-source --library-crates core --interface core.interface --codegen-interface core.codegen-interface \
    --interface operations.interface --codegen-interface operations.codegen-interface --lossy-casts kernels "$KERNELS"
```

The paths are visible in the PTX. The default build omits them. Source mode uses forward slashes for Windows paths. It rejects double quotes, control characters and literal backslashes in file names because the assembler cannot preserve them. The compiler gets the bodies and the source positions from the same session. With `--from-source`, it warns on standard error for each kernel it cannot trace to a file, such as a macro expansion, and omits that kernel’s line record.

On Linux with the [GPU host](https://github.com/openrattleorg/stack/blob/main/gpu/README.md) on `PATH`, try:

```sh
nsys profile --trace=cuda --sample=none --cpuctxsw=none -o kernels gpu lines.ptx 100003
nsys stats --report cuda_gpu_kern_sum kernels.nsys-rep
line=$(grep -n 'fn vector_add(' "$KERNELS" | cut -d: -f1)
cuda-gdb -ex 'set breakpoint pending on' -ex "break $KERNELS:$line" -ex run --args gpu lines.ptx 100003
```

The report lists `vector_add`. Once the driver loads the module the pending breakpoint can stop a GPU thread at the function name. Use `stepi` for the next device instruction and `continue` to finish. The compiler records the entry line only. It has no line for each statement in the optimized body.

## Running them

No CI job has a GPU, so run them yourself after a change to `compiler/backend/ptx`, to the MIR optimizer or to a kernel's front end. They need Linux (WSL works), an NVIDIA driver, Python 3.9 or newer, a stage 2 `rattle` and `emit_ptx`:

```sh
rattle/tests/ptx/gpu_check.sh RATTLE EMIT_PTX WORK
```

It ends with `every check passed` and the status 0. A fourth argument is the number of crates of random kernels, 40 to a crate. The default is 8; try some hundred after a larger change.

`gpu_check.sh` does not run `narrow`. On an `sm_80` or newer GPU, build `//tests/ptx:narrow` and run it as a separate step on the `WORK/build/narrow.ptx` written by `build_check.sh`:

```sh
bazel run //tests/ptx:narrow -- WORK/build/narrow.ptx
```

`programs.py PROGRAMS.ptx --time` also prints how long larger launches take, with their copies, to compare two versions of the compiler on one GPU. No time fails a test.

The GPU that runs them may also draw your screen, so a kernel with a wild address or an endless loop can freeze the machine. The tests plant faults only where neither can come of it, give up on a launch after a second, and launch nothing more after one that failed. Don't change PTX at random and launch it: that froze a machine while these tests were written.

## When a random kernel differs

The test prints the seed, the inputs and both results, and then looks for a smaller kernel that still differs, for about a minute. `random_kernels.py ... --seed N --crates 1` gives the same kernels again. Its files stay in `WORK/random`.

The generator writes only what is defined for every input, so a difference is a bug: of `emit_ptx`, the MIR optimizer, the CPU's code generator, NVIDIA's driver, or of the generator itself. A NaN counts as any other.

The driver compiles the PTX, with an optimizer of its own. If a kernel is right without that one, the line says so. Then read the PTX: if it is right too, the fault is NVIDIA's. Five of 16,000 kernels differed that way when this was written, with the driver 621.47 and an RTX 5070 Ti (`--seed 100000 --crates 400`), and none in another way. NVIDIA's `ptxas` 13.5 makes the same three mistakes:

- `x.abs() >= -1.0` is always true for it, though it is false for a NaN.
- `(x | 1) * (x | 1) & 1` is 0 for it, and not 1.
- Rounding the `f32` whose bits are 0 or 1 gives 0.0 or 1.0, though both round to 0. This one needs more code around it: `--seed 100335 --crates 1`.

`random_kernels.py ... --controls` plants faults of 16 kinds in the kernels that the GPU gets, one in each, and fails if one kind never shows. `gpu_check.sh` runs that too.

## What they don't check

- Races. Nothing looks for threads that write what others use, or for a barrier that not all of them reach.
- Atomic operations, shared memory and barriers in random kernels. Only `run.py` and `programs.py` have them.
- What `emit_ptx` refuses. The generator avoids three things that it refused when this was written: `checked_mul` and `overflowing_mul`, a reference to a constant (`x.cmp(&5)`), and a larger table of constants (one of 64 numbers). It also never writes anything that may panic, such as an `assert!` or an `unwrap`.
