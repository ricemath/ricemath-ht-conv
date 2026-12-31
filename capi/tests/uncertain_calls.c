// cppcheck-suppress-file constVariable ; test locals are set up in place
// cppcheck-suppress-file constVariablePointer ; strtok results are split in place
// cppcheck-suppress-file uninitvar ; sd is filled in the loop above the call
/* C99 test of the uncertainty call forms (_u, _f32_u, _propagate, _f32_propagate) of every
 * in-scope function. Run: uncertain_calls <path of tests/data/uncertain_reference.tsv>.
 * The table of functions is capi/tests/uncertain_table.h, written by tools/gen_capi_uncertain.py. */
#include "ricemath_htconv.h"
#include "ricemath_ht_conv_uncertain_calls.h"
#include <math.h>
#include <pthread.h>
#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

/* NOLINTBEGIN(readability-isolate-declaration,readability-braces-around-statements,readability-function-cognitive-complexity,bugprone-suspicious-memory-comparison,cert-exp42-c,cert-flp37-c):
 * this test packs many cases into one table-driven file; the declarations, the nested loops and
 * the byte-for-byte compares of whole result structures (a test of "unchanged on error") are intended. */
static unsigned checks;
static int failed;
static void check(int ok, const char *what, const char *name) {
    ++checks;
    if (!ok) { printf("FAIL: %s (%s)\n", what, name); failed = 1; }
}
#define CHECK(x, name) check((x), #x, (name))

typedef struct {
    double x[4], sd[4], corr[16];
    int use_corr, want_grad, choice, f32;
} call_in;
typedef struct {
    double value, sd, grad[4];
    int32_t note;
    rm_htconv_error_detail d;
} call_out;
typedef int (*call_fn)(const call_in *, call_out *);
typedef struct { const char *name; int n; call_fn plain, u, prop; } entry;
static unsigned rows_of[64];

#define L1(M) M(0)
#define L2(M) L1(M), M(1)
#define L3(M) L2(M), M(2)
#define L4(M) L3(M), M(3)
#define XD(i) in->x[i]
#define XF(i) ((float)in->x[i])
#define MD(i) (&md[i])
#define MF(i) (&mf[i])
#define PRE_N(in)
#define POST_N(in)
#define PRE_P(in) (in)->choice,
#define POST_P(in)
#define PRE_Q(in)
#define POST_Q(in) , (in)->choice

/* One function: the plain call, the measured call and the lower-level call, both precisions. */
#define FN(name, n, k) \
static int plain_##name(const call_in *in, call_out *o) { \
    if (in->f32) { rm_htconv_estimate_f32 e = { 0, 0 }; \
        int32_t s = rm_htconv_##name##_f32(PRE_##k(in) L##n(XF) POST_##k(in), &e, NULL); \
        if (!s) { o->value = (double)e.value; } return (int)s; } \
    { rm_htconv_estimate e = { 0, 0 }; \
      int32_t s = rm_htconv_##name(PRE_##k(in) L##n(XD) POST_##k(in), &e, NULL); \
      if (!s) { o->value = e.value; } return (int)s; } } \
static int u_##name(const call_in *in, call_out *o) { \
    int i; int32_t s; \
    if (in->f32) { rm_measured_f32 mf[n]; rm_measured_out_f32 r; \
        memset(&r, 0xA5, sizeof r); \
        for (i = 0; i < (n); ++i) { mf[i].value = (float)in->x[i]; mf[i].std_dev = (float)in->sd[i]; } \
        s = rm_ht_conv_##name##_f32_u(PRE_##k(in) L##n(MF) POST_##k(in), &r, &o->d); \
        if (!s) { o->value = (double)r.value; o->sd = (double)r.std_dev; o->note = r.note; } return (int)s; } \
    { rm_measured md[n]; rm_measured_out r; \
      memset(&r, 0xA5, sizeof r); \
      for (i = 0; i < (n); ++i) { md[i].value = in->x[i]; md[i].std_dev = in->sd[i]; } \
      s = rm_ht_conv_##name##_u(PRE_##k(in) L##n(MD) POST_##k(in), &r, &o->d); \
      if (!s) { o->value = r.value; o->sd = r.std_dev; o->note = r.note; } return (int)s; } } \
static int prop_##name(const call_in *in, call_out *o) { \
    int i; int32_t s; \
    if (in->f32) { float x[n], sd[n], c[(n) * (n)], g[n], v = 7, w = 7; int32_t note = -7; \
        for (i = 0; i < (n); ++i) { x[i] = (float)in->x[i]; sd[i] = (float)in->sd[i]; g[i] = 7; } \
        for (i = 0; i < (n) * (n); ++i) c[i] = (float)in->corr[i]; \
        s = rm_ht_conv_##name##_f32_propagate(PRE_P_##k(in) x, sd, in->use_corr ? c : NULL, &v, &w, &note, \
                in->want_grad ? g : NULL POST_##k(in), &o->d); \
        if (!s) { o->value = (double)v; o->sd = (double)w; o->note = note; \
            for (i = 0; i < (n); ++i) o->grad[i] = (double)g[i]; } return (int)s; } \
    { double v = 7, w = 7, g[n]; int32_t note = -7; \
      for (i = 0; i < (n); ++i) g[i] = 7; \
      s = rm_ht_conv_##name##_propagate(PRE_P_##k(in) in->x, in->sd, in->use_corr ? in->corr : NULL, &v, &w, &note, \
              in->want_grad ? g : NULL POST_##k(in), &o->d); \
      if (!s) { o->value = v; o->sd = w; o->note = note; for (i = 0; i < (n); ++i) o->grad[i] = g[i]; } \
      return (int)s; } }
/* The lower-level calls take the choice in front of value or after out_grad. */
#define PRE_P_N(in)
#define PRE_P_P(in) (in)->choice,
#define PRE_P_Q(in)
#include "uncertain_table.h"

static entry table[] = { TABLE_ENTRIES };
#define COUNT (sizeof table / sizeof table[0])

static entry *find(const char *name) {
    size_t i;
    for (i = 0; i < COUNT; ++i) { if (!strcmp(table[i].name, name)) { return &table[i]; } }
    return NULL;
}

/* A function that must exist in the table: stop the test when it does not. */
static entry *need(const char *name) {
    entry *e = find(name);
    if (!e) { printf("FAIL: %s is not in the table\n", name); exit(1); }
    return e;
}

static call_in make(const double *x, const double *sd, int n, int choice, int f32) {
    call_in in; int i;
    memset(&in, 0, sizeof in);
    for (i = 0; i < n; ++i) { in.x[i] = x[i]; in.sd[i] = sd ? sd[i] : 0.0; }
    in.choice = choice; in.f32 = f32; in.want_grad = 1;
    return in;
}

static int near(double a, double b, double rel) { return fabs(a - b) <= rel * fabs(b) + 1e-300; }

/* Scenario: Replay the uncertainty reference in C. */
static void replay(const char *path) {
    char line[1024];
    FILE *f = fopen(path, "r");
    if (!f) { printf("FAIL: cannot open %s\n", path); failed = 1; return; }
    if (!fgets(line, sizeof line, f)) { failed = 1; (void)fclose(f); return; }
    while (fgets(line, sizeof line, f)) {
        char *name = strtok(line, "\t"), *xs = strtok(NULL, "\t"), *xs_unused_placeholder;
        const char *vs;
        char *colon; const char *p; double x[4], g[4], want, sd[4] = { 0 }, var = 0; int n = 0, ng = 0, choice = 0, f32, i; entry *e;
        if (!name || !xs || !vs || !gs) { continue; }
        colon = strchr(name, ':');
        if (colon) { *colon++ = 0;
            choice = !strcmp(colon, "staggered") || !strcmp(colon, "from_fluid") || !strcmp(colon, "assisting"); }
        e = find(name);
        if (!e) { continue; }
        for (p = strtok(xs, ","); p && n < 4; p = strtok(NULL, ",")) { x[n++] = strtod(p, NULL); }
        for (p = strtok(gs, ","); p && ng < 4; p = strtok(NULL, ",")) { g[ng++] = strtod(p, NULL); }
        want = strtod(vs, NULL);
        if (n != e->n || ng != n) { check(0, "row width", name); continue; }
        ++rows_of[e - table];
        for (i = 0; i < n; ++i) { sd[i] = 1e-6 * fabs(x[i]); var += g[i] * g[i] * sd[i] * sd[i]; }
        for (f32 = 0; f32 < 2; ++f32) {
            double tol = f32 ? 1e-3 : 1e-9;
            call_in ex = make(x, NULL, n, choice, f32), ui = make(x, sd, n, choice, f32);
            call_out po, pe, ue, pu, uu; int sp, spe, sue, spu, suu;
            memset(&po, 0, sizeof po); memset(&pe, 0, sizeof pe); memset(&ue, 0, sizeof ue);
            memset(&pu, 0, sizeof pu); memset(&uu, 0, sizeof uu);
            sp = e->plain(&ex, &po); spe = e->prop(&ex, &pe); sue = e->u(&ex, &ue);
            spu = e->prop(&ui, &pu); suu = e->u(&ui, &uu);
            CHECK(sp == 0 && spe == 0 && sue == 0 && spu == 0 && suu == 0, name);
            /* nominal bits equal the plain result, in every form */
            CHECK(memcmp(&po.value, &pe.value, sizeof(double)) == 0, name);
            CHECK(memcmp(&po.value, &ue.value, sizeof(double)) == 0, name);
            CHECK(memcmp(&po.value, &pu.value, sizeof(double)) == 0, name);
            CHECK(memcmp(&po.value, &uu.value, sizeof(double)) == 0, name);
            CHECK(near(po.value, want, f32 ? 1e-5 : 1e-9), name);
            /* all-exact inputs: no uncertainty; the gradient is the reference gradient */
            CHECK(pe.sd == 0.0 && ue.sd == 0.0, name);
            for (i = 0; i < n; ++i) { CHECK(near(pe.grad[i], g[i], tol) || fabs(pe.grad[i] - g[i]) < 1e-12, name); }
            /* uncertain inputs: the same deviation in both forms, as the reference gradient gives */
            CHECK(pu.sd == uu.sd, name);
            if (pu.note == 0 && uu.note == 0 && !f32) { CHECK(near(pu.sd, sqrt(var), 1e-6), name); }
            for (i = 0; i < n; ++i) { CHECK(pu.grad[i] == pe.grad[i] || pu.note != 0, name); }
        }
    }
    fclose(f);
}

/* Scenario: Cover every in-scope C function. */
static void coverage(void) {
    size_t i;
    CHECK(COUNT == 61, "table size");
    for (i = 0; i < COUNT; ++i) { check(rows_of[i] > 0, "no reference row", table[i].name); }
}

/* Scenario: Handle linked and exact inputs. */
static void linked(void) {
    entry *e = need("colburn_nusselt");
    const double x[2] = { 1e5, 1.0 }, sd[2] = { 1000.0, 0.02 };
    int f32;
    for (f32 = 0; f32 < 2; ++f32) {
        call_in in = make(x, sd, 2, 0, f32); call_out a, b, c, d, z;
        double var;
        memset(&a, 0, sizeof a); b = c = d = z = a;
        CHECK(e->prop(&in, &a) == 0, "independent");
        in.use_corr = 1; in.corr[0] = 1; in.corr[1] = 0; in.corr[2] = 0; in.corr[3] = 1;
        CHECK(e->prop(&in, &b) == 0 && b.sd == a.sd, "identity matrix equals NULL");
        in.corr[1] = in.corr[2] = 0.5;
        CHECK(e->prop(&in, &c) == 0, "linked");
        var = a.grad[0] * a.grad[0] * sd[0] * sd[0] + a.grad[1] * a.grad[1] * sd[1] * sd[1]
              + 2 * 0.5 * a.grad[0] * a.grad[1] * sd[0] * sd[1];
        CHECK(near(c.sd, sqrt(var), f32 ? 1e-4 : 1e-12), "full covariance sum");
        in.corr[1] = in.corr[2] = -0.5;
        CHECK(e->prop(&in, &d) == 0 && d.sd != c.sd, "sign of the correlation");
        in.use_corr = 0; in.want_grad = 0;
        CHECK(e->prop(&in, &z) == 0 && z.sd == a.sd, "NULL out_grad succeeds");
        in = make(x, NULL, 2, 0, f32);
        CHECK(e->prop(&in, &z) == 0 && z.sd == 0.0, "all exact");
        CHECK(a.grad[0] > 0.0 && a.grad[1] > 0.0, "gradient order: output by input");
    }
}

/* Scenario: Leave outputs untouched on errors. */
static void errors(void) {
    entry *e = need("colburn_nusselt");
    const double x[2] = { 1e5, 1.0 }, bad[3] = { -1.0, INFINITY, NAN };
    int f32, k, form;
    for (f32 = 0; f32 < 2; ++f32) for (k = 0; k < 3; ++k) for (form = 0; form < 2; ++form) {
        double sd[2] = { 0.0, 0.0 };
        call_in in; call_out o, before; int s; call_fn fn = form ? e->prop : e->u;
        sd[1] = bad[k];
        in = make(x, sd, 2, 0, f32);
        memset(&o, 0x5A, sizeof o); before = o;
        s = fn(&in, &o);
        CHECK((s & 255) == RM_HT_CONV_BAD_STD_DEV && (s >> 8) == 2, "bad std_dev names its input");
        CHECK(!strcmp(o.d.field, "std_dev"), "detail names std_dev");
        CHECK(memcmp(&o, &before, offsetof(call_out, d)) == 0, "outputs unchanged (std_dev)");
    }
    for (f32 = 0; f32 < 2; ++f32) for (form = 0; form < 2; ++form) {
        const double xs[2] = { -1.0, 1.0 }, sd[2] = { 0.1, 0.0 };
        call_in in = make(xs, sd, 2, 0, f32); call_out o, before, p; int s, sp; call_fn fn = form ? e->prop : e->u;
        memset(&p, 0, sizeof p);
        sp = e->plain(&in, &p);
        memset(&o, 0x5A, sizeof o); before = o;
        s = fn(&in, &o);
        CHECK(sp != 0 && s == sp, "nominal error keeps the plain code");
        CHECK(memcmp(&o, &before, offsetof(call_out, d)) == 0, "outputs unchanged (nominal)");
    }
    {   /* a bad correlation matrix */
        const double sd[2] = { 1.0, 1.0 };
        call_in in = make(x, sd, 2, 0, 0); call_out o, before; int s;
        in.use_corr = 1; in.corr[0] = in.corr[3] = 1; in.corr[1] = 0.5; in.corr[2] = 0.4;
        memset(&o, 0x5A, sizeof o); before = o;
        s = e->prop(&in, &o);
        CHECK((s & 255) == RM_HT_CONV_BAD_CORRELATION, "asymmetric correlation");
        CHECK(memcmp(&o, &before, offsetof(call_out, d)) == 0, "outputs unchanged (corr)");
    }
    {   /* required NULL pointers: every result stays unchanged */
        rm_measured re = { 1e5, 1.0 }, pr = { 1.0, 0.0 };
        rm_measured_out r; rm_htconv_error_detail d;
        const double v[2] = { 1e5, 1.0 }, s2[2] = { 1.0, 0.0 };
        double ov = 7, os = 7, g[2] = { 7, 7 }; int32_t note = 7;
        memset(&r, 0x5A, sizeof r);
        { int s = rm_ht_conv_colburn_nusselt_u(NULL, &pr, &r, &d); CHECK((s & 255) == 4 && d.code == s && (s >> 8) == 1, "null input"); }
        CHECK((rm_ht_conv_colburn_nusselt_u(&re, &pr, NULL, &d) & 255) == 4, "null out");
        CHECK((rm_ht_conv_colburn_nusselt_u(&re, &pr, &r, NULL) & 255) == 0, "null detail allowed");
        memset(&r, 0x5A, sizeof r);
        CHECK((rm_ht_conv_colburn_nusselt_u(&re, NULL, &r, &d) & 255) == 4, "null second input");
        { const unsigned char *b = (const unsigned char *)&r; size_t i; int same = 1;
          for (i = 0; i < sizeof r; ++i) { if (b[i] != 0x5A) { same = 0; } }
          CHECK(same, "measured output unchanged on NULL"); }
        CHECK((rm_ht_conv_colburn_nusselt_propagate(NULL, s2, NULL, &ov, &os, &note, g, &d) & 255) == 4, "null value");
        CHECK((rm_ht_conv_colburn_nusselt_propagate(v, NULL, NULL, &ov, &os, &note, g, &d) & 255) == 4, "null std_dev");
        CHECK((rm_ht_conv_colburn_nusselt_propagate(v, s2, NULL, NULL, &os, &note, g, &d) & 255) == 4, "null out_value");
        CHECK((rm_ht_conv_colburn_nusselt_propagate(v, s2, NULL, &ov, NULL, &note, g, &d) & 255) == 4, "null out_std_dev");
        CHECK((rm_ht_conv_colburn_nusselt_propagate(v, s2, NULL, &ov, &os, NULL, g, &d) & 255) == 4, "null out_note");
        CHECK(ov == 7 && os == 7 && note == 7 && g[0] == 7 && g[1] == 7, "outputs unchanged on NULL");
        CHECK((rm_ht_conv_colburn_nusselt_propagate(v, s2, NULL, &ov, &os, &note, NULL, NULL) & 255) == 0, "NULL out_grad and detail");
    }
    {   /* a jump leaves no valid output */
        entry *z = need("zukauskas_tube_bank_nusselt");
        const double zx[4] = { 1000.0, 0.7, 0.7, 1.5 }, zs[4] = { 50.0, 0.0, 0.0, 0.0 };
        for (f32 = 0; f32 < 2; ++f32) for (form = 0; form < 2; ++form) {
            call_in in = make(zx, zs, 4, 0, f32); call_out o, before; int s; call_fn fn = form ? z->prop : z->u;
            memset(&o, 0x5A, sizeof o); before = o;
            s = fn(&in, &o);
            CHECK(s != 0 && (s & 255) == RM_HTCONV_NO_VALUE, "jump gives an error");
            CHECK(o.d.reason[0] != 0, "jump has a reason");
            CHECK(memcmp(&o, &before, offsetof(call_out, d)) == 0, "outputs unchanged (jump)");
        }
    }
}

/* Scenario: Warn when an input crosses its limit. */
static void limits(void) {
    entry *e = need("colburn_nusselt");
    int f32, form;
    for (f32 = 0; f32 < 2; ++f32) for (form = 0; form < 2; ++form) {
        const double x[2] = { 1e4, 1.0 }, sd[2] = { 600.0, 0.0 }, y[2] = { 1e5, 1.0 }, s2[2] = { 1.0, 0.0 };
        call_in in = make(x, sd, 2, 0, f32), ok = make(y, s2, 2, 0, f32); call_out o; call_fn fn = form ? e->prop : e->u;
        memset(&o, 0, sizeof o);
        CHECK(fn(&in, &o) == 0 && o.note == RM_HT_CONV_NOTE_NEAR_LIMIT + 256 * 1 && isfinite(o.value) && isfinite(o.sd), "near_limit names re");
        memset(&o, 0, sizeof o);
        CHECK(fn(&ok, &o) == 0 && o.note == 0, "ordinary result has no note");
    }
}

/* Scenario: Return a consistent corner gradient. */
static void corner(void) {
    entry *e = need("tube_bank_max_velocity_ratio");
    int f32;
    for (f32 = 0; f32 < 2; ++f32) {
        const double x[2] = { 2.5, 1.224744871 }, sd[2] = { 0.0, 0.01 };
        call_in in = make(x, sd, 2, 1, f32); call_out o, q; int s;
        memset(&o, 0, sizeof o); q = o;
        s = e->prop(&in, &o);
        CHECK(s == 0 && (o.note & 255) == RM_HT_CONV_NOTE_NEAR_LIMIT, "corner reports near_limit");
        CHECK(isfinite(o.sd) && o.sd >= 0.0 && isfinite(o.grad[0]) && isfinite(o.grad[1]), "corner is finite");
        CHECK(e->u(&in, &q) == 0 && q.sd == o.sd && q.note == o.note, "both forms agree at a corner");
        in = make(x, NULL, 2, 1, f32); memset(&o, 0, sizeof o);
        CHECK(e->prop(&in, &o) == 0 && o.sd == 0.0 && isfinite(o.grad[1]), "exact corner: no division by zero");
    }
}

/* Scenario: Isolate results across four threads. */
typedef struct { int id, bad; double want_v, want_s; } job;
static void *worker(void *arg) {
    job *j = (job *)arg; entry *e = need("colburn_nusselt"); int i;
    const double x[2] = { 1e4 * (j->id + 1), 1.0 }, sd[2] = { 10.0 * (j->id + 1), 0.01 }, neg[2] = { -1.0, 0.0 };
    for (i = 0; i < 300; ++i) {
        call_in in = make(x, sd, 2, 0, 0), badin = make(x, neg, 2, 0, 0); call_out o, b;
        memset(&o, 0, sizeof o); memset(&b, 0, sizeof b);
        if ((i & 1 ? e->u : e->prop)(&in, &o) != 0 || o.value != j->want_v || o.sd != j->want_s) { j->bad = 1; }
        if (((i & 1) ? e->prop : e->u)(&badin, &b) == 0 || (b.d.code & 255) != RM_HT_CONV_BAD_STD_DEV || b.value != 0.0) { j->bad = 1; }
    }
    return NULL;
}
static void threads(void) {
    pthread_t t[4]; job j[4]; entry *e = need("colburn_nusselt"); int i;
    for (i = 0; i < 4; ++i) {
        const double x[2] = { 1e4 * (i + 1), 1.0 }, sd[2] = { 10.0 * (i + 1), 0.01 };
        call_in in = make(x, sd, 2, 0, 0); call_out o;
        memset(&o, 0, sizeof o);
        CHECK(e->prop(&in, &o) == 0, "single thread");
        j[i].id = i; j[i].bad = 0; j[i].want_v = o.value; j[i].want_s = o.sd;
    }
    for (i = 0; i < 4; ++i) { CHECK(pthread_create(&t[i], NULL, worker, &j[i]) == 0, "thread start"); }
    for (i = 0; i < 4; ++i) { pthread_join(t[i], NULL); CHECK(!j[i].bad, "thread results are its own"); }
}

int main(int argc, char **argv) {
    if (argc != 2) { printf("usage: uncertain_calls <reference.tsv>\n"); return 2; }
    replay(argv[1]); coverage(); linked(); errors(); limits(); corner(); threads();
    printf("%s %u checks\n", failed ? "FAILED" : "ok", checks);
    return failed;
}
/* NOLINTEND(readability-isolate-declaration,readability-braces-around-statements,readability-function-cognitive-complexity,bugprone-suspicious-memory-comparison,cert-exp42-c,cert-flp37-c) */
