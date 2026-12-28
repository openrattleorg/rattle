#!/bin/bash
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

# Runs each build of the program in each way that it panics, and compares what it prints to standard error.
for program; do
  for way in main result option index named unnamed; do
    "$program" $way 2>&1 | cat
  done 2> /dev/null | diff "$(dirname "$0")/expected.txt" - || exit
done
