/* Starting and waiting for processes, for `std::process::Command`. */
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <poll.h>
#include <signal.h>
#include <spawn.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include <sys/wait.h>
#include <unistd.h>

extern char **environ;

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

/* Starts `program`. `modes` has two bits for each of the three streams: inherit, null or a pipe
   whose other end goes to `fds`. Answers the process, or a negated `errno`. */
int32_t bc_spawn(const uint8_t *program, size_t program_len, const uint8_t *args, size_t args_len,
                 const uint8_t *edits, size_t edits_len, const uint8_t *dir, size_t dir_len, int32_t modes,
                 int32_t flags, int32_t group, int32_t *fds, size_t fds_len) {
    char *text = malloc(program_len + args_len + edits_len + dir_len + 2);
    if (!text) return -ENOMEM;
    char *name = text, *argt = name + program_len + 1, *envt = argt + args_len, *cwd = envt + edits_len;
    memcpy(name, program, program_len);
    name[program_len] = 0;
    memcpy(argt, args, args_len);
    memcpy(envt, edits, edits_len);
    memcpy(cwd, dir, dir_len);
    cwd[dir_len] = 0;

    size_t argc = 0, envc = 0;
    char **rest = listed(argt, args_len, &argc), **changed = listed(envt, edits_len, &envc);
    char **argv = calloc(argc + 2, sizeof *argv);
    char **envp = changed ? environment(flags & 1, changed, envc) : NULL;
    int failed = !rest || !argv || !envp ? ENOMEM : 0;
    int pipes[3][2] = {{-1, -1}, {-1, -1}, {-1, -1}};
    posix_spawn_file_actions_t actions;
    posix_spawnattr_t attr;
    posix_spawn_file_actions_init(&actions);
    posix_spawnattr_init(&attr);
    if (!failed) {
        argv[0] = name;
        memcpy(argv + 1, rest, argc * sizeof *rest);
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
    if (!failed && (flags & 2)) failed = posix_spawn_file_actions_addchdir_np(&actions, cwd);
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
        failed = start(&pid, name, &actions, &attr, argv, envp);
    }
    posix_spawn_file_actions_destroy(&actions);
    posix_spawnattr_destroy(&attr);
    for (int fd = 0; fd < 3; fd++) {
        int ours = pipes[fd][fd ? 0 : 1], theirs = pipes[fd][fd ? 1 : 0];
        if (theirs >= 0) close(theirs);
        if (ours >= 0 && failed) close(ours);
        if ((size_t)fd < fds_len) fds[fd] = failed ? -1 : ours;
    }
    free(envp);
    free(argv);
    free(changed);
    free(rest);
    free(text);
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
