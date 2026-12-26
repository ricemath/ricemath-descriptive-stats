"""Write fortran/src/ricemath_stats_streaming.f90: derived types over the streaming C exports.

Run from the repository root: python3 -I fortran/gen/gen_streaming.py
"""

from pathlib import Path

OUT = Path("fortran/src/ricemath_stats_streaming.f90")
# kind name, C prefix, extra init argument, push arguments, getters (name, takes bias)
KINDS = [
    (
        "moments",
        "running_moments",
        "",
        ["x"],
        True,
        [
            ("mean", 0),
            ("variance", 0),
            ("variance_population", 0),
            ("standard_deviation", 0),
            ("standard_error", 0),
            ("min", 0),
            ("max", 0),
            ("skewness", 1),
            ("kurtosis", 1),
        ],
    ),
    (
        "weighted",
        "running_weighted",
        "",
        ["x", "w"],
        True,
        [("sum_of_weights", 0), ("mean", 0), ("variance", 0)],
    ),
    (
        "covariance",
        "running_covariance",
        "",
        ["x", "y"],
        True,
        [("covariance", 0), ("correlation", 0), ("slope", 0), ("intercept", 0)],
    ),
    (
        "exponential",
        "exponential_moments",
        "alpha",
        ["x"],
        False,
        [("mean", 0), ("variance", 0), ("standard_deviation", 0)],
    ),
]


D = "type(rm_error_detail), intent(inout) :: detail"
STAT = (
    "    integer(c_int32_t), intent(out), optional :: stat\n    type(rm_error_detail) "
    ":: detail\n    integer(c_int32_t) :: rc\n"
)


def interfaces(spec: tuple, variant: tuple[str, str, str]) -> list[str]:
    """Return the interface blocks of the C exports of one type.

    spec is name, c, extra, pargs, merge, getters; variant is ty, sfx, wp.
    """
    name, c, extra, pargs, merge, getters = spec
    ty, sfx, wp = variant
    decl = f"type({ty}), intent(inout) :: state"
    end = f"      {D}\n    end function"
    head = (
        "    integer(c_int32_t) function c_{}(state, {}) &\n        bind(c, "
        "name='{}')\n      import\n"
    )
    out = [
        head.format(
            f"{name}_init{sfx}", extra + ", detail" if extra else "detail", f"{c}_init{sfx}"
        )
        + f"      {decl}\n"
        + (f"      real({wp}), value :: alpha\n" if extra else "")
        + end
    ]
    pd = "\n".join(f"      real({wp}), value :: {a}" for a in pargs)
    out.append(
        head.format(f"{name}_push{sfx}", ", ".join([*pargs, "detail"]), f"{c}_push{sfx}")
        + f"      {decl}\n{pd}\n"
        + end
    )
    arr = "".join(
        f"      real({wp}), intent(in) :: {a}(*)\n      integer(c_size_t), value :: {a}_len\n"
        for a in pargs
    )
    out.append(
        head.format(
            f"{name}_push_array{sfx}",
            ", ".join([f"{a}, {a}_len" for a in pargs] + ["detail"]),
            f"{c}_push_array{sfx}",
        )
        + f"      {decl}\n{arr}"
        + end
    )
    if merge:
        out.append(
            head.format(f"{name}_merge{sfx}", "other, detail", f"{c}_merge{sfx}")
            + f"      {decl}\n      type({ty}), intent(in) :: other\n"
            + end
        )
    ro = f"      type({ty}), intent(in) :: state\n"
    out.append(
        head.format(f"{name}_count{sfx}", "out, detail", f"{c}_count{sfx}")
        + ro
        + "      integer(c_int64_t), intent(out) :: out\n"
        + end
    )
    for g, bias in getters:
        bd = "      integer(c_int32_t), value :: bias\n" if bias else ""
        out.append(
            head.format(
                f"{name}_{g}{sfx}", ("bias, " if bias else "") + "out, detail", f"{c}_{g}{sfx}"
            )
            + f"{ro}{bd}      real({wp}), intent(out) :: out\n"
            + end
        )
    return out


def wrapper(op: tuple[str, int], spec: tuple[str, str, list], variant: tuple[str, str, str]) -> str:
    """Return the Fortran procedure that wraps one C export.

    op is pn, bias; spec is name, extra, pargs; variant is ty, sfx, wp.
    """
    pn, bias = op
    name, extra, pargs = spec
    ty, sfx, wp = variant
    p = f"rm_{name}{sfx}_{pn}"
    st = f"    type({ty}), intent(inout) :: state\n"
    done = "    if (present(stat)) stat = rc\n"
    if pn == "init":
        sig = f"  subroutine {p}({'state, ' + extra + ', stat' if extra else 'state, stat'})\n{st}"
        sig += f"    real({wp}), intent(in) :: alpha\n" if extra else ""
        return (
            sig
            + STAT
            + f"    rc = c_{name}_init{sfx}(state, {extra + ', ' if extra else ''}detail)\n{done} "
            f" end subroutine {p}\n"
        )
    if pn == "push":
        return (
            f"  subroutine {p}(state, {', '.join(pargs)}, stat)\n{st}"
            f"    real({wp}), intent(in) :: {', '.join(pargs)}\n{STAT}"
            f"    rc = c_{name}_push{sfx}(state, {', '.join(pargs)}, detail)\n{done} "
            f" end subroutine {p}\n"
        )
    if pn == "push_array":
        return (
            f"  subroutine {p}(state, {', '.join(a + 's' for a in pargs)}, stat)\n{st}"
            + "".join(f"    real({wp}), intent(in) :: {a}s(:)\n" for a in pargs)
            + STAT
            + f"    rc = c_{name}_push_array{sfx}(state, "
            + ", ".join(f"{a}s, int(size({a}s), c_size_t)" for a in pargs)
            + f", detail)\n{done}  end subroutine {p}\n"
        )
    if pn == "merge":
        return (
            f"  subroutine {p}(state, other, stat)\n{st}    type({ty}), intent(in) :: other\n{STAT}"
            f"    rc = c_{name}_merge{sfx}(state, other, detail)\n{done}  end subroutine {p}\n"
        )
    if pn == "count":
        return (
            f"  function {p}(state) result(res)\n    type({ty}), intent(in) :: "
            "state\n    integer(c_int64_t) :: res\n"
            "    type(rm_error_detail) :: detail\n    integer(c_int32_t) :: "
            f"rc\n    rc = c_{name}_count{sfx}(state, res, detail)\n  end function "
            f"{p}\n"
        )
    bd = "    integer(c_int32_t), intent(in) :: bias\n" if bias else ""
    return (
        f"  function {p}(state{', bias' if bias else ''}, stat) result(res)\n "
        f"   type({ty}), intent(in) :: state\n{bd}"
        f"    integer(c_int32_t), intent(out), optional :: stat\n    real({wp}) :: res\n"
        f"    type(rm_error_detail) :: detail\n    integer(c_int32_t) :: rc\n"
        f"    res = ieee_value(res, ieee_quiet_nan)\n"
        f"    rc = c_{name}_{pn}{sfx}(state, {'bias, ' if bias else ''}res, detail)\n{done} "
        f" end function {p}\n"
    )


PROCS = (
    "histogram_init",
    "histogram_push_array",
    "histogram_push_array_skipping",
    "histogram_merge",
    "histogram_quantile_bins",
    "sketch_init",
    "sketch_push_array",
    "sketch_push_array_skipping",
    "sketch_merge",
    "sketch_quantile",
)

# Interface blocks of the C exports of the running histogram and the sketch.
# @S@ is the name suffix, @W@ the real kind.
IFACE = """    integer(c_int32_t) function c_histogram_init@S@(state, edges, edges_len, counts, \
counts_len, detail) &
        bind(c, name='rm_stats_running_histogram_init@S@')
      import
      type(rm_histogram@S@), intent(inout) :: state
      real(@W@), intent(in) :: edges(*)
      integer(c_size_t), value :: edges_len
      integer(c_int64_t), intent(inout) :: counts(*)
      integer(c_size_t), value :: counts_len
      type(rm_error_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_histogram_push_array@S@(state, data, data_len, detail) &
        bind(c, name='rm_stats_running_histogram_push_array@S@')
      import
      type(rm_histogram@S@), intent(inout) :: state
      real(@W@), intent(in) :: data(*)
      integer(c_size_t), value :: data_len
      type(rm_error_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_histogram_skip@S@(state, data, data_len, skipped, detail) &
        bind(c, name='rm_stats_running_histogram_push_array_skipping@S@')
      import
      type(rm_histogram@S@), intent(inout) :: state
      real(@W@), intent(in) :: data(*)
      integer(c_size_t), value :: data_len
      integer(c_size_t), intent(out) :: skipped
      type(rm_error_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_histogram_merge@S@(state, other, detail) &
        bind(c, name='rm_stats_running_histogram_merge@S@')
      import
      type(rm_histogram@S@), intent(inout) :: state
      type(rm_histogram@S@), intent(in) :: other
      type(rm_error_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_histogram_bins@S@(state, q, out, detail) &
        bind(c, name='rm_stats_running_histogram_quantile_bins@S@')
      import
      type(rm_histogram@S@), intent(in) :: state
      real(@W@), value :: q
      type(rm_interval@S@), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_sketch_init@S@(state, relative_error, min_abs, pos, pos_len, \
neg, neg_len, detail) &
        bind(c, name='rm_stats_running_sketch_init@S@')
      import
      type(rm_sketch@S@), intent(inout) :: state
      real(@W@), value :: relative_error, min_abs
      integer(c_int64_t), intent(inout) :: pos(*), neg(*)
      integer(c_size_t), value :: pos_len, neg_len
      type(rm_error_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_sketch_push_array@S@(state, data, data_len, detail) &
        bind(c, name='rm_stats_running_sketch_push_array@S@')
      import
      type(rm_sketch@S@), intent(inout) :: state
      real(@W@), intent(in) :: data(*)
      integer(c_size_t), value :: data_len
      type(rm_error_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_sketch_skip@S@(state, data, data_len, skipped, detail) &
        bind(c, name='rm_stats_running_sketch_push_array_skipping@S@')
      import
      type(rm_sketch@S@), intent(inout) :: state
      real(@W@), intent(in) :: data(*)
      integer(c_size_t), value :: data_len
      integer(c_size_t), intent(out) :: skipped
      type(rm_error_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_sketch_merge@S@(state, other, detail) &
        bind(c, name='rm_stats_running_sketch_merge@S@')
      import
      type(rm_sketch@S@), intent(inout) :: state
      type(rm_sketch@S@), intent(in) :: other
      type(rm_error_detail), intent(inout) :: detail
    end function
    integer(c_int32_t) function c_sketch_quantile@S@(state, q, out, detail) &
        bind(c, name='rm_stats_running_sketch_quantile@S@')
      import
      type(rm_sketch@S@), intent(in) :: state
      real(@W@), value :: q
      type(rm_sketch_value@S@), intent(out) :: out
      type(rm_error_detail), intent(inout) :: detail
    end function
"""

# The procedures. Arrays given to an init call must be contiguous variables:
# the state keeps their address.
PROCEDURES = """  subroutine rm_histogram_init@S@(state, edges, counts, stat)
    type(rm_histogram@S@), intent(inout) :: state
    real(@W@), intent(in), contiguous :: edges(:)
    integer(c_int64_t), intent(inout), contiguous :: counts(:)
    integer(c_int32_t), intent(out), optional :: stat
    type(rm_error_detail) :: detail
    integer(c_int32_t) :: rc
    rc = c_histogram_init@S@(state, edges, int(size(edges), c_size_t), counts, int(size(counts), \
c_size_t), detail)
    if (present(stat)) stat = rc
  end subroutine rm_histogram_init@S@

  subroutine rm_histogram_push_array@S@(state, xs, stat)
    type(rm_histogram@S@), intent(inout) :: state
    real(@W@), intent(in), contiguous :: xs(:)
    integer(c_int32_t), intent(out), optional :: stat
    type(rm_error_detail) :: detail
    integer(c_int32_t) :: rc
    rc = c_histogram_push_array@S@(state, xs, int(size(xs), c_size_t), detail)
    if (present(stat)) stat = rc
  end subroutine rm_histogram_push_array@S@

  subroutine rm_histogram_push_array_skipping@S@(state, xs, skipped, stat)
    type(rm_histogram@S@), intent(inout) :: state
    real(@W@), intent(in), contiguous :: xs(:)
    integer(c_int64_t), intent(out) :: skipped
    integer(c_int32_t), intent(out), optional :: stat
    type(rm_error_detail) :: detail
    integer(c_size_t) :: n
    integer(c_int32_t) :: rc
    n = 0
    rc = c_histogram_skip@S@(state, xs, int(size(xs), c_size_t), n, detail)
    skipped = int(n, c_int64_t)
    if (present(stat)) stat = rc
  end subroutine rm_histogram_push_array_skipping@S@

  subroutine rm_histogram_merge@S@(state, other, stat)
    type(rm_histogram@S@), intent(inout) :: state
    type(rm_histogram@S@), intent(in) :: other
    integer(c_int32_t), intent(out), optional :: stat
    type(rm_error_detail) :: detail
    integer(c_int32_t) :: rc
    rc = c_histogram_merge@S@(state, other, detail)
    if (present(stat)) stat = rc
  end subroutine rm_histogram_merge@S@

  subroutine rm_histogram_quantile_bins@S@(state, q, lower, upper, stat)
    type(rm_histogram@S@), intent(in) :: state
    real(@W@), intent(in) :: q
    real(@W@), intent(out) :: lower, upper
    integer(c_int32_t), intent(out), optional :: stat
    type(rm_error_detail) :: detail
    type(rm_interval@S@) :: bin
    integer(c_int32_t) :: rc
    lower = ieee_value(lower, ieee_quiet_nan)
    upper = lower
    rc = c_histogram_bins@S@(state, q, bin, detail)
    if (rc == RM_OK) then
      lower = bin%lower
      upper = bin%upper
    end if
    if (present(stat)) stat = rc
  end subroutine rm_histogram_quantile_bins@S@

  subroutine rm_sketch_init@S@(state, relative_error, min_abs, pos, neg, stat)
    type(rm_sketch@S@), intent(inout) :: state
    real(@W@), intent(in) :: relative_error, min_abs
    integer(c_int64_t), intent(inout), contiguous :: pos(:), neg(:)
    integer(c_int32_t), intent(out), optional :: stat
    type(rm_error_detail) :: detail
    integer(c_int32_t) :: rc
    rc = c_sketch_init@S@(state, relative_error, min_abs, pos, int(size(pos), c_size_t), neg, \
int(size(neg), c_size_t), detail)
    if (present(stat)) stat = rc
  end subroutine rm_sketch_init@S@

  subroutine rm_sketch_push_array@S@(state, xs, stat)
    type(rm_sketch@S@), intent(inout) :: state
    real(@W@), intent(in), contiguous :: xs(:)
    integer(c_int32_t), intent(out), optional :: stat
    type(rm_error_detail) :: detail
    integer(c_int32_t) :: rc
    rc = c_sketch_push_array@S@(state, xs, int(size(xs), c_size_t), detail)
    if (present(stat)) stat = rc
  end subroutine rm_sketch_push_array@S@

  subroutine rm_sketch_push_array_skipping@S@(state, xs, skipped, stat)
    type(rm_sketch@S@), intent(inout) :: state
    real(@W@), intent(in), contiguous :: xs(:)
    integer(c_int64_t), intent(out) :: skipped
    integer(c_int32_t), intent(out), optional :: stat
    type(rm_error_detail) :: detail
    integer(c_size_t) :: n
    integer(c_int32_t) :: rc
    n = 0
    rc = c_sketch_skip@S@(state, xs, int(size(xs), c_size_t), n, detail)
    skipped = int(n, c_int64_t)
    if (present(stat)) stat = rc
  end subroutine rm_sketch_push_array_skipping@S@

  subroutine rm_sketch_merge@S@(state, other, stat)
    type(rm_sketch@S@), intent(inout) :: state
    type(rm_sketch@S@), intent(in) :: other
    integer(c_int32_t), intent(out), optional :: stat
    type(rm_error_detail) :: detail
    integer(c_int32_t) :: rc
    rc = c_sketch_merge@S@(state, other, detail)
    if (present(stat)) stat = rc
  end subroutine rm_sketch_merge@S@

  function rm_sketch_quantile@S@(state, q, holds, stat) result(res)
    type(rm_sketch@S@), intent(in) :: state
    real(@W@), intent(in) :: q
    integer(c_int32_t), intent(out), optional :: holds
    integer(c_int32_t), intent(out), optional :: stat
    real(@W@) :: res
    type(rm_error_detail) :: detail
    type(rm_sketch_value@S@) :: out
    integer(c_int32_t) :: rc
    res = ieee_value(res, ieee_quiet_nan)
    rc = c_sketch_quantile@S@(state, q, out, detail)
    if (rc == RM_OK) res = out%value
    if (present(holds)) holds = merge(out%bound_holds, 0_c_int32_t, rc == RM_OK)
    if (present(stat)) stat = rc
  end function rm_sketch_quantile@S@
"""


def quantile_part() -> tuple[list[str], str, str, list[str]]:
    """Return the types, interfaces, procedures and public names of the histogram and the sketch."""
    types, ifaces, procs, names = [], [], [], []
    for sfx in ("", "_f32"):
        wp = "c_float" if sfx else "c_double"
        for name, words in (("histogram", 8), ("sketch", 16)):
            types += [
                f"  type, bind(c) :: rm_{name}{sfx}",
                f"    integer(c_int64_t) :: words({words}) = 0",
                f"  end type rm_{name}{sfx}",
                "",
            ]
            names.append(f"rm_{name}{sfx}")
        types += [
            f"  type, bind(c) :: rm_sketch_value{sfx}",
            f"    real({wp}) :: value = 0",
            "    integer(c_int32_t) :: bound_holds = 0",
            f"  end type rm_sketch_value{sfx}",
            "",
        ]
        ifaces.append(IFACE.replace("@S@", sfx).replace("@W@", wp))
        procs.append(PROCEDURES.replace("@S@", sfx).replace("@W@", wp))
        names += [f"rm_{n}{sfx}" for n in PROCS]
    return types, "".join(ifaces), "\n".join(procs), names


def main() -> None:
    """Build the module text."""
    types, ifaces, procs = [], [], []
    for name, cname, extra, pargs, merge, getters in KINDS:
        for sfx in ("", "_f32"):
            ty = f"rm_{name}{sfx}"
            wp = "c_float" if sfx else "c_double"
            types += [
                f"  type, bind(c) :: {ty}",
                "    integer(c_int64_t) :: words(8) = 0",
                f"  end type {ty}",
                "",
            ]
            ifaces += interfaces(
                (name, f"rm_stats_{cname}", extra, pargs, merge, getters), (ty, sfx, wp)
            )
            ops = [
                (n, 0)
                for n in ("init", "push", "push_array", *(["merge"] if merge else []), "count")
            ] + getters.copy()
            procs += [wrapper(op, (name, extra, pargs), (ty, sfx, wp)) for op in ops]
    pub = ", &\n    ".join(p.split("\n")[0].split()[1].split("(")[0] for p in procs)
    qt, qi, qp, qn = quantile_part()
    types += qt
    pub += ", &\n    " + ", &\n    ".join(qn)
    text = (
        "! Generated by fortran/gen/gen_streaming.py. The state is a plain record "
        "of 64 bytes owned by the caller.\n"
        "module ricemath_stats_streaming\n  use, intrinsic :: iso_c_binding\n "
        " use, intrinsic :: ieee_arithmetic\n"
        "  use ricemath_stats_types\n  implicit none\n  private\n  public :: "
        "rm_moments, rm_moments_f32, rm_weighted, rm_weighted_f32, &\n"
        "    rm_covariance, rm_covariance_f32, rm_exponential, rm_exponential_f32, &\n    "
        + pub
        + "\n\n"
        + "\n".join(types)
        + "  interface\n"
        + "\n".join(ifaces)
        + "\n"
        + qi
        + "  end interface\n\ncontains\n\n"
        + "\n".join(procs)
        + "\n"
        + qp
        + "end module ricemath_stats_streaming\n"
    )
    OUT.write_text(text)


if __name__ == "__main__":
    main()
