/* Document check: the example lines are printed through the exported UDFs and compared with docs/excel-xll.md. */
#include "harness.h"
#include "xll_abi.h"
#include <stddef.h>
#include <minwindef.h>
#include <math.h>
#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include <stdint.h>
#define DOCS_PATH "docs/excel-xll.md"
#define DOCS_MARKER "<!-- expected output of the XLL harness example -->"
#define DOCS_LINES 4
typedef XLOPER12 *(WINAPI *DocsUdf1)(double);
typedef XLOPER12 *(WINAPI *DocsUdf4)(double, double, double, double);

static void docs_format(char *line, size_t size, const char *call, const XLOPER12 *value) {
    if (value != NULL && value->xltype == xltypeNum) { (void)snprintf(line, size, "%s = %.11e", call, value->val.num); }
    else if (value != NULL && value->xltype == xltypeErr && value->val.err == xlerrNum) { (void)snprintf(line, size, "%s = #NUM!", call); }
    else { (void)snprintf(line, size, "%s = unexpected result", call); }
}

static void docs_lines(HMODULE module, char lines[DOCS_LINES][160]) {
    DocsUdf1 tc = NULL; DocsUdf4 rackett = NULL; DocsUdf4 antoine = NULL;
    harness_symbol(module, "xll_cg_tc", (void *)&tc); harness_symbol(module, "xll_rackett_volume", (void *)&rackett); harness_symbol(module, "xll_antoine_pressure", (void *)&antoine);
    for (size_t i = 0; i < DOCS_LINES; ++i) { lines[i][0] = '\0'; }
    if (tc == NULL || rackett == NULL || antoine == NULL) { return; }
    docs_format(lines[0], 160, "CHEMPROPS.CG_TC(1.5)", tc(1.5));
    docs_format(lines[1], 160, "CHEMPROPS.RACKETT_VOLUME(500, 4000000, 0.27, 300)", rackett(500, 4000000, 0.27, 300));
    docs_format(lines[2], 160, "CHEMPROPS.ANTOINE_PRESSURE(10, 1500, 230, 350)", antoine(10, 1500, 230, 350));
    docs_format(lines[3], 160, "CHEMPROPS.CG_TC(NAN)", tc(NAN));
}

typedef struct {
    char *name;
    double a[16], b[16], e[3], want;
    size_t n, m, coef;
    int inverse;
    XLOPER12 x, y, cells_a[16], cells_b[16];
} Expansion;
static size_t expansion_numbers(char *text, double *values) {
    size_t n = 0; char *end = text;
    while (n < 16) { double v = strtod(text, &end); if (end == text) { break; } values[n++] = v; text = end; }
    return n;
}
static XLOPER12 expansion_array(const double *values, size_t n, XLOPER12 *cells) {
    for (size_t i = 0; i < n; ++i) { cells[i] = (XLOPER12){.val.num = values[i], .xltype = xltypeNum}; }
    return (XLOPER12){.val.array = {cells, 1, (int32_t)n}, .xltype = xltypeMulti};
}
static int expansion_parse(char *line, int inverse, Expansion *row) {
    char *col[6] = {0}; size_t columns = 0; char *token = strtok(line, "\t\r\n");
    while (token != NULL && columns < 6) { col[columns++] = token; token = strtok(NULL, "\t\r\n"); }
    size_t expected = inverse != 0 ? 6 : 5; harness_check(columns == expected);
    if (columns != expected) { return 0; }
    row->name = col[0]; row->inverse = inverse; row->n = expansion_numbers(col[1], row->a);
    row->want = strtod(col[inverse != 0 ? 2 : 4], NULL);
    row->coef = 5;
    if (strncmp(row->name, "wagner", 6) == 0 || strncmp(row->name, "dippr_102", 9) == 0 || strncmp(row->name, "dippr_105", 9) == 0) { row->coef = 4; }
    if (inverse != 0) { for (size_t i = 0; i < 3; ++i) { row->e[i] = strtod(col[i + 3], NULL); } }
    else { row->m = expansion_numbers(col[2], row->b); if (strcmp(col[3], "-") != 0) { row->e[0] = strtod(col[3], NULL); } }
    return 1;
}
static const XLOPER12 *expansion_wagner_temperature(HMODULE module, const Expansion *row) {
    typedef XLOPER12 *(WINAPI *Udf)(const XLOPER12 *, double, double, double, double, double); Udf udf = NULL;
    harness_symbol(module, "xll_wagner_temperature", (void *)&udf);
    return udf == NULL ? NULL : udf(&row->x, row->a[4], row->a[5], row->e[0], row->e[1], row->e[2]);
}
static const XLOPER12 *expansion_wagner36_temperature(HMODULE module, const Expansion *row) {
    typedef XLOPER12 *(WINAPI *Udf)(const XLOPER12 *, double, double, double, double, double); Udf udf = NULL;
    harness_symbol(module, "xll_wagner36_temperature", (void *)&udf);
    return udf == NULL ? NULL : udf(&row->x, row->a[4], row->a[5], row->e[0], row->e[1], row->e[2]);
}
static const XLOPER12 *expansion_dippr_100_temperature(HMODULE module, const Expansion *row) {
    typedef XLOPER12 *(WINAPI *Udf)(const XLOPER12 *, double, double, double); Udf udf = NULL;
    harness_symbol(module, "xll_dippr_100_temperature", (void *)&udf);
    return udf == NULL ? NULL : udf(&row->x, row->e[0], row->e[1], row->e[2]);
}
static const XLOPER12 *expansion_dippr_101_temperature(HMODULE module, const Expansion *row) {
    typedef XLOPER12 *(WINAPI *Udf)(const XLOPER12 *, double, double, double); Udf udf = NULL;
    harness_symbol(module, "xll_dippr_101_temperature", (void *)&udf);
    return udf == NULL ? NULL : udf(&row->x, row->e[0], row->e[1], row->e[2]);
}
static const XLOPER12 *expansion_dippr_102_temperature(HMODULE module, const Expansion *row) {
    typedef XLOPER12 *(WINAPI *Udf)(const XLOPER12 *, double, double, double); Udf udf = NULL;
    harness_symbol(module, "xll_dippr_102_temperature", (void *)&udf);
    return udf == NULL ? NULL : udf(&row->x, row->e[0], row->e[1], row->e[2]);
}
static const XLOPER12 *expansion_dippr_104_temperature(HMODULE module, const Expansion *row) {
    typedef XLOPER12 *(WINAPI *Udf)(const XLOPER12 *, double, double, double); Udf udf = NULL;
    harness_symbol(module, "xll_dippr_104_temperature", (void *)&udf);
    return udf == NULL ? NULL : udf(&row->x, row->e[0], row->e[1], row->e[2]);
}
static const XLOPER12 *expansion_dippr_105_temperature(HMODULE module, const Expansion *row) {
    typedef XLOPER12 *(WINAPI *Udf)(const XLOPER12 *, double, double, double); Udf udf = NULL;
    harness_symbol(module, "xll_dippr_105_temperature", (void *)&udf);
    return udf == NULL ? NULL : udf(&row->x, row->e[0], row->e[1], row->e[2]);
}
static const XLOPER12 *expansion_dippr_106_temperature(HMODULE module, const Expansion *row) {
    typedef XLOPER12 *(WINAPI *Udf)(const XLOPER12 *, double, double, double, double); Udf udf = NULL;
    harness_symbol(module, "xll_dippr_106_temperature", (void *)&udf);
    return udf == NULL ? NULL : udf(&row->x, row->a[5], row->e[0], row->e[1], row->e[2]);
}
static const XLOPER12 *expansion_dippr_107_temperature(HMODULE module, const Expansion *row) {
    typedef XLOPER12 *(WINAPI *Udf)(const XLOPER12 *, double, double, double); Udf udf = NULL;
    harness_symbol(module, "xll_dippr_107_temperature", (void *)&udf);
    return udf == NULL ? NULL : udf(&row->x, row->e[0], row->e[1], row->e[2]);
}
static const XLOPER12 *expansion_kay_tc(HMODULE module, const Expansion *row) {
    typedef XLOPER12 *(WINAPI *Udf)(const XLOPER12 *, const XLOPER12 *); Udf udf = NULL;
    harness_symbol(module, "xll_kay_tc", (void *)&udf);
    return udf == NULL ? NULL : udf(&row->x, &row->y);
}
static const XLOPER12 *expansion_kay_pc(HMODULE module, const Expansion *row) {
    typedef XLOPER12 *(WINAPI *Udf)(const XLOPER12 *, const XLOPER12 *); Udf udf = NULL;
    harness_symbol(module, "xll_kay_pc", (void *)&udf);
    return udf == NULL ? NULL : udf(&row->x, &row->y);
}
static const XLOPER12 *expansion_kay_omega(HMODULE module, const Expansion *row) {
    typedef XLOPER12 *(WINAPI *Udf)(const XLOPER12 *, const XLOPER12 *); Udf udf = NULL;
    harness_symbol(module, "xll_kay_omega", (void *)&udf);
    return udf == NULL ? NULL : udf(&row->x, &row->y);
}
static const XLOPER12 *expansion_lorentz_sigma(HMODULE module, const Expansion *row) {
    typedef XLOPER12 *(WINAPI *Udf)(double, double); Udf udf = NULL;
    harness_symbol(module, "xll_lorentz_sigma", (void *)&udf);
    return udf == NULL ? NULL : udf(row->a[0], row->b[0]);
}
static const XLOPER12 *expansion_berthelot_epsilon(HMODULE module, const Expansion *row) {
    typedef XLOPER12 *(WINAPI *Udf)(double, double, double); Udf udf = NULL;
    harness_symbol(module, "xll_berthelot_epsilon", (void *)&udf);
    return udf == NULL ? NULL : udf(row->a[0], row->b[0], row->e[0]);
}
typedef const XLOPER12 *(*ExpansionCall)(HMODULE, const Expansion *);
static const struct { const char *name; ExpansionCall call; } EXPANSIONS[] = {
    {"wagner_temperature", expansion_wagner_temperature},
    {"wagner36_temperature", expansion_wagner36_temperature},
    {"dippr_100_temperature", expansion_dippr_100_temperature},
    {"dippr_101_temperature", expansion_dippr_101_temperature},
    {"dippr_102_temperature", expansion_dippr_102_temperature},
    {"dippr_104_temperature", expansion_dippr_104_temperature},
    {"dippr_105_temperature", expansion_dippr_105_temperature},
    {"dippr_106_temperature", expansion_dippr_106_temperature},
    {"dippr_107_temperature", expansion_dippr_107_temperature},
    {"kay_tc", expansion_kay_tc},
    {"kay_pc", expansion_kay_pc},
    {"kay_omega", expansion_kay_omega},
    {"lorentz_sigma", expansion_lorentz_sigma},
    {"berthelot_epsilon", expansion_berthelot_epsilon},
 };
static const XLOPER12 *expansion_invoke(HMODULE module, Expansion *row) {
    row->x = expansion_array(row->a, row->inverse != 0 ? row->coef : row->n, row->cells_a);
    row->y = expansion_array(row->b, row->m, row->cells_b);
    for (size_t i = 0; i < sizeof EXPANSIONS / sizeof EXPANSIONS[0]; ++i) {
        if (strcmp(row->name, EXPANSIONS[i].name) == 0) { return EXPANSIONS[i].call(module, row); }
    }
    return NULL;
}
static void expansion_result(const XLOPER12 *got, const Expansion *row, int invalid) {
    harness_check(got != NULL); if (got == NULL) { return; }
    if (invalid != 0) { harness_check(got->xltype == xltypeErr); return; }
    double bound = row->inverse != 0 ? 1e-8 * row->want : 4 * 2.220446049250313e-16 * fmax(fabs(row->want), 1e-300);
    int ok = got->xltype == xltypeNum && fabs(got->val.num - row->want) <= bound;
    harness_check(ok); if (!ok) { printf("reference differs: %s\n", row->name); }
}
static unsigned expansion_row(HMODULE module, char *line, int inverse) {
    Expansion row = {0}; if (!expansion_parse(line, inverse, &row)) { return 0; }
    expansion_result(expansion_invoke(module, &row), &row, 0);
    if (inverse != 0) { row.e[2] = row.e[1]; } else { row.a[0] = -1; }
    expansion_result(expansion_invoke(module, &row), &row, 1);
    return 1;
}
static unsigned expansion_file(HMODULE module, const char *path, int inverse) {
    FILE *ref = fopen(path, "r"); harness_check(ref != NULL); if (ref == NULL) { return 0; }
    unsigned rows = 0; char line[2048];
    while (fgets(line, sizeof line, ref) != NULL) { if (line[0] != '#') { rows += expansion_row(module, line, inverse); } }
    harness_check(fclose(ref) == 0); return rows;
}
static void expansion_check(HMODULE module) {
    unsigned rows = expansion_file(module, "tests/data/inverse.tsv", 1);
    rows += expansion_file(module, "tests/data/mixture.tsv", 0);
    harness_check(rows == 67);
}

void docs_check(HMODULE module) {
    expansion_check(module);
    static char text[1 << 20];
    size_t row_count = 0; const UdfRow *rows = harness_rows(&row_count);
    FILE *file = fopen(DOCS_PATH, "rb");
    harness_check(file != NULL);
    if (file == NULL) { puts("FAIL: docs/excel-xll.md is missing"); return; }
    size_t length = fread(text, 1, sizeof text - 1, file); (void)fclose(file); text[length] = '\0';
    for (size_t i = 0; i < row_count; ++i) {
        if (strstr(text, rows[i].name) == NULL) { harness_check(0); printf("FAIL: docs/excel-xll.md does not name %s\n", rows[i].name); }
    }
    char lines[DOCS_LINES][160];
    docs_lines(module, lines);
    const char *cursor = strstr(text, DOCS_MARKER);
    harness_check(cursor != NULL);
    if (cursor == NULL) { puts("FAIL: marker line is missing"); return; }
    cursor = strstr(cursor, "```text\n");
    harness_check(cursor != NULL);
    if (cursor == NULL) { puts("FAIL: text block is missing"); return; }
    cursor += strlen("```text\n");
    for (size_t i = 0; i < DOCS_LINES; ++i) {
        const char *end = strchr(cursor, '\n'); size_t size = end == NULL ? strlen(cursor) : (size_t)(end - cursor);
        if (strlen(lines[i]) != size || strncmp(lines[i], cursor, size) != 0) {
            harness_check(0); printf("FAIL: docs example line %u differs\n  XLL: %s\n  doc: %.*s\n", (unsigned)(i + 1), lines[i], (int)size, cursor); return;
        }
        if (end == NULL) { harness_check(0); return; }
        cursor = end + 1;
    }
    harness_check(strncmp(cursor, "```", 3) == 0);
}
