# Libraries for programs with no verdict

These crates stand for packages of others that `antt/` uses, so that it can be built with Rattle (#2077). Nothing here is proved, and a program that uses one can only be built with `--unproved`.

- `libc` has the names of the C library that `antt/` calls, over Linux's system calls. No C library is linked. It is for x86-64 only.
- `num_bigint` has the natural numbers of num-bigint, `BigUint`. Its files are in [`third_party/num-bigint`](../third_party/num-bigint).
- `serde_json` reads and writes JSON with the names of the crate serde_json. It is written for this repository and has no derive.
- `mimalloc` has the name `MiMalloc` for the library's own heap.
- `linux_calls` declares those system calls. The compiler lets only the library's own crates and one of this name do that.

`linux_calls` is named in `--library-crates`. [`tests/unproved/libc.sh`](../../tests/unproved/libc.sh) builds and runs `libc`, and [`num_bigint.sh`](../../tests/unproved/num_bigint.sh) has Python check what `num_bigint` computes, in a program whose allocator is `MiMalloc`. [`serde_json.sh`](../../tests/unproved/serde_json.sh) has Python compare what `serde_json` reads and writes.
