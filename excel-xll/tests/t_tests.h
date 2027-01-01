/* Given generated t-test rows, when worksheet exports run, then every result field
 * matches the oracle within its declared tolerance. Summary counts and options are checked. */
#ifndef RICEMATH_XLL_T_TESTS_H
#define RICEMATH_XLL_T_TESTS_H
static const char *const t_names[] = {
    "t_test_one_sample", "t_test_two_sample", "t_test_paired",
    "t_test_one_sample_from_summary", "t_test_two_sample_from_summary"
};
static XLOPER12 *t_invoke(HMODULE dll, size_t kind, double *x, size_t nx, double *y, size_t ny, double mu, double mode, double level) {
    XLOPER12 cx[4096]; XLOPER12 cy[4096];
    XLOPER12 rx = stats_range(cx, x, nx, nx); XLOPER12 ry = stats_range(cy, y, ny, ny);
    char name[96]; (void)snprintf(name, sizeof name, "xll_%s", t_names[kind]);
#define T_INVOKE(params, ...) { typedef XLOPER12 *(WINAPI *Fn)params; Fn fn; LOAD_PROC(fn, dll, name); return fn == NULL ? NULL : fn(__VA_ARGS__); }
    switch (kind) {
    case 0: T_INVOKE((XLOPER12 *, double, double), &rx, mu, level);
    case 1: T_INVOKE((XLOPER12 *, XLOPER12 *, double, double), &rx, &ry, mode, level);
    case 2: T_INVOKE((XLOPER12 *, XLOPER12 *, double), &rx, &ry, level);
    case 3: T_INVOKE((double, double, double, double, double), x[0], x[1], x[2], mu, level);
    case 4: T_INVOKE((double, double, double, double, double, double, double, double), x[0], x[1], x[2], y[0], y[1], y[2], mode, level);
    default: return NULL;
    }
#undef T_INVOKE
}
static int t_matches(const XLOPER12 *out, char **f) {
    if (out == NULL || out->xltype != xltypeMulti || out->val.array.rows != 1 || out->val.array.columns != 9) { return 0; }
    double scale = fabs(strtod(f[11], NULL)) + fabs(strtod(f[14], NULL) - strtod(f[13], NULL)) / 2;
    for (size_t i = 0; i < 9; ++i) {
        double want = strtod(f[i + 6], NULL); const XLOPER12 *cell = &out->val.array.lparray[i];
        double tol = 1e-10 * scale;
        if (i < 2) { tol = 1e-12; }
        else if (i < 5) { tol = 1e-10 * fabs(want); }
        if (cell->xltype != xltypeNum || !(fabs(cell->val.num - want) <= tol)) { return 0; }
    }
    return 1;
}
static void t_replay(HMODULE dll) {
    FILE *file = fopen("tests/data/t_tests.tsv", "r");
    if (file == NULL) { stats_check(0, "t-test replay file"); return; }
    char line[65536]; unsigned counts[5] = {0};
    while (fgets(line, sizeof line, file) != NULL) {
        if (line[0] == '#') { continue; }
        char *f[15]; size_t nf = 0; char *part = strtok(line, "\t\r\n");
        while (part != NULL && nf < 15) { f[nf++] = part; part = strtok(NULL, "\t\r\n"); }
        if (nf != 15) { continue; }
        for (size_t kind = 0; kind < 5; ++kind) {
            if (strcmp(f[0], t_names[kind]) != 0) { continue; }
            double x[4096] = {0}; double y[4096] = {0};
            size_t nx = stats_list(f[1], x); size_t ny = stats_list(f[2], y);
            double mu = strtod(f[3], NULL); double mode = strcmp(f[4], "pooled") == 0 ? 0 : 1;
            double level = strtod(f[5], NULL);
            stats_check(t_matches(t_invoke(dll, kind, x, nx, y, ny, mu, mode, level), f), t_names[kind]);
            const XLOPER12 *bad = t_invoke(dll, kind, x, nx, y, ny, mu, mode, 1);
            stats_check(bad != NULL && bad->xltype == xltypeErr && bad->val.err == xlerrNum, "t-test invalid confidence");
            ++counts[kind];
        }
    }
    (void)fclose(file);
    for (size_t i = 0; i < 5; ++i) { stats_check(counts[i] > 0, t_names[i]); }
    printf("XLL t-test replay: %u rows\n", counts[0] + counts[1] + counts[2] + counts[3] + counts[4]);
}
static void t_edges(HMODULE dll) {
    double x[] = {0, 1, 3}; double y[] = {1, 2, 4};
    for (size_t kind = 0; kind < 5; ++kind) {
        double saved = x[2]; if (kind >= 3) { x[2] = 2.5; }
        const XLOPER12 *out = t_invoke(dll, kind, x, kind >= 3 ? 3 : 0, y, 3, 0, 1, 0.95);
        stats_check(out != NULL && out->xltype == xltypeErr && out->val.err == xlerrNum, "t-test empty sample or fractional count");
        x[2] = saved;
    }
    for (size_t kind = 1; kind <= 4; kind += 3) {
        const XLOPER12 *out = t_invoke(dll, kind, x, 3, y, 3, 0, 0.5, 0.95);
        stats_check(out != NULL && out->xltype == xltypeErr && out->val.err == xlerrNum, "t-test fractional variances option");
    }
    const double invalid_counts[] = {-1, NAN, INFINITY, 9007199254740992};
    for (size_t i = 0; i < sizeof invalid_counts / sizeof invalid_counts[0]; ++i) {
        x[2] = invalid_counts[i];
        const XLOPER12 *out = t_invoke(dll, 3, x, 3, y, 3, 0, 1, 0.95);
        stats_check(out != NULL && out->xltype == xltypeErr && out->val.err == xlerrNum, "t-test invalid summary count");
        x[2] = 3; y[2] = invalid_counts[i];
        out = t_invoke(dll, 4, x, 3, y, 3, 0, 1, 0.95);
        stats_check(out != NULL && out->xltype == xltypeErr && out->val.err == xlerrNum, "t-test invalid second summary count");
    }
    x[2] = 4194305;
    const XLOPER12 *large = t_invoke(dll, 3, x, 3, y, 3, 0, 1, 0.95);
    stats_check(large != NULL && large->xltype == xltypeMulti, "summary count above cell allocation limit");
    typedef XLOPER12 *(WINAPI *VersionFn)(void); VersionFn version;
    LOAD_PROC(version, dll, "xll_version");
    stats_check(version != NULL && same_text(version(), rm_stats_version()), "version text equals C version");
}
#endif
