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
