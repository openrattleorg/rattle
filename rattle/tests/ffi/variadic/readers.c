// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

// Functions with a variable number of arguments. Each reads its arguments as C says, so a wrong register, a wrong
// stack slot or a wrong count of float registers in `al` gives a wrong answer or a crash.
#include <stdarg.h>
#include <stdint.h>

// `n` doubles, each weighed by its place from 1.
double sum_doubles(int n, ...) {
    va_list ap;
    va_start(ap, n);
    double sum = 0;
    for (int i = 0; i < n; i++) sum += va_arg(ap, double) * (i + 1);
    va_end(ap);
    return sum;
}

// `n` 64-bit integers, each weighed by its place from 1.
int64_t sum_longs(int n, ...) {
    va_list ap;
    va_start(ap, n);
    int64_t sum = 0;
    for (int i = 0; i < n; i++) sum += va_arg(ap, int64_t) * (i + 1);
    va_end(ap);
    return sum;
}

// One argument for each letter: `i` int, `u` unsigned int, `l` long, `d` double, `p` pointer to a double.
// The answer weighs each by its place from 1, and takes a pointer's value from what it points to.
double sum_kinds(const char *kinds, ...) {
    va_list ap;
    va_start(ap, kinds);
    double sum = 0;
    for (int i = 0; kinds[i]; i++) {
        double value = 0;
        switch (kinds[i]) {
            case 'i': value = va_arg(ap, int); break;
            case 'u': value = va_arg(ap, unsigned int); break;
            case 'l': value = (double)va_arg(ap, int64_t); break;
            case 'd': value = va_arg(ap, double); break;
            case 'p': value = *va_arg(ap, double *); break;
        }
        sum += value * (i + 1);
    }
    va_end(ap);
    return sum;
}

// Nothing is read after the first argument.
int just_the_first(int first, ...) { return first + 1; }
