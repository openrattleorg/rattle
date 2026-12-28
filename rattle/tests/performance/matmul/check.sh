#!/bin/bash
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

# Runs the program once in each way at a size that isn't a multiple of 8, and compares what it prints,
# times left out, with `expected.txt`: the same checksum checked and wrapping, and a panic at the
# same item, with the same message, where a sum or a product overflows.
for way in checked wrapping add multiply; do
  "$1" $way 20 1 2>&1 | sed 's/ best_us=[0-9]*$//'
done 2> /dev/null | diff "$(dirname "$0")/expected.txt" -
