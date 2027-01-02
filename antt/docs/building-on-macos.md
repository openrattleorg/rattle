# Building AnTT on macOS

AnTT, the proof checker, builds and runs on Apple silicon Macs. The full Rattle compiler does not: it targets x86-64 Linux only. So on a Mac you can work on AnTT, its standard library, proofs, the language server and the docs.

## Steps

1. Install [rustup](https://rustup.rs). The first `cargo` run installs the pinned nightly from `antt/rust-toolchain.toml` for you.
2. Build:

   ```sh
   cd antt
   cargo build --release -p antt -p antt-core
   ```

3. Check the standard library to confirm it works:

   ```sh
   target/release/antt check lib
   ```

   The command should exit with status 0 (`echo $?` right after it shows the status), and the last line should say `0 not` with nothing about errors or limits. The line also counts the modules and declarations, which grow with the library.

4. Try the primer's worked files:

   ```sh
   cd docs/primer && ../../target/release/antt check src
   ```

   `src/Holes.antt` reports errors on purpose, because it shows how holes look. Everything else is admitted.

## What we measured

| | |
|---|---|
| Machine | Apple M5 Ultra, macOS 27.3 |
| Toolchain | rustc 1.99.0-nightly (2026-08-14), as pinned |
| Release build | 8 min 21 s with `-j 6`, 652 MB in `target/` |
| `antt check lib` | 0.5 s, 2178 declarations admitted |

## The cache

AnTT keeps a cache of what it has checked, keyed by which build of `antt` wrote it. On macOS it tells builds apart by the UUID that Apple's linker writes into the executable (`LC_UUID`), read from the running image, so a second `antt check lib` loads every module from the cache. `antt report lib` shows the build as `src-<hash>.bid-<uuid>`, and the UUID matches `dwarfdump --uuid target/release/antt`. A binary linked with `-no_uuid` has none, and then runs without the cache; verdicts are the same either way. [macos-build-id.md](macos-build-id.md) argues why this key is sound.

## The full gate

The full gate, `./devloop.sh --landing`, also runs on a Mac. It needs bash 4 or newer, since macOS ships bash 3.2, and Python 3.13. It takes long, and CI runs it on every pull request, so you can also run `cargo test` for the crates you changed and let CI run the rest. The tests that need `/dev/full`, `ulimit -v` or signal 40 are left out on macOS, which lacks them.

## Linux on a Mac

For the Rattle compiler, or for the full gate as CI runs it, run Linux in a VM. With [Colima](https://github.com/abiosoft/colima), one ARM VM with Rosetta runs both ARM64 and x86-64 Linux containers:

```sh
colima start rattle-linux --arch aarch64 --vm-type vz --vz-rosetta \
  --cpu 6 --memory 16 --mount "$PWD/..:w"
docker run --rm -it -v "$PWD/..:/w" -w /w/antt rust bash            # ARM64, native speed
docker run --rm -it --platform linux/amd64 -v "$PWD/..:/w" rust bash  # x86-64, through Rosetta
```

Run these from `antt/`. Give the VM what your Mac can spare: the full gate wants more than 16 GB.

## Getting help

Open an issue with your macOS version, chip and the last 20 lines of the build output.
