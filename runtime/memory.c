#define _GNU_SOURCE
#include <errno.h>
#include <pthread.h>
#include <fcntl.h>
#include <sys/stat.h>
#include <limits.h>
#include <malloc.h>
#include <locale.h>
#include <sched.h>
#include <signal.h>
#include <stdio.h>
#include <unistd.h>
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

/* The handle cells made in memory the program was given, ordered by address. A block is asked
 * for its cells before it is freed, so no other thread can have the address yet. */
static struct cell { uint64_t at, tag, slot; } *cells;
static size_t cell_count, cell_room;
static char cell_lock;

static void cells_locked(void) { while (__atomic_test_and_set(&cell_lock, __ATOMIC_ACQUIRE)) {} }
static void cells_unlock(void) { __atomic_clear(&cell_lock, __ATOMIC_RELEASE); }

/* The first cell at or after `at`. */
static size_t cell_from(uint64_t at) {
    size_t lo = 0, hi = cell_count;
    while (lo < hi) {
        size_t mid = lo + (hi - lo) / 2;
        if (cells[mid].at < at) lo = mid + 1; else hi = mid;
    }
    return lo;
}

static void cell_insert(struct cell c) {
    if (cell_count == cell_room) {
        cell_room = cell_room ? cell_room * 2 : 16;
        cells = realloc(cells, cell_room * sizeof *cells);
        if (!cells) abort();
    }
    size_t i = cell_from(c.at);
    memmove(cells + i + 1, cells + i, (cell_count - i) * sizeof *cells);
    cells[i] = c;
    cell_count++;
}

static struct cell cell_remove(size_t i) {
    struct cell c = cells[i];
    memmove(cells + i, cells + i + 1, (cell_count - i - 1) * sizeof *cells);
    cell_count--;
    return c;
}

void bc_cell_add(uint64_t at, uint64_t tag, uint64_t slot) {
    cells_locked();
    cell_insert((struct cell){ at, tag, slot });
    cells_unlock();
}

uint64_t bc_usable(uint64_t at) { return malloc_usable_size((void *)(uintptr_t)at); }

/* The slot of one cell of `tag` that starts in the `size` bytes at `at`, or in the whole block at
 * `at` for no size, which is forgotten; -1 when there is none. */
int64_t bc_cell_take(uint64_t tag, uint64_t at, uint64_t size) {
    if (!size) size = bc_usable(at);
    int64_t slot = -1;
    cells_locked();
    for (size_t i = cell_from(at); i < cell_count && cells[i].at - at < size; i++)
        if (cells[i].tag == tag) {
            struct cell c = cell_remove(i);
            memset((void *)(uintptr_t)c.at, 0, sizeof(uint64_t));
            slot = (int64_t)c.slot;
            break;
        }
    cells_unlock();
    return slot;
}

/* The cells in the first `size` bytes at `from` are at the same offsets at `to`, which holds a
 * copy of those bytes. */
void bc_cells_move(uint64_t from, uint64_t to, uint64_t size) {
    cells_locked();
    for (size_t i = cell_from(from); i < cell_count && cells[i].at - from < size;) {
        struct cell c = cell_remove(i);
        memset((void *)(uintptr_t)c.at, 0, sizeof(uint64_t));
        c.at = to + (c.at - from);
        cell_insert(c);
        i = cell_from(from);
    }
    cells_unlock();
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

/* Rust's `ThreadId`: the main thread is 1, the others are counted as they ask. */
static _Thread_local uint64_t own_thread;

uint64_t bc_thread_id(void) {
    static _Atomic uint64_t next = (uint64_t)1 << 32;
    if (!own_thread) own_thread = gettid() == getpid() ? 1 : next++;
    return own_thread;
}

/* The index `ThreadLocal` keeps this thread's value at. One ended is handed to the next thread, value
 * and all, as the `thread_local` crate does, so that there are only as many as ran at once. */
static _Thread_local uint64_t own_index; /* one more than the index, 0 before it has one */
static pthread_mutex_t index_lock = PTHREAD_MUTEX_INITIALIZER;
static uint64_t *free_indices, free_count, free_room, next_index;

uint64_t bc_thread_index(void) {
    if (!own_index) {
        pthread_mutex_lock(&index_lock);
        own_index = 1 + (free_count ? free_indices[--free_count] : next_index++);
        pthread_mutex_unlock(&index_lock);
    }
    return own_index - 1;
}

static void end_index(void) {
    if (!own_index) return;
    pthread_mutex_lock(&index_lock);
    if (free_count == free_room) {
        uint64_t room = free_room * 2 + 16, *grown = realloc(free_indices, room * sizeof *grown);
        if (grown) free_indices = grown, free_room = room;
    }
    if (free_count < free_room) free_indices[free_count++] = own_index - 1;
    pthread_mutex_unlock(&index_lock);
}

/* A spawned thread runs as a task on a thread of the pool, which is that Rust thread until it
 * leaves. A task may be run inside another on one OS thread, so leaving puts the old one back. */
struct outer { uint64_t index; struct outer *up; };
static _Thread_local struct outer *outers;

uint64_t bc_enter_thread(uint64_t id) {
    struct outer *o = malloc(sizeof *o);
    if (!o) abort();
    *o = (struct outer){ own_index, outers };
    outers = o, own_index = 0;
    uint64_t before = own_thread;
    own_thread = id;
    return before;
}

void bc_leave_thread(uint64_t before) {
    end_index();
    struct outer *o = outers;
    own_index = o->index, outers = o->up;
    free(o);
    own_thread = before;
}

/* Rust's `available_parallelism`: the processors this thread may run on, no more than the
 * version 2 control group's quota over it and its parents. */
uint64_t bc_parallelism(void) {
    cpu_set_t set;
    uint64_t n = sched_getaffinity(0, sizeof set, &set) ? (uint64_t)sysconf(_SC_NPROCESSORS_ONLN) : (uint64_t)CPU_COUNT(&set);
    char group[4096] = "", line[4096];
    FILE *f = fopen("/proc/self/cgroup", "r");
    if (!f) return n;
    while (fgets(line, sizeof line, f))
        if (!strncmp(line, "0::", 3)) {
            line[strcspn(line, "\n")] = 0;
            strcpy(group, line + 3);
        }
    fclose(f);
    while (group[0] == '/') {
        char path[8192], quota[32];
        unsigned long long period;
        snprintf(path, sizeof path, "/sys/fs/cgroup%s/cpu.max", group[1] ? group : "");
        if ((f = fopen(path, "r"))) {
            if (fscanf(f, "%31s %llu", quota, &period) == 2 && strcmp(quota, "max") && period) {
                uint64_t most = strtoull(quota, NULL, 10) / period;
                if (!most) most = 1;
                if (most < n) n = most;
            }
            fclose(f);
        }
        if (!group[1]) break;
        char *cut = strrchr(group, '/');
        cut[cut == group] = 0;
    }
    return n;
}

void bc_yield(void) { sched_yield(); }
/* Without Blood's crash report, which Rust does not write. */
void bc_abort(void) { signal(SIGABRT, SIG_DFL); abort(); }

int32_t bc_set_len(int32_t fd, uint64_t len) { return ftruncate(fd, (off_t)len) ? errno : 0; }

/* A C string of `len` bytes, or 0 where one of them is a NUL or there is no memory. */
static char *terminated(const uint8_t *at, size_t len) {
    char *s = memchr(at, 0, len) ? 0 : malloc(len + 1);
    if (!s) return 0;
    memcpy(s, at, len);
    s[len] = 0;
    return s;
}

int32_t bc_setenv(const uint8_t *name, size_t name_len, const uint8_t *value, size_t value_len) {
    char *n = terminated(name, name_len), *v = terminated(value, value_len);
    int32_t failed = !n || !v || setenv(n, v, 1);
    free(n);
    free(v);
    return failed;
}

int32_t bc_unsetenv(const uint8_t *name, size_t name_len) {
    char *n = terminated(name, name_len);
    int32_t failed = !n || unsetenv(n);
    free(n);
    return failed;
}

/* The two below answer the length of the path written to `out`, or a negated `errno`. */
int64_t bc_read_link(const uint8_t *path, size_t len, uint8_t *out, size_t room) {
    char *p = terminated(path, len);
    if (!p) return -EINVAL;
    ssize_t n = readlink(p, (char *)out, room);
    int64_t got = n < 0 ? -errno : (size_t)n < room ? n : -ENAMETOOLONG;
    free(p);
    return got;
}

int64_t bc_canonicalize(const uint8_t *path, size_t len, uint8_t *out, size_t room) {
    char full[PATH_MAX], *p = terminated(path, len);
    if (!p) return -EINVAL;
    int64_t got = -ENAMETOOLONG;
    if (!realpath(p, full)) got = -errno;
    else if (strlen(full) <= room) memcpy(out, full, got = strlen(full));
    free(p);
    return got;
}

int32_t bc_symlink(const uint8_t *target, size_t target_len, const uint8_t *link, size_t link_len) {
    char *t = terminated(target, target_len), *l = terminated(link, link_len);
    int32_t failed = !t || !l ? EINVAL : symlink(t, l) ? errno : 0;
    free(t);
    free(l);
    return failed;
}
// The thread pool this thread is working for, as `par.blood` packs it.
static _Thread_local uint64_t pool_held;

uint64_t bc_pool(void) { return pool_held; }

uint64_t bc_pool_swap(uint64_t held) {
    uint64_t before = pool_held;
    pool_held = held;
    return before;
}

/* The count moved, or a negated `errno`. */
int64_t bc_read_at(int32_t fd, uint8_t *into, size_t room, uint64_t at) {
    ssize_t n = pread(fd, into, room, (off_t)at);
    return n < 0 ? -errno : n;
}

int64_t bc_write_at(int32_t fd, const uint8_t *from, size_t len, uint64_t at) {
    ssize_t n = pwrite(fd, from, len, (off_t)at);
    return n < 0 ? -errno : n;
}

_Bool bc_is_terminal(int32_t fd) { return isatty(fd); }

int32_t bc_hard_link(const uint8_t *from, size_t from_len, const uint8_t *to, size_t to_len) {
    char *f = terminated(from, from_len), *t = terminated(to, to_len);
    int32_t failed = !f || !t ? EINVAL : link(f, t) ? errno : 0;
    free(f);
    free(t);
    return failed;
}

/* The "C" locale, whatever the program sets: Rust writes a decimal point. */
static locale_t plain;
__attribute__((constructor)) static void make_plain(void) { plain = newlocale(LC_ALL_MASK, "C", 0); }

/* Only text Rust takes as a float comes here. */
float bc_parse_f32(const uint8_t *at, size_t len) {
    char *s = terminated(at, len);
    float out = s ? strtof_l(s, 0, plain) : 0;
    free(s);
    return out;
}

/* `std::fs::copy`: the bytes copied, -errno, or INT64_MIN where `from` is no regular file. */
static int64_t copy_between(const char *from, const char *to) {
    int in = open(from, O_RDONLY | O_CLOEXEC);
    if (in < 0) return -errno;
    struct stat meta, made;
    int64_t total = 0;
    int out = -1;
    if (fstat(in, &meta)) total = -errno;
    else if (!S_ISREG(meta.st_mode)) total = INT64_MIN;
    else if ((out = open(to, O_WRONLY | O_CREAT | O_TRUNC | O_CLOEXEC, meta.st_mode & 07777)) < 0 || fstat(out, &made)) total = -errno;
    else if (S_ISREG(made.st_mode) && fchmod(out, meta.st_mode & 07777)) total = -errno;
    else {
        char buffer[65536];
        for (;;) {
            ssize_t got = read(in, buffer, sizeof buffer);
            if (got < 0 && errno == EINTR) continue;
            if (got < 0) total = -errno;
            if (got <= 0) break;
            ssize_t done = 0;
            while (done < got) {
                ssize_t put = write(out, buffer + done, (size_t)(got - done));
                if (put < 0 && errno != EINTR) break;
                if (put > 0) done += put;
            }
            if (done < got) { total = -errno; break; }
            total += got;
        }
    }
    close(in);
    if (out >= 0) close(out);
    return total;
}

int64_t bc_copy_file(const uint8_t *from, size_t from_len, const uint8_t *to, size_t to_len) {
    char *f = terminated(from, from_len), *t = terminated(to, to_len);
    int64_t got = !f || !t ? -EINVAL : copy_between(f, t);
    free(f);
    free(t);
    return got;
}

int32_t bc_sync(int32_t fd, _Bool data) { return (data ? fdatasync(fd) : fsync(fd)) ? errno : 0; }

/* A slice header, {data, length}: Blood reads it through a pointer to have a `[T]` over that memory. */
uint64_t bc_fat(uint64_t at, uint64_t len) {
    static _Thread_local struct { uint64_t at, len; } slot;
    slot.at = at;
    slot.len = len;
    return (uint64_t)(uintptr_t)&slot;
}

/* Where the bytes of a `[u8]` are. */
uint64_t bc_address(const uint8_t *xs, size_t len) {
    (void)len;
    return (uint64_t)(uintptr_t)xs;
}

/* Where the compiler must have its memory accesses in order. */
void bc_volatile_point(void) { __asm__ __volatile__("" ::: "memory"); }

/* The environment as NUL-ended entries, as far as `room` goes; answers the room all of it takes. */
extern char **environ;
uint64_t bc_environment(uint8_t *out, size_t room) {
    size_t need = 0;
    for (char **e = environ; e && *e; e++) {
        size_t len = strlen(*e) + 1;
        if (need + len <= room) memcpy(out + need, *e, len);
        need += len;
    }
    return need;
}

/* `lock cmpxchg16b`: `io` holds the value expected and then the new one, each low half first, and
 * is left with what was there. */
void bc_cmpxchg16b(uint64_t at, uint64_t *io) {
    __asm__ __volatile__("lock cmpxchg16b %0"
                         : "+m"(*(unsigned __int128 *)(uintptr_t)at), "+a"(io[0]), "+d"(io[1])
                         : "b"(io[2]), "c"(io[3])
                         : "memory", "cc");
}
