// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

// C shared library for verifying ARM64 Linux dynamic linking & full AAPCS64 FFI ABI.

#include <stdbool.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>

static int ctor_ran = 0;

__attribute__((constructor))
static void init_dyn_test(void) {
    ctor_ran = 1;
}

int32_t dyn_add_i32(int32_t a, int32_t b) {
    return a + b;
}

uint64_t dyn_mul_u64(uint64_t a, uint64_t b) {
    return a * b;
}

// Return dirty upper bits to verify Rattle masks foreign `bool` returns to {0, 1}.
uint64_t dyn_dirty_bool(int32_t odd) {
    return odd ? 0x1234567800000003ULL : 0x1234567800000002ULL;
}

// Rattle slice `&[u8]` passes (ptr, len) as two separate C arguments.
uint64_t dyn_sum_bytes(const uint8_t *ptr, size_t len) {
    uint64_t acc = 0;
    for (size_t i = 0; i < len; i++) {
        acc += ptr[i];
    }
    return acc;
}

// Regression test for Linux AAPCS64 8-byte stack argument alignment (vs Darwin natural packing),
// modeled directly on compiler/antt/src/facade.rt::add_stored_interface (11 C args with bools on stack).
uint64_t dyn_check_11_args(
    uint64_t a0,
    const uint8_t *s1_ptr, size_t s1_len,
    const uint8_t *s2_ptr, size_t s2_len,
    uint64_t a5,
    uint64_t a6,
    const uint8_t *s3_ptr, size_t s3_len,
    bool flag1,
    bool flag2
) {
    uint64_t sum = a0 + a5 + a6;
    for (size_t i = 0; i < s1_len; i++) sum += s1_ptr[i];
    for (size_t i = 0; i < s2_len; i++) sum += s2_ptr[i] * 2;
    for (size_t i = 0; i < s3_len; i++) sum += s3_ptr[i] * 3;
    if (flag1) sum += 100000ULL;
    if (flag2) sum += 200000ULL;
    return sum;
}

// 12 integer/bool/u32 args: tests stack slots [SP+0], [SP+8], [SP+16], [SP+24] on Linux AAPCS64.
uint64_t dyn_check_12_mixed(
    uint64_t a0, uint64_t a1, uint64_t a2, uint64_t a3,
    uint64_t a4, uint64_t a5, uint64_t a6, uint64_t a7,
    uint8_t s0, bool s1, bool s2, uint32_t s3
) {
    return a0 + a1 + a2 + a3 + a4 + a5 + a6 + a7
        + ((uint64_t)s0 * 10ULL)
        + (s1 ? 1000ULL : 0ULL)
        + (s2 ? 2000ULL : 0ULL)
        + (uint64_t)s3;
}

// Scalar float & double arguments (S0/D0 + X0 -> D0) and 10-float stack spill (D0..D7 + stack).
double dyn_mix_floats(float a, double b, int32_t k) {
    return (double)a * 2.0 + b + (double)k;
}

double dyn_sum_10_f64(
    double f0, double f1, double f2, double f3, double f4,
    double f5, double f6, double f7, double f8, double f9
) {
    return f0 + f1 + f2 + f3 + f4 + f5 + f6 + f7 + f8 + f9;
}

// HFA structs (1..=4 homogeneous floats in S/D registers)
struct PairF32 {
    float a;
    float b;
};

struct Vec2 {
    double x;
    double y;
};

struct Vec4F32 {
    float x;
    float y;
    float z;
    float w;
};

struct PairF32 dyn_swap_pair_f32(struct PairF32 p) {
    struct PairF32 out = { p.b + 1.0f, p.a + 2.0f };
    return out;
}

struct Vec2 dyn_add_vec2(struct Vec2 u, struct Vec2 v) {
    struct Vec2 out = { u.x + v.x, u.y + v.y };
    return out;
}

struct Vec4F32 dyn_scale_vec4(struct Vec4F32 v, float s) {
    struct Vec4F32 out = { v.x * s, v.y * s, v.z * s, v.w * s };
    return out;
}

// Non-HFA composite <= 16 bytes (X0/X1)
struct SmallMix {
    uint32_t tag;
    uint64_t val;
};

struct SmallMix dyn_bump_small(struct SmallMix m) {
    struct SmallMix out = { m.tag + 1, m.val + 100 };
    return out;
}

// Non-HFA composite > 16 bytes (AAPCS64 Rule B.4 caller-copy pointer + X8 indirect return).
// Mutates parameter copy in-place to verify Rattle's caller original is NOT modified!
struct Wide {
    uint64_t a;
    double b;
    uint64_t c;
};

struct Wide dyn_reverse_wide(struct Wide w) {
    struct Wide out = { w.c, w.b + 0.5, w.a };
    *(volatile uint64_t *)&w.a = 0xBADBEEFULL;
    *(volatile uint64_t *)&w.c = 0xBADBEEFULL;
    return out;
}

// 128-bit integer with AAPCS64 even-register alignment rule (tag in X0, x in X2:X3, y in X4:X5).
__uint128_t dyn_add_u128_after_u8(uint8_t tag, __uint128_t x, __uint128_t y) {
    return x + y + (__uint128_t)tag;
}

// Verify .init_array constructor ran AND __libc_start_main initialized glibc __environ.
int32_t dyn_check_ctor_and_env(const uint8_t *name_ptr, size_t name_len) {
    if (ctor_ran != 1) {
        return -1;
    }
    char buf[64];
    if (name_len >= sizeof(buf)) {
        return -2;
    }
    memcpy(buf, name_ptr, name_len);
    buf[name_len] = '\0';
    const char *val = getenv(buf);
    if (!val) {
        return -3;
    }
    return strcmp(val, "dynamic_ok") == 0 ? 42 : -4;
}
