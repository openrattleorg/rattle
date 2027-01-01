// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

#include <stdint.h>

uint32_t call_back(uint32_t (*function)(uint32_t), uint32_t argument) { return function(argument); }

// Writes the first byte of the buffer, and returns it.
uint32_t mark(uint8_t *buffer) {
    buffer[0] = 1;
    return buffer[0];
}
