#define _GNU_SOURCE
#include <errno.h>
#include <poll.h>
#include <pthread.h>
#include <sys/socket.h>
#include <fcntl.h>
#include <sys/stat.h>
#include <malloc.h>
#include <signal.h>
#include <stdbool.h>
#include <stdio.h>
#include <unistd.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>
#include <sys/file.h>
#include <sys/random.h>
#include <string.h>
#include <time.h>
#include <math.h>
#include <netdb.h>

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

/* Blood's pool has at most max(256, 16 per processor) OS threads. A task that waits keeps its
 * one, so what is queued behind that many waiting tasks never runs, and they may wait for it for
 * ever. Rust has no such limit: a program that meets it is ended and told why. */
static uint64_t threads_made, threads_begun, threads_ended;

/* Past this many in flight the pool may be full: it is never smaller. */
#define MANY_THREADS 200

/* Ends the program once a thread has waited for a turn through five seconds in which none began
 * or ended and nothing ran. */
static void *watch_threads(void *unused) {
    (void)unused;
    uint64_t began = 0, ended = 0, used = 0;
    for (unsigned still = 0; still < 5;) {
        sleep(1);
        uint64_t m = __atomic_load_n(&threads_made, __ATOMIC_SEQ_CST);
        uint64_t b = __atomic_load_n(&threads_begun, __ATOMIC_SEQ_CST);
        uint64_t e = __atomic_load_n(&threads_ended, __ATOMIC_SEQ_CST);
        struct timespec spent;
        clock_gettime(CLOCK_PROCESS_CPUTIME_ID, &spent);
        uint64_t ms = (uint64_t)spent.tv_sec * 1000 + (uint64_t)spent.tv_nsec / 1000000;
        still = m > b && b - e >= MANY_THREADS && b == began && e == ended && ms - used < 50 ? still + 1 : 0;
        began = b, ended = e, used = ms;
    }
    fprintf(stderr, "more than %llu threads waiting at once: Blood's pool cannot run them\n", (unsigned long long)(began - ended));
    _exit(101);
}

static void start_watch(void) {
    pthread_t watch;
    if (!pthread_create(&watch, NULL, watch_threads, NULL)) pthread_detach(watch);
}

void bc_thread_made(void) {
    static pthread_once_t once = PTHREAD_ONCE_INIT;
    uint64_t m = __atomic_add_fetch(&threads_made, 1, __ATOMIC_SEQ_CST);
    if (m - __atomic_load_n(&threads_ended, __ATOMIC_SEQ_CST) >= MANY_THREADS) pthread_once(&once, start_watch);
}

/* Whether the pool has a thread for one more: `Builder::spawn` answers an error otherwise. */
bool bc_thread_room(void) {
    cpu_set_t set;
    uint64_t n = sched_getaffinity(0, sizeof set, &set) ? 1 : (uint64_t)CPU_COUNT(&set);
    uint64_t most = 16 * (n < 4096 ? n : 4096);
    uint64_t live = __atomic_load_n(&threads_made, __ATOMIC_SEQ_CST) - __atomic_load_n(&threads_ended, __ATOMIC_SEQ_CST);
    return live < (most > 256 ? most : 256) - 2;
}

uint64_t bc_enter_thread(uint64_t id) {
    __atomic_add_fetch(&threads_begun, 1, __ATOMIC_SEQ_CST);
    struct outer *o = malloc(sizeof *o);
    if (!o) abort();
    *o = (struct outer){ own_index, outers };
    outers = o, own_index = 0;
    uint64_t before = own_thread;
    own_thread = id;
    return before;
}

void bc_leave_thread(uint64_t before) {
    __atomic_add_fetch(&threads_ended, 1, __ATOMIC_SEQ_CST);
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

int32_t bc_flock(int32_t fd, int32_t operation) { return flock(fd, operation) ? errno : 0; }

int32_t bc_set_len(int32_t fd, uint64_t len) { return ftruncate(fd, (off_t)len) ? errno : 0; }
int32_t bc_fchmod(int32_t fd, uint32_t mode) { return fchmod(fd, (mode_t)mode) ? errno : 0; }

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

/* Held by all that read or change the environment, as Rust does. */
pthread_rwlock_t bc_environ_lock = PTHREAD_RWLOCK_INITIALIZER;
/* The environment as NUL-ended entries, as far as `room` goes; answers the room all of it takes. */
uint64_t bc_environment(uint8_t *out, size_t room) {
    size_t need = 0;
    pthread_rwlock_rdlock(&bc_environ_lock);
    for (char **e = environ; e && *e; e++) {
        size_t len = strlen(*e) + 1;
        if (need + len <= room) memcpy(out + need, *e, len);
        need += len;
    }
    pthread_rwlock_unlock(&bc_environ_lock);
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

#define ONE(n) double bc_##n(double x) { return n(x); } float bc_##n##f(float x) { return n##f(x); }
#define TWO(n) double bc_##n(double x, double y) { return n(x, y); } float bc_##n##f(float x, float y) { return n##f(x, y); }

ONE(sin)
ONE(cos)
ONE(tan)
ONE(asin)
ONE(acos)
ONE(atan)
ONE(sinh)
ONE(cosh)
ONE(tanh)
ONE(asinh)
ONE(acosh)
ONE(exp)
ONE(exp2)
ONE(expm1)
ONE(log)
ONE(log1p)
ONE(log2)
ONE(log10)
TWO(atan2)
TWO(pow)
TWO(hypot)

/* Rust links its own `cbrt`, which is correctly rounded; glibc's can be one unit off. */

/* Whether the cube root of `x > 0` lies below the midpoint of `y` and the float above it. The
   midpoint is `m * 2^(ye - 54)` with `m` odd, so its cube is never `x` itself. */
static int above(double y, double x) {
    int ye, xe;
    uint64_t m = 2 * (uint64_t)ldexp(frexp(y, &ye), 53) + 1;
    uint64_t of = (uint64_t)ldexp(frexp(x, &xe), 53);
    unsigned __int128 square = (unsigned __int128)m * m;
    unsigned __int128 low = (unsigned __int128)(uint64_t)square * m;
    unsigned __int128 cube_over_2_64 = (square >> 64) * m + (low >> 64);
    return (uint64_t)(cube_over_2_64 >> (xe - 3 * ye + 109 - 64)) >= of;
}

double bc_cbrt(double x) {
    if (x == 0 || !isfinite(x))
        return cbrt(x);
    double a = fabs(x), y = cbrt(a);
    while (!above(y, a))
        y = nextafter(y, INFINITY);
    while (above(nextafter(y, 0), a))
        y = nextafter(y, 0);
    return copysign(y, x);
}

float bc_cbrtf(float x) { return (float)bc_cbrt(x); }

/* The mapped HTTP server's waits and sockets (serve.blood). `got` is what happened to each of
 * `want`: 1 to read, 2 to write; a failed or closed one counts as both. */
int32_t bc_serve_poll(const int32_t *fds, size_t n, const int32_t *want, size_t wanted, int32_t *got, size_t room, int32_t millis) {
    if (wanted != n) return -EINVAL;
    struct pollfd *all = malloc((n ? n : 1) * sizeof *all);
    if (!all) return -ENOMEM;
    for (size_t i = 0; i < n; i++)
        all[i] = (struct pollfd){fds[i], (want[i] & 1 ? POLLIN : 0) | (want[i] & 2 ? POLLOUT : 0), 0};
    int ready;
    do ready = poll(all, n, millis); while (ready < 0 && errno == EINTR);
    int failed = ready < 0 ? -errno : 0;
    for (size_t i = 0; i < n && i < room; i++) {
        int broken = all[i].revents & (POLLERR | POLLHUP | POLLNVAL);
        got[i] = failed ? 0 : (all[i].revents & POLLIN || broken ? 1 : 0) | (all[i].revents & POLLOUT || broken ? 2 : 0);
    }
    free(all);
    return failed ? failed : ready;
}

int32_t bc_serve_accept(int32_t fd) {
    int got;
    do got = accept4(fd, 0, 0, SOCK_CLOEXEC | SOCK_NONBLOCK); while (got < 0 && errno == EINTR);
    return got < 0 ? -errno : got;
}

/* The bytes read, 0 at the end, -1 where nothing is there yet and -2 where the socket failed. */
int64_t bc_serve_recv(int32_t fd, uint8_t *into, size_t room) {
    ssize_t got;
    do got = recv(fd, into, room, MSG_DONTWAIT); while (got < 0 && errno == EINTR);
    return got >= 0 ? got : errno == EAGAIN || errno == EWOULDBLOCK ? -1 : -2;
}

int64_t bc_serve_send(int32_t fd, const uint8_t *from, size_t len) {
    ssize_t put;
    do put = send(fd, from, len, MSG_DONTWAIT | MSG_NOSIGNAL); while (put < 0 && errno == EINTR);
    return put >= 0 ? put : errno == EAGAIN || errno == EWOULDBLOCK ? -1 : -2;
}

/* A pipe that wakes a poll: neither end waits. */
int32_t bc_serve_pipe(int32_t *ends, size_t n) {
    return n != 2 || pipe2(ends, O_CLOEXEC | O_NONBLOCK) ? -1 : 0;
}

/* The pipe of this thread that wakes a wait of its for a socket, made once. */
static _Thread_local int bc_woken[2] = {-1, -1};

int32_t bc_waker(int32_t *ends, size_t n) {
    if (n != 2 || (bc_woken[0] < 0 && pipe2(bc_woken, O_CLOEXEC | O_NONBLOCK))) return -1;
    ends[0] = bc_woken[0];
    ends[1] = bc_woken[1];
    return 0;
}

void bc_serve_wake(int32_t fd) {
    uint8_t one = 1;
    if (write(fd, &one, 1) < 0) return; /* a full pipe wakes as well */
}

void bc_serve_drain(int32_t fd) {
    uint8_t all[256];
    while (read(fd, all, sizeof all) > 0) {}
}

/* The lock the running future of a `join!` holds, one more than its number, or 0 (thread.blood). */
static _Thread_local uint64_t bc_turned;

uint64_t bc_turn(void) { return bc_turned; }

void bc_set_turn(uint64_t n) { bc_turned = n; }

/* Waits until one of the two descriptors has something to read or has ended: bit 0 for the
   first, bit 1 for the second. A negative descriptor is left out. */
int32_t bc_ready(int32_t first, int32_t second) {
    struct pollfd both[2] = {{first, POLLIN, 0}, {second, POLLIN, 0}};
    int got;
    do got = poll(both, 2, -1);
    while (got < 0 && errno == EINTR);
    if (got < 0) return -errno;
    return (both[0].revents != 0) | (both[1].revents != 0) << 1;
}

/* Waits until `fd` can be read, or written when `write` is not 0, for `most_ms` at most. 0 when
 * ready, 1 when the time passed, or the negated errno; a closed or failed socket counts as ready, and
 * the call that follows answers why. */
static _Thread_local uint64_t bc_polled;

/* How often this thread has slept in a wait for a socket: what an idle wait costs. */
uint64_t bc_polls(void) { return bc_polled; }

int32_t bc_wait_fd(int32_t fd, int32_t write, int32_t most_ms) {
    bc_polled++;
    struct pollfd one = {fd, write ? POLLOUT : POLLIN, 0};
    int got;
    do got = poll(&one, 1, most_ms);
    while (got < 0 && errno == EINTR);
    return got < 0 ? -errno : got == 0;
}


/* Signals a program listens for: each arrival is counted, and a listener waits for the count to
 * pass the one it saw. */
static volatile uint32_t signals_seen[65];

static void count_signal(int sig) { __atomic_add_fetch(&signals_seen[sig], 1, __ATOMIC_SEQ_CST); }

/* The arrivals of `sig` so far, listening for it from now on. Negative when it cannot be caught. */
int64_t bc_signal_listen(int32_t sig) {
    if (sig <= 0 || sig > 64 || sig == SIGKILL || sig == SIGSTOP || sig == SIGILL || sig == SIGFPE ||
        sig == SIGSEGV)
        return -1;
    struct sigaction action;
    memset(&action, 0, sizeof action);
    action.sa_handler = count_signal;
    action.sa_flags = SA_RESTART;
    if (sigaction(sig, &action, NULL) != 0) return -1;
    return __atomic_load_n(&signals_seen[sig], __ATOMIC_SEQ_CST);
}

int64_t bc_signal_count(int32_t sig) { return __atomic_load_n(&signals_seen[sig], __ATOMIC_SEQ_CST); }

/* The watch of the running task: what its waits ask besides what they wait for (runtime/tokio.blood).
 * A task is a thread. 0 is none. */
static _Thread_local uint64_t bc_watched;

uint64_t bc_watch(void) { return bc_watched; }

void bc_set_watch(uint64_t id) { bc_watched = id; }

/* All of `n` bytes from the kernel, or its errno: a signal is waited out, a short answer asked on. */
int32_t bc_getrandom(uint8_t *out, size_t n) {
    for (size_t at = 0; at < n;) {
        ssize_t got = getrandom(out + at, n - at, 0);
        if (got < 0 && errno != EINTR) return errno;
        if (got > 0) at += (size_t)got;
    }
    return 0;
}

/* When the file was made, in nanoseconds, or INT64_MIN where that is not recorded: `stat` has no
 * field for it. */
int64_t bc_birth_ns(int32_t fd) {
    struct statx got;
    if (statx(fd, "", AT_EMPTY_PATH, STATX_BTIME, &got) != 0 || !(got.stx_mask & STATX_BTIME)) return INT64_MIN;
    return (int64_t)got.stx_btime.tv_sec * 1000000000 + got.stx_btime.tv_nsec;
}

/* `connect` to a numeric address that waits no longer than `millis`. */
int32_t bc_tcp_connect_within(const uint8_t *host, size_t len, uint16_t port, int32_t millis) {
    char name[64], service[8];
    if (len >= sizeof name) return -EINVAL;
    memcpy(name, host, len);
    name[len] = 0;
    snprintf(service, sizeof service, "%u", port);
    struct addrinfo hints = {0}, *found = 0;
    hints.ai_socktype = SOCK_STREAM;
    hints.ai_flags = AI_NUMERICHOST;
    if (getaddrinfo(name, service, &hints, &found)) return -EINVAL;
    int fd = socket(found->ai_family, SOCK_STREAM | SOCK_CLOEXEC | SOCK_NONBLOCK, 0);
    int got = fd < 0 ? -errno : fd;
    if (fd >= 0 && connect(fd, found->ai_addr, found->ai_addrlen)) {
        int failed = errno;
        if (failed == EINPROGRESS) {
            struct pollfd wait = {fd, POLLOUT, 0};
            struct timespec now, end;
            clock_gettime(CLOCK_MONOTONIC, &end);
            int64_t until = (int64_t)end.tv_sec * 1000 + end.tv_nsec / 1000000 + millis, left = millis;
            int ready;
            while ((ready = poll(&wait, 1, left)) < 0 && errno == EINTR) {
                clock_gettime(CLOCK_MONOTONIC, &now);
                left = until - ((int64_t)now.tv_sec * 1000 + now.tv_nsec / 1000000);
                if (left < 0) left = 0;
            }
            socklen_t size = sizeof failed;
            if (ready == 0) failed = ETIMEDOUT;
            else if (ready < 0 || getsockopt(fd, SOL_SOCKET, SO_ERROR, &failed, &size)) failed = errno;
        }
        if (failed) got = -failed;
    }
    if (got >= 0) fcntl(fd, F_SETFL, fcntl(fd, F_GETFL) & ~O_NONBLOCK);
    else if (fd >= 0) close(fd);
    freeaddrinfo(found);
    return got;
}
