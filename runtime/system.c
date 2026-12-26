/* Starting and waiting for processes, for `std::process::Command`. */
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <signal.h>
#include <spawn.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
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

/* Sockets. Each answers a descriptor, or the negated errno. A program in Rust ignores SIGPIPE, so a
 * write to a closed peer is an error. */
#include <netdb.h>
#include <netinet/in.h>
#include <netinet/tcp.h>
#include <sys/socket.h>
#include <sys/time.h>
#include <sys/un.h>

static int new_socket(int family) {
    signal(SIGPIPE, SIG_IGN);
    int fd = socket(family, SOCK_STREAM | SOCK_CLOEXEC, 0);
    return fd < 0 ? -errno : fd;
}

static int unix_address(const uint8_t *path, size_t len, struct sockaddr_un *a, socklen_t *size) {
    memset(a, 0, sizeof *a);
    a->sun_family = AF_UNIX;
    if (memchr(path, 0, len) || len >= sizeof a->sun_path) return -1;
    memcpy(a->sun_path, path, len);
    *size = offsetof(struct sockaddr_un, sun_path) + len + 1;
    return 0;
}

/* -2000 is a path no address holds, which Rust refuses before it asks. */
int32_t bc_unix_socket(const uint8_t *path, size_t len, _Bool listens) {
    struct sockaddr_un a;
    socklen_t size;
    if (unix_address(path, len, &a, &size)) return -2000;
    int fd = new_socket(AF_UNIX);
    if (fd < 0) return fd;
    int failed = listens ? bind(fd, (struct sockaddr *)&a, size) || listen(fd, -1) : connect(fd, (struct sockaddr *)&a, size);
    if (failed) {
        int e = errno;
        close(fd);
        return -e;
    }
    return fd;
}

int32_t bc_socket_pair(uint8_t *out) {
    signal(SIGPIPE, SIG_IGN);
    int fds[2];
    if (socketpair(AF_UNIX, SOCK_STREAM | SOCK_CLOEXEC, 0, fds)) return -errno;
    memcpy(out, fds, sizeof fds);
    return 0;
}

/* The address of one end as Rust prints it, and its port. */
static int64_t printed_address(struct sockaddr_storage *s, socklen_t size, uint8_t *out, size_t room, uint8_t *port);

/* -1000 less the code of getaddrinfo, when the name is not found. Given room, the name is only looked up:
   each address as it prints and a newline. */
int32_t bc_tcp_socket(const uint8_t *host, size_t len, uint16_t port, _Bool listens, uint8_t *out, size_t room) {
    char *name = terminated(host, len);
    if (!name) return -EINVAL;
    char service[8];
    snprintf(service, sizeof service, "%u", port);
    struct addrinfo hints = {0}, *found = 0;
    hints.ai_socktype = SOCK_STREAM;
    int code = getaddrinfo(name, service, &hints, &found);
    free(name);
    if (code) return -1000 - (code < 0 ? -code : code);
    int got = room ? 0 : -EINVAL;
    for (struct addrinfo *a = found; a; a = a->ai_next) {
        if (room) {
            struct sockaddr_storage s = {0};
            memcpy(&s, a->ai_addr, a->ai_addrlen);
            uint8_t number[2];
            int64_t n = (size_t)got < room ? printed_address(&s, a->ai_addrlen, out + got, room - got - 1, number) : -1;
            if (n >= 0) { got += n; out[got++] = '\n'; }
            continue;
        }
        int fd = new_socket(a->ai_family);
        if (fd < 0) { got = fd; continue; }
        int one = 1;
        if (listens) setsockopt(fd, SOL_SOCKET, SO_REUSEADDR, &one, sizeof one);
        if (listens ? !bind(fd, a->ai_addr, a->ai_addrlen) && !listen(fd, 128) : !connect(fd, a->ai_addr, a->ai_addrlen)) {
            got = fd;
            break;
        }
        got = -errno;
        close(fd);
    }
    freeaddrinfo(found);
    return got;
}

int32_t bc_socket_resolve_error(int32_t code, uint8_t *out, size_t room) {
    const char *text = gai_strerror(-code);
    size_t len = strlen(text);
    if (len > room) len = room;
    memcpy(out, text, len);
    return len;
}

int32_t bc_socket_accept(int32_t fd) {
    int got;
    do got = accept4(fd, 0, 0, SOCK_CLOEXEC); while (got < 0 && errno == EINTR);
    return got < 0 ? -errno : got;
}


int64_t bc_socket_name(int32_t fd, _Bool peer, uint8_t *out, size_t room, uint8_t *port) {
    struct sockaddr_storage s;
    socklen_t size = sizeof s;
    memset(&s, 0, sizeof s);
    if (peer ? getpeername(fd, (struct sockaddr *)&s, &size) : getsockname(fd, (struct sockaddr *)&s, &size)) return -errno;
    return printed_address(&s, size, out, room, port);
}

static int64_t printed_address(struct sockaddr_storage *s, socklen_t size, uint8_t *out, size_t room, uint8_t *port) {
    char text[256] = "";
    uint16_t number = 0;
    if (s->ss_family == AF_UNIX) {
        struct sockaddr_un *u = (struct sockaddr_un *)s;
        size_t len = size - offsetof(struct sockaddr_un, sun_path);
        if (size <= offsetof(struct sockaddr_un, sun_path)) snprintf(text, sizeof text, "(unnamed)");
        else if (!u->sun_path[0]) snprintf(text, sizeof text, "\"%.*s\" (abstract)", (int)len - 1, u->sun_path + 1);
        else snprintf(text, sizeof text, "\"%.*s\" (pathname)", (int)strnlen(u->sun_path, len), u->sun_path);
    } else {
        char host[NI_MAXHOST];
        if (getnameinfo((struct sockaddr *)s, size, host, sizeof host, 0, 0, NI_NUMERICHOST)) return -EINVAL;
        number = ntohs(s->ss_family == AF_INET6 ? ((struct sockaddr_in6 *)s)->sin6_port : ((struct sockaddr_in *)s)->sin_port);
        snprintf(text, sizeof text, s->ss_family == AF_INET6 ? "[%s]:%u" : "%s:%u", host, number);
    }
    size_t len = strlen(text);
    if (len > room) len = room;
    memcpy(out, text, len);
    memcpy(port, &number, sizeof number);
    return len;
}

int32_t bc_socket_shutdown(int32_t fd, int32_t how) { return shutdown(fd, how) ? errno : 0; }

int32_t bc_socket_nonblocking(int32_t fd, _Bool on) {
    int flags = fcntl(fd, F_GETFL);
    return flags < 0 || fcntl(fd, F_SETFL, on ? flags | O_NONBLOCK : flags & ~O_NONBLOCK) ? errno : 0;
}

int32_t bc_socket_nodelay(int32_t fd, _Bool on) {
    int v = on;
    return setsockopt(fd, IPPROTO_TCP, TCP_NODELAY, &v, sizeof v) ? errno : 0;
}

int32_t bc_socket_timeout(int32_t fd, _Bool sends, uint64_t secs, uint32_t nanos) {
    struct timeval t = {0};
    t.tv_sec = secs > INT64_MAX ? INT64_MAX : secs;
    t.tv_usec = nanos / 1000;
    if ((secs || nanos) && !t.tv_sec && !t.tv_usec) t.tv_usec = 1;
    return setsockopt(fd, SOL_SOCKET, sends ? SO_SNDTIMEO : SO_RCVTIMEO, &t, sizeof t) ? errno : 0;
}

int32_t bc_socket_dup(int32_t fd) {
    int got = fcntl(fd, F_DUPFD_CLOEXEC, 0);
    return got < 0 ? -errno : got;
}

int32_t bc_socket_broadcast(int32_t fd, _Bool on) {
    int v = on;
    return setsockopt(fd, SOL_SOCKET, SO_BROADCAST, &v, sizeof v) ? errno : 0;
}

/* The addresses a name and a port stand for, or -1000 less the code of getaddrinfo. */
static int datagram_addresses(const uint8_t *host, size_t len, uint16_t port, struct addrinfo **found) {
    char *name = terminated(host, len);
    if (!name) return -EINVAL;
    char service[8];
    snprintf(service, sizeof service, "%u", port);
    struct addrinfo hints = {0};
    hints.ai_socktype = SOCK_DGRAM;
    int code = getaddrinfo(name, service, &hints, found);
    free(name);
    return code ? -1000 - (code < 0 ? -code : code) : 0;
}

int32_t bc_udp_socket(const uint8_t *host, size_t len, uint16_t port) {
    struct addrinfo *found = 0;
    int got = datagram_addresses(host, len, port, &found);
    if (got) return got;
    got = -EINVAL;
    for (struct addrinfo *a = found; a; a = a->ai_next) {
        int fd = socket(a->ai_family, SOCK_DGRAM | SOCK_CLOEXEC, 0);
        if (fd < 0) { got = -errno; continue; }
        if (!bind(fd, a->ai_addr, a->ai_addrlen)) { got = fd; break; }
        got = -errno;
        close(fd);
    }
    freeaddrinfo(found);
    return got;
}

int32_t bc_udp_toward(int32_t fd, const uint8_t *host, size_t len, uint16_t port, const uint8_t *data, size_t size, _Bool connects) {
    struct addrinfo *found = 0;
    int got = datagram_addresses(host, len, port, &found);
    if (got) return got;
    ssize_t n;
    if (connects) n = connect(fd, found->ai_addr, found->ai_addrlen);
    else do n = sendto(fd, data, size, MSG_NOSIGNAL, found->ai_addr, found->ai_addrlen); while (n < 0 && errno == EINTR);
    got = n < 0 ? -errno : (int)n;
    freeaddrinfo(found);
    return got;
}

int64_t bc_udp_send(int32_t fd, const uint8_t *data, size_t size) {
    ssize_t n;
    do n = send(fd, data, size, MSG_NOSIGNAL); while (n < 0 && errno == EINTR);
    return n < 0 ? -errno : n;
}

int64_t bc_udp_receive(int32_t fd, uint8_t *into, size_t size, uint8_t *text, size_t room, uint8_t *port, size_t port_size, uint8_t *length, size_t length_size) {
    struct sockaddr_storage s;
    socklen_t from = sizeof s;
    memset(&s, 0, sizeof s);
    ssize_t n;
    do n = recvfrom(fd, into, size, 0, (struct sockaddr *)&s, &from); while (n < 0 && errno == EINTR);
    if (n < 0) return -errno;
    int64_t written = printed_address(&s, from, text, room, port);
    uint16_t short_length = written < 0 ? 0 : written;
    memcpy(length, &short_length, sizeof short_length);
    return n;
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
