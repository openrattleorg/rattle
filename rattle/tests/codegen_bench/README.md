# Codegen benchmarks

`bench.py` times the code that a Rattle compiler makes for five small programs, and compares two results. It says whether a change to the compiler made that code slower. It proves nothing: every program is built with `--unproved -O3`.

| Workload | One operation | What it watches |
|---|---|---|
| `router` | One path lookup among 12 routes | A large value returned by a function ([#95](https://github.com/openrattleorg/rattle/issues/95)) |
| `router_small` | The same lookup | The control for `router`: the same work, with the rare large part in an enum |
| `scalar` | One turn of an integer loop | Registers, shifts and branches |
| `matmul` | One multiply and add of a 48 × 48 matrix product | Slice indexing in nested loops |
| `zlib` | One byte, compressed and decompressed | A real library, `examples/zlib` |

## Run it

PACKAGE is a folder with `rattle`, the compiler, and `std/`, the built library.

```sh
python3 -B rattle/tests/codegen_bench/bench.py PACKAGE --compiler COMMIT --save new.json
python3 -B rattle/tests/codegen_bench/bench.py PACKAGE --baseline old.json
```

Name workloads at the end to run only those. Pass `--target` if the compiler's default is another system. The exit status is 0 if nothing is slower, 1 if a workload is, and 2 if there is no measurement.

## How a sample is taken

- Each sample is a process of its own. It runs the work once to warm up, then once under the clock.
- Each round runs every workload once, in a new order. The first round is thrown away, and 25 count.
- Every sample's checksum has to be right, so a wrong program is never timed as a fast one.
- The result is the median and the middle half of the samples, in nanoseconds per operation.

## When it is slower

A workload is slower if its median grew by more than the threshold (10%) and the middle halves of the two results are apart. A median that moved while the halves overlap is inconclusive: run it again with more `--samples`.

Results are compared only if the processor, the system and the flags are the same. Otherwise the table says that nothing is compared, and the exit status is 0.

## The baseline

There is no stored baseline yet. One needs a machine that later runs also use, and free runners change processors. Until then, time both compilers on one machine in one sitting, as the `codegen-bench` workflow does with its `base` input.

To store one for a machine, run `bench.py` with `--save` while nothing else runs, and name the compiler's commit with `--compiler`. To update it, do the same again in the pull request that changes the speed, and say there why the figures moved. Never update it only to turn a slower result green.

## Add a workload

Write a program that calls `timed::run`, and add it to `WORKLOADS` in `bench.py`. Its checksum has to depend on all of its work. Compute it another way too where you can, as `test_bench.py` does for `zlib`, and not only with the compiler under test.
