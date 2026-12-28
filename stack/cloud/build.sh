#!/bin/bash
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
#
# build.sh IMAGE: tests the notes example with the Rattle compiler and puts its program in the container image IMAGE
# (Containerfile). An image is never built from failing code. Linux on x86-64 only, as Rattle's programs are.
set -euo pipefail
image=${1:?usage: build.sh IMAGE}
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
STACK_OUT=$work/out ./test.sh notes
mkdir -p "$work/image/data"
cp -L "$work/out/notes" "$work/image/notes"
docker build -f cloud/Containerfile -t "$image" "$work/image"
