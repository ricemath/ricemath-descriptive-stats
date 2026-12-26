"""Write fortran/src/ricemath_stats_counts.f90: the count tests and p-value adjustments.

Run from the repository root: python3 -I fortran/gen/gen_counts.py
The C functions are in capi/include/ricemath_descriptive_stats.h. A table is a flat row-major
array with its row and column counts. The method of p_adjust is an integer code 0 to 6.
"""

from pathlib import Path

OUT = Path("fortran/src/ricemath_stats_counts.f90")

# (suffix, Fortran real kind, result type of a chi-square or G test, type of McNemar)
VARIANTS = (
    ("", "c_double", "rm_categorical", "rm_test_result"),
    ("_f32", "c_float", "rm_categorical_f32", "rm_test_result_f32"),
)

# name, extra arguments (C name, Fortran declaration), call list after the count arrays
TEMPLATE_IFACE = """    function c_{n}{s}({args}) bind(c, name='rm_stats_{n}{s}')
      import
{decls}
      integer(c_int32_t) :: c_{n}{s}
    end function c_{n}{s}"""


def iface(n: str, s: str, w: str, cat: str, tr: str) -> str:
    """Return the bind(c) interfaces of one variant."""
    d = "      "
    det = d + "type(rm_error_detail), intent(inout) :: detail"
    obs = [
        d + "integer(c_int64_t), intent(in) :: observed(*)",
        d + "integer(c_size_t), value :: observed_len",
    ]
    exp = [
        d + f"real({w}), intent(in) :: expected(*)",
        d + "integer(c_size_t), value :: expected_len",
        d + "integer(c_size_t), value :: estimated_parameters",
    ]
    tab = [
        d + "integer(c_int64_t), intent(in) :: table(*)",
        d + "integer(c_size_t), value :: rows, cols",
    ]
    table = {
        "chi_square_gof": (
            "observed, observed_len, expected, expected_len, estimated_parameters, out, detail",
            obs + exp + [d + f"type({cat}), intent(out) :: out"],
        ),
        "g_test_gof": (
            "observed, observed_len, expected, expected_len, estimated_parameters, out, detail",
            obs + exp + [d + f"type({cat}), intent(out) :: out"],
        ),
        "chi_square_gof_uniform": (
            "observed, observed_len, out, detail",
            [*obs, d + f"type({cat}), intent(out) :: out"],
        ),
        "chi_square_independence": (
            "table, rows, cols, yates, out, detail",
            [
                *tab,
                d + "integer(c_int32_t), value :: yates",
                d + f"type({cat}), intent(out) :: out",
            ],
        ),
        "g_test_independence": (
            "table, rows, cols, out, detail",
            [*tab, d + f"type({cat}), intent(out) :: out"],
        ),
        "expected_counts": (
            "table, rows, cols, out, out_len, detail",
            [
                *tab,
                d + f"real({w}), intent(inout) :: out(*)",
                d + "integer(c_size_t), value :: out_len",
            ],
        ),
        "cramers_v": (
            "table, rows, cols, out, detail",
            [*tab, d + f"real({w}), intent(out) :: out"],
        ),
        "phi_coefficient": (
            "a, b, c, dd, out, detail",
            [d + "integer(c_int64_t), value :: a, b, c, dd", d + f"real({w}), intent(out) :: out"],
        ),
        "mcnemar": (
            "b, c, exact, out, detail",
            [
                d + "integer(c_int64_t), value :: b, c",
                d + "integer(c_int32_t), value :: exact",
                d + f"type({tr}), intent(out) :: out",
            ],
        ),
        "p_adjust": (
            "p, p_len, method, out, out_len, work, work_len, detail",
            [
                d + f"real({w}), intent(in) :: p(*)",
                d + "integer(c_size_t), value :: p_len",
                d + "integer(c_int32_t), value :: method",
                d + f"real({w}), intent(inout) :: out(*)",
                d + "integer(c_size_t), value :: out_len",
                d + "integer(c_size_t), intent(inout) :: work(*)",
                d + "integer(c_size_t), value :: work_len",
            ],
        ),
        "reject": (
            "p, p_len, alpha, method, flags, flags_len, work, work_len, count, detail",
            [
                d + f"real({w}), intent(in) :: p(*)",
                d + "integer(c_size_t), value :: p_len",
                d + f"real({w}), value :: alpha",
                d + "integer(c_int32_t), value :: method",
                d + "integer(c_int8_t), intent(inout) :: flags(*)",
                d + "integer(c_size_t), value :: flags_len",
                d + "integer(c_size_t), intent(inout) :: work(*)",
                d + "integer(c_size_t), value :: work_len",
                d + "integer(c_size_t), intent(out) :: count",
            ],
        ),
    }
    arglist, decls = table[n]
    arglist = arglist.replace("dd", "d") if n == "phi_coefficient" else arglist
    return TEMPLATE_IFACE.format(
        n=n,
        s=s,
        args=arglist.replace("a, b, c, d,", "a, b, c, dd,") if n == "phi_coefficient" else arglist,
        decls="\n".join([*decls, det]),
    )


def wrapper(n: str, s: str, w: str, cat: str, tr: str) -> tuple[str, str]:
    """Return the Fortran subroutine that calls one C function."""
    nm = f"rm_{n}{s}"
    tail = [
        "    integer(c_int32_t), intent(out) :: status",
        "    type(rm_error_detail), intent(out), optional :: detail",
        "    type(rm_error_detail) :: local",
        "    local = rm_error_detail()",
    ]
    end = ["    if (present(detail)) detail = local", f"  end subroutine {nm}"]
    gof = (
        "observed, expected, estimated_parameters, res",
        [
            "integer(c_int64_t), intent(in) :: observed(:)",
            f"real({w}), intent(in) :: expected(:)",
            "integer, intent(in) :: estimated_parameters",
            f"type({cat}), intent(out) :: res",
        ],
        (
            "c_{n}{s}(observed, int(size(observed), c_size_t), expected, int(size(expected), "
            "c_size_t), int(estimated_parameters, c_size_t), res, local)"
        ),
    )
    tab = (
        "table, rows, cols, {x}res",
        ["integer(c_int64_t), intent(in) :: table(:)", "integer, intent(in) :: rows, cols"],
        "c_{n}{s}(table, int(rows, c_size_t), int(cols, c_size_t), {c}res, local)",
    )
    spec = {
        "chi_square_gof": gof,
        "g_test_gof": gof,
        "chi_square_gof_uniform": (
            "observed, res",
            ["integer(c_int64_t), intent(in) :: observed(:)", f"type({cat}), intent(out) :: res"],
            "c_{n}{s}(observed, int(size(observed), c_size_t), res, local)",
        ),
        "chi_square_independence": (
            "table, rows, cols, yates, res",
            [
                "integer(c_int64_t), intent(in) :: table(:)",
                "integer, intent(in) :: rows, cols",
                "logical, intent(in) :: yates",
                f"type({cat}), intent(out) :: res",
            ],
            (
                "c_{n}{s}(table, int(rows, c_size_t), int(cols, c_size_t), merge(1_c_int32_t, "
                "0_c_int32_t, yates), res, local)"
            ),
        ),
        "g_test_independence": (
            "table, rows, cols, res",
            tab[1] + [f"type({cat}), intent(out) :: res"],
            "c_{n}{s}(table, int(rows, c_size_t), int(cols, c_size_t), res, local)",
        ),
        "cramers_v": (
            "table, rows, cols, res",
            tab[1] + [f"real({w}), intent(out) :: res"],
            "c_{n}{s}(table, int(rows, c_size_t), int(cols, c_size_t), res, local)",
        ),
        "expected_counts": (
            "table, rows, cols, out",
            tab[1] + [f"real({w}), intent(inout) :: out(:)"],
            (
                "c_{n}{s}(table, int(rows, c_size_t), int(cols, c_size_t), out, int(size(out), "
                "c_size_t), local)"
            ),
        ),
        "phi_coefficient": (
            "a, b, c, d, res",
            ["integer(c_int64_t), intent(in) :: a, b, c, d", f"real({w}), intent(out) :: res"],
            "c_{n}{s}(a, b, c, d, res, local)",
        ),
        "mcnemar": (
            "b, c, exact, res",
            [
                "integer(c_int64_t), intent(in) :: b, c",
                "logical, intent(in) :: exact",
                f"type({tr}), intent(out) :: res",
            ],
            "c_{n}{s}(b, c, merge(1_c_int32_t, 0_c_int32_t, exact), res, local)",
        ),
        "p_adjust": (
            "p, method, out, work",
            [
                f"real({w}), intent(in) :: p(:)",
                "integer, intent(in) :: method",
                f"real({w}), intent(inout) :: out(:)",
                "integer(c_size_t), intent(inout) :: work(:)",
            ],
            (
                "c_{n}{s}(p, int(size(p), c_size_t), int(method, c_int32_t), out, "
                "int(size(out), c_size_t), work, int(size(work), c_size_t), local)"
            ),
        ),
        "reject": (
            "p, alpha, method, flags, work, count",
            [
                f"real({w}), intent(in) :: p(:)",
                f"real({w}), intent(in) :: alpha",
                "integer, intent(in) :: method",
                "integer(c_int8_t), intent(inout) :: flags(:)",
                "integer(c_size_t), intent(inout) :: work(:)",
                "integer(c_size_t), intent(out) :: count",
            ],
            (
                "c_{n}{s}(p, int(size(p), c_size_t), alpha, int(method, c_int32_t), "
                "flags, int(size(flags), c_size_t), work, int(size(work), c_size_t), "
                "count, local)"
            ),
        ),
    }
    args, decls, call = spec[n]
    call = call.replace("{x}", "").replace("{c}", "").format(n=n, s=s)
    return "\n".join(
        [
            f"  subroutine {nm}({args}, status, detail)",
            *["    " + x for x in decls],
            *tail,
            f"    status = {call}",
            *end,
        ]
    ), nm


NAMES = (
    "chi_square_gof",
    "chi_square_gof_uniform",
    "chi_square_independence",
    "expected_counts",
    "g_test_gof",
    "g_test_independence",
    "cramers_v",
    "phi_coefficient",
    "mcnemar",
    "p_adjust",
    "reject",
)


def main() -> None:
    """Write the module."""
    out = [
        "! Generated by fortran/gen/gen_counts.py. Do not edit by hand.",
        (
            "! Count tests and p-value adjustments. A table is a flat row-major array "
            "with rows and cols."
        ),
        (
            "! The method of rm_p_adjust and rm_reject is a code: 0 bonferroni, 1 "
            "sidak, 2 holm, 3 holm-sidak,"
        ),
        "! 4 hochberg, 5 bh, 6 by. Tests give a status code; a status of zero means success.",
        "module ricemath_stats_counts",
        "  use, intrinsic :: iso_c_binding",
        "  use ricemath_stats_types",
        "  implicit none",
        "  private",
        "  interface",
    ]
    names, bodies = [], []
    for s, w, cat, tr in VARIANTS:
        for n in NAMES:
            out.append(iface(n, s, w, cat, tr))
            b, nm = wrapper(n, s, w, cat, tr)
            names.append(nm)
            bodies.append(b)
    out.append("  end interface")
    out += [f"  public :: {n}" for n in names]
    out += ["contains", *bodies, "end module ricemath_stats_counts"]
    OUT.write_text("\n".join(out) + "\n", encoding="utf-8")
    print(len(names), "wrappers")


main()
