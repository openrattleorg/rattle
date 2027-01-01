// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

#include <pthread.h>
#include <stddef.h>
#include <stdint.h>

uint32_t my_name(void);

static void *ask(void *name) {
    *(uint32_t *)name = my_name();
    return NULL;
}

// No thread here runs a Rattle `main`, so none is called `main`, whichever asks first. Rust does the same.
int main(void) {
    pthread_t threads[2];
    uint32_t names[2] = {9, 9};
    for (int index = 0; index < 2; index++) {
        if (pthread_create(&threads[index], NULL, ask, &names[index])) return 1;
    }
    for (int index = 0; index < 2; index++) {
        if (pthread_join(threads[index], NULL)) return 2;
    }
    if (names[0] != 0 || names[1] != 0) return 3;
    return my_name() == 0 ? 0 : 4;
}
