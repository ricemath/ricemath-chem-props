/* C99 end to end test of both uncertainty calling forms (_u and _propagate).
 * Usage: c99_uncertain <path of uncertain_reference.tsv>. Exit 0 when all checks pass. */
#include <math.h>
#include <pthread.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "ricemath_chemprops_uncertain.h"

typedef rm_measured M;
typedef rm_measured_out O;
typedef int32_t (*Prop)(const double *, const double *, const double *, O *, double *, RmChempropsErrorDetail *);
typedef int32_t (*Prop32)(const float *, const float *, const float *, rm_measured_out_f32 *, float *, RmChempropsErrorDetail *);
typedef int32_t (*U1)(M, O *, RmChempropsErrorDetail *);
typedef int32_t (*U2)(M, M, O *, RmChempropsErrorDetail *);
typedef int32_t (*U3)(M, M, M, O *, RmChempropsErrorDetail *);
typedef int32_t (*U4)(M, M, M, M, O *, RmChempropsErrorDetail *);
typedef int32_t (*U5)(M, M, M, M, M, O *, RmChempropsErrorDetail *);
typedef union { U1 u1; U2 u2; U3 u3; U4 u4; U5 u5; } UCall;
typedef struct { const char *name; int n; Prop prop; Prop32 prop32; UCall u; } Entry;

#define E(nm, n, ar) { #nm, n, rm_chemprops_##nm##_propagate, rm_chemprops_##nm##_propagate_f32, { .ar = rm_chemprops_##nm##_u } },
static const Entry TABLE[] = {
    E(cg_tc, 1, u1)
    E(cg_pc, 1, u1)
    E(cg_vc, 1, u1)
    E(cg_tb, 1, u1)
    E(cg_tm, 1, u1)
    E(cg_omega, 1, u1)
    E(rackett_volume, 4, u4)
    E(rackett_volume_ref, 5, u5)
    E(costald_volume, 4, u4)
    E(joback_tb, 1, u1)
    E(joback_tm, 1, u1)
    E(joback_tc, 2, u2)
    E(joback_pc, 2, u2)
    E(joback_vc, 1, u1)
    E(joback_hf, 1, u1)
    E(joback_gf, 1, u1)
    E(joback_hvap, 1, u1)
    E(joback_hfus, 1, u1)
    E(lydersen_tc, 2, u2)
    E(lydersen_pc, 2, u2)
    E(lydersen_vc, 1, u1)
    E(letsou_stiel_viscosity, 5, u5)
    E(chapman_enskog_viscosity, 4, u4)
    E(sato_riedel_conductivity, 4, u4)
    E(eucken_conductivity, 3, u3)
    E(eucken_modified_conductivity, 3, u3)
    E(antoine_pressure, 4, u4)
    E(antoine_temperature, 4, u4)
    E(lee_kesler_pressure, 4, u4)
    E(ambrose_walton_pressure, 4, u4)
    E(acentric_factor, 2, u2)
    E(lee_kesler_acentric, 3, u3)
    E(watson_enthalpy, 5, u5)
    E(pitzer_enthalpy, 3, u3)
    E(riedel_enthalpy, 3, u3)
    E(chen_enthalpy, 3, u3)
    E(lorentz_sigma, 2, u2)
    E(berthelot_epsilon, 3, u3)
};
#undef E
#define COUNT (sizeof TABLE / sizeof TABLE[0])


typedef double V5[5];
static int failures = 0;
static pthread_mutex_t lock = PTHREAD_MUTEX_INITIALIZER;
#define CHECK(cond, what) do { if (!(cond)) { pthread_mutex_lock(&lock); failures++; \
    fprintf(stderr, "FAIL %s:%d %s\n", __FILE__, __LINE__, what); pthread_mutex_unlock(&lock); } } while (0)

static int32_t call_u(const Entry *e, const V5 x, const V5 s, O *out, RmChempropsErrorDetail *d)
{
    M m[5] = {{0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}};
    int i;
    for (i = 0; i < e->n && i < 5; i++) {
        m[i].value = x[i];
        m[i].std_dev = s[i];
    }
    switch (e->n) {
    case 1: return e->u.u1(m[0], out, d);
    case 2: return e->u.u2(m[0], m[1], out, d);
    case 3: return e->u.u3(m[0], m[1], m[2], out, d);
    case 4: return e->u.u4(m[0], m[1], m[2], m[3], out, d);
    default: return e->u.u5(m[0], m[1], m[2], m[3], m[4], out, d);
    }
}

static const Entry *find(const char *name)
{
    size_t i;
    for (i = 0; i < COUNT; i++) {
        if (strcmp(TABLE[i].name, name) == 0) {
            return &TABLE[i];
        }
    }
    return NULL;
}

static int close_to(double a, double b, double tol)
{
    double scale = fabs(b) > 1e-300 ? fabs(b) : 1e-300;
    return fabs(a - b) <= tol * scale;
}

static int same_bits(double a, double b)
{
    uint64_t ua = 0;
    uint64_t ub = 0;
    memcpy(&ua, &a, sizeof ua);
    memcpy(&ub, &b, sizeof ub);
    return ua == ub;
}

#define POISON 0xA5
static void poison(void *p, size_t n) { memset(p, POISON, n); }
static int poisoned(const void *p, size_t n)
{
    const unsigned char *b = (const unsigned char *)p;
    size_t i;
    for (i = 0; i < n; i++) {
        if (b[i] != POISON) {
            return 0;
        }
    }
    return 1;
}

/* Scenario: C99 reference replay. */
static V5 first_x[64];
static int have_first[64];
static char EMPTY[] = "0";

typedef struct { const Entry *e; int n; V5 x; V5 grad; double value; } Row;

static int split(char *line, char **field, int cap)
{
    int nf = 1;
    char *p = line;
    field[0] = line;
    for (; *p != 0 && nf < cap; p++) {
        if (*p == '\t') {
            *p = 0;
            field[nf++] = p + 1;
        }
    }
    return nf;
}

static void base_name(const char *raw, char *name, size_t cap)
{
    size_t len;
    strncpy(name, raw, cap - 1);
    name[cap - 1] = 0;
    len = strlen(name);
    if (len > 2 && strcmp(name + len - 2, "_u") == 0) {
        name[len - 2] = 0;
    } else if (len > 10 && strcmp(name + len - 10, "_propagate") == 0) {
        name[len - 10] = 0;
    }
}

static double num(const char *s) { return strtod(s, NULL); }

/* Returns 1 for a row to replay, 0 for a row to skip. */
static int load_row(char *line, Row *row)
{
    char *field[32];
    char name[96];
    int nf;
    int k;
    for (k = 0; k < 32; k++) {
        field[k] = EMPTY;
    }
    nf = split(line, field, 32);
    row->n = (int)strtol(field[1], NULL, 10);
    base_name(field[0], name, sizeof name);
    if (strncmp(name, "record_eval_", 12) == 0) {
        return 0;
    }
    row->e = find(name);
    CHECK(row->e != NULL, name);
    if (row->e == NULL || row->n < 1 || row->n > 5 || nf != 3 + 2 * row->n) {
        CHECK(row->e == NULL, name);
        return 0;
    }
    CHECK(row->n == row->e->n, name);
    for (k = 0; k < row->n; k++) {
        row->x[k] = num(field[2 + k]);
        row->grad[k] = num(field[3 + row->n + k]);
    }
    row->value = num(field[2 + row->n]);
    return 1;
}

static void check_row32(const Row *row)
{
    float xf[5] = {0, 0, 0, 0, 0};
    float sf[5] = {0, 0, 0, 0, 0};
    float gf[5];
    rm_measured_out_f32 outf;
    int32_t code;
    int k;
    for (k = 0; k < row->n; k++) {
        xf[k] = (float)row->x[k];
    }
    code = row->e->prop32(xf, sf, NULL, &outf, gf, NULL);
    CHECK(code == 0 && outf.note == 0 && outf.std_dev == 0.0f, row->e->name);
}

static void check_grad(const Row *row, const double *g)
{
    int k;
    for (k = 0; k < row->n; k++) {
        CHECK(close_to(g[k], row->grad[k], 1e-9), row->e->name);
    }
}

static void check_row(const Row *row)
{
    const Entry *e = row->e;
    V5 s = {0, 0, 0, 0, 0};
    V5 g;
    V5 xs = {0, 0, 0, 0, 0};
    O out;
    O out_u;
    int32_t code;
    int k;
    for (k = 0; k < row->n; k++) {
        xs[k] = row->x[k];
    }
    poison(&out, sizeof out);
    code = e->prop(xs, s, NULL, &out, g, NULL);
    CHECK(code == 0, e->name);
    CHECK(close_to(out.value, row->value, 1e-9), e->name);
    check_grad(row, g);
    CHECK(out.std_dev == 0.0 && out.note == 0, e->name);
    code = call_u(e, xs, s, &out_u, NULL);
    CHECK(code == 0 && same_bits(out_u.value, out.value) && out_u.std_dev == 0.0 && out_u.note == 0, e->name);
    check_row32(row);
}

static void remember_first(const Row *row)
{
    int idx = (int)(row->e - TABLE);
    if (idx >= 0 && idx < 64 && !have_first[idx]) {
        int k;
        have_first[idx] = 1;
        for (k = 0; k < row->n; k++) {
            first_x[idx][k] = row->x[k];
        }
    }
}

static int replay(const char *path)
{
    char line[2048];
    int rows = 0;
    FILE *f = fopen(path, "r");
    if (f == NULL) {
        fprintf(stderr, "cannot open %s\n", path);
        failures++;
        return 0;
    }
    while (fgets(line, sizeof line, f) != NULL) {
        Row row;
        if (line[0] == '#' || line[0] == '\n' || !load_row(line, &row)) {
            continue;
        }
        check_row(&row);
        remember_first(&row);
        rows++;
    }
    fclose(f);
    return rows;
}

/* Scenario: C99 error preservation. */
static void bad_std_case(const Entry *e, int i, int k, double bad)
{
    V5 s = {0, 0, 0, 0, 0};
    V5 g;
    O out;
    RmChempropsErrorDetail d;
    int32_t code;
    s[k] = bad;
    poison(&out, sizeof out);
    poison(g, sizeof g);
    memset(&d, 0, sizeof d);
    code = e->prop(first_x[i], s, NULL, &out, g, &d);
    CHECK(code == RM_CHEMPROPS_INVALID_INPUT + 256 * (k + 1), e->name);
    CHECK(strcmp(d.field, "std_dev") == 0, e->name);
    CHECK(poisoned(&out, sizeof out) && poisoned(g, sizeof g), e->name);
    poison(&out, sizeof out);
    code = call_u(e, first_x[i], s, &out, NULL);
    CHECK(code == RM_CHEMPROPS_INVALID_INPUT + 256 * (k + 1), e->name);
    CHECK(poisoned(&out, sizeof out), e->name);
}

static void null_case(const Entry *e, int i)
{
    V5 s = {0, 0, 0, 0, 0};
    V5 g;
    O out;
    int32_t code;
    poison(&out, sizeof out);
    poison(g, sizeof g);
    code = e->prop(NULL, s, NULL, &out, g, NULL);
    CHECK((code & 255) == RM_CHEMPROPS_NULL_POINTER && poisoned(&out, sizeof out) && poisoned(g, sizeof g), e->name);
    code = e->prop(first_x[i], NULL, NULL, &out, g, NULL);
    CHECK((code & 255) == RM_CHEMPROPS_NULL_POINTER && poisoned(&out, sizeof out) && poisoned(g, sizeof g), e->name);
    code = e->prop(first_x[i], s, NULL, NULL, g, NULL);
    CHECK((code & 255) == RM_CHEMPROPS_NULL_POINTER && poisoned(g, sizeof g), e->name);
    code = e->prop(first_x[i], s, NULL, &out, NULL, NULL);
    CHECK((code & 255) == RM_CHEMPROPS_NULL_POINTER && poisoned(&out, sizeof out), e->name);
    code = call_u(e, first_x[i], s, NULL, NULL);
    CHECK((code & 255) == RM_CHEMPROPS_NULL_POINTER, e->name);
}

/* An invalid nominal value; the plain call is the reference. */
static void nominal_case(const Entry *cg)
{
    V5 x1 = {0.5, 0, 0, 0, 0};
    V5 s1 = {0.01, 0, 0, 0, 0};
    V5 g;
    double plain;
    O out;
    RmChempropsErrorDetail d;
    RmChempropsErrorDetail pd;
    int32_t code;
    int32_t pcode;
    poison(&out, sizeof out);
    poison(g, sizeof g);
    code = cg->prop(x1, s1, NULL, &out, g, &d);
    pcode = rm_chemprops_cg_tc(0.5, &plain, &pd);
    CHECK(code == pcode && code != 0 && strcmp(d.reason, pd.reason) == 0, "cg_tc nominal");
    CHECK(poisoned(&out, sizeof out) && poisoned(g, sizeof g), "cg_tc nominal");
}

/* The jump of the sole output. */
static void jump_case(const Entry *pc)
{
    V5 y1 = {-0.1, 0, 0, 0, 0};
    V5 s1 = {0.01, 0, 0, 0, 0};
    V5 g;
    O out;
    RmChempropsErrorDetail d;
    int32_t code;
    poison(&out, sizeof out);
    poison(g, sizeof g);
    code = pc->prop(y1, s1, NULL, &out, g, &d);
    CHECK((code & 255) == RM_CHEMPROPS_NO_VALUE, "sole output jump");
    CHECK(poisoned(&out, sizeof out) && poisoned(g, sizeof g), "sole output jump");
    poison(&out, sizeof out);
    code = call_u(pc, y1, s1, &out, &d);
    CHECK((code & 255) == RM_CHEMPROPS_NO_VALUE && poisoned(&out, sizeof out), "sole output jump _u");
}

static void nominal_and_jump(void)
{
    const Entry *cg = find("cg_tc");
    const Entry *pc = find("cg_pc");
    if (cg == NULL || pc == NULL) {
        failures++;
        return;
    }
    nominal_case(cg);
    jump_case(pc);
}

static void errors(void)
{
    const double bad[3] = {-1.0, INFINITY, NAN};
    size_t i;
    int k;
    int b;
    for (i = 0; i < COUNT; i++) {
        CHECK(have_first[i], TABLE[i].name);
        for (k = 0; k < TABLE[i].n; k++) {
            for (b = 0; b < 3; b++) {
                bad_std_case(&TABLE[i], (int)i, k, bad[b]);
            }
        }
        null_case(&TABLE[i], (int)i);
    }
    nominal_and_jump();
}

static void warning_case_more(const Entry *cg, const Entry *jt)
{
    V5 s1 = {0.05, 0, 0, 0, 0};
    V5 calm = {2.0, 0, 0, 0, 0};
    V5 g;
    O b;
    int32_t code = cg->prop(calm, s1, NULL, &b, g, NULL);
    CHECK(code == 0 && b.note == 0 && strcmp(rm_chemprops_note_text(b.note), "") == 0, "calm");
    CHECK(jt != NULL, "joback_tc entry");
}

/* One warning case, shared by the warning scenario and the threads. */
static void warning_case(void)
{
    const Entry *cg = find("cg_tc");
    const Entry *jt = find("joback_tc");
    V5 x1 = {1.05, 0, 0, 0, 0};
    V5 s1 = {0.05, 0, 0, 0, 0};
    V5 x2 = {10.0, 0.3, 0, 0, 0};
    V5 s2 = {6.0, 0.0, 0, 0, 0};
    V5 g;
    O a;
    O b;
    int32_t code;
    if (cg == NULL || jt == NULL) {
        failures++;
        return;
    }
    code = call_u(cg, x1, s1, &a, NULL);
    CHECK(code == 0 && a.note == RM_CHEMPROPS_NOTE_NEAR_LIMIT + 256, "near_limit _u");
    CHECK(strcmp(rm_chemprops_note_text(a.note), "near_limit") == 0, "note text");
    code = cg->prop(x1, s1, NULL, &b, g, NULL);
    CHECK(code == 0 && b.note == a.note && same_bits(a.value, b.value) && same_bits(a.std_dev, b.std_dev), "near_limit propagate");
    warning_case_more(cg, jt);
    code = call_u(jt, x2, s2, &a, NULL);
    CHECK(code == 0 && a.note == RM_CHEMPROPS_NOTE_NEAR_LIMIT + 256, "joback_tc near_limit");
}

/* Correlated corners: the reported deviation follows the gradient and the correlation. */
static void corner_case(const Entry *jp, double rho)
{
    V5 x = {30.0, 0.1, 0, 0, 0};
    V5 s = {0.4, 0.002, 0, 0, 0};
    V5 z = {0, 0, 0, 0, 0};
    V5 g;
    V5 g0;
    double r[4] = {1.0, rho, rho, 1.0};
    double var = 0.0;
    O out;
    int a;
    int b;
    CHECK(jp->prop(x, z, NULL, &out, g0, NULL) == 0, "gradient");
    CHECK(jp->prop(x, s, r, &out, g, NULL) == 0, "correlated");
    for (a = 0; a < 2; a++) {
        for (b = 0; b < 2; b++) {
            var += g[a] * g[b] * s[a] * s[b] * r[2 * a + b];
        }
    }
    CHECK(close_to(out.std_dev, sqrt(var), 1e-9) && g[0] == g0[0] && g[1] == g0[1], "corner deviation");
}

/* Scenario: C99 warnings and jumps. */
static void warnings(void)
{
    const Entry *jp = find("joback_pc");
    const Entry *cg = find("cg_tc");
    const double rho[4] = {-0.8, 0.0, 0.5, 1.0};
    V5 x1 = {1.05, 0, 0, 0, 0};
    V5 s1 = {0.05, 0, 0, 0, 0};
    V5 g1;
    O out;
    int i;
    if (jp == NULL || cg == NULL) {
        failures++;
        return;
    }
    warning_case();
    for (i = 0; i < 4; i++) {
        corner_case(jp, rho[i]);
    }
    /* a corner and a limit inside 2 standard deviations stay status 0 */
    CHECK(cg->prop(x1, s1, NULL, &out, g1, NULL) == 0 && (out.note & 255) == RM_CHEMPROPS_NOTE_NEAR_LIMIT
          && isfinite(out.value) && isfinite(out.std_dev), "limit warning");
    /* Every function of the scope has a single output, so a jump is always the sole output; the
     * unavailable note value is checked through its text. */
    CHECK(strcmp(rm_chemprops_note_text(RM_CHEMPROPS_NOTE_UNAVAILABLE), "unavailable") == 0, "unavailable text");
}

/* Scenario: Four concurrent callers. */
static void thread_jump(const Entry *pc)
{
    V5 y = {-0.1, 0, 0, 0, 0};
    V5 sy = {0.01, 0, 0, 0, 0};
    V5 g1;
    O out;
    RmChempropsErrorDetail d;
    int32_t code;
    memset(&d, 0, sizeof d);
    code = pc->prop(y, sy, NULL, &out, g1, &d);
    CHECK((code & 255) == RM_CHEMPROPS_NO_VALUE, "thread 1 code");
    code = call_u(pc, y, sy, &out, &d);
    CHECK((code & 255) == RM_CHEMPROPS_NO_VALUE, "thread 1 code u");
}

static void thread_detail(const Entry *jp)
{
    V5 x = {30.0, 0.1, 0, 0, 0};
    V5 sb = {0.4, -1.0, 0, 0, 0};
    V5 g;
    O out;
    RmChempropsErrorDetail d;
    int32_t code;
    memset(&d, 0, sizeof d);
    code = jp->prop(x, sb, NULL, &out, g, &d);
    CHECK(code == 1 + 256 * 2 && strcmp(d.field, "std_dev") == 0, "thread 2 detail");
}

static void thread_plain(const Entry *jp)
{
    V5 x = {30.0, 0.1, 0, 0, 0};
    V5 s = {0.4, 0.002, 0, 0, 0};
    V5 g;
    O out;
    O u;
    int32_t code = jp->prop(x, s, NULL, &out, g, NULL);
    CHECK(code == 0 && out.note == 0, "thread 3 prop");
    code = call_u(jp, x, s, &u, NULL);
    CHECK(code == 0 && same_bits(u.value, out.value) && same_bits(u.std_dev, out.std_dev), "thread 3 u");
}

typedef struct { int id; int done; } Job;

static void *worker(void *arg)
{
    Job *job = (Job *)arg;
    const int id = job->id;
    const Entry *pc = find("cg_pc");
    const Entry *jp = find("joback_pc");
    int it;
    if (pc == NULL || jp == NULL) {
        CHECK(0, "thread entries");
        return NULL;
    }
    for (it = 0; it < 500; it++) {
        if (id == 0) {
            warning_case();
        } else if (id == 1) {
            thread_jump(pc);
        } else if (id == 2) {
            thread_detail(jp);
        } else {
            thread_plain(jp);
        }
    }
    job->done = 1;
    return NULL;
}

static void threads(void)
{
    Job jobs[4] = {{0, 0}, {1, 0}, {2, 0}, {3, 0}};
    pthread_t t[4];
    size_t i;
    for (i = 0; i < 4; i++) {
        CHECK(pthread_create(&t[i], NULL, worker, &jobs[i]) == 0, "create");
    }
    for (i = 0; i < 4; i++) {
        pthread_join(t[i], NULL);
        CHECK(jobs[i].done == 1, "thread finished");
    }
}

int main(int argc, char **argv)
{
    int rows;
    if (argc < 2) {
        fprintf(stderr, "usage: c99_uncertain reference.tsv\n");
        return 2;
    }
    rows = replay(argv[1]);
    CHECK(rows >= 150, "rows replayed");
    errors();
    warnings();
    threads();
    if (failures != 0) {
        fprintf(stderr, "%d failures\n", failures);
        return 1;
    }
    printf("c99_uncertain ok: %d rows, %d functions\n", rows, (int)COUNT);
    return 0;
}
