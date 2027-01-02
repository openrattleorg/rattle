# Native ARM64 Linux (`aarch64-linux`) Bootstrap & Self-Host

One-command driver for building and self-hosting the full 210-crate `rattle` compiler + embedded `libantt_facade.so` prover natively on ARM64 Linux (Raspberry Pi 4/5, AWS Graviton, Arch Linux ARM, Debian/Ubuntu, or `linux/arm64` Docker).

## Quickstart

### 1. Native 2-stage fixed-point self-host on ARM64 Linux (or in `linux/arm64` Docker)

```bash
python3 rattle/bootstrap/linux-arm64/build_rattle_linux.py self-host \
  --compiler build/linux-rattle/rattle \
  --so build/linux-rattle/libantt_facade.so \
  --out-dir build/linux-rattle-verified \
  -j 8
```

To rebuild `libantt_facade.so` from `antt/` + freshly generated `antt.shims` via Cargo, omit `--so` (add `--offline` if `~/.cargo/registry` is already populated):

```bash
python3 rattle/bootstrap/linux-arm64/build_rattle_linux.py self-host \
  --compiler build/linux-rattle/rattle \
  --offline \
  -j 8
```

### 2. Custom ELF dynamic linkers (`--dynamic-linker`)

By default, dynamic-PIE `aarch64-linux` binaries target glibc (`/lib/ld-linux-aarch64.so.1`, `DT_NEEDED` = `libc.so.6`, `libm.so.6`, `libpthread.so.0`, entry via `__libc_start_main`).

Pass `--dynamic-linker <path>` on `build`, `arm64-link`, or `verdict` to target other ARM64 Linux dynamic linkers:

| Target Environment | Flag | `DT_NEEDED` | Startup Entry |
|---|---|---|---|
| **glibc** (Debian, Ubuntu, Arch Linux ARM, Fedora) | *(default)* `/lib/ld-linux-aarch64.so.1` | `libc.so.6`, `libm.so.6`, `libpthread.so.0` | `__libc_start_main` |
| **Alpine / musl** | `--dynamic-linker /lib/ld-musl-aarch64.so.1` | `libc.musl-aarch64.so.1` | `__libc_start_main` |
| **Android Bionic** | `--dynamic-linker /system/bin/linker64` | `libc.so`, `libm.so` | `__libc_init` |

Run the end-to-end Alpine musl + Android Bionic ELF test suite:

```bash
./rattle/bootstrap/linux-arm64/tests/run_musl_and_bionic_test.sh
```
