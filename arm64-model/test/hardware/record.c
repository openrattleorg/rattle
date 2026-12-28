// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

// record.c: runs one AArch64 instruction at a time on this CPU, and writes down what it did.
//
// It reads cases, one per line, from the file named on the command line (or the standard input), and
// writes each back with the machine's answer added. A case is seven fields separated by tabs:
//
//   id  class  inst  asm  word  in  memin
//
// `word` is the instruction as eight hex digits. It can also be a sequence of them, separated by commas
// and written one after the other from SLOT (the vectors of `../virtual` run what an instruction is lowered
// to): then `ok` is a `brk` word of the code page that no word of the sequence is, and `pc` in `in` is SLOT. `in` is the state to start from, as words that read
// `name=hex` and are separated by spaces: `x0` to `x30`, `sp`, `v0` to `v31` (32 digits, the high
// half first), `nzcv` (one digit: N is 8, Z is 4, C is 2, V is 1), `fpsr` and `tpidr` (the register
// `tpidr_el0`). What `in` leaves out starts as zero, but for `sp`, which starts at DEFAULT_SP. FPCR is
// always zero. `memin` is `-`, or `address:bytes`, the bytes in memory order as hex, which the data
// area holds before the instruction runs (the rest of it is zero).
//
// The answer is three more fields: `out`, `memout` and `end`.
//
//   out     every register that `in` names or that the instruction changed, in the notation of `in`,
//           with `pc` (the address of the instruction is SLOT) and `fpsr` where it is named or changed.
//   memout  the same range as `memin`, after the instruction (`-` if `memin` is `-`). If any other
//           byte of the data area changed, the field ends with ` stray`.
//   end     `ok` if the instruction was followed by the next one, or the branch it took landed on one
//           of the `brk` words around SLOT. Otherwise the signal the process got, as
//           `SIGNAME:si_code:si_addr`, or `TIMEOUT` if it ran for over a second. A `svc` is not run:
//           the kernel acts before anything can be read, so its `out` is `in` with the pc at the next
//           instruction, worked out here, and its `end` is `SVC`.
//
// How it works: there is one page of code at CODE_BASE. All its words are `brk #0xf00` but for the one at
// SLOT, which gets the instruction to run. For each case, a signal handler sets the registers, the
// flags and the vector state from `in`, and returns to SLOT through the kernel's `sigreturn`, so that
// every register of the process, the flags included, is exactly what `in` says. Reaching a `brk` word
// gives another signal, and its handler copies the whole state out, and then puts back the state of the
// harness. A fault does the same, so it comes out as an `end`. Around the code page, 272 MiB are
// mapped and not accessible, so that a branch out of the page is a fault at its target.
//
// The data area is three pages at ARENA. The caller keeps the accesses it wants to compare inside
// `memin`. Nothing else of the process is written, because the handlers run on their own stack.

#define _GNU_SOURCE
#include <asm/sigcontext.h>
#include <errno.h>
#include <signal.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <sys/syscall.h>
#include <sys/time.h>
#include <ucontext.h>
#include <unistd.h>

#define CODE_BASE 0x200000000000ULL
#define SLOT (CODE_BASE + 0x800)
#define CODE_SIZE 0x1000ULL
#define REACH 0x11000000ULL
#define ARENA 0x300000000000ULL
#define ARENA_SIZE 0x3000ULL
#define DEFAULT_SP (ARENA + 0x1080)
#define BRK_PAD 0xd4201e00U /* brk #0xf00 */

typedef unsigned __int128 u128;

typedef struct {
    uint64_t x[31];
    uint64_t sp;
    u128 v[32];
    uint32_t nzcv; /* 0 to 15 */
    uint32_t fpsr;
    uint64_t tpidr;
    uint64_t pc;
} State;

/* Which parts of `in` the line named. */
typedef struct {
    uint32_t x;      /* bit n: xn; bit 31 is not used */
    uint32_t v;      /* bit n: vn */
    int sp, nzcv, fpsr, tpidr;
} Named;

static volatile sig_atomic_t running;
static State in_state, out_state;
static volatile int out_sig, out_code;
static volatile uint64_t out_addr;
static mcontext_t saved;
static uint64_t harness_tp;
static uint32_t *slot;
static size_t seq_len = 1;
static size_t last_len = 1;
static unsigned char arena_before[ARENA_SIZE];

static struct fpsimd_context *find_fpsimd(mcontext_t *m) {
    struct _aarch64_ctx *h = (struct _aarch64_ctx *)m->__reserved;
    while (h->magic != 0) {
        if (h->magic == FPSIMD_MAGIC) return (struct fpsimd_context *)h;
        h = (struct _aarch64_ctx *)((char *)h + h->size);
    }
    return 0;
}

static inline void set_tpidr(uint64_t v) { __asm__ volatile("msr tpidr_el0, %0" ::"r"(v) : "memory"); }
static inline uint64_t get_tpidr(void) {
    uint64_t v;
    __asm__ volatile("mrs %0, tpidr_el0" : "=r"(v)::"memory");
    return v;
}

/* Copies bytes without calling anything: the handlers run with a thread pointer that is not the thread's. */
static void copy(void *to, const void *from, size_t n) {
    volatile unsigned char *d = to;
    const volatile unsigned char *s = from;
    for (size_t i = 0; i < n; i++) d[i] = s[i];
}

/* SIGUSR1: set the machine to the state of the case, and go to the instruction. */
static void on_start(int sig, siginfo_t *si, void *ctx) {
    (void)sig;
    (void)si;
    ucontext_t *uc = ctx;
    mcontext_t *m = &uc->uc_mcontext;
    copy(&saved, m, sizeof saved);
    for (int i = 0; i < 31; i++) m->regs[i] = in_state.x[i];
    m->sp = in_state.sp;
    m->pc = SLOT;
    m->pstate = (m->pstate & ~0xF0000000ULL) | ((uint64_t)in_state.nzcv << 28);
    struct fpsimd_context *f = find_fpsimd(m);
    f->fpsr = in_state.fpsr;
    f->fpcr = 0;
    for (int i = 0; i < 32; i++) f->vregs[i] = in_state.v[i];
    running = 1;
    set_tpidr(in_state.tpidr);
}

/* A `brk`, a fault, or the alarm: copy the state out, and put the harness back. */
static void on_stop(int sig, siginfo_t *si, void *ctx) {
    uint64_t tp = get_tpidr();
    set_tpidr(harness_tp);
    if (!running) return;
    ucontext_t *uc = ctx;
    mcontext_t *m = &uc->uc_mcontext;
    for (int i = 0; i < 31; i++) out_state.x[i] = m->regs[i];
    out_state.sp = m->sp;
    out_state.pc = m->pc;
    out_state.nzcv = (uint32_t)(m->pstate >> 28) & 0xF;
    out_state.tpidr = tp;
    struct fpsimd_context *f = find_fpsimd(m);
    out_state.fpsr = f->fpsr;
    for (int i = 0; i < 32; i++) out_state.v[i] = f->vregs[i];
    out_sig = sig;
    out_code = si->si_code;
    out_addr = (uint64_t)si->si_addr;
    running = 0;
    copy(m, &saved, sizeof saved);
}

static int hexval(int c) {
    if (c >= '0' && c <= '9') return c - '0';
    if (c >= 'a' && c <= 'f') return c - 'a' + 10;
    if (c >= 'A' && c <= 'F') return c - 'A' + 10;
    return -1;
}

static u128 parse_hex(const char *s, size_t *len) {
    u128 r = 0;
    size_t n = 0;
    while (hexval(s[n]) >= 0) r = (r << 4) | (u128)hexval(s[n++]);
    if (len) *len = n;
    return r;
}

static void die(const char *what, const char *line) {
    fprintf(stderr, "record: %s: %s\n", what, line);
    exit(1);
}

static int parse_register(const char *name, int *kind) {
    /* kind: 0 x, 1 v; returns the number, or -1. */
    char *end;
    if ((name[0] == 'x' || name[0] == 'v') && name[1] >= '0' && name[1] <= '9') {
        long n = strtol(name + 1, &end, 10);
        if (*end == 0 && n >= 0 && n < (name[0] == 'x' ? 31 : 32)) {
            *kind = name[0] == 'v';
            return (int)n;
        }
    }
    return -1;
}

static void parse_in(char *text, State *st, Named *named) {
    memset(st, 0, sizeof *st);
    memset(named, 0, sizeof *named);
    st->sp = DEFAULT_SP;
    for (char *tok = strtok(text, " "); tok; tok = strtok(0, " ")) {
        char *eq = strchr(tok, '=');
        if (!eq) die("no '=' in the state", tok);
        *eq = 0;
        const char *name = tok, *val = eq + 1;
        u128 v = parse_hex(val, 0);
        int kind;
        int n = parse_register(name, &kind);
        if (n >= 0 && kind == 0) {
            st->x[n] = (uint64_t)v;
            named->x |= 1u << n;
        } else if (n >= 0) {
            st->v[n] = v;
            named->v |= 1u << n;
        } else if (!strcmp(name, "sp")) {
            st->sp = (uint64_t)v;
            named->sp = 1;
        } else if (!strcmp(name, "nzcv")) {
            st->nzcv = (uint32_t)v & 0xF;
            named->nzcv = 1;
        } else if (!strcmp(name, "fpsr")) {
            st->fpsr = (uint32_t)v;
            named->fpsr = 1;
        } else if (!strcmp(name, "tpidr")) {
            st->tpidr = (uint64_t)v;
            named->tpidr = 1;
        } else if (!strcmp(name, "pc")) {
            /* The address of the instruction: always SLOT. */
        } else {
            die("unknown register", name);
        }
    }
}

static void put_v(FILE *o, u128 v) { fprintf(o, "%016lx%016lx", (unsigned long)(v >> 64), (unsigned long)v); }

static void print_out(FILE *o, const State *in, const Named *named, const State *out) {
    int first = 1;
#define SEP() (first ? (void)(first = 0) : (void)fputc(' ', o))
    for (int i = 0; i < 31; i++) {
        if ((named->x >> i & 1) || in->x[i] != out->x[i]) {
            SEP();
            fprintf(o, "x%d=%016lx", i, (unsigned long)out->x[i]);
        }
    }
    if (named->sp || in->sp != out->sp) {
        SEP();
        fprintf(o, "sp=%016lx", (unsigned long)out->sp);
    }
    for (int i = 0; i < 32; i++) {
        if ((named->v >> i & 1) || in->v[i] != out->v[i]) {
            SEP();
            fprintf(o, "v%d=", i);
            put_v(o, out->v[i]);
        }
    }
    SEP();
    fprintf(o, "nzcv=%x", out->nzcv);
    if (named->fpsr || in->fpsr != out->fpsr) {
        SEP();
        fprintf(o, "fpsr=%08x", out->fpsr);
    }
    if (named->tpidr || in->tpidr != out->tpidr) {
        SEP();
        fprintf(o, "tpidr=%016lx", (unsigned long)out->tpidr);
    }
    SEP();
    fprintf(o, "pc=%016lx", (unsigned long)out->pc);
#undef SEP
}

static const char *signame(int sig) {
    switch (sig) {
    case SIGSEGV: return "SIGSEGV";
    case SIGBUS: return "SIGBUS";
    case SIGILL: return "SIGILL";
    case SIGFPE: return "SIGFPE";
    case SIGTRAP: return "SIGTRAP";
    case SIGALRM: return "TIMEOUT";
    default: return "SIG?";
    }
}

static void run_case(const uint32_t *words, size_t n, const State *st) {
    in_state = *st;
    for (size_t i = 0; i < last_len; i++) slot[i] = BRK_PAD;
    for (size_t i = 0; i < n; i++) slot[i] = words[i];
    last_len = n;
    seq_len = n;
    __builtin___clear_cache((char *)slot, (char *)(slot + (n > 0 ? n : 1)));
    struct itimerval t = {{0, 0}, {1, 0}};
    setitimer(ITIMER_REAL, &t, 0);
    syscall(SYS_tgkill, getpid(), syscall(SYS_gettid), SIGUSR1);
    struct itimerval off = {{0, 0}, {0, 0}};
    setitimer(ITIMER_REAL, &off, 0);
}

static void install(int sig, void (*f)(int, siginfo_t *, void *)) {
    struct sigaction sa;
    memset(&sa, 0, sizeof sa);
    sa.sa_sigaction = f;
    sa.sa_flags = SA_SIGINFO | SA_ONSTACK;
    sigfillset(&sa.sa_mask);
    if (sigaction(sig, &sa, 0) != 0) {
        perror("sigaction");
        exit(1);
    }
}

static void setup(void) {
    static char altstack[1 << 16] __attribute__((aligned(16)));
    stack_t ss = {.ss_sp = altstack, .ss_size = sizeof altstack, .ss_flags = 0};
    if (sigaltstack(&ss, 0) != 0) {
        perror("sigaltstack");
        exit(1);
    }
    void *r = mmap((void *)(CODE_BASE - REACH), 2 * REACH + CODE_SIZE, PROT_NONE,
                   MAP_PRIVATE | MAP_ANONYMOUS | MAP_NORESERVE | MAP_FIXED_NOREPLACE, -1, 0);
    if (r == MAP_FAILED) {
        perror("mmap of the reach around the code");
        exit(1);
    }
    r = mmap((void *)CODE_BASE, CODE_SIZE, PROT_READ | PROT_WRITE | PROT_EXEC,
             MAP_PRIVATE | MAP_ANONYMOUS | MAP_FIXED, -1, 0);
    if (r == MAP_FAILED) {
        perror("mmap of the code page");
        exit(1);
    }
    uint32_t *code = (uint32_t *)CODE_BASE;
    for (size_t i = 0; i < CODE_SIZE / 4; i++) code[i] = BRK_PAD;
    slot = (uint32_t *)SLOT;
    __builtin___clear_cache((char *)CODE_BASE, (char *)(CODE_BASE + CODE_SIZE));
    r = mmap((void *)ARENA, ARENA_SIZE, PROT_READ | PROT_WRITE,
             MAP_PRIVATE | MAP_ANONYMOUS | MAP_FIXED_NOREPLACE, -1, 0);
    if (r == MAP_FAILED) {
        perror("mmap of the data area");
        exit(1);
    }
    install(SIGUSR1, on_start);
    install(SIGTRAP, on_stop);
    install(SIGSEGV, on_stop);
    install(SIGBUS, on_stop);
    install(SIGILL, on_stop);
    install(SIGFPE, on_stop);
    install(SIGALRM, on_stop);
    harness_tp = get_tpidr();
}

/* Splits a line at its tabs, in place. Returns how many fields there are. */
static int split(char *line, char **field, int max) {
    int n = 0;
    char *p = line;
    while (n < max) {
        field[n++] = p;
        char *t = strchr(p, '\t');
        if (!t) break;
        *t = 0;
        p = t + 1;
    }
    return n;
}

static int process(char *line, FILE *o) {
    char *f[16];
    char copy_of_line[1 << 16];
    if (strlen(line) >= sizeof copy_of_line) die("line too long", "");
    strcpy(copy_of_line, line);
    int n = split(line, f, 16);
    if (n < 7) die("a case needs seven fields", copy_of_line);
    uint32_t words[256];
    size_t nwords = 0;
    for (char *w = f[4]; *w && nwords < 256;) {
        words[nwords++] = (uint32_t)strtoul(w, &w, 16);
        if (*w == ',') w++;
    }
    uint32_t word = words[0];
    State in, out;
    Named named;
    char text[1 << 14];
    snprintf(text, sizeof text, "%s", f[5]);
    parse_in(text, &in, &named);

    /* The data area: zero, and then the bytes of memin. */
    memset((void *)ARENA, 0, ARENA_SIZE);
    uint64_t mem_addr = 0;
    size_t mem_len = 0;
    if (strcmp(f[6], "-") != 0) {
        char *colon = strchr(f[6], ':');
        if (!colon) die("memin needs 'address:bytes'", f[6]);
        mem_addr = (uint64_t)parse_hex(f[6], 0);
        const char *h = colon + 1;
        size_t len = strlen(h) / 2;
        if (mem_addr < ARENA || mem_addr + len > ARENA + ARENA_SIZE) die("memin outside the data area", f[6]);
        for (size_t i = 0; i < len; i++) ((unsigned char *)mem_addr)[i] = (unsigned char)(hexval(h[2 * i]) * 16 + hexval(h[2 * i + 1]));
        mem_len = len;
    }
    memcpy(arena_before, (void *)ARENA, ARENA_SIZE);

    in.pc = SLOT;
    memset(&out_state, 0, sizeof out_state);
    out_sig = 0;
    int is_svc = nwords == 1 && (word & 0xFFE0001FU) == 0xD4000001U;
    if (is_svc) {
        out = in;
        out.pc = SLOT + 4;
    } else {
        run_case(words, nwords, &in);
        out = out_state;
    }

    /* The line as it came, then the answer. */
    for (int i = 0; i < 7; i++) fprintf(o, "%s\t", f[i]);
    print_out(o, &in, &named, &out);
    fputc('\t', o);
    if (mem_len) {
        for (size_t i = 0; i < mem_len; i++) fprintf(o, "%02x", ((unsigned char *)mem_addr)[i]);
        int stray = 0;
        for (size_t i = 0; i < ARENA_SIZE; i++) {
            uint64_t a = ARENA + i;
            if (a >= mem_addr && a < mem_addr + mem_len) continue;
            if (((unsigned char *)ARENA)[i] != arena_before[i]) stray = 1;
        }
        if (stray) fputs(" stray", o);
    } else {
        int stray = memcmp((void *)ARENA, arena_before, ARENA_SIZE) != 0;
        fputs(stray ? "- stray" : "-", o);
    }
    fputc('\t', o);
    if (is_svc) {
        fputs("SVC", o);
    } else if (out_sig == SIGTRAP && !(out.pc >= SLOT && out.pc < SLOT + 4 * nwords)) {
        fputs("ok", o);
    } else if (out_sig == SIGALRM) {
        fputs("TIMEOUT", o);
    } else {
        fprintf(o, "%s:%d:%lx", signame(out_sig), out_code, (unsigned long)out_addr);
    }
    fputc('\n', o);
    return 1;
}

int main(int argc, char **argv) {
    FILE *i = stdin;
    if (argc > 1 && strcmp(argv[1], "-") != 0) {
        i = fopen(argv[1], "r");
        if (!i) {
            perror(argv[1]);
            return 1;
        }
    }
    FILE *o = stdout;
    if (argc > 2) {
        o = fopen(argv[2], "w");
        if (!o) {
            perror(argv[2]);
            return 1;
        }
    }
    setup();
    char *line = 0;
    size_t cap = 0;
    ssize_t len;
    long count = 0;
    while ((len = getline(&line, &cap, i)) > 0) {
        if (line[len - 1] == '\n') line[--len] = 0;
        if (len == 0 || line[0] == '#') continue;
        process(line, o);
        count++;
    }
    fflush(o);
    fprintf(stderr, "record: %ld cases\n", count);
    return 0;
}
