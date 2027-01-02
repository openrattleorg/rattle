#!/usr/bin/env bash
# Copyright 2026 Anthropic PBC
# SPDX-License-Identifier: Apache-2.0
#
# End-to-end verification and benchmark of `--cpu armv8.0-a|armv8.1-lse`:
#   1. CLI negative checks (`--cpu armv8.1-lse --target x86_64-linux`, `--cpu bogus`)
#   2. Native `arm64-macos`: both `--cpu armv8.0-a` (LL/SC, LSE=0) and `--cpu armv8.1-lse` (LSE>0, default)
#      plus byte-for-byte identity of macOS default == `--cpu armv8.1-lse`
#   3. `aarch64-linux` Docker: default == `--cpu armv8.0-a` byte-for-byte (`LSE=0 LLSC>0`, Cortex-A53 QEMU 0 SIGILL)
#      vs `--cpu armv8.1-lse` (`LSE>0 LLSC=0`, emits `ldaddal`, `ldclral`, `ldsetal`, `ldeoral`, `swpal`, `casal`)
#   4. 8-thread contended `AtomicU64::fetch_add` (2,000,000 ops) benchmark on both macOS and Linux Docker

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
REPO_DIR="$(cd "$SCRIPT_DIR/../../../../.." && pwd)"
RATTLE="${RATTLE:-$REPO_DIR/build/rattle}"
LIB="$REPO_DIR/rattle/library"
IMAGE="${DOCKER_IMAGE:-rust:1-slim@sha256:bdf548b9314415469f081d13981d641e7720fb716ca288af2006993cdf8fd819}"

if [ ! -x "$RATTLE" ]; then
  echo "error: compiler not found at $RATTLE (set RATTLE=/path/to/rattle)" >&2
  exit 1
fi

TMP_DIR="$(mktemp -d "${TMPDIR:-/tmp}/rattle-arm64-lse-XXXXXX")"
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
  "cpu_lse_test=$SCRIPT_DIR/src/main.rt,core,os,std"
)
FETCHES_SRC="$REPO_DIR/rattle/compiler/backend/codegen/quick/tests/fetches/sample/src/main.rt"

echo "=== 1. CLI negative checks ==="
if "$RATTLE" build --unproved --target x86_64-linux --cpu armv8.1-lse \
    --crate-name cpu_lse_test --output "$TMP_DIR/bad_x64" "${STD_ARGS[@]}" >/dev/null 2>&1; then
  echo "FAIL: --cpu on x86_64-linux should have been rejected" >&2
  exit 1
fi
if "$RATTLE" build --unproved --target aarch64-linux --cpu bogus \
    --crate-name cpu_lse_test --output "$TMP_DIR/bad_cpu" "${STD_ARGS[@]}" >/dev/null 2>&1; then
  echo "FAIL: invalid --cpu value should have been rejected" >&2
  exit 1
fi
echo "  [PASS] CLI negative checks rejected --cpu on x86_64-linux and invalid --cpu"

echo "=== 2. Build macOS & Linux variants (default, armv8.0-a, armv8.1-lse) ==="
"$RATTLE" build --unproved --target arm64-macos --crate-name cpu_lse_test \
  --output "$TMP_DIR/mac_default" --threads 8 "${STD_ARGS[@]}"
"$RATTLE" build --unproved --target arm64-macos --cpu armv8.0-a --crate-name cpu_lse_test \
  --output "$TMP_DIR/mac_v80" --threads 8 "${STD_ARGS[@]}"
"$RATTLE" build --unproved --target arm64-macos --cpu armv8.1-lse --crate-name cpu_lse_test \
  --output "$TMP_DIR/mac_lse" --threads 8 "${STD_ARGS[@]}"

cmp "$TMP_DIR/mac_default" "$TMP_DIR/mac_lse"
echo "  [PASS] arm64-macos default == --cpu armv8.1-lse byte-for-byte"

"$RATTLE" build --unproved --target aarch64-linux --crate-name cpu_lse_test \
  --output "$TMP_DIR/lin_default" --threads 8 "${STD_ARGS[@]}"
"$RATTLE" build --unproved --target aarch64-linux --cpu armv8.0-a --crate-name cpu_lse_test \
  --output "$TMP_DIR/lin_v80" --threads 8 "${STD_ARGS[@]}"
"$RATTLE" build --unproved --target aarch64-linux --cpu armv8.1-lse --crate-name cpu_lse_test \
  --output "$TMP_DIR/lin_lse" --threads 8 "${STD_ARGS[@]}"

cmp "$TMP_DIR/lin_default" "$TMP_DIR/lin_v80"
echo "  [PASS] aarch64-linux default == --cpu armv8.0-a byte-for-byte"

# Build upstream bitwise fetch_{and,or,xor} intrinsic test (exercises ldclral/ldsetal/ldeoral across 8/16/32/64-bit)
"$RATTLE" build --unproved --target arm64-macos --cpu armv8.0-a --crate-name core \
  --library-crates core --output "$TMP_DIR/fetches_mac_v80" "core=$FETCHES_SRC"
"$RATTLE" build --unproved --target arm64-macos --cpu armv8.1-lse --crate-name core \
  --library-crates core --output "$TMP_DIR/fetches_mac_lse" "core=$FETCHES_SRC"
"$RATTLE" build --unproved --target aarch64-linux --cpu armv8.0-a --crate-name core \
  --library-crates core --output "$TMP_DIR/fetches_lin_v80" "core=$FETCHES_SRC"
"$RATTLE" build --unproved --target aarch64-linux --cpu armv8.1-lse --crate-name core \
  --library-crates core --output "$TMP_DIR/fetches_lin_lse" "core=$FETCHES_SRC"

echo "=== 3. Verify macOS execution, codesign, and disassembly ==="
for bin in "$TMP_DIR/mac_v80" "$TMP_DIR/mac_lse"; do
  codesign -v -v "$bin" >/dev/null 2>&1
  OUT="$("$bin")"
  test "$OUT" = "arm64_cpu_lse ok"
done
for bin in "$TMP_DIR/fetches_mac_v80" "$TMP_DIR/fetches_mac_lse"; do
  codesign -v -v "$bin" >/dev/null 2>&1
  set +e
  "$bin"
  RC=$?
  set -e
  test "$RC" -eq 42
  echo "  [PASS] $(basename "$bin"): exit=$RC"
done
MAC_V80_LSE=$(objdump -d "$TMP_DIR/mac_v80" | grep -Eic '[[:space:]](cas|ldadd|swp|ldset|ldclr|ldeor|ldsmax|ldsmin|ldumax|ldumin)[abhl]*[[:space:]]' || true)
MAC_V80_LLSC=$(objdump -d "$TMP_DIR/mac_v80" | grep -Eic '[[:space:]](ldaxr|stlxr)[bh]?[[:space:]]' || true)
MAC_LSE_LSE=$(objdump -d "$TMP_DIR/mac_lse" | grep -Eic '[[:space:]](cas|ldadd|swp|ldset|ldclr|ldeor|ldsmax|ldsmin|ldumax|ldumin)[abhl]*[[:space:]]' || true)
MAC_LSE_LLSC=$(objdump -d "$TMP_DIR/mac_lse" | grep -Eic '[[:space:]](ldaxr|stlxr)[bh]?[[:space:]]' || true)
echo "  mac_v80: LSE=$MAC_V80_LSE LLSC=$MAC_V80_LLSC"
echo "  mac_lse: LSE=$MAC_LSE_LSE LLSC=$MAC_LSE_LLSC"
test "$MAC_V80_LSE" -eq 0 && test "$MAC_V80_LLSC" -gt 0
test "$MAC_LSE_LSE" -gt 0 && test "$MAC_LSE_LLSC" -eq 0

echo "=== 4. Verify aarch64-linux Docker execution & instruction counts ==="
docker run --rm --platform linux/arm64 -v "$TMP_DIR:/t:ro" "$IMAGE" sh -eu -c '
  ! readelf -lW /t/lin_default | grep -qE "INTERP|DYNAMIC"
  ! readelf -lW /t/lin_lse | grep -qE "INTERP|DYNAMIC"

  for bin in /t/lin_v80 /t/lin_lse; do
    OUT="$("$bin")"
    test "$OUT" = "arm64_cpu_lse ok"
    TEXT_RANGE=$(readelf -lW "$bin" | awk "/LOAD.*R E/ {print \$2, \$5}")
    set -- $TEXT_RANGE
    OFF=$1; LEN=$2
    STOP=$(printf 0x%x $((OFF + LEN)))
    DISASM="$(objdump -D -b binary -m aarch64 --start-address="$OFF" --stop-address="$STOP" "$bin")"
    LSE=$(printf "%s\n" "$DISASM" | grep -Eic "[[:space:]](cas|ldadd|swp|ldset|ldclr|ldeor|ldsmax|ldsmin|ldumax|ldumin)[abhl]*[[:space:]]" || true)
    LLSC=$(printf "%s\n" "$DISASM" | grep -Eic "[[:space:]](ldaxr|stlxr)[bh]?[[:space:]]" || true)
    echo "  $(basename "$bin") .text: LSE=$LSE LLSC=$LLSC"
    if [ "$(basename "$bin")" = "lin_v80" ]; then
      test "$LSE" -eq 0 && test "$LLSC" -gt 0
    else
      test "$LSE" -gt 0 && test "$LLSC" -eq 0
      for mnem in ldaddal swpal casal; do
        COUNT=$(printf "%s\n" "$DISASM" | grep -Eic "[[:space:]]${mnem}[bh]?[[:space:]]" || true)
        echo "    lin_lse ${mnem}[bh]?: $COUNT"
        test "$COUNT" -gt 0
      done
    fi
  done

  # Verify bitwise fetch_{and,or,xor} intrinsics (ldclral / ldsetal / ldeoral across bool/8/16/32/64-bit)
  for bin in /t/fetches_lin_v80 /t/fetches_lin_lse; do
    set +e
    "$bin"
    RC=$?
    set -e
    test "$RC" -eq 42
    echo "  [PASS] $(basename "$bin"): exit=$RC"
    TEXT_RANGE=$(readelf -lW "$bin" | awk "/LOAD.*R E/ {print \$2, \$5}")
    set -- $TEXT_RANGE
    OFF=$1; LEN=$2
    STOP=$(printf 0x%x $((OFF + LEN)))
    DISASM="$(objdump -D -b binary -m aarch64 --start-address="$OFF" --stop-address="$STOP" "$bin")"
    LSE=$(printf "%s\n" "$DISASM" | grep -Eic "[[:space:]](cas|ldadd|swp|ldset|ldclr|ldeor|ldsmax|ldsmin|ldumax|ldumin)[abhl]*[[:space:]]" || true)
    LLSC=$(printf "%s\n" "$DISASM" | grep -Eic "[[:space:]](ldaxr|stlxr)[bh]?[[:space:]]" || true)
    echo "  $(basename "$bin") .text: LSE=$LSE LLSC=$LLSC"
    if [ "$(basename "$bin")" = "fetches_lin_v80" ]; then
      test "$LSE" -eq 0 && test "$LLSC" -gt 0
    else
      test "$LSE" -gt 0 && test "$LLSC" -eq 0
      for mnem in ldclral ldsetal ldeoral; do
        COUNT=$(printf "%s\n" "$DISASM" | grep -Eic "[[:space:]]${mnem}[bh]?[[:space:]]" || true)
        echo "    fetches_lin_lse ${mnem}[bh]?: $COUNT"
        test "$COUNT" -gt 0
      done
    fi
  done
'

if docker image inspect omarchy-cortex-a53-verify:latest >/dev/null 2>&1; then
  echo "=== 5. Cortex-A53 QEMU (ARMv8.0-A) check: default=0 SIGILL, --cpu armv8.1-lse=SIGILL ==="
  docker run --rm --platform linux/arm64 -v "$TMP_DIR:/t:ro" omarchy-cortex-a53-verify:latest \
    sh -eu -c '
      OUT="$(qemu-aarch64 -cpu cortex-a53 /t/lin_default)"
      test "$OUT" = "arm64_cpu_lse ok"
      echo "  [PASS] qemu-aarch64 -cpu cortex-a53 /t/lin_default: 0 SIGILL"
      set +e
      qemu-aarch64 -cpu cortex-a53 /t/lin_lse >/dev/null 2>&1
      RC=$?
      set -e
      echo "  [PASS] qemu-aarch64 -cpu cortex-a53 /t/lin_lse exited rc=$RC (expected SIGILL=132)"
      test "$RC" -eq 132
    '
fi

echo "=== 6. 8-thread contended AtomicU64::fetch_add (2,000,000 ops) benchmark (median of 5) ==="
python3 - "$TMP_DIR/mac_v80" "$TMP_DIR/mac_lse" <<'PY'
import re, statistics, subprocess, sys
for label, path in [("arm64-macos armv8.0-a (LL/SC)", sys.argv[1]), ("arm64-macos armv8.1-lse (LSE)", sys.argv[2])]:
    samples = []
    for _ in range(5):
        out = subprocess.check_output([path, "bench"], text=True).strip()
        m = re.search(r"bench_us=(\d+)", out)
        assert m, f"unexpected output: {out}"
        samples.append(int(m.group(1)) / 1000.0)
    med = statistics.median(samples)
    print(f"  {label}: median={med:.2f} ms  runs={[round(s, 2) for s in samples]}")
PY

python3 - "$TMP_DIR" "$IMAGE" <<'PY'
import re, statistics, subprocess, sys
tmp_dir, image = sys.argv[1], sys.argv[2]
for label, path in [("aarch64-linux armv8.0-a (LL/SC)", "/t/lin_v80"), ("aarch64-linux armv8.1-lse (LSE)", "/t/lin_lse")]:
    out = subprocess.check_output(
        ["docker", "run", "--rm", "--platform", "linux/arm64", "-v", f"{tmp_dir}:/t:ro", image,
         "sh", "-eu", "-c", f"for i in 1 2 3 4 5; do {path} bench; done"],
        text=True,
    )
    samples = [int(m.group(1)) / 1000.0 for m in re.finditer(r"bench_us=(\d+)", out)]
    assert len(samples) == 5, f"unexpected output: {out}"
    med = statistics.median(samples)
    print(f"  {label}: median={med:.2f} ms  runs={[round(s, 2) for s in samples]}")
PY

echo "ALL ARM64 --cpu LSE CHECKS PASSED!"
