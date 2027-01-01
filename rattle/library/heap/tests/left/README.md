# left

How much slower it is to free the blocks that an ended thread left than to free a heap's own. It measures the
first line of the measurements in [the heap's README](../../README.md): dropping their blocks in no order, which
it records as up to 2.3 times the time of a heap's own pages.

One program does the same work twice. It makes 2,000 blocks of 448 bytes in a heap, and frees them in an order
that a seed sets, so that two frees in a row are almost never in the same page. The phases differ in whose pages
hold the blocks:

| Phase | Who made the blocks | Whose pages they are |
|---|---|---|
| `0` | this thread | this thread's own |
| `1` | a thread that then ended | the segments that thread left, which no heap has |

Everything else is the same: the same size, the same count, the same permutation, the same bytes allocated (which
the program prints, and `output.txt` records), and the same first write of each block, so that both phases free
pages that the host has already given. So the two times have the same allocation work and the same memory
touched, and the ratio is about the frees.

```sh
cd rattle
bazel build //library/heap/tests/left:left
bash library/heap/tests/left/bench.sh bazel-bin/library/heap/tests/left/left 15
```

`bench.sh` prints the median of 15 runs of each phase, their ratio, and the machine, the commit and the command.
A pull request quotes it: the number before the change, the number
after, and the machine they came from. `runs`, `size` and `count` can be given as the second, third and
fourth arguments.

## Measured

28 December 2026, x86-64 desktop, 6 cores / 12 threads, 16 GB, Windows 11. The library and the compiler of
0.1.0-preview.4 (commit `9e5782279`) at `-O3`, not those of `main`, with the program of this folder. Median of 15 runs:
`bash bench.sh left.exe 15 SIZE COUNT`.

| Size | Blocks | Own pages | Ended thread's pages | Ratio |
|---|---|---|---|---|
| 448 bytes | 2,000 | 6.6 µs | 39.4 µs | 6.0 |
| 64 bytes | 20,000 | 102 µs | 494 µs | 4.9 |
| 4,096 bytes | 2,000 | 208 µs | 431 µs | 2.1 |

These are more than the 2.3 that the heap's README records, which is from another system. A run on Linux with the
library of `main` is still to be made.

What to say when the number is quoted:

- Both phases keep what a thread holds for reuse: up to 8 blocks of a size, and up to 64 small neighbors in a row
  before a page's list is written. With 2,000 blocks of one size the first is 8 frees of the 2,000; the second
  happens only when two frees in a row land in the same page, which a random order makes rare.
- An empty page is given back inside the timed loop, as it is when a program drops its last block of a size, and
  the last page of a small segment unmaps it. That is work on the blocks too, and it is in both times.
- Neither phase replaces the blocks it frees.
- The first phase runs in the main thread, whose heap is never dropped; the second runs in a thread that made one
  block of its own before the other thread ended, so that both free through the path of a thread with a heap.

The tests are `input.txt` with `output.txt`, which run phase 0, and `ended_input.txt` with the same `output.txt`,
which run phase 1. Both print the bytes they allocated and no time, so that the output is the same twice.
