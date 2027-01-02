#!/usr/bin/env bash
# Copyright 2026 Anthropic PBC
# SPDX-License-Identifier: Apache-2.0

# build.sh: builds antt and antt-core in target/pgo/release with profile-guided optimization.
# It builds both with counters, has them check antt's own libraries, and builds again with the counts.
# It needs Linux and the llvm-profdata of rustc's own LLVM: `rustup component add llvm-tools`, or its path in LLVM_PROFDATA.
set -euo pipefail
unset CDPATH
cd "$(dirname "$0")/../.."

merge=${LLVM_PROFDATA:-$(rustc --print target-libdir)/../bin/llvm-profdata}
if [[ ! -x $merge ]]; then
  echo "There is no llvm-profdata at $merge. Run \`rustup component add llvm-tools\`, or set LLVM_PROFDATA to the path of one for the LLVM version that \`rustc -vV\` prints." >&2
  exit 2
fi
if [[ -n "${RUSTFLAGS+x}${CARGO_ENCODED_RUSTFLAGS+x}" ]]; then
  echo "RUSTFLAGS or CARGO_ENCODED_RUSTFLAGS is set, and would replace the flags for the profile. Unset it and run again." >&2
  exit 2
fi

target=${CARGO_TARGET_DIR:-target}
if [[ $OSTYPE == darwin* ]]; then
  # macOS realpath cannot resolve a missing directory.
  out=$(python3 -I -c 'import os, sys; print(os.path.realpath(sys.argv[1]))' "$target")/pgo
else
  out=$(realpath -m "$target")/pgo
fi
# Thin link-time optimization builds on many threads, and with the counts it is nearly as fast as fat.
export CARGO_PROFILE_RELEASE_LTO=thin CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16
build() {
  tools/workspace/run cargo build --release -p antt -p antt-core --target-dir "$1" --config "target.'cfg(all())'.rustflags = [$2]"
}

build "$out/counting" "'-Cprofile-generate=$out/unused'"
tools/pgo/train.sh "$out/counting/release/antt" "$merge" "$out/antt.profdata" "$out/counting/release/antt-core"
# -pgso=false: LLVM would otherwise compile for size what these libraries seldom run, and other texts may run it often.
build "$out" "'-Cprofile-use=$out/antt.profdata', '-Cllvm-args=-pgso=false'"
echo "Built $out/release/antt and $out/release/antt-core."
