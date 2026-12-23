#include <errno.h>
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

/* `core::sync::atomic` on memory reached through a raw pointer, on `size` bytes at `at`. Every
 * order is sequentially consistent, which is at least what was asked for. */
#define BY_SIZE(action) \
    switch (size) { case 1: action(uint8_t); case 2: action(uint16_t); case 4: action(uint32_t); default: action(uint64_t); }

uint64_t bc_atomic_load(uint64_t at, uint64_t size) {
#define LOAD(t) return __atomic_load_n((t *)(uintptr_t)at, __ATOMIC_SEQ_CST)
    BY_SIZE(LOAD)
}

/* `op`: swap, add, sub, and, or, xor, nand. Answers what was there. */
uint64_t bc_atomic_update(uint64_t at, uint64_t size, uint64_t op, uint64_t v) {
#define UPDATE(t) { t *p = (t *)(uintptr_t)at; \
    switch (op) { \
    case 0: return __atomic_exchange_n(p, (t)v, __ATOMIC_SEQ_CST); \
    case 1: return __atomic_fetch_add(p, (t)v, __ATOMIC_SEQ_CST); \
    case 2: return __atomic_fetch_sub(p, (t)v, __ATOMIC_SEQ_CST); \
    case 3: return __atomic_fetch_and(p, (t)v, __ATOMIC_SEQ_CST); \
    case 4: return __atomic_fetch_or(p, (t)v, __ATOMIC_SEQ_CST); \
    case 5: return __atomic_fetch_xor(p, (t)v, __ATOMIC_SEQ_CST); \
    default: return __atomic_fetch_nand(p, (t)v, __ATOMIC_SEQ_CST); \
    } }
    BY_SIZE(UPDATE)
}

/* Writes `v` where `want` was. Answers what was there. */
uint64_t bc_atomic_compare(uint64_t at, uint64_t size, uint64_t want, uint64_t v) {
#define COMPARE(t) { t seen = (t)want; \
    __atomic_compare_exchange_n((t *)(uintptr_t)at, &seen, (t)v, 0, __ATOMIC_SEQ_CST, __ATOMIC_SEQ_CST); \
    return seen; }
    BY_SIZE(COMPARE)
}
int32_t bc_errno(void) { return errno; }
