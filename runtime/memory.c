#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>

/* Rust's global allocator: `align` is a power of two, `size` not zero. */
uint64_t bc_alloc(uint64_t size, uint64_t align) {
    if (align <= _Alignof(max_align_t))
        return (uint64_t)(uintptr_t)malloc(size);
    return (uint64_t)(uintptr_t)aligned_alloc(align, (size + align - 1) / align * align);
}

void bc_free(uint64_t at) { free((void *)(uintptr_t)at); }

uint64_t bc_realloc(uint64_t at, uint64_t size, uint64_t align, uint64_t new_size) {
    uint64_t to = bc_alloc(new_size, align);
    if (to) {
        memcpy((void *)(uintptr_t)to, (void *)(uintptr_t)at, size < new_size ? size : new_size);
        bc_free(at);
    }
    return to;
}

/* The one permanent copy of `size` bytes: `at`, from `bc_alloc`, is kept or freed. */
uint64_t bc_intern(uint64_t at, uint64_t size) {
    static struct kept { uint64_t at, size; struct kept *next; } *all[4096];
    static char lock;
    const unsigned char *bytes = (const unsigned char *)(uintptr_t)at;
    uint64_t hash = 1469598103934665603u;
    for (uint64_t i = 0; i < size; i++) hash = (hash ^ bytes[i]) * 1099511628211u;
    while (__atomic_test_and_set(&lock, __ATOMIC_ACQUIRE)) {}
    struct kept *k = all[hash % 4096];
    while (k && !(k->size == size && !memcmp((const void *)(uintptr_t)k->at, bytes, size))) k = k->next;
    if (k) {
        bc_free(at);
        at = k->at;
    } else if ((k = malloc(sizeof *k))) {
        *k = (struct kept){ at, size, all[hash % 4096] };
        all[hash % 4096] = k;
    }
    __atomic_clear(&lock, __ATOMIC_RELEASE);
    return at;
}
