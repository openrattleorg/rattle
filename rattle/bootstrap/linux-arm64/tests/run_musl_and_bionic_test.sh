#!/usr/bin/env bash
# Copyright 2026 Anthropic PBC
# SPDX-License-Identifier: Apache-2.0
#
# End-to-end verification of `--dynamic-linker <path>` on `--target aarch64-linux`:
#   1. Alpine Linux (`alpine:3.21` musl) live execution of full `dyn_suite` (baseline & -O3)
#      + conditional AnTT verdict (`verdict_dyn`, -O3) + ARMv8.0-A zero-LSE check.
#   2. Android Bionic (`/system/bin/linker64`) ELF64 structure check:
#      PT_INTERP = /system/bin/linker64, DT_NEEDED = libc.so + libm.so (no libc.so.6),
#      __libc_init dynamic symbol (no __libc_start_main), NT_GNU_BUILD_ID, LSE=0.
#   3. Negative CLI checks (rejects --dynamic-linker on arm64-macos / x86_64-linux / empty path).

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
REPO_DIR="$(cd "$SCRIPT_DIR/../../../.." && pwd)"
RATTLE="${RATTLE:-$REPO_DIR/build/rattle}"
LIB="$REPO_DIR/rattle/library"
DYN_TESTS="$REPO_DIR/rattle/bootstrap/macos/tests/linux_arm64_dynamic"
ALPINE_IMAGE="${ALPINE_IMAGE:-alpine:3.21@sha256:bc21487101ae47172509130ee1092cc273a831968d64b617776d1f69c81e42ab}"
DEBIAN_IMAGE="${DEBIAN_IMAGE:-rust:1-slim@sha256:bdf548b9314415469f081d13981d641e7720fb716ca288af2006993cdf8fd819}"

if [ ! -x "$RATTLE" ]; then
  echo "error: compiler not found at $RATTLE (set RATTLE=/path/to/rattle)" >&2
  exit 1
fi

TMP_DIR="$(mktemp -d "${TMPDIR:-/tmp}/rattle-dynlink-XXXXXX")"
trap 'rm -rf "$TMP_DIR"' EXIT

STD_ARGS=(
  --library-crates core,os,access,heap,global,alloc,std
  "core=$LIB/core/src/lib.rt"
  "os=$LIB/os/src/lib.rt,core"
  "global=$LIB/global/src/lib.rt,core"
  "access=$LIB/access/src/lib.rt,core,os"
  "alloc=$LIB/alloc/src/lib.rt,core,global"
  "heap=$LIB/heap/src/lib.rt,core,os,access,alloc"
  "std=$LIB/std/src/lib.rt,core,os,access,heap,global,alloc"
)

echo "=== 1. Negative CLI validation for --dynamic-linker ==="
if "$RATTLE" build --unproved --target arm64-macos --dynamic-linker /lib/ld-musl-aarch64.so.1 \
  --crate-name hello --output "$TMP_DIR/bad_mac" "${STD_ARGS[@]}" \
  "hello=$REPO_DIR/rattle/tests/programs/hello/src/main.rt,core,os,std" >/dev/null 2>&1; then
  echo "FAIL: --dynamic-linker accepted on arm64-macos" >&2
  exit 1
fi
if "$RATTLE" build --unproved --target x86_64-linux --dynamic-linker /lib/ld-musl-aarch64.so.1 \
  --crate-name hello --output "$TMP_DIR/bad_x64" "${STD_ARGS[@]}" \
  "hello=$REPO_DIR/rattle/tests/programs/hello/src/main.rt,core,os,std" >/dev/null 2>&1; then
  echo "FAIL: --dynamic-linker accepted on x86_64-linux" >&2
  exit 1
fi
if "$RATTLE" build --unproved --target aarch64-linux --dynamic-linker "" \
  --crate-name hello --output "$TMP_DIR/bad_empty" "${STD_ARGS[@]}" \
  "hello=$REPO_DIR/rattle/tests/programs/hello/src/main.rt,core,os,std" >/dev/null 2>&1; then
  echo "FAIL: empty --dynamic-linker accepted on aarch64-linux" >&2
  exit 1
fi
echo "[PASS] --dynamic-linker rejected on non-aarch64-linux targets and empty path"

echo "=== 2. Build musl libdyn_test.so + musl dyn_suite (baseline & -O3) ==="
docker run --rm --platform linux/arm64 \
  -v "$DYN_TESTS:/src:ro" -v "$TMP_DIR:/out" "$ALPINE_IMAGE" \
  sh -eu -c '
    apk add --no-cache gcc musl-dev >/dev/null
    gcc -shared -fPIC -O2 -Wall -Wextra -o /out/libdyn_test.so /src/libdyn_test.c
  '

"$RATTLE" build --unproved --target aarch64-linux \
  --dynamic-linker /lib/ld-musl-aarch64.so.1 \
  --crate-name dyn_suite --image '$ORIGIN/libdyn_test.so' \
  --output "$TMP_DIR/dyn_suite_musl" --threads 8 \
  "${STD_ARGS[@]}" \
  "dyn_suite=$DYN_TESTS/src/main.rt,core,os,std"

"$RATTLE" build --unproved --target aarch64-linux -O3 --whole-program --no-fallback \
  --dynamic-linker /lib/ld-musl-aarch64.so.1 \
  --crate-name dyn_suite --image '$ORIGIN/libdyn_test.so' \
  --output "$TMP_DIR/dyn_suite_musl_o3" --threads 8 \
  "${STD_ARGS[@]}" \
  "dyn_suite=$DYN_TESTS/src/main.rt,core,os,std"

echo "=== 3. Execute musl dyn_suite (baseline & -O3) live inside $ALPINE_IMAGE ==="
docker run --rm --platform linux/arm64 -v "$TMP_DIR:/t:ro" "$ALPINE_IMAGE" sh -eu -c '
  apk add --no-cache binutils >/dev/null
  for bin in /t/dyn_suite_musl /t/dyn_suite_musl_o3; do
    readelf -lW "$bin" | grep -q "/lib/ld-musl-aarch64.so.1"
    readelf -d "$bin" | grep -q "libc.musl-aarch64.so.1"
    ! readelf -d "$bin" | grep -q "libc.so.6"
    readelf -n "$bin" | grep -q "NT_GNU_BUILD_ID"
    RATTLE_DYN_ENV=dynamic_ok "$bin" dynarg
    TEXT_RANGE=$(readelf -lW "$bin" | awk "/LOAD.*R E/ {print \$2, \$5}")
    set -- $TEXT_RANGE
    OFF=$1; LEN=$2
    STOP=$(printf 0x%x $((OFF + LEN)))
    LSE=$(objdump -D -b binary -m aarch64 --start-address="$OFF" --stop-address="$STOP" "$bin" | grep -Eic "[[:space:]](cas|ldadd|swp|ldset|ldclr|ldeor|stadd|stset|stclr|steor)[abhl]*[[:space:]]" || true)
    LLSC=$(objdump -D -b binary -m aarch64 --start-address="$OFF" --stop-address="$STOP" "$bin" | grep -Eic "[[:space:]](ldaxr|stlxr)[bh]?[[:space:]]" || true)
    echo "$bin (musl) .text: LSE=$LSE LLSC=$LLSC"
    test "$LSE" -eq 0 && test "$LLSC" -gt 0
  done
'

echo "=== 3b. Conditional AnTT verdict (verdict_dyn) with musl --dynamic-linker ==="
# Ensure checked AnTT logic cache is ready and build a minimal core crate providing Option lang item
python3 -B - "$RATTLE" "$REPO_DIR" "$TMP_DIR" "$DYN_TESTS" <<'PY'
import subprocess, sys
from pathlib import Path

rattle = Path(sys.argv[1]).resolve()
repo_dir = Path(sys.argv[2]).resolve()
tmp_dir = Path(sys.argv[3]).resolve()
dyn_tests = Path(sys.argv[4]).resolve()
rattle_dir = repo_dir / "rattle"
sys.path.insert(0, str(rattle_dir / "bootstrap/macos"))
import prove_macos as pm

logic_cache = repo_dir / "build/logic-cache"
hashes_file, checked_dir, libs = pm.ensure_checked_logic(rattle, logic_cache, 8)
logic_args = [
    "--checked-logic", str(checked_dir),
    "--logic-hashes", str(hashes_file),
    "--threads", "8",
]
for name, src_dir in libs:
    logic_args += ["--logic", f"{name}={src_dir}"]

mini_core = tmp_dir / "mini_core.rt"
mini_core.write_text(
    '#![targets("x86_64-linux")]\n'
    '#![total]\n'
    '#[lang = "prelude"] pub mod prelude {}\n'
    '#[lang = "option"] pub enum Option<T> { None, Some(T) }\n',
    encoding="utf-8",
)
core_rti = tmp_dir / "core.rti"
core_contracts = tmp_dir / "core.contracts"
core_thm = tmp_dir / "core.theorem"
subprocess.run(
    [str(rattle), "interface", "--library-crates", "core", "--crate-name", "core",
     "--output", str(core_rti), str(mini_core)],
    cwd=rattle_dir, check=True,
)
subprocess.run(
    [str(rattle), "contracts", "--library-crates", "core", "--crate-name", "core",
     "--output", str(core_contracts), *logic_args, "--untracked", str(mini_core)],
    cwd=rattle_dir, check=True,
)
subprocess.run(
    [str(rattle), "theorem", "--library-crates", "core", "--crate-name", "core",
     "--contracts", str(core_contracts),
     "--output", str(core_thm), *logic_args, "--untracked", str(mini_core)],
    cwd=rattle_dir, check=True,
)
vd_thm = tmp_dir / "verdict_dyn.theorem"
subprocess.run(
    [str(rattle), "theorem", "--library-crates", "core", "--crate-name", "verdict_dyn",
     "--interface", str(core_rti), "--contracts", str(core_contracts),
     "--output", str(vd_thm),
     "--antt", f"Lib.antt={dyn_tests / 'verdict_proofs.antt'}",
     *logic_args, "--untracked", str(dyn_tests / "verdict_dyn.rt")],
    cwd=rattle_dir, check=True,
)
subprocess.run(
    [str(rattle), "verdict", "--crate-name", "verdict_dyn", "--target", "aarch64-linux",
     "--image", "$ORIGIN/libdyn_test.so",
     "--dynamic-linker", "/lib/ld-musl-aarch64.so.1",
     "--axiom", "verdict_dyn::*",
     "--output", str(tmp_dir / "verdict_dyn_musl"),
     *logic_args, str(core_thm), str(vd_thm)],
    cwd=rattle_dir, check=True,
)
PY

docker run --rm --platform linux/arm64 -v "$TMP_DIR:/t:ro" "$ALPINE_IMAGE" sh -eu -c '
  apk add --no-cache binutils >/dev/null
  bin=/t/verdict_dyn_musl
  readelf -lW "$bin" | grep -q "/lib/ld-musl-aarch64.so.1"
  readelf -d "$bin" | grep -q "libc.musl-aarch64.so.1"
  ! readelf -d "$bin" | grep -q "libc.so.6"
  readelf -n "$bin" | grep -q "NT_GNU_BUILD_ID"
  set +e
  "$bin"
  RC=$?
  set -e
  echo "verdict_dyn_musl exit=$RC (expected 42)"
  test "$RC" -eq 42
  TEXT_RANGE=$(readelf -lW "$bin" | awk "/LOAD.*R E/ {print \$2, \$5}")
  set -- $TEXT_RANGE
  OFF=$1; LEN=$2
  STOP=$(printf 0x%x $((OFF + LEN)))
  LSE=$(objdump -D -b binary -m aarch64 --start-address="$OFF" --stop-address="$STOP" "$bin" | grep -Eic "[[:space:]](cas|ldadd|swp|ldset|ldclr|ldeor|stadd|stset|stclr|steor)[abhl]*[[:space:]]" || true)
  echo "$bin (musl verdict) .text: LSE=$LSE"
  test "$LSE" -eq 0
'

echo "=== 4. Build & inspect Android Bionic (/system/bin/linker64) dynamic-PIE ELF ==="
"$RATTLE" build --unproved --target aarch64-linux \
  --dynamic-linker /system/bin/linker64 \
  --crate-name dyn_suite --image '$ORIGIN/libdyn_test.so' \
  --output "$TMP_DIR/dyn_suite_bionic" --threads 8 \
  "${STD_ARGS[@]}" \
  "dyn_suite=$DYN_TESTS/src/main.rt,core,os,std"

docker run --rm --platform linux/arm64 -v "$TMP_DIR:/t:ro" "$DEBIAN_IMAGE" sh -eu -c '
  bin=/t/dyn_suite_bionic
  readelf -lW "$bin" | grep -q "/system/bin/linker64"
  readelf -d "$bin" | grep -q "Shared library: \[libc.so\]"
  readelf -d "$bin" | grep -q "Shared library: \[libm.so\]"
  ! readelf -d "$bin" | grep -q "libc.so.6"
  readelf -D -rW "$bin" | grep -q " __libc_init + 0"
  ! readelf -D -rW "$bin" | grep -q "__libc_start_main"
  readelf -n "$bin" | grep -q "NT_GNU_BUILD_ID"
  TEXT_RANGE=$(readelf -lW "$bin" | awk "/LOAD.*R E/ {print \$2, \$5}")
  set -- $TEXT_RANGE
  OFF=$1; LEN=$2
  STOP=$(printf 0x%x $((OFF + LEN)))
  LSE=$(objdump -D -b binary -m aarch64 --start-address="$OFF" --stop-address="$STOP" "$bin" | grep -Eic "[[:space:]](cas|ldadd|swp|ldset|ldclr|ldeor|stadd|stset|stclr|steor)[abhl]*[[:space:]]" || true)
  LLSC=$(objdump -D -b binary -m aarch64 --start-address="$OFF" --stop-address="$STOP" "$bin" | grep -Eic "[[:space:]](ldaxr|stlxr)[bh]?[[:space:]]" || true)
  echo "$bin (Android Bionic) .text: LSE=$LSE LLSC=$LLSC"
  test "$LSE" -eq 0 && test "$LLSC" -gt 0
'

echo "ALL MUSL + ANDROID BIONIC --dynamic-linker CHECKS PASSED!"
