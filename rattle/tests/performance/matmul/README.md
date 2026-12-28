# Matrix product with overflow checks

Issue #108 is a loop that the Rust dialect's overflow checks keep scalar. This folder times it.

```rust
for j in 0..n {
    c[i * n + j] += x * b[k * n + j];
}
```

| File | What it is |
|---|---|
| `src/main.rt` | The program, in the dialect, built proved at O3 by `BUILD.bazel` |
| `c/checked.c` | The checked loop in C: scalar, and two wide versions written by hand that stop where the scalar loop would |
| `run.sh` | Runs each program a few times at each size, and prints the medians and the checksums |
| `check.sh`, `expected.txt` | The test: what the program prints at N = 20, times left out |

`matmul checked N` runs the loop above, and `matmul wrapping N` the same with `wrapping_add` and `wrapping_mul`. Both print the same checksum for each `N`, and so does the C copy. `matmul add N` and `matmul multiply N` change two items so that the checked loop panics at item 13 of a row, with `attempt to add with overflow` or `attempt to multiply with overflow`. `bazel test //tests/performance/matmul:matmul_test` checks those outputs at N = 20, so a change that makes this loop wide has to keep them.

## Running it

From `rattle/`, with the compiler in `build/rattle`:

```sh
bazel build //tests/performance/matmul
gcc -O2 -march=x86-64-v3 -fno-tree-vectorize tests/performance/matmul/c/checked.c -o /tmp/c-checked
tests/performance/matmul/run.sh \
  "rattle checked=bazel-bin/tests/performance/matmul/matmul checked" \
  "rattle wrapping=bazel-bin/tests/performance/matmul/matmul wrapping" \
  "C wide=/tmp/c-checked bounds"
```

`PROCESSES`, `REPEATS` and `SIZES` change how many processes run, how many timed runs each makes after a warm-up, and the sizes.

## What it shows

On `main` at 466ee9037, on a Ryzen 9 7950X3D shared with other work (a load of 17 to 20 on 32 threads), the medians in milliseconds were:

| n | Rattle checked | Rattle wrapping | rustc, default release | rustc, `overflow-checks=on` | rustc, x86-64-v3 | rustc, x86-64-v3, `overflow-checks=on` |
|--:|--:|--:|--:|--:|--:|--:|
| 256 | 7.88 | 0.82 | 2.44 | 13.13 | 1.22 | 13.35 |
| 512 | 63.6 | 5.62 | 17.7 | 106.5 | 8.33 | 106.7 |
| 1024 | 518 | 48.9 | 145 | 915 | 68.6 | 876 |

Versioning has already moved the index checks out of Rattle's checked loop. Each turn is `mov`, `imul`, `jo`, `add`, `jo`, `mov`, `inc`, `cmp`, `jb`. rustc's checked loop has the same shape, with an index check still inside. The wrapping loop runs 8 turns at a time in AVX2, unrolled four times.

The vectorizer leaves the checked loop scalar, and no proof could let it do otherwise. A wide turn would load items that the scalar loop never reaches when it panics first, and in Mid's memory those bytes may be unmapped. `compiler/backend/codegen/optimizing/passes/vector/README.md` says why, and the RFC on readable bytes ([#1114](https://github.com/openrattleorg/rattle/pull/1114)) proposes what would allow it. `c/checked.c` estimates the gain. At a load of 15 to 21, its scalar loop took 7.79, 67.1 and 494 ms, and its wide loops 3.26, 27.0 and 207 ms (checks in lanes of 64 bits) and 1.65, 14.2 and 101 ms (lanes of 32 bits).

The machine is shared, so the times move with its load. Runs at a load of 30 took up to twice as long for the scalar loops. Compare rows from one run.
