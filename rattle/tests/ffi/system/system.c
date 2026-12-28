// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

// Plain C, with no `ms_abi`: on Linux, `extern "system"` is C's convention. A Rattle build that took it for
// Microsoft's would read these arguments from the wrong registers.
#include <stdint.h>

typedef uint64_t (*Three)(uint64_t, uint64_t, uint64_t);
typedef double (*Mixed)(double, uint32_t, double, uint8_t, uint64_t, uint64_t, uint64_t);

uint64_t sys_add3(uint64_t a, uint64_t b, uint64_t c) { return a + 10 * b + 100 * c; }

// Seven arguments: the sixth integer goes in a register of System V and the seventh on the stack, where Microsoft's
// convention has the fifth on the stack already.
uint64_t sys_many(uint64_t a, uint64_t b, uint64_t c, uint64_t d, uint64_t e, uint64_t f, uint64_t g) {
    return a + 10 * b + 100 * c + 1000 * d + 10000 * e + 100000 * f + 1000000 * g;
}

double sys_scale(double x, uint32_t n) { return x * n; }

uint64_t sys_call(Three f, uint64_t x) { return f(x, x + 1, x + 2); }

double sys_call_mixed(Mixed f) { return f(1.5, 2, 3.5, 4, 5, 6, 7); }

// Rattle's.
uint64_t r_system_three(uint64_t a, uint64_t b, uint64_t c);
double r_system_mixed(double a, uint32_t b, double c, uint8_t d, uint64_t e, uint64_t f, uint64_t g);

uint64_t sys_call_export(void) { return r_system_three(1, 2, 3); }

double sys_call_export_mixed(void) { return r_system_mixed(1.5, 2, 3.5, 4, 5, 6, 7); }

// A pointer of C's, which Rattle calls as one of `extern "system" fn`.
static uint64_t c_three(uint64_t a, uint64_t b, uint64_t c) { return 1000 * a + 100 * b + c; }

Three sys_get_three(void) { return c_three; }
