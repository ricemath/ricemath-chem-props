/* Document check: the example lines are printed through the exported UDFs and compared with docs/excel-xll.md. */
#include "harness.h"
#include "xll_abi.h"
#include <stddef.h>
#include <minwindef.h>
#include <math.h>
#include <stdio.h>
#include <string.h>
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

void docs_check(HMODULE module) {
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
