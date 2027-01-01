"""Write fortran/src/ricemath_stats_generated.f90 from capi/include/ricemath_descriptive_stats.h.

Run from the repository root: python3 -I fortran/gen/gen_wrappers.py
"""

import re
from pathlib import Path

HEADER = Path("capi/include/ricemath_descriptive_stats.h")

# The count tests and p-value adjustments are not bound in this language yet; the number forms
# (`rm_ratio` and `int64_t`) of this language come with their own task.
_NOT_YET = re.compile(
    r"^.*(?:\brm_stats_(?:chi_square_|g_test_|cramers_v|phi_coefficient|mcnemar|p_adjust|reject|expected_counts)|RmStatsCategorical|\brm_ratio\b|\bint64_t\b).*\n",
    re.MULTILINE,
)
STREAMING = re.compile(r"rm_stats_(running_|exponential_moments_|quantile_sketch_)")
OUT = Path("fortran/src/ricemath_stats_generated.f90")
PROTO = re.compile(r"^int32_t (rm_stats_\w+)\((.*?)\); /\*", re.MULTILINE)
RESULT_TYPES = {
    "RmStatsTestResult*": "rm_test_result",
    "RmStatsTestResultF32*": "rm_test_result_f32",
    "RmStatsInterval*": "rm_interval",
    "RmStatsIntervalF32*": "rm_interval_f32",
    "RmStatsLineFit*": "rm_line_fit",
    "RmStatsLineFitF32*": "rm_line_fit_f32",
    "RmStatsOriginFit*": "rm_origin_fit",
    "RmStatsOriginFitF32*": "rm_origin_fit_f32",
    "RmStatsBand*": "rm_band",
    "RmStatsBandF32*": "rm_band_f32",
    "RmStatsFitSummary*": "rm_fit_summary",
    "RmStatsFitSummaryF32*": "rm_fit_summary_f32",
    "RmStatsTheilSen*": "rm_theil_sen_fit",
    "RmStatsTheilSenF32*": "rm_theil_sen_fit_f32",
    "RmStatsAdK*": "rm_ad_k_result",
    "RmStatsAdKF32*": "rm_ad_k_result_f32",
    "RmStatsKaplanMeier*": "rm_kaplan_meier_fit",
    "RmStatsKaplanMeierF32*": "rm_kaplan_meier_fit_f32",
    "RmStatsKaplanMeierMean*": "rm_kaplan_meier_mean_fit",
    "RmStatsKaplanMeierMeanF32*": "rm_kaplan_meier_mean_fit_f32",
    "RmStatsLogrank*": "rm_logrank_result",
    "RmStatsLogrankF32*": "rm_logrank_result_f32",
    "RmStatsCensoredKendall*": "rm_censored_kendall_result",
    "RmStatsCensoredKendallF32*": "rm_censored_kendall_result_f32",
    "RmStatsRatio*": "rm_ratio_result",
    "RmStatsRatioF32*": "rm_ratio_result_f32",
}
# Statistics records follow the field order of the public C header.
STATS_TYPES = {
    "RmStatsTTestResult": "rm_t_test_result",
    "RmStatsAnovaResult": "rm_anova_result",
    "RmStatsKruskalWallisResult": "rm_kruskal_wallis_result",
    "RmStatsFTestResult": "rm_f_test_result",
    "RmStatsLeveneResult": "rm_levene_result",
    "RmStatsBartlettResult": "rm_bartlett_result",
    "RmStatsSampleSummary": "rm_sample_summary",
    "RmStatsGroupComparison": "rm_group_comparison",
    "RmStatsPairedComparison": "rm_paired_comparison",
}
RESULT_TYPES.update({name + "*": value for name, value in STATS_TYPES.items()})

RAW = {
    "const double*": "real(c_double), intent(in) :: {n}(*)",
    "double*": "real(c_double), intent(inout) :: {n}(*)",
    "const float*": "real(c_float), intent(in) :: {n}(*)",
    "float*": "real(c_float), intent(inout) :: {n}(*)",
    "const uint64_t*": "integer(c_int64_t), intent(in) :: {n}(*)",
    "const size_t*": "integer(c_size_t), intent(in) :: {n}(*)",
    "const uint8_t*": "integer(c_int8_t), intent(in) :: {n}(*)",
    "size_t*": "integer(c_size_t), intent(inout) :: {n}(*)",
    "size_t": "integer(c_size_t), value :: {n}",
    "int32_t": "integer(c_int32_t), value :: {n}",
    "double": "real(c_double), value :: {n}",
    "float": "real(c_float), value :: {n}",
    "RmStatsErrorDetail*": "type(rm_error_detail), intent(inout) :: {n}",
}


def split(args: str) -> list[tuple[str, str]]:
    """Split a parameter list into (c type, name) pairs."""
    pairs = []
    for arg in args.split(","):
        m = re.match(r"\s*(.*?)\s*(\w+)$", arg.strip())
        if m is None:
            message = f"Invalid C parameter declaration: {arg}"
            raise ValueError(message)
        pairs.append((m[1].replace(" *", "*").replace("* ", "*"), m[2]))
    return pairs


def raw_decl(ctype: str, name: str, *, scalar: bool = False) -> str:
    """Return the declaration of one argument of the bind(c) interface."""
    if scalar and ctype in ("double*", "float*", "size_t*"):
        base = {
            "double*": "real(c_double)",
            "float*": "real(c_float)",
            "size_t*": "integer(c_size_t)",
        }
        return f"{base[ctype]}, intent(inout) :: {name}"
    if ctype in RAW:
        return RAW[ctype].format(n=name)
    return f"type({RESULT_TYPES[ctype]}), intent(out) :: {name}"


def one_param(
    params: list[tuple[str, str]], i: int, wp: str, *, has_out_len: bool
) -> tuple[int, list[str], list[str], list[str]]:
    """Return the next index, the arguments, the declarations and the call items of a parameter."""
    t, n = params[i]
    nxt = params[i + 1][1] if i + 1 < len(params) else ""
    summary = any(m == "group_count" for _, m in params) and any(m == "n" for _, m in params)
    inferred = {
        "detail": "local",
        **({"out_len": "int(size(ranks), c_size_t)"} if has_out_len else {}),
        **({"group_count": "int(size(n), c_size_t)"} if summary else {}),
    }
    if n in inferred:
        return i + 1, [], [], [inferred[n]]
    summary_array = summary and t.startswith("const")
    if summary_array or nxt == n + "_len" or (n == "sizes" and nxt == "group_count"):
        intent = "in" if t.startswith("const") else "inout"
        base = "integer(c_size_t)" if t.endswith("size_t*") else f"real({wp})"
        call = [n] if summary_array else [n, f"int(size({n}), c_size_t)"]
        step = 1 if summary_array else 2
        return i + step, [n], [f"{base}, intent({intent}) :: {n}(:)"], call
    if n == "out" and has_out_len:
        return i + 1, ["ranks"], [f"real({wp}), intent(inout) :: ranks(:)"], ["ranks"]
    if n == "out":
        if t in ("double*", "float*"):
            decl = f"real({wp}), intent(out) :: res"
        else:
            decl = raw_decl(t, "res")
        return i + 1, ["res"], [decl], ["res"]
    fixed = {
        "const uint8_t*": f"integer(c_int8_t), intent(in) :: {n}(:)",
        "const uint64_t*": f"integer(c_int64_t), intent(in) :: {n}(4)",
    }
    if t in fixed:
        return i + 1, [n], [fixed[t]], [n]
    scalar = n == "inside" and "inside_len" not in [m for _, m in params]
    decl = raw_decl(t, n, scalar=scalar).replace(", value", ", intent(in)")
    return i + 1, [n], [decl], [n]


def flag_checks(params: list[tuple[str, str]]) -> list[str]:
    """Return the lines that reject a flag array whose length differs from its sample."""
    lines = []
    for t, n in params:
        if t == "const uint8_t*":
            sample = n.replace("detected", "").rstrip("_") or "values"
            lines += [
                f"    if (size({n}) /= size({sample})) then",
                "      status = RM_INVALID_INPUT",
                "      if (present(detail)) detail = local",
                "      return",
                "    end if",
            ]
    return lines


def summary_checks(params: list[tuple[str, str]]) -> list[str]:
    """Reject summary arrays that are shorter than the count array before calling C."""
    if not any(n == "group_count" for _, n in params) or not any(n == "n" for _, n in params):
        return []
    lines = []
    for t, n in params:
        if t.startswith("const") and n != "n":
            lines += [
                f"    if (size({n}) /= size(n)) then",
                "      status = RM_INVALID_INPUT",
                "      local%code = status",
                "      local%reason(:19) = transfer('length must match n', local%reason(:19))",
                f"      local%field(:len('{n}')) = transfer('{n}', local%field(:len('{n}')))",
                "      if (present(detail)) detail = local",
                "      return",
                "    end if",
            ]
    return lines


def wrapper(cname: str, params: list[tuple[str, str]]) -> tuple[str, str]:
    """Write the Fortran subroutine that calls one C function."""
    wp = "c_float" if cname.endswith("_f32") else "c_double"
    name = "rm_" + cname[len("rm_stats_") :]
    has_out_len = any(n == "out_len" for _, n in params) and "rank" in cname
    args, decls, call = [], [], []
    i = 0
    while i < len(params):
        i, a, d, c = one_param(params, i, wp, has_out_len=has_out_len)
        args += a
        decls += d
        call += c
    lines = [f"  subroutine {name}({', '.join([*args, 'status', 'detail'])})"]
    lines += [f"    {d}" for d in decls]
    lines += [f"    {d}" for d in ()]
    lines += [
        "    integer(c_int32_t), intent(out) :: status",
        "    type(rm_error_detail), intent(out), optional :: detail",
        "    type(rm_error_detail) :: local",
        "    local = rm_error_detail()",
        *flag_checks(params),
        *summary_checks(params),
        f"    status = c_{cname}({', '.join(call)})",
        "    if (present(detail)) detail = local",
        f"  end subroutine {name}",
    ]
    return name, "\n".join(lines)


def main() -> None:
    """Generate the raw interface and the wrappers."""
    text = _NOT_YET.sub("", HEADER.read_text(encoding="utf-8"))
    # rm_error_kind is written by hand in ricemath_stats.f90.
    funcs = [
        (m[1], split(m[2]))
        for m in PROTO.finditer(text)
        # The streaming accumulators and quantile sketches come from gen_streaming.py.
        if m[1] != "rm_stats_error_kind"
        and not STREAMING.match(m[1])
        # Single-precision statistics are a separate language-gap task.
        and not (
            m[1].endswith("_f32")
            and (
                any(t.removesuffix("F32*") in STATS_TYPES for t, _ in split(m[2]))
                or m[1] in ("rm_stats_cohen_d_f32", "rm_stats_hedges_g_f32")
            )
        )
    ]
    out = [
        (
            "! Generated by fortran/gen/gen_wrappers.py from "
            "capi/include/ricemath_descriptive_stats.h."
        ),
        "! Do not edit by hand.",
        "module ricemath_stats_generated",
        "  use, intrinsic :: iso_c_binding",
        "  use ricemath_stats_types",
        "  implicit none",
        "  private",
    ]
    kinds = {
        "double": "real(c_double)",
        "uint64_t": "integer(c_int64_t)",
        "int32_t": "integer(c_int32_t)",
    }
    for cname, name in STATS_TYPES.items():
        record = re.search(r"typedef struct " + cname + r" \{(.*?)\}", text)
        if record is None:
            message = f"C header is missing statistics record {cname}"
            raise ValueError(message)
        body = record[1]
        out += [f"  type, bind(c), public :: {name}"]
        for field in body.split(";"):
            if field.strip():
                ctype, member = field.split()
                out += [f"    {kinds[ctype]} :: {member} = 0"]
        out += [f"  end type {name}"]
    out += ["  interface"]
    for cname, params in funcs:
        args = ", ".join(n for _, n in params)
        out.extend(
            (
                f"    function c_{cname}({args}) bind(c, name='{cname}')",
                "      import",
            )
        )
        names = [n for _, n in params]
        out += [
            "      " + raw_decl(t, n, scalar=n in ("out", "inside") and n + "_len" not in names)
            for t, n in params
        ]
        out.extend(
            (
                f"      integer(c_int32_t) :: c_{cname}",
                f"    end function c_{cname}",
            )
        )
    out.append("  end interface")
    names, bodies = [], []
    for cname, params in funcs:
        name, body = wrapper(cname, params)
        names.append(name)
        bodies.append(body)
    out += [f"  public :: {n}" for n in names]
    out.append("contains")
    out += bodies
    out.append("end module ricemath_stats_generated")
    OUT.write_text("\n".join(out) + "\n", encoding="utf-8")
    print(len(names), "wrappers")


main()
