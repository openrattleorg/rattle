#!/bin/bash
# Copyright 2026 Anthropic PBC
# SPDX-License-Identifier: Apache-2.0

# Checks that the reference and stage 0 agree with the compiler's specs and declarations.

set -euo pipefail
cd "$(dirname "$0")"

mounts/generate.sh --check
[ "${IN_JAIL:-}" ] || ../bootstrap/mounts/generate.sh  # a jail gets them made
stage0/check-library.sh
../bootstrap/check-steps.sh
"${ANTT:-antt}" check .
"${ANTT:-antt}" check --step-limit 400000000000 --memory-limit 256GiB ../bootstrap/proof
"${ANTT:-antt}" check stage0/src
"${ANTT:-antt}" check validate/src
validate/tools/check_loop.sh
