#!/bin/bash
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
#
# cross.sh COMPILER LIBRARY: builds the compiler for an Apple silicon Mac on x86-64 Linux, so that a Mac has little left
# to do. COMPILER is a Rattle compiler that runs here. As in ../../bootstrap.sh it only builds stage 1 and is then trusted.
# LIBRARY is rattle/library of the commit that COMPILER was built from. Stage 1 gets that one, since a compiler refuses
# lang items that it doesn't know, and this tree's library may have new ones.
#
# It leaves in the repository's build/stage3 the compiler and antt.shims, the source of the library that it loads. On the
# Mac, `build_rattle.py reproduce` builds that library, has the compiler build itself, and compares the two.
set -euo pipefail

if [ $# -ne 2 ] || [ ! -x "$1" ] || [ ! -f "$2/core/src/lib.rt" ]; then echo "usage: cross.sh COMPILER LIBRARY" >&2; exit 2; fi
given=$(realpath "$1") its_library=$(realpath "$2")
cd "$(dirname "$0")/../.."
source bootstrap/steps.sh

rm -rf build/stage1 ../build/stage3
mkdir -p build/stage1
export ANTT_CACHE_DIR=$PWD/build/stage1/antt-cache

echo "Stage 0"
build_antt antt --config profile.release.lto=false --config profile.release.codegen-units=16
generate_sources
bootstrap/mounts/generate.sh

echo "Stage 1"
# This tree's library is back in its place however the script ends.
[ ! -e build/own-library ] || { echo "error: rattle/build/own-library is left from a run that was killed: it is rattle/library" >&2; exit 1; }
trap '[ ! -e build/own-library ] || { rm -rf library; mv build/own-library library; }' EXIT
mv library build/own-library
cp -R "$its_library" library
compile "$given" build/stage1 compiler/cli/bootstrap
rm -rf library
mv build/own-library library
link "$given" build/stage1 bootstrap

echo "The compiler for macOS"
python3 -B bootstrap/macos/build_rattle.py cross build/stage1/bootstrap ../build/stage3 -j "$(nproc)"

echo "The proofs of the Stage 0 backend for macOS"
antt check bootstrap/macos/src
