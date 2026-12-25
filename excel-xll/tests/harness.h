#ifndef XLL_HARNESS_H
#define XLL_HARNESS_H

#include <stddef.h>
#include <stdint.h>
#include <minwindef.h>

typedef struct {
    const char *symbol;
    const char *name;
    const char *type;
    const char *help;
} UdfRow;

const UdfRow *harness_rows(size_t *count);
void harness_check(int ok);
void harness_symbol(HMODULE module, const char *name, void *output);
uint64_t harness_bits(double value);

void coverage(void);
void replay(HMODULE module, const char *path);
void docs_check(HMODULE module);
void uncertain_check(HMODULE module);

#endif
