// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

// Calls back with each kind of value that the two calling conventions pass differently.

#include <stdbool.h>
#include <stdint.h>
#include <stdlib.h>

typedef struct { float x, y; } Point;
typedef struct { double weight; int32_t count; } Mixed;
typedef struct { uint64_t low, high; } Pair;
typedef struct { uint8_t bytes[21]; } Large;

Point add_points(Point a, Point b);
Mixed scale(Mixed it, int32_t by);
uint64_t after_five(int a, int b, int c, int d, int e, Pair pair, uint64_t last);
Large reversed(Large it);
double ninth(double a, double b, double c, double d, double e, double f, double g, float h, double i, int times);
int64_t narrow_sum(int8_t a, uint8_t b, int16_t c, uint16_t d, bool e);
int8_t negated(int8_t it);

// C leaves the upper bits of a narrow argument's register undefined, so this fills them.
static int64_t with_dirty_registers(void) {
    int64_t (*wide)(uint64_t, uint64_t, uint64_t, uint64_t, uint64_t) = (void *)narrow_sum;
    uint64_t dirt = 0xABCDEF0100000000;
    return wide(dirt | 0xFFFFFFFF, dirt | 200, dirt | 0xFFFFFED4, dirt | 60000, dirt | 1);
}

// The number of the first check that fails, or 0.
static int first_failure(void) {
    Point sum = add_points((Point){1.5, 2}, (Point){0.25, -4});
    if (sum.x != 1.75 || sum.y != -2) return 1;

    Mixed scaled = scale((Mixed){0.5, -3}, 4);
    if (scaled.weight != 2 || scaled.count != -12) return 2;

    if (after_five(1, 2, 3, 4, 5, (Pair){6, 7}, 8) != 8775) return 3;

    Large large;
    for (int index = 0; index < 21; index++) large.bytes[index] = index;
    large = reversed(large);
    if (large.bytes[0] != 20 || large.bytes[20] != 0) return 4;

    if (ninth(1, 2, 3, 4, 5, 6, 7, 0.5, 9, 3) != 27.5) return 5;
    if (narrow_sum(-1, 200, -300, 60000, true) != 59900) return 6;
    if (with_dirty_registers() != 59900) return 7;
    return negated(5) == -5 ? 0 : 8;
}

// Returns 100 if each check passes. A failure ends the program here, since its number would go back through
// an adapter, and a broken one could make it look like a pass.
uint8_t call_each(void) {
    int failed = first_failure();
    if (failed) _Exit(failed);
    return 100;
}
