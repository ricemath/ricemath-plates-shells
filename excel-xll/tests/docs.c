/* Check the guide against exported UDFs and the registration list. */
#include "xll_abi.h"
#include <stdio.h>
#include <string.h>
#include <minwindef.h>
#include <libloaderapi.h>
#include <stddef.h>

int check_docs(HMODULE module);

typedef XLOPER12 *(WINAPI *DocsRound)(double, double, double, double, double, double, double);
typedef XLOPER12 *(WINAPI *DocsDome)(double, double, double);
typedef XLOPER12 *(WINAPI *DocsNavier)(double, double, double, XLOPER12 *, double, XLOPER12 *, double);
static const char *const doc_names[] = {
#define UDF(c, id, shape, help) "| `PLATESSHELLS." #id "` |",
#include "udf_list.h"
#undef UDF
    "| `PLATESSHELLS.VERSION` |",
};

static int format_example(char *line, size_t capacity, const char *name, const XLOPER12 *value, int columns) {
    if (value == NULL) { return 0; }
    if (columns == 0) {
        if (value->xltype != xltypeErr || value->val.err != xlerrNum) { return 0; }
        return snprintf(line, capacity, "%s: #NUM!", name) > 0;
    }
    if (value->xltype != xltypeMulti || value->val.array.rows != 1
        || value->val.array.columns != columns || value->val.array.lparray == NULL) { return 0; }
    int used = snprintf(line, capacity, "%s:", name);
    for (int i = 0; i < columns; ++i) {
        const XLOPER12 *cell = &value->val.array.lparray[i];
        if (cell->xltype != xltypeNum || used < 0 || (size_t)used >= capacity) { return 0; }
        int added = snprintf(line + used, capacity - (size_t)used, " %.12g", cell->val.num);
        if (added < 0 || (size_t)added >= capacity - (size_t)used) { return 0; }
        used += added;
    }
    return 1;
}

static int examples(HMODULE module, char lines[4][256]) {
    DocsRound circular = NULL; DocsDome dome = NULL; DocsNavier navier = NULL;
    FARPROC address = GetProcAddress(module, "xll_circular_uniform");
    memcpy((void *)&circular, (const void *)&address, sizeof(circular));
    address = GetProcAddress(module, "xll_spherical_dome_weight");
    memcpy((void *)&dome, (const void *)&address, sizeof(dome));
    address = GetProcAddress(module, "xll_navier_uniform");
    memcpy((void *)&navier, (const void *)&address, sizeof(navier));
    if (circular == NULL || dome == NULL || navier == NULL) { return 0; }
    XLOPER12 sizes[] = {{.xltype = xltypeNum, .val.num = 2}, {.xltype = xltypeNum, .val.num = 3}};
    XLOPER12 points[] = {{.xltype = xltypeNum, .val.num = 1}, {.xltype = xltypeNum, .val.num = 1.5}};
    XLOPER12 size = {.xltype = xltypeMulti, .val.array = {sizes, 1, 2}};
    XLOPER12 at = {.xltype = xltypeMulti, .val.array = {points, 1, 2}};
    return format_example(lines[0], 256, "circular", circular(2e11, 0.02, 0.3, 1, 1, 1e4, 0), 5)
        && format_example(lines[1], 256, "navier", navier(2e11, 0.02, 0.3, &size, 1000, &at, 5), 4)
        && format_example(lines[2], 256, "dome", dome(1000, 10, 0.5), 2)
        && format_example(lines[3], 256, "invalid thickness", circular(2e11, 0, 0.3, 1, 1, 1e4, 0), 0);
}

static int compare_example(FILE *file, char lines[4][256], size_t *line_number) {
    char line[512] = {0};
    for (size_t i = 0; i < 5; ++i) {
        const char *expected = i == 4 ? "```" : lines[i];
        ++*line_number;
        if (fgets(line, sizeof(line), file) == NULL) { (void)strcpy(line, "<end of file>"); }
        line[strcspn(line, "\r\n")] = '\0';
        if (strcmp(line, expected) != 0) {
            (void)fprintf(stderr, "docs/excel-xll.md:%llu: expected [%s], found [%s]\n", (unsigned long long)*line_number, expected, line);
            return 0;
        }
    }
    return 1;
}

static int read_document(FILE *file, char lines[4][256]) {
    const char marker[] = "<!-- expected output of the XLL harness example -->";
    unsigned found[sizeof(doc_names) / sizeof(doc_names[0])] = {0};
    char line[2048] = {0}; size_t line_number = 0; int marked = 0; int blocks = 0;
    while (fgets(line, sizeof(line), file) != NULL) {
        ++line_number; line[strcspn(line, "\r\n")] = '\0';
        for (size_t i = 0; i < sizeof(doc_names) / sizeof(doc_names[0]); ++i) {
            if (strncmp(line, doc_names[i], strlen(doc_names[i])) == 0) { ++found[i]; }
        }
        if (strcmp(line, marker) == 0) { marked = 1; continue; }
        if (!marked || line[0] == '\0') { continue; }
        if (strcmp(line, "```text") != 0 || !compare_example(file, lines, &line_number)) { return 0; }
        ++blocks; marked = 0;
    }
    if (ferror(file) || marked || blocks != 1) {
        (void)fprintf(stderr, "docs/excel-xll.md: expected one marked text block, found %d\n", blocks);
        return 0;
    }
    int ok = 1;
    for (size_t i = 0; i < sizeof(doc_names) / sizeof(doc_names[0]); ++i) {
        if (found[i] != 1) {
            (void)fprintf(stderr, "docs/excel-xll.md: expected one function row %s, found %u\n", doc_names[i], found[i]); ok = 0;
        }
    }
    return ok;
}

/* Given the guide, exported UDF results and registered names must match it. */
int check_docs(HMODULE module) {
    char lines[4][256] = {{0}};
    if (!examples(module, lines)) { (void)fprintf(stderr, "XLL document example call failed\n"); return 0; }
    for (size_t i = 0; i < 4; ++i) { (void)puts(lines[i]); }
    FILE *file = fopen("docs/excel-xll.md", "r");
    if (file == NULL) { (void)fprintf(stderr, "missing docs/excel-xll.md\n"); return 0; }
    int ok = read_document(file, lines);
    if (fclose(file) != 0) { return 0; }
    return ok;
}
