/* Document check: the example lines are printed through the exported UDFs and compared with docs/excel-xll.md. */
#include "harness.h"
#include "xll_abi.h"
#include <stddef.h>
#include <minwindef.h>
#include <math.h>
#include <stdio.h>
#include <string.h>
#include <stdlib.h>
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

static size_t expansion_numbers(char *text, double *values) {
    size_t n = 0; char *end = text;
    while (n < 16) { double v = strtod(text, &end); if (end == text) { break; } values[n++] = v; text = end; }
    return n;
}
static XLOPER12 expansion_array(const double *values, size_t n, XLOPER12 *cells) {
    for (size_t i = 0; i < n; ++i) { cells[i] = (XLOPER12){.val.num = values[i], .xltype = xltypeNum}; }
    return (XLOPER12){.val.array = {cells, 1, (int32_t)n}, .xltype = xltypeMulti};
}
static void expansion_check(HMODULE module) {
    const char *paths[] = {"tests/data/inverse.tsv", "tests/data/mixture.tsv"};
    unsigned rows = 0;
    for (size_t file = 0; file < 2; ++file) {
        FILE *ref = fopen(paths[file], "r"); harness_check(ref != NULL); if (ref == NULL) { continue; }
        char line[2048];
        while (fgets(line, sizeof line, ref) != NULL) {
            if (line[0] == '#') { continue; }
            char *col[6] = {0}; size_t columns = 0; char *token = strtok(line, "\t\r\n");
            while (token != NULL && columns < 6) { col[columns++] = token; token = strtok(NULL, "\t\r\n"); }
            harness_check(columns == (file == 0 ? 6u : 5u)); if (columns != (file == 0 ? 6u : 5u)) { continue; }
            double a[16] = {0}; double b[16] = {0}; double e[3] = {0};
            size_t n = expansion_numbers(col[1], a); size_t m = file == 0 ? 0 : expansion_numbers(col[2], b);
            double want = strtod(col[file == 0 ? 2 : 4], NULL);
            if (file == 0) { for (size_t i = 0; i < 3; ++i) { e[i] = strtod(col[i + 3], NULL); } }
            else if (strcmp(col[3], "-") != 0) { e[0] = strtod(col[3], NULL); }
            for (int invalid = 0; invalid < 2; ++invalid) {
                if (invalid != 0) { if (file == 0) { e[2] = e[1]; } else { a[0] = -1; } }
                XLOPER12 cells_a[16]; XLOPER12 cells_b[16];
                size_t coef = strncmp(col[0], "wagner", 6) == 0 || strncmp(col[0], "dippr_102", 9) == 0 || strncmp(col[0], "dippr_105", 9) == 0 ? 4 : 5;
                XLOPER12 x = expansion_array(a, file == 0 ? coef : n, cells_a);
                XLOPER12 y = expansion_array(b, m, cells_b);
                const XLOPER12 *got = NULL;
                if (strcmp(col[0], "wagner_temperature") == 0) {
                    typedef XLOPER12 *(WINAPI *Udf)(const XLOPER12 *, double, double, double, double, double); Udf udf = NULL;
                    harness_symbol(module, "xll_wagner_temperature", (void *)&udf);
                    if (udf != NULL) { got = udf(&x, a[4], a[5], e[0], e[1], e[2]); }
                }
                if (strcmp(col[0], "wagner36_temperature") == 0) {
                    typedef XLOPER12 *(WINAPI *Udf)(const XLOPER12 *, double, double, double, double, double); Udf udf = NULL;
                    harness_symbol(module, "xll_wagner36_temperature", (void *)&udf);
                    if (udf != NULL) { got = udf(&x, a[4], a[5], e[0], e[1], e[2]); }
                }
                if (strcmp(col[0], "dippr_100_temperature") == 0) {
                    typedef XLOPER12 *(WINAPI *Udf)(const XLOPER12 *, double, double, double); Udf udf = NULL;
                    harness_symbol(module, "xll_dippr_100_temperature", (void *)&udf);
                    if (udf != NULL) { got = udf(&x, e[0], e[1], e[2]); }
                }
                if (strcmp(col[0], "dippr_101_temperature") == 0) {
                    typedef XLOPER12 *(WINAPI *Udf)(const XLOPER12 *, double, double, double); Udf udf = NULL;
                    harness_symbol(module, "xll_dippr_101_temperature", (void *)&udf);
                    if (udf != NULL) { got = udf(&x, e[0], e[1], e[2]); }
                }
                if (strcmp(col[0], "dippr_102_temperature") == 0) {
                    typedef XLOPER12 *(WINAPI *Udf)(const XLOPER12 *, double, double, double); Udf udf = NULL;
                    harness_symbol(module, "xll_dippr_102_temperature", (void *)&udf);
                    if (udf != NULL) { got = udf(&x, e[0], e[1], e[2]); }
                }
                if (strcmp(col[0], "dippr_104_temperature") == 0) {
                    typedef XLOPER12 *(WINAPI *Udf)(const XLOPER12 *, double, double, double); Udf udf = NULL;
                    harness_symbol(module, "xll_dippr_104_temperature", (void *)&udf);
                    if (udf != NULL) { got = udf(&x, e[0], e[1], e[2]); }
                }
                if (strcmp(col[0], "dippr_105_temperature") == 0) {
                    typedef XLOPER12 *(WINAPI *Udf)(const XLOPER12 *, double, double, double); Udf udf = NULL;
                    harness_symbol(module, "xll_dippr_105_temperature", (void *)&udf);
                    if (udf != NULL) { got = udf(&x, e[0], e[1], e[2]); }
                }
                if (strcmp(col[0], "dippr_106_temperature") == 0) {
                    typedef XLOPER12 *(WINAPI *Udf)(const XLOPER12 *, double, double, double, double); Udf udf = NULL;
                    harness_symbol(module, "xll_dippr_106_temperature", (void *)&udf);
                    if (udf != NULL) { got = udf(&x, a[5], e[0], e[1], e[2]); }
                }
                if (strcmp(col[0], "dippr_107_temperature") == 0) {
                    typedef XLOPER12 *(WINAPI *Udf)(const XLOPER12 *, double, double, double); Udf udf = NULL;
                    harness_symbol(module, "xll_dippr_107_temperature", (void *)&udf);
                    if (udf != NULL) { got = udf(&x, e[0], e[1], e[2]); }
                }
                if (strcmp(col[0], "kay_tc") == 0) {
                    typedef XLOPER12 *(WINAPI *Udf)(const XLOPER12 *, const XLOPER12 *); Udf udf = NULL;
                    harness_symbol(module, "xll_kay_tc", (void *)&udf);
                    if (udf != NULL) { got = udf(&x, &y); }
                }
                if (strcmp(col[0], "kay_pc") == 0) {
                    typedef XLOPER12 *(WINAPI *Udf)(const XLOPER12 *, const XLOPER12 *); Udf udf = NULL;
                    harness_symbol(module, "xll_kay_pc", (void *)&udf);
                    if (udf != NULL) { got = udf(&x, &y); }
                }
                if (strcmp(col[0], "kay_omega") == 0) {
                    typedef XLOPER12 *(WINAPI *Udf)(const XLOPER12 *, const XLOPER12 *); Udf udf = NULL;
                    harness_symbol(module, "xll_kay_omega", (void *)&udf);
                    if (udf != NULL) { got = udf(&x, &y); }
                }
                if (strcmp(col[0], "lorentz_sigma") == 0) {
                    typedef XLOPER12 *(WINAPI *Udf)(double, double); Udf udf = NULL;
                    harness_symbol(module, "xll_lorentz_sigma", (void *)&udf);
                    if (udf != NULL) { got = udf(a[0], b[0]); }
                }
                if (strcmp(col[0], "berthelot_epsilon") == 0) {
                    typedef XLOPER12 *(WINAPI *Udf)(double, double, double); Udf udf = NULL;
                    harness_symbol(module, "xll_berthelot_epsilon", (void *)&udf);
                    if (udf != NULL) { got = udf(a[0], b[0], e[0]); }
                }
                harness_check(got != NULL);
                if (got != NULL) {
                    if (invalid != 0) { harness_check(got->xltype == xltypeErr); }
                    else { double bound = file == 0 ? 1e-8 * want : 4 * 2.220446049250313e-16 * fmax(fabs(want), 1e-300);
                        harness_check(got->xltype == xltypeNum && fabs(got->val.num - want) <= bound); }
                }
            }
            ++rows;
        }
        harness_check(fclose(ref) == 0);
    }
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
