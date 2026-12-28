// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

// The checked loop of issue #108 written by hand in C, to estimate what a compiler could gain
// without changing what the loop does: it stops at the first overflow, with the same message.
//
// `checked VARIANT [N] [REPEATS] [add|multiply]` times one of these, as `../src/main.rt` does:
//   scalar   the loop as it is, one turn at a time, as Rattle and rustc compile it today
//   lanes    turns 8 at a time, each checked as Mid computes it today: in lanes of 64 bits
//   bounds   the same, with checks in lanes of 32 bits: bounds on b for each x, and signs for c + p
// A wide turn in which any lane overflows stores nothing, and the scalar loop runs from its first
// turn, so it stops where the scalar loop would. The wide variants read up to 7 items that the
// scalar loop may never reach: the step that rfcs/0000-readable-bytes.md is about.
//
// Build: gcc -O2 -march=x86-64-v3 -fno-tree-vectorize checked.c -o checked
// (add -funroll-loops to unroll the scalar loop).

#include <immintrin.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

__attribute__((noinline, noreturn)) static void overflow(int add) {
    fprintf(stderr, "attempt to %s with overflow\n", add ? "add" : "multiply");
    abort();
}

static inline void turns(int x, const int *b, int *c, size_t j, size_t n) {
    for (; j < n; j++) {
        int product, sum;
        if (__builtin_mul_overflow(x, b[j], &product)) overflow(0);
        if (__builtin_add_overflow(c[j], product, &sum)) overflow(1);
        c[j] = sum;
    }
}

// The first turn from which the scalar loop has to go on.
static size_t lanes(int x, const int *b, int *c, size_t n) {
    const __m256i bias = _mm256_set1_epi64x(1ll << 31);
    const __m256i high = _mm256_set1_epi64x((long long)0xffffffff00000000ull);
    __m256i x32 = _mm256_set1_epi32(x), x64 = _mm256_set1_epi64x(x);
    size_t j = 0;
    for (; j + 8 <= n; j += 8) {
        __m256i vb = _mm256_loadu_si256((const __m256i *)(b + j));
        __m256i vc = _mm256_loadu_si256((const __m256i *)(c + j));
        __m256i b0 = _mm256_cvtepi32_epi64(_mm256_castsi256_si128(vb));
        __m256i b1 = _mm256_cvtepi32_epi64(_mm256_extracti128_si256(vb, 1));
        __m256i c0 = _mm256_cvtepi32_epi64(_mm256_castsi256_si128(vc));
        __m256i c1 = _mm256_cvtepi32_epi64(_mm256_extracti128_si256(vc, 1));
        __m256i p0 = _mm256_mul_epi32(x64, b0), p1 = _mm256_mul_epi32(x64, b1);
        __m256i s0 = _mm256_add_epi64(p0, c0), s1 = _mm256_add_epi64(p1, c1);
        // A whole number fits 32 bits where adding 2^31 leaves the high half 0.
        __m256i any = _mm256_or_si256(
            _mm256_or_si256(_mm256_add_epi64(p0, bias), _mm256_add_epi64(p1, bias)),
            _mm256_or_si256(_mm256_add_epi64(s0, bias), _mm256_add_epi64(s1, bias)));
        if (!_mm256_testz_si256(any, high)) break;
        __m256i sum = _mm256_add_epi32(_mm256_mullo_epi32(x32, vb), vc);
        _mm256_storeu_si256((__m256i *)(c + j), sum);
    }
    return j;
}

static long long floor_div(long long a, long long b) {
    long long q = a / b;
    return (a % b != 0 && (a < 0) != (b < 0)) ? q - 1 : q;
}

static long long ceil_div(long long a, long long b) {
    long long q = a / b;
    return (a % b != 0 && (a < 0) == (b < 0)) ? q + 1 : q;
}

static size_t bounds(int x, const int *b, int *c, size_t n) {
    // x * b fits 32 bits exactly where low <= b <= high.
    long long low = INT32_MIN, high = INT32_MAX;
    if (x > 0) {
        low = ceil_div(INT32_MIN, x);
        high = floor_div(INT32_MAX, x);
    } else if (x < 0) {
        low = ceil_div(INT32_MAX, x);
        high = floor_div(INT32_MIN, x);
        if (high > INT32_MAX) high = INT32_MAX;
    }
    __m256i x32 = _mm256_set1_epi32(x);
    __m256i least = _mm256_set1_epi32((int)low), most = _mm256_set1_epi32((int)high);
    size_t j = 0;
    for (; j + 8 <= n; j += 8) {
        __m256i vb = _mm256_loadu_si256((const __m256i *)(b + j));
        __m256i vc = _mm256_loadu_si256((const __m256i *)(c + j));
        __m256i product = _mm256_mullo_epi32(x32, vb);
        __m256i sum = _mm256_add_epi32(product, vc);
        __m256i bad = _mm256_or_si256(_mm256_cmpgt_epi32(vb, most), _mm256_cmpgt_epi32(least, vb));
        // A sum overflows where its sign differs from both of its terms'.
        __m256i flipped = _mm256_and_si256(_mm256_xor_si256(sum, vc), _mm256_xor_si256(sum, product));
        bad = _mm256_or_si256(bad, flipped);
        if (_mm256_movemask_ps(_mm256_castsi256_ps(bad))) break;
        _mm256_storeu_si256((__m256i *)(c + j), sum);
    }
    return j;
}

__attribute__((noinline)) static void multiply(int variant, const int *a, const int *b, int *c, size_t n) {
    for (size_t at = 0; at < n * n; at++) c[at] = 0;
    for (size_t i = 0; i < n; i++)
        for (size_t k = 0; k < n; k++) {
            int x = a[i * n + k];
            const int *row = b + k * n;
            int *into = c + i * n;
            size_t j = variant == 1 ? lanes(x, row, into, n) : variant == 2 ? bounds(x, row, into, n) : 0;
            turns(x, row, into, j, n);
        }
}

static uint64_t now(void) {
    struct timespec t;
    clock_gettime(CLOCK_MONOTONIC, &t);
    return (uint64_t)t.tv_sec * 1000000000u + (uint64_t)t.tv_nsec;
}

int main(int argc, char **argv) {
    const char *name = argc > 1 ? argv[1] : "scalar";
    int variant = !strcmp(name, "lanes") ? 1 : !strcmp(name, "bounds") ? 2 : 0;
    size_t n = argc > 2 ? (size_t)atoi(argv[2]) : 256;
    int *a = malloc(n * n * 4), *b = malloc(n * n * 4), *c = malloc(n * n * 4);
    uint64_t seed = 42;
    for (size_t at = 0; at < n * n; at++) {
        seed = (seed * 1103515245 + 12345) % 2147483648u;
        a[at] = (int)((seed >> 16) % 1000);
    }
    for (size_t at = 0; at < n * n; at++) {
        seed = (seed * 1103515245 + 12345) % 2147483648u;
        b[at] = (int)((seed >> 16) % 1000);
    }
    int repeats = argc > 3 ? atoi(argv[3]) : 5;
    // As in `../src/main.rt`: a sum overflows at row 1 of b, item 13, or a product at row 0, item 13.
    if (argc > 4 && n > 13 && !strcmp(argv[4], "add")) {
        a[0] = a[1] = 46340;
        b[13] = b[n + 13] = 46340;
    } else if (argc > 4 && n > 13 && !strcmp(argv[4], "multiply")) {
        a[0] = 46341;
        b[13] = 46341;
    }
    uint64_t best = UINT64_MAX;
    for (int round = 0; round <= repeats; round++) {
        uint64_t start = now();
        multiply(variant, a, b, c, n);
        uint64_t took = now() - start;
        if (round > 0 && took < best) best = took;
    }
    // The same checksum as main.rt's.
    uint64_t sum = 0;
    for (size_t at = 0; at < n * n; at++) sum = sum * 31 + (uint64_t)(int64_t)c[at] + at;
    printf("%s n=%zu checksum=%llu best_us=%llu\n", name, n, (unsigned long long)sum,
           (unsigned long long)(best / 1000));
    return 0;
}
