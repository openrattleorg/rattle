// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

#include <stdint.h>

struct part {
    uint8_t bytes[65536];
};

// Reads both ends of each argument, so that the copies are observable.
uint32_t sum_ends(struct part a, struct part b, struct part c, struct part d, struct part e, struct part f,
                  struct part g, struct part h) {
    return a.bytes[0] + a.bytes[65535] + b.bytes[0] + b.bytes[65535] + c.bytes[0] + c.bytes[65535] + d.bytes[0]
           + d.bytes[65535] + e.bytes[0] + e.bytes[65535] + f.bytes[0] + f.bytes[65535] + g.bytes[0]
           + g.bytes[65535] + h.bytes[0] + h.bytes[65535];
}
