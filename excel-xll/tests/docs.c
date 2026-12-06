/* Given the XLL exports, keep the guide's function table and example observable. */
#include "xll_abi.h"
#include "docs.h"
#include <minwindef.h>
#include <libloaderapi.h>
#include <stdio.h>
#include <string.h>

typedef XLOPER12 *(WINAPI *DocScalar)(XLOPER12 *);
typedef XLOPER12 *(WINAPI *DocPair)(XLOPER12 *, XLOPER12 *);
typedef XLOPER12 *(WINAPI *DocCode)(XLOPER12 *, double);
static int doc_number(char *line, size_t size, const char *name, const XLOPER12 *value) {
    if (value == NULL || value->xltype != xltypeNum) {
        fprintf(stderr, "XLL document: %s did not return a number\n", name); return 0;
    }
    int count = snprintf(line, size, "%s = %.12g\n", name, value->val.num);
    return count >= 0 && (size_t)count < size;
}
typedef struct { char text[4][128]; } DocLines;
static int doc_example(HMODULE dll, DocLines *lines) {
    DocScalar mean; LOAD_PROC(mean, dll, "xll_mean");
    DocScalar median; LOAD_PROC(median, dll, "xll_median");
    DocPair pearson; LOAD_PROC(pearson, dll, "xll_pearson");
    DocCode variance; LOAD_PROC(variance, dll, "xll_variance");
    if (mean == NULL || median == NULL || pearson == NULL || variance == NULL) { return 0; }
    /* Caller examples, not reference fixtures: equal spacing and two swapped pairs. */
    XLOPER12 xcells[5]; XLOPER12 ycells[5];
    const double y[] = {2, 1, 4, 3, 5};
    for (size_t i = 0; i < 5; ++i) {
        xcells[i].xltype = xltypeNum; xcells[i].val.num = (double)(i + 1);
        ycells[i].xltype = xltypeNum; ycells[i].val.num = y[i];
    }
    XLOPER12 x = {.val.array = {xcells, 1, 5}, .xltype = xltypeMulti};
    XLOPER12 other = {.val.array = {ycells, 1, 5}, .xltype = xltypeMulti};
    if (!doc_number(lines->text[0], 128, "STATS.MEAN", mean(&x)) ||
        !doc_number(lines->text[1], 128, "STATS.MEDIAN", median(&x)) ||
        !doc_number(lines->text[2], 128, "STATS.PEARSON", pearson(&x, &other))) { return 0; }
    const XLOPER12 *bad = variance(&x, 2);
    if (bad == NULL || bad->xltype != xltypeErr || bad->val.err != xlerrNum) { return 0; }
    (void)snprintf(lines->text[3], 128, "STATS.VARIANCE(data,2) = #NUM!\n");
    for (size_t i = 0; i < 4; ++i) { fputs(lines->text[i], stdout); }
    return 1;
}
static int doc_read_line(FILE *file, char *line, size_t size) {
    if (fgets(line, (int)size, file) == NULL) { return 0; }
    size_t len = strlen(line);
    if (len >= 2 && line[len - 2] == '\r' && line[len - 1] == '\n') {
        line[len - 2] = '\n'; line[len - 1] = '\0';
    }
    return 1;
}
static unsigned doc_compare(FILE *file, const DocLines *expected, unsigned *line_number) {
    char line[2048];
    if (!doc_read_line(file, line, sizeof line) || strcmp(line, "```text\n") != 0) {
        fprintf(stderr, "XLL document line %u: expected text block\n", *line_number + 1); return 1;
    }
    ++*line_number;
    for (size_t i = 0; i < 4; ++i) {
        ++*line_number;
        int read = doc_read_line(file, line, sizeof line);
        if (!read || strcmp(line, expected->text[i]) != 0) {
            fprintf(stderr, "XLL document line %u: expected %sfound %s", *line_number, expected->text[i], read ? line : "<end of file>\n");
            return 1;
        }
    }
    ++*line_number;
    if (!doc_read_line(file, line, sizeof line) || strcmp(line, "```\n") != 0) {
        fprintf(stderr, "XLL document line %u: expected end of text block\n", *line_number); return 1;
    }
    return 0;
}
static unsigned doc_names(FILE *file) {
    static const char *const names[] = {
#define UDF(name, id, shape, help) "| `STATS." #id "` |",
#include "udf_list.h"
#undef UDF
    };
    unsigned found[sizeof names / sizeof names[0]] = {0};
    char line[2048];
    if (fseek(file, 0, SEEK_SET) != 0) { return 1; }
    while (doc_read_line(file, line, sizeof line)) {
        for (size_t i = 0; i < sizeof names / sizeof names[0]; ++i) {
            if (strncmp(line, names[i], strlen(names[i])) == 0) { ++found[i]; }
        }
    }
    for (size_t i = 0; i < sizeof names / sizeof names[0]; ++i) {
        if (found[i] != 1) {
            fprintf(stderr, "XLL document: expected one function row for %s; found %u\n", names[i], found[i]); return 1;
        }
    }
    return 0;
}
unsigned check_docs(HMODULE dll) {
    DocLines expected;
    if (!doc_example(dll, &expected)) { fprintf(stderr, "XLL document: example call failed\n"); return 1; }
    FILE *file = fopen("docs/excel-xll.md", "r");
    if (file == NULL) { fprintf(stderr, "XLL document: cannot open docs/excel-xll.md\n"); return 1; }
    char line[2048]; unsigned number = 0; unsigned failures_found = 1;
    while (doc_read_line(file, line, sizeof line)) {
        ++number;
        if (strcmp(line, "<!-- expected output of the XLL harness example -->\n") == 0) {
            failures_found = doc_compare(file, &expected, &number); break;
        }
    }
    if (feof(file)) { fprintf(stderr, "XLL document: example marker missing\n"); }
    failures_found += doc_names(file);
    if (ferror(file)) { ++failures_found; }
    (void)fclose(file); return failures_found;
}
