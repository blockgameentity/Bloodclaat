/* The C of the mapped crates that call a library of the system, which only some programs link: each part
   is compiled where the translator defines its macro, and then the package links its library. */
#ifdef BLOODCLAAT_CURL
/* One HTTP request over libcurl, for `reqwest`. Nothing here calls back into Blood: the response is
   gathered whole and copied out afterwards. */
#include <pthread.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

/* What is used of libcurl, declared here: the package then needs the library and no header, whose
   place differs from one system to the next. libcurl keeps these numbers. */
typedef void CURL;
typedef int CURLcode;
struct curl_slist;
typedef long long curl_off;
int curl_global_init(long flags);
CURL *curl_easy_init(void);
CURLcode curl_easy_setopt(CURL *curl, int option, ...);
CURLcode curl_easy_perform(CURL *curl);
CURLcode curl_easy_getinfo(CURL *curl, int info, ...);
void curl_easy_reset(CURL *curl);
void curl_easy_cleanup(CURL *curl);
/* The multi interface runs a transfer in steps, between which it can be given up. */
typedef void CURLM;
struct CURLMsg { int msg; CURL *easy; union { void *whatever; CURLcode result; } data; };
CURLM *curl_multi_init(void);
int curl_multi_add_handle(CURLM *multi, CURL *curl);
int curl_multi_remove_handle(CURLM *multi, CURL *curl);
int curl_multi_perform(CURLM *multi, int *running);
int curl_multi_poll(CURLM *multi, void *fds, unsigned int count, int timeout_ms, int *ready);
struct CURLMsg *curl_multi_info_read(CURLM *multi, int *left);
int curl_multi_cleanup(CURLM *multi);
struct curl_slist *curl_slist_append(struct curl_slist *list, const char *line);
void curl_slist_free_all(struct curl_slist *list);
struct curl_blob { void *data; size_t len; unsigned int flags; };
enum {
    OPT_SSLCERT_BLOB = 40291, OPT_SSLKEY_BLOB = 40292, OPT_CAINFO_BLOB = 40309, INFO_CAINFO = 0x10003d, BLOB_COPY = 1,
    ONLY_ROOTS = 1, UNCHECKED = 2,
    GLOBAL_DEFAULT = 3, OUT_OF_MEMORY = 27, TLS_1_2 = 6, FOLLOW_BY_CODE = 2,
    OPT_WRITEDATA = 10001, OPT_URL = 10002, OPT_PROXY = 10004, OPT_WRITEFUNCTION = 20011,
    OPT_COPYPOSTFIELDS = 10165, OPT_HTTPHEADER = 10023, OPT_HEADERDATA = 10029, OPT_SSLVERSION = 32,
    OPT_CUSTOMREQUEST = 10036, OPT_NOBODY = 44, OPT_FOLLOWLOCATION = 52, OPT_SSL_VERIFYPEER = 64,
    OPT_MAXREDIRS = 68, OPT_HEADERFUNCTION = 20079, OPT_SSL_VERIFYHOST = 81, OPT_NOSIGNAL = 99,
    OPT_POSTFIELDSIZE_LARGE = 30120, OPT_TIMEOUT_MS = 155, OPT_PROTOCOLS_STR = 10318,
    OPT_REDIR_PROTOCOLS_STR = 10319, OPT_AUTOREFERER = 58, OPT_CONNECTTIMEOUT_MS = 156, INFO_EFFECTIVE_URL = 0x100001, INFO_RESPONSE_CODE = 0x200002,
};

/* What a part of an answer is. */
enum { BODY, HEADERS, URL, PARTS };

struct text { char *at; size_t len, room; };
/* What a transfer run in steps still holds is in `multi` and the fields after it. */
struct answer {
    struct text part[PARTS];
    CURLM *multi;
    CURL *curl;
    struct curl_slist *list;
    uint64_t client;
    CURLcode code;
    long status;
};

static int add(struct text *t, const char *from, size_t n) {
    if (t->len + n + 1 > t->room) {
        size_t room = t->room ? t->room : 256;
        while (room < t->len + n + 1) room *= 2;
        char *at = realloc(t->at, room);
        if (!at) return 0;
        t->at = at;
        t->room = room;
    }
    memcpy(t->at + t->len, from, n);
    t->len += n;
    t->at[t->len] = 0;
    return 1;
}

static size_t on_body(char *from, size_t size, size_t n, void *into) {
    struct answer *a = into;
    return add(&a->part[BODY], from, size * n) ? size * n : 0;
}

static size_t on_header(char *from, size_t size, size_t n, void *into) {
    struct answer *a = into;
    /* A status line starts the headers of the response after a redirect or a `100 Continue`. */
    if (size * n >= 5 && !memcmp(from, "HTTP/", 5)) a->part[HEADERS].len = 0;
    return add(&a->part[HEADERS], from, size * n) ? size * n : 0;
}

/* Handles not in use, with what they keep: open connections, names looked up, TLS sessions. Each is
   used by one thread at a time, and only for clients of the same settings (`client`). */
#define IDLE 32
static struct { CURL *curl; CURLM *multi; uint64_t client; } idle[IDLE];
static size_t idles;
static pthread_mutex_t held = PTHREAD_MUTEX_INITIALIZER;
static pthread_once_t once = PTHREAD_ONCE_INIT;
extern pthread_rwlock_t bc_environ_lock;

static void start_curl(void) { curl_global_init(GLOBAL_DEFAULT); }

static CURL *take(uint64_t client, CURLM **multi) {
    CURL *out = NULL;
    *multi = NULL;
    pthread_once(&once, start_curl);
    pthread_mutex_lock(&held);
    for (size_t i = idles; i-- > 0;)
        if (idle[i].client == client) {
            out = idle[i].curl;
            *multi = idle[i].multi;
            idle[i] = idle[--idles];
            break;
        }
    pthread_mutex_unlock(&held);
    if (out) curl_easy_reset(out);
    return out ? out : curl_easy_init();
}

static void put(CURL *curl, CURLM *multi, uint64_t client) {
    CURL *gone = NULL;
    CURLM *held_by_gone = NULL;
    pthread_mutex_lock(&held);
    if (idles == IDLE) {
        gone = idle[0].curl;
        held_by_gone = idle[0].multi;
        memmove(idle, idle + 1, (IDLE - 1) * sizeof *idle);
        idles--;
    }
    idle[idles].curl = curl;
    idle[idles].multi = multi;
    idle[idles++].client = client;
    pthread_mutex_unlock(&held);
    if (gone) curl_easy_cleanup(gone);
    if (held_by_gone) curl_multi_cleanup(held_by_gone);
}

static char *copied(const uint8_t *from, size_t len) {
    char *out = malloc(len + 1);
    if (!out) return NULL;
    memcpy(out, from, len);
    out[len] = 0;
    return out;
}

/* The system's root certificates, where libcurl says they are, then `roots`: what is given to
   libcurl takes the place of its file, so those added keep the system's beside them. */
static int trust_roots(CURL *curl, const uint8_t *roots, size_t len, int only) {
    struct text all = {0};
    int ok = 1;
    if (!only) {
        pthread_rwlock_rdlock(&bc_environ_lock);
        const char *path = getenv("SSL_CERT_FILE");
        if (!path) curl_easy_getinfo(curl, INFO_CAINFO, &path);
        FILE *f = path ? fopen(path, "rb") : NULL;
        pthread_rwlock_unlock(&bc_environ_lock);
        if (f) {
            char buf[4096];
            size_t n;
            while (ok && (n = fread(buf, 1, sizeof buf, f)) > 0) ok = add(&all, buf, n);
            fclose(f);
            ok = ok && add(&all, "\n", 1);
        }
    }
    ok = ok && add(&all, (const char *)roots, len);
    if (ok) {
        struct curl_blob blob = {all.at, all.len, BLOB_COPY};
        curl_easy_setopt(curl, OPT_CAINFO_BLOB, &blob);
    }
    free(all.at);
    return ok;
}

/* Reads what the transfer came to and lets go of its handle. One given up is cleaned up: its connection
   is in the middle of an answer and cannot be used again. */
static void finish(struct answer *a, int given_up) {
    if (!a->curl) return;
    if (!given_up) {
        curl_easy_getinfo(a->curl, INFO_RESPONSE_CODE, &a->status);
        char *at = NULL;
        curl_easy_getinfo(a->curl, INFO_EFFECTIVE_URL, &at);
        if (at && !add(&a->part[URL], at, strlen(at))) a->code = OUT_OF_MEMORY;
    }
    if (a->multi) curl_multi_remove_handle(a->multi, a->curl);
    if (given_up) {
        curl_easy_cleanup(a->curl);
        if (a->multi) curl_multi_cleanup(a->multi);
    } else {
        put(a->curl, a->multi, a->client);
    }
    a->curl = NULL;
    a->multi = NULL;
    curl_slist_free_all(a->list);
    a->list = NULL;
}

/* Sends the request and answers the response, or NULL where there is no memory for one. `result`
   holds the status, then libcurl's code. `headers` are lines that each end with a NUL. Where `stepped`,
   nothing is waited for: `bc_http_step` runs the transfer and `bc_http_end` ends it. */
int64_t bc_http_perform(uint64_t client, const uint8_t *method, size_t method_len, const uint8_t *url, size_t url_len,
                        const uint8_t *headers, size_t headers_len, const uint8_t *body, size_t body_len, int32_t has_body,
                        int64_t timeout_ms, int64_t connect_ms, int32_t redirects, int32_t https_only, const uint8_t *roots,
                        size_t roots_len, const uint8_t *identity, size_t identity_len, int32_t trust, int32_t *result,
                        size_t result_len, int32_t stepped) {
    struct answer *a = calloc(1, sizeof *a);
    char *verb = copied(method, method_len), *to = copied(url, url_len), *lines = copied(headers, headers_len);
    struct curl_slist *list = NULL;
    CURL *curl = NULL;
    CURLM *multi = NULL;
    if (a) a->code = OUT_OF_MEMORY;
    if (!a || !verb || !to || !lines || result_len < 2) goto done;
    curl = take(client, &multi);
    a->curl = curl;
    a->multi = multi;
    a->client = client;
    if (!curl) goto done;
    for (size_t i = 0; i < headers_len; i += strlen(lines + i) + 1) {
        struct curl_slist *next = curl_slist_append(list, lines + i);
        if (!next) goto done;
        a->list = list = next;
    }
    /* libcurl would wait for a `100 Continue` before a large body; reqwest does not. */
    {
        struct curl_slist *next = curl_slist_append(list, "Expect:");
        if (!next) goto done;
        a->list = list = next;
    }
    curl_easy_setopt(curl, OPT_NOSIGNAL, 1L);
    curl_easy_setopt(curl, OPT_URL, to);
    curl_easy_setopt(curl, OPT_PROTOCOLS_STR, https_only ? "https" : "http,https");
    curl_easy_setopt(curl, OPT_REDIR_PROTOCOLS_STR, https_only ? "https" : "http,https");
    curl_easy_setopt(curl, OPT_SSL_VERIFYPEER, trust & UNCHECKED ? 0L : 1L);
    curl_easy_setopt(curl, OPT_SSL_VERIFYHOST, trust & UNCHECKED ? 0L : 2L);
    if (roots_len && !trust_roots(curl, roots, roots_len, trust & ONLY_ROOTS)) goto done;
    if (identity_len) {
        struct curl_blob blob = {(void *)identity, identity_len, BLOB_COPY};
        curl_easy_setopt(curl, OPT_SSLCERT_BLOB, &blob);
        curl_easy_setopt(curl, OPT_SSLKEY_BLOB, &blob);
    }
    curl_easy_setopt(curl, OPT_SSLVERSION, (long)TLS_1_2);
    /* A libcurl older than 8.13 takes this as plain following. */
    curl_easy_setopt(curl, OPT_FOLLOWLOCATION, redirects < 0 ? 0L : (long)FOLLOW_BY_CODE);
    curl_easy_setopt(curl, OPT_MAXREDIRS, redirects < 0 ? 0L : (long)redirects);
    curl_easy_setopt(curl, OPT_AUTOREFERER, 1L);
    /* libcurl reads `http_proxy` in lower case only. */
    pthread_rwlock_rdlock(&bc_environ_lock);
    if (!strncmp(to, "http://", 7) && !getenv("http_proxy")) {
        const char *proxy = getenv("HTTP_PROXY");
        if (proxy && *proxy && !getenv("REQUEST_METHOD")) curl_easy_setopt(curl, OPT_PROXY, proxy);
    }
    pthread_rwlock_unlock(&bc_environ_lock);
    if (has_body) {
        curl_easy_setopt(curl, OPT_POSTFIELDSIZE_LARGE, (curl_off)body_len);
        curl_easy_setopt(curl, OPT_COPYPOSTFIELDS, body_len ? (const char *)body : "");
    }
    if (!strcmp(verb, "HEAD")) curl_easy_setopt(curl, OPT_NOBODY, 1L);
    else if (strcmp(verb, "GET") ? !(has_body && !strcmp(verb, "POST")) : has_body) curl_easy_setopt(curl, OPT_CUSTOMREQUEST, verb);
    curl_easy_setopt(curl, OPT_HTTPHEADER, list);
    curl_easy_setopt(curl, OPT_WRITEFUNCTION, on_body);
    curl_easy_setopt(curl, OPT_WRITEDATA, a);
    curl_easy_setopt(curl, OPT_HEADERFUNCTION, on_header);
    curl_easy_setopt(curl, OPT_HEADERDATA, a);
    if (timeout_ms >= 0) curl_easy_setopt(curl, OPT_TIMEOUT_MS, (long)(timeout_ms > 0 ? timeout_ms : 1));
    if (connect_ms >= 0) curl_easy_setopt(curl, OPT_CONNECTTIMEOUT_MS, (long)(connect_ms > 0 ? connect_ms : 1));
    if (stepped) {
        if (!a->multi) a->multi = curl_multi_init();
        if (!a->multi || curl_multi_add_handle(a->multi, curl)) goto done;
        a->code = -1;
    } else {
        a->code = curl_easy_perform(curl);
    }
done:
    if (a && a->code >= 0) finish(a, 0);
    free(verb);
    free(to);
    free(lines);
    if (result_len >= 2) {
        result[0] = a ? (int32_t)a->status : 0;
        result[1] = a ? (int32_t)a->code : OUT_OF_MEMORY;
    }
    return (int64_t)(intptr_t)a;
}

/* Runs a transfer for up to `ms` milliseconds; 1 once it is over. */
int32_t bc_http_step(int64_t h, int32_t ms) {
    struct answer *a = (struct answer *)(intptr_t)h;
    if (!a->curl) return 1;
    int running = 0, left = 0;
    if (!curl_multi_perform(a->multi, &running) && running) {
        curl_multi_poll(a->multi, NULL, 0, ms, NULL);
        return 0;
    }
    struct CURLMsg *m;
    a->code = OUT_OF_MEMORY;
    while ((m = curl_multi_info_read(a->multi, &left)))
        if (m->msg == 1 && m->easy == a->curl) a->code = m->data.result;
    return 1;
}

/* Ends a transfer run in steps, `given_up` before its end or not; `result` as `bc_http_perform`. */
void bc_http_end(int64_t h, int32_t given_up, int32_t *result, size_t result_len) {
    struct answer *a = (struct answer *)(intptr_t)h;
    finish(a, given_up);
    if (result_len >= 2) {
        result[0] = (int32_t)a->status;
        result[1] = (int32_t)a->code;
    }
}

uint64_t bc_http_length(int64_t h, int32_t part) { return ((struct answer *)(intptr_t)h)->part[part].len; }

void bc_http_copy(int64_t h, int32_t part, uint8_t *into, size_t len) {
    struct text *t = &((struct answer *)(intptr_t)h)->part[part];
    if (len && t->len >= len) memcpy(into, t->at, len);
}

/* Puts what the body of `h` says in the place of it, 0 where it is damaged or ends too early (`system.c`). */
int bc_decoded(int coding, const char *from, size_t len, int (*add)(void *, const char *, size_t), void *into);
static int add_to(void *into, const char *from, size_t n) { return add(into, from, n); }
int32_t bc_http_decode(int64_t h, int32_t coding) {
    struct text *t = &((struct answer *)(intptr_t)h)->part[BODY], to = {0};
    int whole = bc_decoded(coding, t->at, t->len, add_to, &to);
    free(t->at);
    *t = to;
    return whole;
}

void bc_http_free(int64_t h) {
    struct answer *a = (struct answer *)(intptr_t)h;
    if (!a) return;
    for (int i = 0; i < PARTS; i++) free(a->part[i].at);
    free(a);
}
#endif

#ifdef BLOODCLAAT_PQ
/* PostgreSQL over libpq, for `sqlx`. Each function is one step on one connection: none waits for the
   server, none calls back into Blood, and the only SQL is what it is given.
   Two more ask the system what `sqlx` does: the name of the user, and whether a file of passwords is
   for its owner alone. A connection is its
   address, which the runtime gives to one task at a time; there is no table, and nothing is shared
   between connections. */
#include <pwd.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>

/* What is used of libpq, declared here: the package then needs the library and no header, whose place
   differs from one system to the next. libpq keeps these numbers. */
typedef struct pg_conn PGconn;
typedef struct pg_result PGresult;
typedef unsigned int Oid;
typedef void (*notices)(void *, const char *);
PGconn *PQconnectStart(const char *conninfo);
int PQconnectPoll(PGconn *c);
int PQstatus(const PGconn *c);
int PQtransactionStatus(const PGconn *c);
char *PQerrorMessage(const PGconn *c);
int PQsocket(const PGconn *c);
int PQsetnonblocking(PGconn *c, int on);
notices PQsetNoticeProcessor(PGconn *c, notices proc, void *with);
void PQfinish(PGconn *c);
int PQsendPrepare(PGconn *c, const char *name, const char *sql, int n, const Oid *types);
int PQsendClosePrepared(PGconn *c, const char *name);
int PQsendQueryPrepared(PGconn *c, const char *name, int n, const char *const *values, const int *lengths,
                        const int *formats, int result);
int PQsendQuery(PGconn *c, const char *query);
int PQflush(PGconn *c);
int PQconsumeInput(PGconn *c);
int PQisBusy(PGconn *c);
PGresult *PQgetResult(PGconn *c);
int PQresultStatus(const PGresult *r);
char *PQresultErrorField(const PGresult *r, int field);
int PQntuples(const PGresult *r);
int PQnfields(const PGresult *r);
char *PQfname(const PGresult *r, int column);
Oid PQftype(const PGresult *r, int column);
int PQgetisnull(const PGresult *r, int row, int column);
int PQgetlength(const PGresult *r, int row, int column);
char *PQgetvalue(const PGresult *r, int row, int column);
char *PQcmdTuples(PGresult *r);
void PQclear(PGresult *r);

/* What a text asked for is. */
enum { PG_MESSAGE, PG_FIELD, PG_NAME, PG_VALUE, PG_AFFECTED };

/* One connection, and the answer last read from it. */
struct pg { PGconn *c; PGresult *r; };

static void pg_quiet(void *with, const char *notice) { (void)with; (void)notice; }

/* `settings` is a connection string, ending with a NUL. */
int64_t bc_pg_start(const uint8_t *settings, size_t n) {
    (void)n;
    struct pg *p = calloc(1, sizeof *p);
    if (!p) abort();
    p->c = PQconnectStart((const char *)settings);
    if (!p->c) abort();
    PQsetNoticeProcessor(p->c, pg_quiet, NULL);
    return (int64_t)(intptr_t)p;
}

static struct pg *pg(int64_t h) { return (struct pg *)(intptr_t)h; }

/* The next step of connecting: 0 connected, 1 wait to read, 2 wait to write, -1 failed. */
int32_t bc_pg_connecting(int64_t h) {
    PGconn *c = pg(h)->c;
    if (PQstatus(c) == 1) return -1; /* CONNECTION_BAD */
    switch (PQconnectPoll(c)) {
    case 1: return 1; /* PGRES_POLLING_READING */
    case 2: return 2; /* PGRES_POLLING_WRITING */
    case 3: return PQsetnonblocking(c, 1) ? -1 : 0; /* PGRES_POLLING_OK */
    default: return -1;
    }
}

int32_t bc_pg_socket(int64_t h) { return PQsocket(pg(h)->c); }
int32_t bc_pg_broken(int64_t h) { return PQstatus(pg(h)->c) != 0; }
/* 0 idle, 1 a command in progress, 2 in a transaction, 3 in a failed one, 4 unknown. */
int32_t bc_pg_transaction(int64_t h) { return PQtransactionStatus(pg(h)->c); }

int32_t bc_pg_send_prepare(int64_t h, const uint8_t *name, size_t named, const uint8_t *sql, size_t long_, const uint32_t *types, size_t n) {
    (void)named;
    (void)long_;
    return PQsendPrepare(pg(h)->c, (const char *)name, (const char *)sql, (int)n, types);
}

int32_t bc_pg_send_close(int64_t h, const uint8_t *name, size_t named) {
    (void)named;
    return PQsendClosePrepared(pg(h)->c, (const char *)name);
}

/* `params` holds per parameter its length in four bytes of this machine's order, -1 for NULL, and the
   bytes. They go in binary, and the answer is asked for in binary. */
int32_t bc_pg_send(int64_t h, const uint8_t *name, size_t named, const uint8_t *params, size_t length, int32_t n) {
    (void)named;
    const char **values = calloc((size_t)n + 1, sizeof *values);
    int *lengths = calloc((size_t)n + 1, sizeof *lengths), *formats = calloc((size_t)n + 1, sizeof *formats);
    if (!values || !lengths || !formats) abort();
    size_t at = 0;
    for (int32_t i = 0; i < n && at + 4 <= length; i++) {
        int32_t size;
        memcpy(&size, params + at, 4);
        at += 4;
        formats[i] = 1;
        if (size < 0) continue;
        values[i] = (const char *)params + at;
        lengths[i] = size;
        at += (size_t)size;
    }
    int sent = PQsendQueryPrepared(pg(h)->c, (const char *)name, n, values, lengths, formats, 1);
    free(values);
    free(lengths);
    free(formats);
    return sent;
}

/* What is left to send: 0 nothing, 1 wait until the socket takes more, -1 failed. */
/* One command without parameters, ended by a NUL, as `BEGIN`. */
int32_t bc_pg_send_text(int64_t h, const uint8_t *sql, size_t n) {
    (void)n;
    return PQsendQuery(pg(h)->c, (const char *)sql);
}
int32_t bc_pg_flush(int64_t h) { return PQflush(pg(h)->c); }

/* Reads what has arrived: 1 an answer can be taken, 0 wait for more, -1 failed. */
int32_t bc_pg_arrived(int64_t h) {
    PGconn *c = pg(h)->c;
    if (!PQconsumeInput(c)) return -1;
    return !PQisBusy(c);
}

/* Takes the next answer in place of the last: its status, or -1 where the statement has no more. */
int32_t bc_pg_next(int64_t h) {
    struct pg *p = pg(h);
    PQclear(p->r);
    p->r = PQgetResult(p->c);
    return p->r ? PQresultStatus(p->r) : -1;
}

/* Lets the answer go, which may be large. */
void bc_pg_clear(int64_t h) {
    PQclear(pg(h)->r);
    pg(h)->r = NULL;
}

int32_t bc_pg_rows(int64_t h) { return PQntuples(pg(h)->r); }
int32_t bc_pg_columns(int64_t h) { return PQnfields(pg(h)->r); }
uint32_t bc_pg_type(int64_t h, int32_t column) { return PQftype(pg(h)->r, column); }

static const char *pg_part(struct pg *p, int32_t part, int32_t a, int32_t b, size_t *n) {
    const char *s = NULL;
    switch (part) {
    case PG_MESSAGE: s = PQerrorMessage(p->c); break;
    case PG_FIELD: s = p->r ? PQresultErrorField(p->r, a) : NULL; break;
    case PG_NAME: s = PQfname(p->r, a); break;
    case PG_AFFECTED: s = p->r ? PQcmdTuples(p->r) : NULL; break;
    case PG_VALUE:
        if (PQgetisnull(p->r, a, b)) break;
        *n = (size_t)PQgetlength(p->r, a, b);
        return PQgetvalue(p->r, a, b);
    }
    *n = s ? strlen(s) : 0;
    return s;
}

/* The length of a text or value, -1 where there is none; then its bytes. */
int64_t bc_pg_length(int64_t h, int32_t part, int32_t a, int32_t b) {
    size_t n = 0;
    return pg_part(pg(h), part, a, b, &n) ? (int64_t)n : -1;
}

void bc_pg_copy(int64_t h, int32_t part, int32_t a, int32_t b, uint8_t *into, size_t room) {
    size_t n = 0;
    const char *s = pg_part(pg(h), part, a, b, &n);
    if (s) memcpy(into, s, n < room ? n : room);
}

void bc_pg_finish(int64_t h) {
    PQclear(pg(h)->r);
    PQfinish(pg(h)->c);
    free(pg(h));
}

/* The user's name into `into`: its length, or 0 where there is none or it does not fit. */
int64_t bc_pg_user(uint8_t *into, size_t room) {
    struct passwd who, *found = NULL;
    char strings[4096];
    if (getpwuid_r(geteuid(), &who, strings, sizeof strings, &found) || !found) return 0;
    size_t n = strlen(found->pw_name);
    if (n > room) return 0;
    memcpy(into, found->pw_name, n);
    return (int64_t)n;
}

/* 1 where `path` is a file that no one but its owner may read. */
int32_t bc_pg_private(const uint8_t *path, size_t n) {
    (void)n;
    struct stat st;
    return !stat((const char *)path, &st) && S_ISREG(st.st_mode) && !(st.st_mode & 077);
}
#endif
