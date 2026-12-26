/* Standard output, sockets, and the waits for them. */
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <poll.h>
#include <pthread.h>
#include <signal.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/syscall.h>
#include <time.h>
#include <unistd.h>

/* What is written to standard output and has not left yet, as Rust's `Stdout` holds it: up to 1,024
 * bytes since the last line end. */
static pthread_mutex_t out_lock = PTHREAD_MUTEX_INITIALIZER;
static uint8_t out_held[1024];
static size_t out_count;

/* All of it to the descriptor, or the errno, with what did leave in `done`. A program without a
 * standard output writes to nowhere, as in Rust. */
static int out_put(const uint8_t *from, size_t len, size_t *done) {
    for (*done = 0; *done < len;) {
        ssize_t n = write(1, from + *done, len - *done);
        if (n > 0) *done += (size_t)n;
        else if (n == 0) return EIO;
        else if (errno == EBADF) *done = len;
        else if (errno != EINTR) return errno;
    }
    return 0;
}

static int out_empty(void) {
    size_t done;
    int failed = out_put(out_held, out_count, &done);
    memmove(out_held, out_held + done, out_count - done);
    out_count -= done;
    return failed;
}

static int out_hold(const uint8_t *from, size_t len) {
    size_t done;
    int failed = out_count + len > sizeof out_held ? out_empty() : 0;
    if (failed) return failed;
    if (len >= sizeof out_held) return out_put(from, len, &done);
    memcpy(out_held + out_count, from, len);
    out_count += len;
    return 0;
}

/* Writes all of `from`: the whole lines leave at once, the rest waits. 0 or the errno. */
int32_t bc_out(const uint8_t *from, size_t len) {
    size_t lines = len, done;
    while (lines && from[lines - 1] != '\n') lines--;
    pthread_mutex_lock(&out_lock);
    int failed = 0;
    if (!lines) {
        if (out_count && out_held[out_count - 1] == '\n') failed = out_empty();
    } else if (!out_count) failed = out_put(from, lines, &done);
    else if (!(failed = out_hold(from, lines))) failed = out_empty();
    if (!failed && len > lines) failed = out_hold(from + lines, len - lines);
    pthread_mutex_unlock(&out_lock);
    return failed;
}

int32_t bc_out_flush(void) {
    pthread_mutex_lock(&out_lock);
    int failed = out_empty();
    pthread_mutex_unlock(&out_lock);
    return failed;
}

/* The end of the program, where a thread that still writes is not waited for. */
__attribute__((destructor)) static void out_end(void) {
    if (pthread_mutex_trylock(&out_lock)) return;
    out_empty();
    pthread_mutex_unlock(&out_lock);
}

/* Blood ends a program that exits or panics here and not in `exit`, and Rust writes what is held in
 * both. `abort` does not come by. */
void _exit(int status) {
    out_end();
    for (;;) syscall(SYS_exit_group, status);
}

static char *terminated(const uint8_t *at, size_t len) {
    char *s = memchr(at, 0, len) ? 0 : malloc(len + 1);
    if (!s) return 0;
    memcpy(s, at, len);
    s[len] = 0;
    return s;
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

/* The bodies that handlers read from their sockets themselves. A token names one from the time the server hands
 * the request on until it is answered: whoever still holds it then reads nothing more, so that no byte of what
 * comes later on that descriptor is taken. `kept` is what `multipart` keeps there meanwhile. */
struct body { uint64_t token; int fd; bool whole; int64_t taken; uint8_t *kept; size_t len; struct body *next; };
static pthread_mutex_t body_lock = PTHREAD_MUTEX_INITIALIZER;
static struct body *bodies;
static uint64_t body_last;

static struct body *body_of(uint64_t token) {
    struct body *b = bodies;
    while (b && b->token != token) b = b->next;
    return b;
}

/* 0, which names none, where there is no memory: the body then counts as broken off. */
uint64_t bc_body_open(int32_t fd) {
    struct body *b = calloc(1, sizeof *b);
    if (!b) return 0;
    pthread_mutex_lock(&body_lock);
    uint64_t token = b->token = ++body_last;
    b->fd = fd;
    b->next = bodies;
    bodies = b;
    pthread_mutex_unlock(&body_lock);
    return token;
}

/* Waits for bytes, as `bc_serve_recv` answers them; with `peek` they stay in the socket. */
int64_t bc_body_recv(uint64_t token, uint8_t *into, size_t room, bool peek) {
    for (;;) {
        pthread_mutex_lock(&body_lock);
        struct body *b = body_of(token);
        int fd = b ? b->fd : -1;
        ssize_t got = -1;
        int why = EBADF;
        if (b) {
            do got = recv(fd, into, room, MSG_DONTWAIT | (peek ? MSG_PEEK : 0)); while (got < 0 && errno == EINTR);
            why = errno;
            if (got > 0 && !peek) b->taken += got;
        }
        pthread_mutex_unlock(&body_lock);
        if (got >= 0) return got;
        if (why != EAGAIN && why != EWOULDBLOCK) return -2;
        /* Looked at again each second: the request may have been answered meanwhile. */
        poll(&(struct pollfd){fd, POLLIN, 0}, 1, 1000);
    }
}

void bc_body_whole(uint64_t token) {
    pthread_mutex_lock(&body_lock);
    struct body *b = body_of(token);
    if (b) b->whole = true;
    pthread_mutex_unlock(&body_lock);
}

/* Ends the token, and answers how much of the body was read from the socket, or -1 for all of it. */
int64_t bc_body_close(uint64_t token) {
    pthread_mutex_lock(&body_lock);
    struct body **at = &bodies, *b;
    while ((b = *at) && b->token != token) at = &b->next;
    if (b) *at = b->next;
    pthread_mutex_unlock(&body_lock);
    int64_t taken = !b || b->whole ? -1 : b->taken;
    if (b) free(b->kept);
    free(b);
    return taken;
}

void bc_body_keep(uint64_t token, const uint8_t *from, size_t len) {
    uint8_t *copy = malloc(len ? len : 1);
    if (copy) memcpy(copy, from, len);
    pthread_mutex_lock(&body_lock);
    struct body *b = body_of(token);
    uint8_t *old = b ? b->kept : copy;
    if (b) b->kept = copy, b->len = copy ? len : 0;
    pthread_mutex_unlock(&body_lock);
    free(old);
}

/* The length of what is kept, and as much of it as fits, or -1 where the token has ended. */
int64_t bc_body_kept(uint64_t token, uint8_t *into, size_t room) {
    pthread_mutex_lock(&body_lock);
    struct body *b = body_of(token);
    int64_t len = b ? (int64_t)b->len : -1;
    if (b && b->kept) memcpy(into, b->kept, b->len < room ? b->len : room);
    pthread_mutex_unlock(&body_lock);
    return len;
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
