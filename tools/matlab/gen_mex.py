"""Write the MATLAB/Octave gateway table and wrappers from the C header.

Usage: python3 -I tools/matlab/gen_mex.py [--check | --list | --list-skipped]
Without a flag it writes matlab/generated/. --check regenerates in memory and fails with a diff.
Slice inputs are vectors; workspace buffers are allocated inside the gateway.
"""

import argparse
import difflib
import re
import sys
import textwrap
from pathlib import Path
from typing import Any

Entry = dict[str, Any]
ROOT = Path(__file__).resolve().parents[2]
HEADER = ROOT / "capi" / "include" / "ricemath_descriptive_stats.h"
OUT = ROOT / "matlab" / "generated"
STATS = OUT / "+ricemath" / "+stats"
FUNC = re.compile(r"^int32_t rm_stats_(\w+)\((.*?)\); /\* (.*?) \*/$")
STRUCT = re.compile(r"^typedef struct (\w+) \{ (.*?) \} \w+;")
PARAM = re.compile(r"^(const )?([\w ]+?)\s*(\*?)(\w+)$")
INTS = ("int32_t", "uint32_t", "int64_t", "uint64_t", "size_t")
FN = (
    "int32_t (*rmx_fn)(int single, const uint64_t *table, "
    "const double *s, const mxArray *v, double *o,"
)
TYPEDEFS = f"""typedef {FN}
                          RmStatsErrorDetail *d);
typedef size_t (*rmx_len)(const mxArray *v, const double *s);
typedef struct rmx_entry {{
    const char *name;
    rmx_fn fn;
    int has_table;
    size_t nscalar;
    const char *kinds;
    size_t nout;
    size_t nvector;
    int vector_out;
    rmx_len outlen;
}} rmx_entry;
"""

# Functions with caller output buffers. The gateway allocates the buffers and returns one flat
# column: vectors are the cells of the call, scalars follow; "len" is the C length of that column,
# "fields" the result fields (a star marks a group of values), "call" the C call arguments.
SPECIAL: dict[str, Entry] = {
    "histogram_counts": {
        "vectors": ["data", "edges"],
        "scalars": [],
        "fields": ["counts*", "inside"],
        "len": "rmx_bins(edges_len) + 1",
        "decl": ["size_t *counts = rmx_alloc(bins, sizeof *counts);", "size_t inside = 0;"],
        "call": "data, data_len, edges, edges_len, counts, bins, &inside",
        "out": ["o[i] = (double)counts[i];", "o[bins] = (double)inside;"],
        "free": ["counts"],
    },
    "histogram_density": {
        "vectors": ["data", "edges"],
        "scalars": [],
        "fields": [],
        "len": "rmx_bins(edges_len)",
        "decl": [
            "size_t *counts = rmx_alloc(bins, sizeof *counts);",
            "{real} *density = rmx_alloc(bins, sizeof *density);",
        ],
        "call": "data, data_len, edges, edges_len, counts, bins, density, bins",
        "out": ["o[i] = {cast}density[i];"],
        "free": ["counts", "density"],
    },
    "histogram_equal_counts": {
        "vectors": ["data"],
        "scalars": [("lo", "double"), ("hi", "double"), ("bins", "size_t")],
        "fields": ["counts*", "inside"],
        "len": "rmx_count(s[2]) + 1",
        "decl": ["size_t *counts = rmx_alloc(bins, sizeof *counts);", "size_t inside = 0;"],
        "call": "data, data_len, ({real})s[0], ({real})s[1], bins, counts, bins, &inside",
        "out": ["o[i] = (double)counts[i];", "o[bins] = (double)inside;"],
        "free": ["counts"],
    },
    "histogram_equal_density": {
        "vectors": ["data"],
        "scalars": [("lo", "double"), ("hi", "double"), ("bins", "size_t")],
        "fields": [],
        "len": "rmx_count(s[2])",
        "decl": [
            "size_t *counts = rmx_alloc(bins, sizeof *counts);",
            "{real} *density = rmx_alloc(bins, sizeof *density);",
        ],
        "call": "data, data_len, ({real})s[0], ({real})s[1], bins, counts, bins, density, bins",
        "out": ["o[i] = {cast}density[i];"],
        "free": ["counts", "density"],
    },
    "histogram_weighted": {
        "vectors": ["data", "weights", "edges"],
        "scalars": [],
        "fields": ["sums*", "total"],
        "len": "rmx_bins(edges_len) + 1",
        "decl": ["{real} *sums = rmx_alloc(bins, sizeof *sums);", "{real} total = 0;"],
        "call": "data, data_len, weights, weights_len, edges, edges_len, sums, bins, &total",
        "out": ["o[i] = {cast}sums[i];", "o[bins] = {cast}total;"],
        "free": ["sums"],
    },
    "histogram_weighted_density": {
        "vectors": ["data", "weights", "edges"],
        "scalars": [],
        "fields": [],
        "len": "rmx_bins(edges_len)",
        "decl": ["{real} *density = rmx_alloc(bins, sizeof *density);"],
        "call": "data, data_len, weights, weights_len, edges, edges_len, density, bins",
        "out": ["o[i] = {cast}density[i];"],
        "free": ["density"],
    },
    "poly_fit": {
        "vectors": ["x", "y"],
        "scalars": [("degree", "size_t"), ("center", "double")],
        "fields": ["coef*", "se*", "r_squared", "residual_sd", "df"],
        "len": "2 * (rmx_count(s[0]) + 1) + 3",
        "decl": [
            "const size_t p = rmx_count(s[0]) + 1;",
            "const size_t work_len = rm_stats_fit_work_len(x_len, p);",
            "{real} *work = rmx_alloc(work_len, sizeof *work);",
            "{real} *coef = rmx_alloc(p, sizeof *coef);",
            "{real} *se = rmx_alloc(p, sizeof *se);",
            "{fit} fit = {{0}};",
        ],
        "call": "x, x_len, y, y_len, p - 1, ({real})s[1], work, work_len, coef, p, se, p, &fit",
        "out": ["o[i] = {cast}coef[i];", "o[p + i] = {cast}se[i];"],
        "tail": [
            "o[2 * p] = {cast}fit.r_squared;",
            "o[2 * p + 1] = {cast}fit.residual_sd;",
            "o[2 * p + 2] = {cast}fit.df;",
        ],
        "loop": "p",
        "free": ["work", "coef", "se"],
    },
    "multi_fit": {
        "vectors": ["design", "y"],
        "scalars": [("columns", "size_t")],
        "fields": ["coef*", "se*", "r_squared", "residual_sd", "df"],
        "len": "2 * rmx_count(s[0]) + 3",
        "decl": [
            "const size_t p = rmx_count(s[0]);",
            "const size_t work_len = rm_stats_fit_work_len(y_len, p);",
            "{real} *work = rmx_alloc(work_len, sizeof *work);",
            "{real} *coef = rmx_alloc(p, sizeof *coef);",
            "{real} *se = rmx_alloc(p, sizeof *se);",
            "{fit} fit = {{0}};",
        ],
        "call": "design, design_len, p, y, y_len, work, work_len, coef, p, se, p, &fit",
        "out": ["o[i] = {cast}coef[i];", "o[p + i] = {cast}se[i];"],
        "tail": [
            "o[2 * p] = {cast}fit.r_squared;",
            "o[2 * p + 1] = {cast}fit.residual_sd;",
            "o[2 * p + 2] = {cast}fit.df;",
        ],
        "loop": "p",
        "free": ["work", "coef", "se"],
    },
    "autocovariance_biased": {
        "vectors": ["data"],
        "scalars": [("max_lag", "size_t")],
        "fields": [],
        "len": "rmx_count(s[0]) + 1",
        "decl": [
            "const size_t p = rmx_count(s[0]) + 1;",
            "{real} *res = rmx_alloc(p, sizeof *res);",
        ],
        "call": "data, data_len, p - 1, res, p",
        "out": ["o[i] = {cast}res[i];"],
        "loop": "p",
        "free": ["res"],
    },
    "autocovariance_unbiased": {
        "vectors": ["data"],
        "scalars": [("max_lag", "size_t")],
        "fields": [],
        "len": "rmx_count(s[0]) + 1",
        "decl": [
            "const size_t p = rmx_count(s[0]) + 1;",
            "{real} *res = rmx_alloc(p, sizeof *res);",
        ],
        "call": "data, data_len, p - 1, res, p",
        "out": ["o[i] = {cast}res[i];"],
        "loop": "p",
        "free": ["res"],
    },
    "autocorrelation_biased": {
        "vectors": ["data"],
        "scalars": [("max_lag", "size_t")],
        "fields": [],
        "len": "rmx_count(s[0]) + 1",
        "decl": [
            "const size_t p = rmx_count(s[0]) + 1;",
            "{real} *res = rmx_alloc(p, sizeof *res);",
        ],
        "call": "data, data_len, p - 1, res, p",
        "out": ["o[i] = {cast}res[i];"],
        "loop": "p",
        "free": ["res"],
    },
    "autocorrelation_unbiased": {
        "vectors": ["data"],
        "scalars": [("max_lag", "size_t")],
        "fields": [],
        "len": "rmx_count(s[0]) + 1",
        "decl": [
            "const size_t p = rmx_count(s[0]) + 1;",
            "{real} *res = rmx_alloc(p, sizeof *res);",
        ],
        "call": "data, data_len, p - 1, res, p",
        "out": ["o[i] = {cast}res[i];"],
        "loop": "p",
        "free": ["res"],
    },
    "theil_sen": {
        "vectors": ["x", "y"],
        "scalars": [("level", "double")],
        "fields": ["slope", "intercept", "slope_lower", "slope_upper"],
        "len": "4",
        "decl": [
            "const size_t work_len = rm_stats_theil_sen_work_len(x_len);",
            "{real} *work = rmx_alloc(work_len, sizeof *work);",
            "{theil} fit = {{0}};",
        ],
        "call": "x, x_len, y, y_len, ({real})s[0], work, work_len, &fit",
        "out": [],
        "tail": [
            "o[0] = {cast}fit.slope;",
            "o[1] = {cast}fit.intercept;",
            "o[2] = {cast}fit.slope_lower;",
            "o[3] = {cast}fit.slope_upper;",
        ],
        "loop": "0",
        "free": ["work"],
    },
    "kolmogorov_exact_sf": {
        "vectors": [],
        "scalars": [("n", "size_t"), ("d", "double")],
        "fields": [],
        "len": "1",
        "decl": [
            "const size_t work_len = rm_stats_ks_one_sample_work_len(rmx_count(s[0]));",
            "{real} *work = rmx_alloc(work_len, sizeof *work);",
            "{real} r = 0;",
        ],
        "call": "rmx_count(s[0]), ({real})s[1], work, work_len, &r",
        "out": [],
        "tail": ["o[0] = {cast}r;"],
        "loop": "0",
        "free": ["work"],
    },
    "anderson_darling_k_sample": {
        "vectors": ["data", "sizes"],
        "scalars": [],
        "fields": ["statistic", "mean", "variance", "p_value"],
        "len": "4",
        "decl": [
            "size_t *cuts = rmx_sizes_{t}(sizes, sizes_len);",
            "const size_t work_len = rmx_product(2, data_len);",
            "{real} *work = rmx_alloc(work_len, sizeof *work);",
            "RmStatsAdK{sfx} r = {{0}};",
        ],
        "call": "data, data_len, cuts, sizes_len, work, work_len, &r",
        "out": [],
        "tail": [
            "o[0] = {cast}r.statistic;",
            "o[1] = {cast}r.mean;",
            "o[2] = {cast}r.variance;",
            "o[3] = {cast}r.p_value;",
        ],
        "loop": "0",
        "free": ["work", "cuts"],
    },
    "kaplan_meier": {
        "vectors": ["values", "detected"],
        "scalars": [("censoring", "int32_t")],
        "fields": ["values*", "cdf*", "variance*", "steps", "below_first", "below_first_variance"],
        "len": "3 * values_len + 3",
        "decl": [
            "const size_t n = values_len;",
            "uint8_t *flags = rmx_flags_{t}(detected, detected_len, n);",
            "size_t *order = rmx_alloc(n, sizeof *order);",
            "{real} *ov = rmx_alloc(n, sizeof *ov);",
            "{real} *oc = rmx_alloc(n, sizeof *oc);",
            "{real} *ow = rmx_alloc(n, sizeof *ow);",
            "RmStatsKaplanMeier{sfx} r = {{0}};",
        ],
        "call": "values, n, flags, (int32_t)s[0], order, n, ov, oc, ow, n, &r",
        "out": ["o[i] = {cast}ov[i];", "o[n + i] = {cast}oc[i];", "o[2 * n + i] = {cast}ow[i];"],
        "tail": [
            "o[3 * n] = (double)r.steps;",
            "o[3 * n + 1] = {cast}r.below_first;",
            "o[3 * n + 2] = {cast}r.below_first_variance;",
        ],
        "loop": "n",
        "free": ["flags", "order", "ov", "oc", "ow"],
    },
    "kaplan_meier_at": {
        "vectors": ["steps_values", "steps_cdf"],
        "scalars": [("t", "double"), ("below_first", "double")],
        "fields": [],
        "len": "1",
        "decl": [
            "const size_t steps_len = rmx_same(steps_values_len, steps_cdf_len);",
            "{real} r = 0;",
        ],
        "call": "({real})s[0], steps_values, steps_cdf, steps_len, ({real})s[1], &r",
        "out": [],
        "tail": ["o[0] = {cast}r;"],
        "loop": "0",
        "free": [],
    },
    "kaplan_meier_quantile": {
        "vectors": ["steps_values", "steps_cdf"],
        "scalars": [("p", "double"), ("below_first", "double")],
        "fields": [],
        "len": "1",
        "decl": [
            "const size_t steps_len = rmx_same(steps_values_len, steps_cdf_len);",
            "{real} r = 0;",
        ],
        "call": "({real})s[0], steps_values, steps_cdf, steps_len, ({real})s[1], &r",
        "out": [],
        "tail": ["o[0] = {cast}r;"],
        "loop": "0",
        "free": [],
    },
    "kaplan_meier_mean": {
        "vectors": ["values", "detected"],
        "scalars": [("censoring", "int32_t")],
        "fields": ["mean", "variance", "restricted"],
        "len": "3",
        "decl": [
            "uint8_t *flags = rmx_flags_{t}(detected, detected_len, values_len);",
            "size_t *order = rmx_alloc(values_len, sizeof *order);",
            "RmStatsKaplanMeierMean{sfx} r = {{0}};",
        ],
        "call": "values, values_len, flags, (int32_t)s[0], order, values_len, &r",
        "out": [],
        "tail": [
            "o[0] = {cast}r.mean;",
            "o[1] = {cast}r.variance;",
            "o[2] = (double)r.restricted;",
        ],
        "loop": "0",
        "free": ["flags", "order"],
    },
    "logrank_test": {
        "vectors": ["x", "x_detected", "y", "y_detected"],
        "scalars": [("censoring", "int32_t"), ("weight", "int32_t"), ("alternative", "int32_t")],
        "fields": ["score", "variance", "statistic", "p_value"],
        "len": "4",
        "decl": [
            "uint8_t *xf = rmx_flags_{t}(x_detected, x_detected_len, x_len);",
            "uint8_t *yf = rmx_flags_{t}(y_detected, y_detected_len, y_len);",
            "const size_t order_len = rmx_product(1, x_len + y_len);",
            "size_t *order = rmx_alloc(order_len, sizeof *order);",
            "RmStatsLogrank{sfx} r = {{0}};",
        ],
        "call": (
            "x, x_len, xf, y, y_len, yf, (int32_t)s[0], (int32_t)s[1], (int32_t)s[2], "
            "order, order_len, &r"
        ),
        "out": [],
        "tail": [
            "o[0] = {cast}r.score;",
            "o[1] = {cast}r.variance;",
            "o[2] = {cast}r.statistic;",
            "o[3] = {cast}r.p_value;",
        ],
        "loop": "0",
        "free": ["xf", "yf", "order"],
    },
    "generalized_kendall": {
        "vectors": ["x", "x_detected", "y", "y_detected"],
        "scalars": [
            ("x_censoring", "int32_t"),
            ("y_censoring", "int32_t"),
            ("alternative", "int32_t"),
        ],
        "fields": ["tau", "score", "variance", "statistic", "p_value"],
        "len": "5",
        "decl": [
            "uint8_t *xf = rmx_flags_{t}(x_detected, x_detected_len, x_len);",
            "uint8_t *yf = rmx_flags_{t}(y_detected, y_detected_len, y_len);",
            "RmStatsCensoredKendall{sfx} r = {{0}};",
        ],
        "call": "x, x_len, xf, (int32_t)s[0], y, y_len, yf, (int32_t)s[1], (int32_t)s[2], &r",
        "out": [],
        "tail": [
            "o[0] = {cast}r.tau;",
            "o[1] = {cast}r.score;",
            "o[2] = {cast}r.variance;",
            "o[3] = {cast}r.statistic;",
            "o[4] = {cast}r.p_value;",
        ],
        "loop": "0",
        "free": ["xf", "yf"],
    },
}


WIDE_FIELDS: set[tuple[str, str]] = set()


def read_header() -> tuple[dict[str, Entry], dict[str, list[str]]]:
    """Read the functions and the struct fields of the C header."""
    funcs: dict[str, Entry] = {}
    structs: dict[str, list[str]] = {}
    for line in HEADER.read_text().splitlines():
        if m := STRUCT.match(line):
            structs[m[1]] = [f.strip().split()[-1] for f in m[2].split(";") if f.strip()]
            for f in m[2].split(";"):
                if f.strip() and f.strip().split()[0] in ("uint64_t", "int64_t", "size_t"):
                    WIDE_FIELDS.add((m[1], f.strip().split()[-1]))
        if (m := FUNC.match(line)) and m[1] not in ("error_kind", "error_kind_name", "version"):
            params = [PARAM.match(raw.strip()) for raw in m[2].split(",")]
            ok = all(params)
            funcs[m[1]] = {
                "name": m[1],
                "doc": m[3],
                "params": [
                    {"type": p[2].strip(), "ptr": bool(p[3]), "name": p[4]} for p in params if p
                ]
                if ok
                else None,
            }
    return funcs, structs


def batch_fields(result: str, fields: list[str]) -> list[str]:
    """Return result assignments with explicit casts for integer members."""
    tail = []
    for i, field in enumerate(fields):
        cast = (
            "(double)" if (result, field) in WIDE_FIELDS or field.startswith("has_") else "{cast}"
        )
        tail.append(f"o[{i}] = {cast}r.{field};")
    return tail


def batch_entries() -> dict[str, Entry]:
    """Shapes of grouped samples, count tables and adjusted probability outputs."""
    _, structs = read_header()
    entries: dict[str, Entry] = {}

    def add(
        name: str,
        vectors: list[str],
        scalars: list[tuple[str, str]],
        result: str,
        call: str,
        **options: list[str] | dict[str, str],
    ) -> None:
        fields = structs.get(result, [])
        tail = batch_fields(result, fields)
        c_type = result if result == "{real}" else result + "{sfx}"
        entries[name] = {
            "vectors": vectors,
            "scalars": scalars,
            "fields": fields,
            "len": str(max(1, len(fields))),
            "decl": [*options.get("decl", []), c_type + " r = {{0}};"],
            "call": call + ", &r",
            "out": [],
            "tail": tail if fields else ["o[0] = {cast}r;"],
            "free": options.get("free", []),
            "integers": options.get("integers", {}),
        }

    for name, result in (
        ("anova_one_way", "RmStatsAnovaResult"),
        ("bartlett", "RmStatsBartlettResult"),
        ("kruskal_wallis", "RmStatsKruskalWallisResult"),
        ("levene", "RmStatsLeveneResult"),
        ("brown_forsythe", "RmStatsLeveneResult"),
    ):
        scalars = [("centre", "int32_t"), ("trim", "double")] if name == "levene" else []
        call = "values, values_len, sizes, sizes_len"
        decl, free = [], []
        if name == "levene":
            call += ", (int32_t)s[0], ({real})s[1]"
        if name == "kruskal_wallis":
            decl = [
                "const size_t scratch_len = rmx_product(2, values_len);",
                "{real} *scratch = rmx_alloc(scratch_len, sizeof *scratch);",
                "size_t *order = rmx_alloc(values_len, sizeof *order);",
            ]
            call += ", scratch, scratch_len, order, values_len"
            free = ["scratch", "order"]
        elif name in ("levene", "brown_forsythe"):
            decl = ["{real} *work = rmx_alloc(values_len, sizeof *work);"]
            call += ", work, values_len"
            free = ["work"]
        add(
            name,
            ["values", "sizes"],
            scalars,
            result,
            call,
            decl=decl,
            free=free,
            integers={"sizes": "size_t"},
        )
    for name, vectors, result in (
        ("anova_one_way_from_summary", ["n", "mean", "sd"], "RmStatsAnovaResult"),
        ("bartlett_from_summary", ["n", "variance"], "RmStatsBartlettResult"),
    ):
        checks = [f"(void)rmx_same(n_len, {v}_len);" for v in vectors[1:]]
        add(
            name,
            vectors,
            [],
            result,
            ", ".join(vectors) + ", n_len",
            decl=checks,
            integers={"n": "size_t"},
        )
    for name in ("chi_square_gof", "g_test_gof", "chi_square_gof_uniform"):
        uniform = name.endswith("uniform")
        vectors = ["observed"] if uniform else ["observed", "expected"]
        scalars = [] if uniform else [("estimated_parameters", "size_t")]
        call = "observed, observed_len" + (
            "" if uniform else ", expected, expected_len, rmx_count(s[0])"
        )
        add(name, vectors, scalars, "RmStatsCategorical", call, integers={"observed": "uint64_t"})
    for name in ("chi_square_independence", "g_test_independence", "cramers_v", "expected_counts"):
        scalars = [("rows", "size_t"), ("cols", "size_t")]
        call = "counts, rmx_count(s[0]), rmx_count(s[1])"
        if name == "chi_square_independence":
            scalars += [("yates", "int32_t")]
            call += ", (int32_t)s[2]"
        add(
            name,
            ["counts"],
            scalars,
            "{real}" if name in ("cramers_v", "expected_counts") else "RmStatsCategorical",
            call,
            decl=["(void)rmx_same(counts_len, rmx_product(rmx_count(s[0]), rmx_count(s[1])));"],
            integers={"counts": "uint64_t"},
        )
    add(
        "phi_coefficient",
        ["counts"],
        [],
        "{real}",
        "counts[0], counts[1], counts[2], counts[3]",
        decl=["(void)rmx_same(counts_len, 4);"],
        integers={"counts": "uint64_t"},
    )
    add(
        "mcnemar",
        ["counts"],
        [("exact", "int32_t")],
        "RmStatsTestResult",
        "counts[0], counts[1], (int32_t)s[0]",
        decl=["(void)rmx_same(counts_len, 2);"],
        integers={"counts": "uint64_t"},
    )
    add(
        "describe_sample",
        ["data"],
        [("confidence", "double")],
        "RmStatsSampleSummary",
        "data, data_len, ({real})s[0], work, data_len",
        decl=["{real} *work = rmx_alloc(data_len, sizeof *work);"],
        free=["work"],
    )
    sp = entries["expected_counts"]
    sp.update(
        len="rmx_product(rmx_count(s[0]), rmx_count(s[1]))",
        decl=[sp["decl"][0], "{real} *r = rmx_alloc(counts_len, sizeof *r);"],
        call="counts, rmx_count(s[0]), rmx_count(s[1]), r, counts_len",
        out=["o[i] = {cast}r[i];"],
        tail=[],
        loop="counts_len",
        free=["r"],
    )
    entries.update(adjustment_entries())
    return entries


def adjustment_entries() -> dict[str, Entry]:
    """Shapes and buffers of adjusted p-values and rejection flags."""
    entries: dict[str, Entry] = {}
    for name in ("p_adjust", "reject"):
        reject = name == "reject"
        scalars = (
            [("alpha", "double"), ("method", "int32_t")] if reject else [("method", "int32_t")]
        )
        entries[name] = {
            "vectors": ["p"],
            "scalars": scalars,
            "fields": ["flags*", "count"] if reject else [],
            "len": "p_len + 1" if reject else "p_len",
            "decl": [
                "size_t *work = rmx_alloc(p_len, sizeof *work);",
                ("uint8_t" if reject else "{real}") + " *r = rmx_alloc(p_len, sizeof *r);",
                *(["size_t count = 0;"] if reject else []),
            ],
            "call": "p, p_len, "
            + ("({real})s[0], (int32_t)s[1]" if reject else "(int32_t)s[0]")
            + ", r, p_len, work, p_len"
            + (", &count" if reject else ""),
            "out": ["o[i] = (double)r[i];" if reject else "o[i] = {cast}r[i];"],
            "tail": ["o[p_len] = (double)count;"] if reject else [],
            "loop": "p_len",
            "free": ["work", "r"],
        }
    return entries


BUFFERS = ("counts", "inside", "density", "sums", "work", "coef", "se")


def unbound_reason(params: list[Entry]) -> str:
    """Return why a parameter list cannot be bound, or an empty string."""
    if any(
        p["name"] in BUFFERS or (p["name"] == "out_len" and params[-2]["name"] != "out")
        for p in params
    ):
        return "caller output buffers"
    if any(p["ptr"] and p["type"] == "size_t" and p["name"] in ("sizes", "n") for p in params):
        return "group sizes array of size_t"
    return ""


def _special_entry(info: Entry) -> Entry:
    """Return the bound entry of a function with a hand-written shape."""
    sp = SPECIAL[info["name"]]
    return {
        "doc": info["doc"],
        "table": False,
        "special": sp,
        "fields": sp["fields"],
        "vectors": [{"name": n, "type": "double", "ptr": True} for n in sp["vectors"]],
        "scalars": [{"name": n, "type": t, "ptr": False} for n, t in sp["scalars"]],
        "vector_out": False,
    }


def _sort_inputs(entry: Entry, inputs: list[Any]) -> None:
    """Put each input parameter into the table, vector or scalar list of the entry."""
    for p in inputs:
        if p["ptr"] and p["name"] == "table" and p["type"] == "uint64_t":
            entry["table"] = True
        elif p["ptr"]:
            if p["name"] not in ("scratch", "order"):
                entry["vectors"].append(p)
        elif not p["name"].endswith("_len"):
            entry["scalars"].append(p)


def classify(info: Entry, structs: dict[str, list[str]]) -> tuple[Entry | None, str]:
    """Return (bound entry, "") or (None, reason)."""
    params = info["params"]
    if params is None:
        return None, "callback"
    if any(p["name"] == "state" for p in params):
        return None, "running state: see matlab/src/ricemath_streaming_mex.c"
    if info["name"] in SPECIAL:
        return _special_entry(info), ""
    if not params or params[-1]["name"] != "detail":
        return None, "no out argument"
    reason = unbound_reason(params)
    if reason:
        return None, reason
    entry = {"doc": info["doc"], "table": False, "scalars": [], "vectors": []}
    inputs = params[:-2] if params[-2]["name"] == "out" else params[:-1]
    _sort_inputs(entry, inputs)
    entry["fields"] = structs.get(params[-2]["type"], [])
    entry["vector_out"] = params[-2]["name"] != "out" or any(p["name"] == "out_len" for p in params)
    return entry, ""


def bound_and_skipped() -> tuple[list[Entry], list[tuple[str, str]]]:
    """Return the bound entries and the skipped (name, reason) pairs."""
    funcs, structs = read_header()
    SPECIAL.update(batch_entries())
    bound: list[Entry] = []
    skipped: list[tuple[str, str]] = []
    for name, info in funcs.items():
        # The number forms of this language come with their own task.
        base = name.removesuffix("_f32").removesuffix("_ratio").removesuffix("_i64")
        if base != name.removesuffix("_f32") and base in funcs:
            continue
        if name.endswith(("_ratio_f32", "_i64_f32")) and base in funcs:
            continue
        entry, why = (None, "") if name.endswith("_f32") else classify(info, structs)
        if entry is not None:
            bound.append({**entry, "name": name})
        elif why:
            skipped.append((name, why))
    return bound, skipped


def branch(e: Entry, funcs: dict[str, Entry], structs: dict[str, list[str]], sfx: str) -> list[str]:
    """C lines of the f32 or the f64 branch of one thunk."""
    if "special" in e:
        return special_branch(e, sfx)
    twin = funcs[e["name"] + sfx]["params"]
    sort = e["name"] == "sort_values"
    out = ("float" if sfx else "double") if sort else twin[-2]["type"]
    body, args, buffers = [], [], []
    real = "float" if sfx else "double"
    cast = "(double)" if sfx else ""
    for k, p in enumerate(e["vectors"]):
        n = p["name"]
        body += [
            f"const size_t {n}_len = mxGetNumberOfElements(mxGetCell(v, {k}));",
            f"{real} *{n} = rmx_load_{'f' if sfx else 'd'}(mxGetCell(v, {k}), {n}_len);",
        ]
        buffers.append(n)
    if any(p["name"] == "scratch" for p in twin):
        n = e["vectors"][0]["name"] + "_len"
        m = e["vectors"][-1]["name"] + "_len"
        need = {
            "spearman": f"rmx_product(3, {n})",
            "spearman_test": f"rmx_product(3, {n})",
            "kendall_tau_b_merge": f"rmx_product(3, {n})",
            "sn": f"rmx_product(2, {n})",
            "qn": f"rmx_product({n}, {n} == 0 ? 0 : {n} - 1) / 2",
            "hodges_lehmann": f"rmx_product({n}, {n} + 1) / 2",
            "hodges_lehmann_shift": f"rmx_product({n}, {m})",
            "ks_one_sample": f"rm_stats_ks_one_sample_work_len({n})",
            "ks_two_sample": f"rmx_product(1, {n} + 2 * {m} + 1)",
            "kuiper_two_sample": f"rmx_product(1, {n} + {m})",
            "mann_whitney": (
                f"fmax((double){n} + (double){m}, s[1] == 0.0 ? "
                f"(double)(rmx_product({n}, {m}) / 2 + 1) : 0.0)"
            ),
            "wilcoxon": (
                f"fmax((double){n}, s[2] == 0.0 ? "
                f"(double)(rmx_product({n}, {n} + 1) / 4 + 1) : 0.0)"
            ),
        }.get(e["name"], n)
        need = f"(size_t)({need})" if e["name"] in ("mann_whitney", "wilcoxon") else need
        body += [
            f"const size_t scratch_len = {need};",
            f"{real} *scratch = rmx_alloc(scratch_len, sizeof *scratch);",
        ]
        buffers.append("scratch")
    if e["name"] == "rank":
        body += [
            "const size_t order_len = data_len;",
            "const size_t out_len = data_len;",
            "size_t *order = rmx_alloc(order_len, sizeof *order);",
        ]
        buffers.append("order")
    for p in twin[:-1] if sort else twin[:-2]:
        n, t = p["name"], p["type"]
        if p in e["scalars"] or n in [q["name"] for q in e["scalars"]]:
            k = [q["name"] for q in e["scalars"]].index(n)
            args.append(f"s[{k}]" if t == "double" else f"({t})s[{k}]")
        else:
            args.append(n)
    names = structs.get(out, [])
    if not sort:
        if e["vector_out"]:
            body.append(f"{out} *r = rmx_alloc(data_len, sizeof *r);")
            buffers.append("r")
            args.append("r")
        else:
            body.append(f"{out} r = {{0}};")
            args.append("&r")
    body.append(f"code = rm_stats_{e['name']}{sfx}({', '.join([*args, 'd'])});")
    if e["vector_out"]:
        value = "data[i]" if sort else "r[i]"
        body += [
            "if (code == 0) {",
            "    for (size_t i = 0; i < data_len; i++) {",
            f"        o[i] = {cast}{value};",
            "    }",
            "}",
        ]
    else:
        body += [
            f"o[{i}] = {'(double)' if (out, f) in WIDE_FIELDS else cast}r.{f};"
            for i, f in enumerate(names)
        ] or [f"o[0] = {cast}r;"]
    body += [f"mxFree({n});" for n in buffers]
    return ["        " + line for line in body]


def special_branch(e: Entry, sfx: str) -> list[str]:
    """C lines of the f32 or the f64 branch of a function with caller output buffers."""
    sp = e["special"]
    real = "float" if sfx else "double"
    kinds = {
        "cast": "(double)" if sfx else "",
        "real": real,
        "fit": "RmStatsFitSummary" + ("F32" if sfx else ""),
        "theil": "RmStatsTheilSen" + ("F32" if sfx else ""),
        "sfx": "F32" if sfx else "",
        "t": "f" if sfx else "d",
    }
    body = []
    for k, n in enumerate(sp["vectors"]):
        integer = sp.get("integers", {}).get(n)
        load = {"uint64_t": "u", "size_t": "z"}.get(integer, "f" if sfx else "d")
        body += [
            f"const size_t {n}_len = mxGetNumberOfElements(mxGetCell(v, {k}));",
            f"{integer or real} *{n} = rmx_load_{load}(mxGetCell(v, {k}), {n}_len);",
        ]
    if "edges" in sp["vectors"]:
        body.append("const size_t bins = rmx_bins(edges_len);")
    elif sp["scalars"] and sp["scalars"][-1][0] == "bins":
        body.append("const size_t bins = rmx_count(s[2]);")
    body += [
        line.replace("{{", "\0")
        .replace("}}", "\1")
        .format(**kinds)
        .replace("\0", "{")
        .replace("\1", "}")
        for line in sp["decl"]
    ]
    body.append(f"code = rm_stats_{e['name']}{sfx}({sp['call'].format(**kinds)}, d);")
    loop = sp.get("loop", "bins")
    body += ["if (code == 0) {"]
    if sp["out"]:
        body += [f"    for (size_t i = 0; i < {loop}; i++) {{"]
        body += [f"        {line.format(**kinds)}" for line in sp["out"]] + ["    }"]
    body += [f"    {line.format(**kinds)}" for line in sp.get("tail", [])]
    body.append("}")
    body += [f"mxFree({n});" for n in (*sp["free"], *reversed(sp["vectors"]))]
    return ["        " + line for line in body]


def length_functions(bound: list[Entry]) -> list[str]:
    """C functions that give the length of the output column of the special entries."""
    lines: list[str] = []
    for e in bound:
        if "special" not in e:
            continue
        sp = e["special"]
        lines += [f"static size_t rmx_len_{e['name']}(const mxArray *v, const double *s)", "{"]
        used = sp["len"]
        lines += [
            f"    const size_t {n}_len = mxGetNumberOfElements(mxGetCell(v, {k}));"
            for k, n in enumerate(sp["vectors"])
            if f"{n}_len" in used
        ]
        lines += [
            "    (void)v;" if not any(f"{n}_len" in used for n in sp["vectors"]) else "",
            "    (void)s;" if "s[" not in used else "",
            f"    return {used};",
            "}",
            "",
        ]
    return [line for line in lines if line != ""]


def table_header(bound: list[Entry]) -> str:
    """Text of the generated gateway table header."""
    funcs, structs = read_header()
    lines = ["/* Generated by python3 -I tools/matlab/gen_mex.py. Do not edit by hand. */"]
    lines += ["#ifndef RICEMATH_STATS_MEX_TABLE_H", "#define RICEMATH_STATS_MEX_TABLE_H", ""]
    lines += [*TYPEDEFS.splitlines(), ""]
    lines += [*length_functions(bound), ""]
    for e in bound:
        lines += [f"static int32_t rmx_{e['name']}(int single, const uint64_t *table,"]
        lines += ["    const double *s, const mxArray *v, double *o, RmStatsErrorDetail *d)", "{"]
        lines += ["    int32_t code;"]
        lines += [] if e["table"] else ["    (void)table;"]
        lines += [] if e["scalars"] else ["    (void)s;"]
        lines += [] if e["vectors"] else ["    (void)v;"]
        lines += ["    if (single != 0) {", *branch(e, funcs, structs, "_f32"), "    } else {"]
        lines += [*branch(e, funcs, structs, ""), "    }", "    return code;", "}", ""]
    lines.append("static const rmx_entry rmx_table[] = {")
    for e in bound:
        kinds = "".join("i" if p["type"] in INTS else "f" for p in e["scalars"])
        n, count, nout = e["name"], len(e["scalars"]), max(1, len(e["fields"]))
        outlen = f"rmx_len_{n}" if "special" in e else "NULL"
        lines.append(
            f'    {{"{n}", rmx_{n}, {int(e["table"])}, {count}, "{kinds}", '
            f"{nout}, {len(e['vectors'])}, {int(e['vector_out'])}, {outlen}}},"
        )
    lines += ["};", "#define RMX_COUNT (sizeof rmx_table / sizeof rmx_table[0])", "#endif", ""]
    return "\n".join(lines)


def wrapper(e: Entry) -> str:
    """Text of the MATLAB wrapper of one bound function."""
    args = (["table"] if e["table"] else []) + [
        p["name"] for p in e.get("vectors", []) + e["scalars"]
    ]
    doc = textwrap.wrap(e["doc"], 90)
    head = f"function result = {e['name']}({', '.join(args)})"
    text = [head, f"% {e['name'].upper()} {doc[0]}", *[f"%   {d}" for d in doc[1:]]]
    text += [f"%   result = ricemath.stats.{head[18:]}", "% Inputs:"]
    text += ["%   table: 2 by 2 matrix of counts (unitless), non-negative integers."] * e["table"]
    for p in e.get("vectors", []):
        if p["name"] in e.get("special", {}).get("integers", {}):
            text.append(
                f"%   {p['name']}: integer vector, non-negative; uint64 keeps exact counts."
            )
        else:
            text.append(f"%   {p['name']}: real numeric vector; copied before the call.")
    for p in e["scalars"]:
        kind = "integer code" if p["type"] in INTS else "real value, unitless"
        text.append(f"%   {p['name']}: {kind}; an array broadcasts and keeps its shape.")
    out = "struct with the fields " + ", ".join(e["fields"]) if e["fields"] else "the value"
    if any(f.endswith("*") for f in e["fields"]):
        out = "struct with the fields " + ", ".join(f.rstrip("*") for f in e["fields"])
        out += " (fields of several values are column vectors)"
    elif e["name"] in ("p_adjust", "expected_counts"):
        out = "column vector in input order (tables use row order)"
    elif "special" in e and not e["fields"]:
        out = "column vector of values, one per bin or lag"
    if e.get("vector_out"):
        out = "column vector (one column per broadcast option)"
    text += ["%", "% Outputs:", f"%   result: {out}; a single input gives a single result."]
    text += ["% Errors:", "%   ricemath:stats:<kind name> with the field and reason."]
    text += ["% Copyright (c) 2026 Kevin J. Rice"]
    if e["name"] == "version":
        call = "    result = ricemath_descriptive_stats_mex('version');"
        return "\n".join([*text, call, "end", ""])
    text[0] = head.replace("result", "varargout", 1)
    text.insert(
        text.index("% Errors:"),
        "%   [result, err]: return C error detail instead of throwing; err is [] on success.",
    )
    text.append("    fields = {" + ", ".join(f"'{f}'" for f in e["fields"]) + "};")
    vectors = "{" + ", ".join(p["name"] for p in e.get("vectors", [])) + "}"
    rest = ", ".join(
        (["table"] if e["table"] else [vectors if e.get("vectors") else "[]"])
        + [p["name"] for p in e["scalars"]]
    )
    text += [
        (
            "    [varargout{1:max(1, nargout)}] = "
            f"ricemath_descriptive_stats_call('{e['name']}', fields, ..."
        ),
        f"{' ' * 33}{rest});",
    ]
    return "\n".join([*text, "end", ""])


def generate() -> dict[Path, str]:
    """Every generated file as a path and its text."""
    bound, _ = bound_and_skipped()
    version = {"name": "version", "doc": "Version text of the C library.", "table": False}
    version |= {"scalars": [], "fields": []}
    files = {OUT / "ricemath_descriptive_stats_mex_table.h": table_header(bound)}
    files[OUT / "miss_hit.cfg"] = "enable: false\n"
    files.update({STATS / f"{e['name']}.m": wrapper(e) for e in (*bound, version)})
    return files


def check(files: dict[Path, str]) -> int:
    """Print a diff for each changed or stale file; return 1 when there is one."""
    bad = False
    for path, text in sorted(files.items()):
        old = path.read_text() if path.exists() else ""
        if old != text:
            bad = True
            old_l, new_l = old.splitlines(keepends=True), text.splitlines(keepends=True)
            sys.stdout.writelines(difflib.unified_diff(old_l, new_l, str(path), "generated"))
    for path in (
        p
        for p in OUT.rglob("*")
        if p.is_file() and p not in files and p.name != "ricemath_streaming_table.h"
    ):
        bad = True
        print(f"stale file: {path}")
    return int(bad)


def main() -> int:
    """Run the command line."""
    ap = argparse.ArgumentParser(description=__doc__)
    for flag in ("--check", "--list", "--list-skipped"):
        ap.add_argument(flag, action="store_true")
    opts = ap.parse_args()
    bound, skipped = bound_and_skipped()
    if opts.list:
        print("\n".join([e["name"] for e in bound] + ["version"]))
    elif opts.list_skipped:
        if skipped:
            print("\n".join(f"{n}\t{why}" for n, why in skipped))
    elif opts.check:
        return check(generate())
    else:
        for path, text in generate().items():
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
    return 0


if __name__ == "__main__":
    sys.exit(main())
