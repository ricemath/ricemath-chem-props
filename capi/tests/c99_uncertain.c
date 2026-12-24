/* C99 end to end test of both uncertainty calling forms (_u and _propagate).
 * Usage: c99_uncertain <path of uncertain_reference.tsv>. Exit 0 when all checks pass. */
#include <math.h>
#include <pthread.h>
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

static int failures = 0;
static pthread_mutex_t lock = PTHREAD_MUTEX_INITIALIZER;
#define CHECK(cond, what) do { if (!(cond)) { pthread_mutex_lock(&lock); failures++; \
    fprintf(stderr, "FAIL %s:%d %s\n", __FILE__, __LINE__, what); pthread_mutex_unlock(&lock); } } while (0)

static int32_t call_u(const Entry *e, const double *x, const double *s, O *out, RmChempropsErrorDetail *d)
{
    M m[5] = {{0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}};
    int i;
    for (i = 0; i < e->n; i++) { m[i].value = x[i]; m[i].std_dev = s[i]; }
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
    for (i = 0; i < COUNT; i++) if (strcmp(TABLE[i].name, name) == 0) return &TABLE[i];
    return NULL;
}

static int close_to(double a, double b, double tol)
{
    double scale = fabs(b) > 1e-300 ? fabs(b) : 1e-300;
    return fabs(a - b) <= tol * scale;
}

static int same_bits(double a, double b) { return memcmp(&a, &b, sizeof a) == 0; }

#define POISON 0xA5
static void poison(void *p, size_t n) { memset(p, POISON, n); }
static int poisoned(const void *p, size_t n)
{
    const unsigned char *b = (const unsigned char *)p;
    size_t i;
    for (i = 0; i < n; i++) if (b[i] != POISON) return 0;
    return 1;
}

/* Scenario: C99 reference replay. Returns the number of replayed rows. */
static double first_x[64][5];
static int have_first[64];
static const char *fld(char *const *f, int i) { return f[i] != NULL ? f[i] : "0"; }
static int n_ok(char *const *field, int nf) { return nf >= 2 && field[0] != NULL && field[1] != NULL; }
static int replay(const char *path)
{
    char line[2048];
    int rows = 0;
    FILE *f = fopen(path, "r");
    if (!f) { fprintf(stderr, "cannot open %s\n", path); failures++; return 0; }
    while (fgets(line, sizeof line, f)) {
        char *field[32] = {0}, *p = line, name[96];
        int nf = 0, n, k, idx;
        const Entry *e;
        double x[5], s[5] = {0, 0, 0, 0, 0}, value, grad[5], g[5];
        float xf[5], sf[5] = {0, 0, 0, 0, 0}, gf[5];
        O out, out_u;
        rm_measured_out_f32 outf, outf_u;
        int32_t code;
        if (line[0] == '#' || line[0] == '\n') continue;
        for (field[nf++] = p; *p && nf < 32; p++) if (*p == '\t') { *p = 0; field[nf++] = p + 1; }
        if (nf < 2 || n_ok(field, nf) == 0) { failures++; continue; }
        n = atoi(field[1]);
        strncpy(name, field[0], sizeof name - 1); name[sizeof name - 1] = 0;
        { size_t L = strlen(name);
          if (L > 2 && strcmp(name + L - 2, "_u") == 0) name[L - 2] = 0;
          else if (L > 10 && strcmp(name + L - 10, "_propagate") == 0) name[L - 10] = 0; }
        if (strncmp(name, "record_eval_", 12) == 0) continue;
        e = find(name);
        CHECK(e != NULL, name);
        if (!e) continue;
        CHECK(n == e->n && nf == 3 + 2 * n, name);
        if (n < 1 || n > 5 || nf < 3 + 2 * n) { failures++; continue; }
        for (k = 0; k < n; k++) { x[k] = atof(fld(field, 2 + k)); xf[k] = (float)x[k]; }
        value = atof(fld(field, 2 + n));
        for (k = 0; k < n; k++) grad[k] = atof(fld(field, 3 + n + k));
        poison(&out, sizeof out);
        code = e->prop(x, s, NULL, &out, g, NULL);
        CHECK(code == 0, name);
        CHECK(close_to(out.value, value, 1e-9), name);
        for (k = 0; k < n; k++) CHECK(close_to(g[k], grad[k], 1e-9), name);
        CHECK(out.std_dev == 0.0 && out.note == 0, name);
        code = call_u(e, x, s, &out_u, NULL);
        CHECK(code == 0 && same_bits(out_u.value, out.value) && out_u.std_dev == 0.0 && out_u.note == 0, name);
        code = e->prop32(xf, sf, NULL, &outf, gf, NULL);
        CHECK(code == 0 && outf.note == 0 && outf.std_dev == 0.0f, name);
        (void)outf_u;
        /* remember the first point of each function for the error scenario */
        idx = (int)(e - TABLE);
        if (!have_first[idx]) { have_first[idx] = 1; for (k = 0; k < n; k++) first_x[idx][k] = x[k]; }
        rows++;
    }
    fclose(f);
    return rows;
}

/* Scenario: C99 error preservation. */
static void errors(void)
{
    size_t i;
    int k;
    for (i = 0; i < COUNT; i++) {
        const Entry *e = &TABLE[i];
        double s[5] = {0, 0, 0, 0, 0}, g[5];
        double bad[3];
        O out;
        RmChempropsErrorDetail d;
        int32_t code;
        int b;
        bad[0] = -1.0; bad[1] = INFINITY; bad[2] = NAN;
        CHECK(have_first[i], e->name);
        for (k = 0; k < e->n; k++) {
            for (b = 0; b < 3; b++) {
                s[k] = bad[b];
                poison(&out, sizeof out); poison(g, sizeof g); memset(&d, 0, sizeof d);
                code = e->prop(first_x[i], s, NULL, &out, g, &d);
                CHECK(code == RM_CHEMPROPS_INVALID_INPUT + 256 * (k + 1), e->name);
                CHECK(strcmp(d.field, "std_dev") == 0, e->name);
                CHECK(poisoned(&out, sizeof out) && poisoned(g, sizeof g), e->name);
                poison(&out, sizeof out);
                code = call_u(e, first_x[i], s, &out, NULL);
                CHECK(code == RM_CHEMPROPS_INVALID_INPUT + 256 * (k + 1), e->name);
                CHECK(poisoned(&out, sizeof out), e->name);
            }
            s[k] = 0.0;
        }
        /* NULL required pointers */
        poison(&out, sizeof out); poison(g, sizeof g);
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
    {
        /* invalid nominal value and the jump of the sole output; the plain call is the reference */
        const Entry *cg = find("cg_tc"), *pc = find("cg_pc");
        double x1[1] = {0.5}, y1[1] = {-0.1}, s1[1] = {0.01}, g[1], plain;
        O out;
        RmChempropsErrorDetail d, pd;
        int32_t code, pcode;
        if (cg == NULL || pc == NULL) { failures++; return; }
        poison(&out, sizeof out); poison(g, sizeof g);
        code = cg->prop(x1, s1, NULL, &out, g, &d);
        pcode = rm_chemprops_cg_tc(0.5, &plain, &pd);
        CHECK(code == pcode && code != 0 && strcmp(d.reason, pd.reason) == 0, "cg_tc nominal");
        CHECK(poisoned(&out, sizeof out) && poisoned(g, sizeof g), "cg_tc nominal");
        poison(&out, sizeof out); poison(g, sizeof g);
        code = pc->prop(y1, s1, NULL, &out, g, &d);
        CHECK((code & 255) == RM_CHEMPROPS_NO_VALUE, "sole output jump");
        CHECK(poisoned(&out, sizeof out) && poisoned(g, sizeof g), "sole output jump");
        poison(&out, sizeof out);
        code = call_u(pc, y1, s1, &out, &d);
        CHECK((code & 255) == RM_CHEMPROPS_NO_VALUE && poisoned(&out, sizeof out), "sole output jump _u");
    }
}

/* One warning case, shared by the warning scenario and the threads. */
static void warning_case(void)
{
    const Entry *cg = find("cg_tc"), *jt = find("joback_tc");
    double x1[1] = {1.05}, s1[1] = {0.05}, x2[2] = {10.0, 0.3}, s2[2] = {6.0, 0.0}, g[2];
    double calm[1] = {2.0};
    O a, b;
    int32_t code;
    code = call_u(cg, x1, s1, &a, NULL);
    CHECK(code == 0 && a.note == RM_CHEMPROPS_NOTE_NEAR_LIMIT + 256, "near_limit _u");
    CHECK(strcmp(rm_chemprops_note_text(a.note), "near_limit") == 0, "note text");
    code = cg->prop(x1, s1, NULL, &b, g, NULL);
    CHECK(code == 0 && b.note == a.note && same_bits(a.value, b.value) && same_bits(a.std_dev, b.std_dev), "near_limit propagate");
    code = call_u(jt, x2, s2, &a, NULL);
    CHECK(code == 0 && a.note == RM_CHEMPROPS_NOTE_NEAR_LIMIT + 256, "joback_tc near_limit");
    code = cg->prop(calm, s1, NULL, &b, g, NULL);
    CHECK(code == 0 && b.note == 0 && strcmp(rm_chemprops_note_text(b.note), "") == 0, "calm");
}

/* Scenario: C99 warnings and jumps. */
static void warnings(void)
{
    const Entry *jp = find("joback_pc"), *cg = find("cg_tc");
    double x[2] = {30.0, 0.1}, s[2] = {0.4, 0.002}, z[2] = {0, 0}, g[2], g0[2], r[4];
    double rho[4] = {-0.8, 0.0, 0.5, 1.0};
    int i, a, b;
    O out;
    warning_case();
    CHECK(jp->prop(x, z, NULL, &out, g0, NULL) == 0, "gradient");
    for (i = 0; i < 4; i++) {
        double var = 0.0;
        r[0] = 1.0; r[1] = r[2] = rho[i]; r[3] = 1.0;
        CHECK(jp->prop(x, s, r, &out, g, NULL) == 0, "correlated");
        for (a = 0; a < 2; a++) for (b = 0; b < 2; b++) var += g[a] * g[b] * s[a] * s[b] * r[2 * a + b];
        CHECK(close_to(out.std_dev, sqrt(var), 1e-9) && g[0] == g0[0] && g[1] == g0[1], "corner deviation");
    }
    {
        /* a corner and a limit inside 2 standard deviations stay status 0 */
        double x1[1] = {1.05}, s1[1] = {0.05}, g1[1];
        CHECK(cg->prop(x1, s1, NULL, &out, g1, NULL) == 0 && (out.note & 255) == RM_CHEMPROPS_NOTE_NEAR_LIMIT
              && isfinite(out.value) && isfinite(out.std_dev), "limit warning");
    }
    /* Every function of the scope has a single output, so a jump is always the sole output; the
     * unavailable note value is checked through its text. */
    CHECK(strcmp(rm_chemprops_note_text(RM_CHEMPROPS_NOTE_UNAVAILABLE), "unavailable") == 0, "unavailable text");
}

/* Scenario: Four concurrent callers. */
static void *worker(void *arg)
{
    int id = (int)(size_t)arg, it;
    const Entry *cg = find("cg_tc"), *pc = find("cg_pc"), *jp = find("joback_pc");
    for (it = 0; it < 500; it++) {
        double g[2], x[2] = {30.0, 0.1}, s[2] = {0.4, 0.002};
        O out;
        RmChempropsErrorDetail d;
        int32_t code;
        switch (id) {
        case 0: warning_case(); break;
        case 1: {
            double y[1] = {-0.1}, sy[1] = {0.01}, g1[1];
            memset(&d, 0, sizeof d);
            code = pc->prop(y, sy, NULL, &out, g1, &d);
            CHECK((code & 255) == RM_CHEMPROPS_NO_VALUE, "thread 1 code");
            code = call_u(pc, y, sy, &out, &d);
            CHECK((code & 255) == RM_CHEMPROPS_NO_VALUE, "thread 1 code u");
            break; }
        case 2: {
            double sb[2] = {0.4, -1.0};
            memset(&d, 0, sizeof d);
            code = jp->prop(x, sb, NULL, &out, g, &d);
            CHECK(code == 1 + 256 * 2 && strcmp(d.field, "std_dev") == 0, "thread 2 detail");
            break; }
        default: {
            O u;
            code = jp->prop(x, s, NULL, &out, g, NULL);
            CHECK(code == 0 && out.note == 0, "thread 3 prop");
            code = call_u(jp, x, s, &u, NULL);
            CHECK(code == 0 && same_bits(u.value, out.value) && same_bits(u.std_dev, out.std_dev), "thread 3 u");
            (void)cg;
            break; }
        }
    }
    return NULL;
}

static void threads(void)
{
    pthread_t t[4];
    size_t i;
    for (i = 0; i < 4; i++) CHECK(pthread_create(&t[i], NULL, worker, (void *)i) == 0, "create");
    for (i = 0; i < 4; i++) pthread_join(t[i], NULL);
}

int main(int argc, char **argv)
{
    int rows;
    if (argc < 2) { fprintf(stderr, "usage: c99_uncertain reference.tsv\n"); return 2; }
    rows = replay(argv[1]);
    CHECK(rows >= 150, "rows replayed");
    errors();
    warnings();
    threads();
    if (failures) { fprintf(stderr, "%d failures\n", failures); return 1; }
    printf("c99_uncertain ok: %d rows, %d functions\n", rows, (int)COUNT);
    return 0;
}
