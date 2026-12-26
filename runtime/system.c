/* Starting and waiting for processes, for `std::process::Command`. */
#define _GNU_SOURCE
#include <dlfcn.h>
#include <errno.h>
#include <fcntl.h>
#include <signal.h>
#include <spawn.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include <sys/file.h>
#include <sys/random.h>
#include <sys/wait.h>
#include <unistd.h>
#include <pthread.h>
#include <sys/stat.h>
#include <limits.h>
#include <locale.h>
#include <stdio.h>

extern pthread_rwlock_t bc_environ_lock;

/* The strings of a buffer that ends each with a NUL, as a list that ends with NULL. */
static char **listed(char *at, size_t len, size_t *count) {
    size_t n = 0;
    for (size_t i = 0; i < len; i++) n += at[i] == 0;
    char **out = calloc(n + 1, sizeof *out);
    if (!out) return NULL;
    size_t k = 0;
    for (size_t i = 0; i < len; i += strlen(at + i) + 1) out[k++] = at + i;
    *count = n;
    return out;
}

static int names(const char *entry, const char *edit, size_t len) {
    return strncmp(entry, edit, len) == 0 && entry[len] == '=';
}

/* The environment of the child: ours, or nothing, with the edits applied in order. An edit is
   `NAME=VALUE`, or a bare `NAME` to take away. */
static char **environment(int clear, char **edits, size_t n) {
    size_t kept = 0;
    if (!clear)
        while (environ[kept]) kept++;
    char **out = calloc(kept + n + 1, sizeof *out);
    if (!out) return NULL;
    size_t len = 0;
    for (size_t i = 0; i < kept; i++) out[len++] = environ[i];
    for (size_t e = 0; e < n; e++) {
        const char *eq = strchr(edits[e], '=');
        size_t name = eq ? (size_t)(eq - edits[e]) : strlen(edits[e]);
        size_t to = 0;
        for (size_t i = 0; i < len; i++)
            if (!names(out[i], edits[e], name)) out[to++] = out[i];
        len = to;
        if (eq) out[len++] = edits[e];
    }
    out[len] = NULL;
    return out;
}

/* `execvp`'s search, over the `PATH` the child gets, as Rust does it. */
static int start(pid_t *pid, const char *program, posix_spawn_file_actions_t *actions, posix_spawnattr_t *attr,
                 char **argv, char **envp) {
    if (strchr(program, '/')) return posix_spawn(pid, program, actions, attr, argv, envp);
    const char *path = NULL;
    for (size_t i = 0; envp[i]; i++)
        if (strncmp(envp[i], "PATH=", 5) == 0) path = envp[i] + 5;
    if (!path) path = "/bin:/usr/bin";
    size_t longest = strlen(path) + strlen(program) + 2;
    char *full = malloc(longest);
    if (!full) return ENOMEM;
    int failed = ENOENT, denied = 0;
    for (const char *dir = path;;) {
        const char *end = strchrnul(dir, ':');
        size_t len = (size_t)(end - dir);
        memcpy(full, dir, len);
        if (len) full[len++] = '/';
        strcpy(full + len, program);
        failed = posix_spawn(pid, full, actions, attr, argv, envp);
        if (failed == EACCES) denied = 1;
        else if (failed != ENOENT && failed != ENOTDIR) break;
        if (!*end) break;
        dir = end + 1;
    }
    free(full);
    return failed && denied && (failed == ENOENT || failed == ENOTDIR) ? EACCES : failed;
}

/* What a program is started with, as C strings. */
struct asked { char *text, *name, *cwd, **rest, **changed, **argv, **envp; };

/* Answers 0, or ENOMEM. Asked under the lock of the environment, which `forget` lets go of: no
   other thread changes meanwhile what the child is given. */
static int ask(struct asked *a, const uint8_t *program, size_t program_len, const uint8_t *args, size_t args_len,
               const uint8_t *edits, size_t edits_len, const uint8_t *dir, size_t dir_len, int32_t flags) {
    memset(a, 0, sizeof *a);
    a->text = malloc(program_len + args_len + edits_len + dir_len + 2);
    if (!a->text) return ENOMEM;
    char *argt = a->text + program_len + 1, *envt = argt + args_len;
    a->name = a->text;
    a->cwd = envt + edits_len;
    memcpy(a->name, program, program_len);
    a->name[program_len] = 0;
    memcpy(argt, args, args_len);
    memcpy(envt, edits, edits_len);
    memcpy(a->cwd, dir, dir_len);
    a->cwd[dir_len] = 0;
    size_t argc = 0, envc = 0;
    a->rest = listed(argt, args_len, &argc);
    a->changed = listed(envt, edits_len, &envc);
    a->argv = calloc(argc + 2, sizeof *a->argv);
    a->envp = a->changed ? environment(flags & 1, a->changed, envc) : NULL;
    if (!a->rest || !a->argv || !a->envp) return ENOMEM;
    a->argv[0] = a->name;
    memcpy(a->argv + 1, a->rest, argc * sizeof *a->rest);
    return 0;
}

static void forget(struct asked *a) {
    pthread_rwlock_unlock(&bc_environ_lock);
    free(a->envp);
    free(a->argv);
    free(a->changed);
    free(a->rest);
    free(a->text);
}

/* Starts `program`. `modes` has two bits for each of the three streams: inherit, null or a pipe
   whose other end goes to `fds`. Answers the process, or a negated `errno`. */
int32_t bc_spawn(const uint8_t *program, size_t program_len, const uint8_t *args, size_t args_len,
                 const uint8_t *edits, size_t edits_len, const uint8_t *dir, size_t dir_len, int32_t modes,
                 int32_t flags, int32_t group, int32_t *fds, size_t fds_len) {
    struct asked a;
    pthread_rwlock_rdlock(&bc_environ_lock);
    int failed = ask(&a, program, program_len, args, args_len, edits, edits_len, dir, dir_len, flags);
    int pipes[3][2] = {{-1, -1}, {-1, -1}, {-1, -1}};
    posix_spawn_file_actions_t actions;
    posix_spawnattr_t attr;
    posix_spawn_file_actions_init(&actions);
    posix_spawnattr_init(&attr);
    if (!failed) {
        for (int fd = 0; fd < 3 && !failed; fd++) {
            int mode = modes >> (2 * fd) & 3;
            if (mode == 1) {
                failed = posix_spawn_file_actions_addopen(&actions, fd, "/dev/null", fd ? O_WRONLY : O_RDONLY, 0);
            } else if (mode == 2) {
                if (pipe2(pipes[fd], O_CLOEXEC)) failed = errno;
                else failed = posix_spawn_file_actions_adddup2(&actions, pipes[fd][fd ? 1 : 0], fd);
            }
        }
    }
    if (!failed && (flags & 2)) failed = posix_spawn_file_actions_addchdir_np(&actions, a.cwd);
    pid_t pid = 0;
    if (!failed) {
        /* A Rust program ignores SIGPIPE, so a closed pipe is an error; its children do not. */
        signal(SIGPIPE, SIG_IGN);
        sigset_t none, pipe_only;
        sigemptyset(&none);
        sigemptyset(&pipe_only);
        sigaddset(&pipe_only, SIGPIPE);
        posix_spawnattr_setsigmask(&attr, &none);
        posix_spawnattr_setsigdefault(&attr, &pipe_only);
        short set = POSIX_SPAWN_SETSIGMASK | POSIX_SPAWN_SETSIGDEF;
        if (group >= 0) {
            set |= POSIX_SPAWN_SETPGROUP;
            posix_spawnattr_setpgroup(&attr, group);
        }
        posix_spawnattr_setflags(&attr, set);
        failed = start(&pid, a.name, &actions, &attr, a.argv, a.envp);
    }
    posix_spawn_file_actions_destroy(&actions);
    posix_spawnattr_destroy(&attr);
    for (int fd = 0; fd < 3; fd++) {
        int ours = pipes[fd][fd ? 0 : 1], theirs = pipes[fd][fd ? 1 : 0];
        if (theirs >= 0) close(theirs);
        if (ours >= 0 && failed) close(ours);
        if ((size_t)fd < fds_len) fds[fd] = failed ? -1 : ours;
    }
    forget(&a);
    return failed ? -failed : pid;
}

/* 1 when the process ended, leaving its wait status; 0 while it runs; else a negated `errno`. */
int32_t bc_wait(int32_t pid, bool no_hang, int32_t *status, size_t len) {
    int raw = 0;
    pid_t got;
    do got = waitpid(pid, &raw, no_hang ? WNOHANG : 0);
    while (got < 0 && errno == EINTR);
    if (got < 0) return -errno;
    if (got == 0) return 0;
    if (len) status[0] = raw;
    return 1;
}

int32_t bc_kill(int32_t pid, int32_t signal) { return kill(pid, signal) ? -errno : 0; }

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
    pthread_rwlock_wrlock(&bc_environ_lock);
    int32_t failed = !n || !v || setenv(n, v, 1);
    pthread_rwlock_unlock(&bc_environ_lock);
    free(n);
    free(v);
    return failed;
}

int32_t bc_chmod(const uint8_t *path, size_t path_len, uint32_t mode) {
    char *p = terminated(path, path_len);
    int32_t failed = !p || chmod(p, mode);
    int why = errno;
    free(p);
    errno = why;
    return failed;
}

int32_t bc_unsetenv(const uint8_t *name, size_t name_len) {
    char *n = terminated(name, name_len);
    pthread_rwlock_wrlock(&bc_environ_lock);
    int32_t failed = !n || unsetenv(n);
    pthread_rwlock_unlock(&bc_environ_lock);
    free(n);
    return failed;
}

/* The two below answer the length of the path written to `out`, or a negated `errno`. With `flags` it is a `struct stat`. */
int64_t bc_read_link(int fd, const uint8_t *path, size_t len, uint8_t *out, size_t room, int32_t flags) {
    char *p = terminated(path, len);
    if (!p) return -EINVAL;
    ssize_t n = flags < 0 ? readlinkat(fd, p, (char *)out, room) : fstatat(fd, p, (void *)out, flags);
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
// The thread pool this thread is working for, as `thread.blood` packs it.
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

int32_t bc_flock(int32_t fd, int32_t operation) { return flock(fd, operation) ? errno : 0; }

int32_t bc_set_len(int32_t fd, uint64_t len) { return ftruncate(fd, (off_t)len) ? errno : 0; }
int32_t bc_fchmod(int32_t fd, uint32_t mode) { return fchmod(fd, (mode_t)mode) ? errno : 0; }

int32_t bc_sync(int32_t fd, _Bool data) { return (data ? fdatasync(fd) : fsync(fd)) ? errno : 0; }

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

/* `CommandExt::exec`: this program becomes the other one. Comes back only if it could not, with
   the `errno`. A piped stream is a pipe whose other end closes as the program starts. */
int32_t bc_exec(const uint8_t *program, size_t program_len, const uint8_t *args, size_t args_len,
                const uint8_t *edits, size_t edits_len, const uint8_t *dir, size_t dir_len, int32_t modes,
                int32_t flags, int32_t group) {
    struct asked a;
    pthread_rwlock_wrlock(&bc_environ_lock);
    int failed = ask(&a, program, program_len, args, args_len, edits, edits_len, dir, dir_len, flags);
    for (int fd = 0; fd < 3 && !failed; fd++) {
        int mode = modes >> (2 * fd) & 3, ends[2] = {-1, -1}, to = -1;
        if (mode == 1) to = open("/dev/null", fd ? O_WRONLY : O_RDONLY);
        else if (mode == 2 && !pipe2(ends, O_CLOEXEC)) to = ends[fd ? 1 : 0];
        if (mode && (to < 0 || dup2(to, fd) < 0)) failed = errno;
        else if (mode && to != fd) close(to);
    }
    if (!failed && (flags & 2) && chdir(a.cwd)) failed = errno;
    if (!failed && group >= 0 && setpgid(0, group)) failed = errno;
    if (!failed) {
        sigset_t none;
        sigemptyset(&none);
        pthread_sigmask(SIG_SETMASK, &none, NULL);
        void (*was)(int) = signal(SIGPIPE, SIG_DFL);
        /* The search goes over the `PATH` of the new environment. */
        char **ours = environ;
        environ = a.envp;
        execvp(a.name, a.argv);
        failed = errno;
        environ = ours;
        signal(SIGPIPE, was);
    }
    forget(&a);
    return failed;
}

/* Content encodings, read by the libraries libcurl reads them with. It has them loaded, so they are found
   by name, and one that is not there is refused before anything is asked. Its own decoding is not used: it takes a body
   that is cut off for a whole one, and reads encodings that nobody asked for. */
struct zip {
    const uint8_t *in; unsigned left; unsigned long taken;
    uint8_t *out; unsigned room; unsigned long given;
    const char *msg; void *state, *alloc, *free, *opaque; int kind; unsigned long sum, reserved;
};
struct span { void *at; size_t size, pos; };
#define LIBRARY(coding) ((coding) == 8 ? "libzstd.so.1" : (coding) == 4 ? "libbrotlidec.so.1" : "libz.so.1")

static void *found(int coding, const char *name) {
    void *library = dlopen(LIBRARY(coding), RTLD_LAZY);
    return library ? dlsym(library, name) : NULL;
}

int32_t bc_http_decoder(int32_t coding) {
    return found(coding, coding == 8 ? "ZSTD_decompressStream" : coding == 4 ? "BrotliDecoderDecompressStream" : "inflate") != NULL;
}

typedef int (*adder)(void *, const char *, size_t);

static int unzip(int coding, const char *from, size_t len, adder add, void *into, char *out, size_t room) {
    int (*start)(struct zip *, int, const char *, int) = found(coding, "inflateInit2_");
    int (*run)(struct zip *, int) = found(coding, "inflate"), (*end)(struct zip *) = found(coding, "inflateEnd"), r;
    struct zip z = {0};
    size_t at = 0;
    if (start(&z, coding == 1 ? 31 : 15, "1", sizeof z)) return 0;
    do {
        if (!z.left) {
            z.left = len - at > 1 << 30 ? 1 << 30 : (unsigned)(len - at);
            z.in = (const uint8_t *)from + at;
            at += z.left;
        }
        z.out = (uint8_t *)out;
        z.room = (unsigned)room;
        r = run(&z, 0);
        if ((r == 0 || r == 1) && !add(into, out, room - z.room)) r = -4;
    } while (r == 0);
    end(&z);
    return r == 1;
}

/* Gives `add` what the `len` bytes at `from` say; 0 where they are damaged or end too early. What comes behind
   the end is left out, only zstd goes on with a second one. No bytes at all say nothing. */
int bc_decoded(int coding, const char *from, size_t len, adder add, void *into) {
    static __thread char out[1 << 16];
    size_t r = 1;
    if (!len) return 1;
    if (coding == 8) {
        void *(*make)(void) = found(coding, "ZSTD_createDStream"), *s = make();
        size_t (*run)(void *, struct span *, struct span *) = found(coding, "ZSTD_decompressStream"), (*end)(void *) = found(coding, "ZSTD_freeDStream");
        unsigned (*bad)(size_t) = found(coding, "ZSTD_isError");
        struct span in = {(void *)from, len, 0}, o;
        do {
            o = (struct span){out, sizeof out, 0};
            r = s ? run(s, &o, &in) : 1;
            if (!s || bad(r) || !add(into, out, o.pos)) { r = 1; break; }
        } while (in.pos < in.size || (r && o.pos == o.size));
        end(s);
    } else if (coding == 4) {
        void *(*make)(void *, void *, void *) = found(coding, "BrotliDecoderCreateInstance"), *s = make(NULL, NULL, NULL);
        int (*run)(void *, size_t *, const char **, size_t *, char **, size_t *) = found(coding, "BrotliDecoderDecompressStream"), step = s ? 3 : 0;
        void (*end)(void *) = found(coding, "BrotliDecoderDestroyInstance");
        const char *in = from;
        for (size_t left = len, room; step == 3;) {
            char *at = out;
            room = sizeof out;
            step = run(s, &left, &in, &room, &at, NULL);
            if (!add(into, out, sizeof out - room)) step = 0;
        }
        if (s) end(s);
        r = step != 1;
    } else r = !unzip(coding, from, len, add, into, out, sizeof out);
    return r == 0;
}
