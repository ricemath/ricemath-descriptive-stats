"""Write fortran/src/ricemath_stats_streaming.f90: derived types over the streaming C exports.

Run from the repository root: python3 -I fortran/gen/gen_streaming.py
"""

from pathlib import Path

OUT = Path("fortran/src/ricemath_stats_streaming.f90")
# kind name, C prefix, extra init argument, push arguments, getters (name, takes bias)
KINDS = [
    ("moments", "running_moments", "", ["x"], True,
     [("mean", 0), ("variance", 0), ("variance_population", 0), ("standard_deviation", 0),
      ("standard_error", 0), ("min", 0), ("max", 0), ("skewness", 1), ("kurtosis", 1)]),
    ("weighted", "running_weighted", "", ["x", "w"], True,
     [("sum_of_weights", 0), ("mean", 0), ("variance", 0)]),
    ("covariance", "running_covariance", "", ["x", "y"], True,
     [("covariance", 0), ("correlation", 0), ("slope", 0), ("intercept", 0)]),
    ("exponential", "exponential_moments", "alpha", ["x"], False,
     [("mean", 0), ("variance", 0), ("standard_deviation", 0)]),
]


D = "type(rm_error_detail), intent(inout) :: detail"
STAT = "    integer(c_int32_t), intent(out), optional :: stat\n    type(rm_error_detail) :: detail\n    integer(c_int32_t) :: rc\n"


def interfaces(name: str, c: str, extra: str, pargs: list, merge: bool, getters: list, ty: str, sfx: str, wp: str) -> list[str]:
    """Return the interface blocks of the C exports of one type."""
    decl = f"type({ty}), intent(inout) :: state"
    end = f"      {D}\n    end function"
    head = "    integer(c_int32_t) function c_{}(state, {}) &\n        bind(c, name='{}')\n      import\n"
    out = [head.format(f"{name}_init{sfx}", extra + ", detail" if extra else "detail", f"{c}_init{sfx}")
           + f"      {decl}\n" + (f"      real({wp}), value :: alpha\n" if extra else "") + end]
    pd = "\n".join(f"      real({wp}), value :: {a}" for a in pargs)
    out.append(head.format(f"{name}_push{sfx}", ", ".join([*pargs, "detail"]), f"{c}_push{sfx}")
               .replace("(state, ", "(state, ", 1) + f"      {decl}\n{pd}\n" + end)
    arr = "".join(f"      real({wp}), intent(in) :: {a}(*)\n      integer(c_size_t), value :: {a}_len\n" for a in pargs)
    out.append(head.format(f"{name}_push_array{sfx}", ", ".join([f"{a}, {a}_len" for a in pargs] + ["detail"]), f"{c}_push_array{sfx}")
               + f"      {decl}\n{arr}" + end)
    if merge:
        out.append(head.format(f"{name}_merge{sfx}", "other, detail", f"{c}_merge{sfx}")
                   + f"      {decl}\n      type({ty}), intent(in) :: other\n" + end)
    ro = f"      type({ty}), intent(in) :: state\n"
    out.append(head.format(f"{name}_count{sfx}", "out, detail", f"{c}_count{sfx}") + ro + "      integer(c_int64_t), intent(out) :: out\n" + end)
    for g, bias in getters:
        bd = "      integer(c_int32_t), value :: bias\n" if bias else ""
        out.append(head.format(f"{name}_{g}{sfx}", ("bias, " if bias else "") + "out, detail", f"{c}_{g}{sfx}")
                   + f"{ro}{bd}      real({wp}), intent(out) :: out\n" + end)
    return out


def wrapper(pn: str, bias: int, name: str, extra: str, pargs: list, ty: str, sfx: str, wp: str) -> str:
    """Return the Fortran procedure that wraps one C export."""
    p = f"rm_{name}{sfx}_{pn}"
    st = f"    type({ty}), intent(inout) :: state\n"
    done = "    if (present(stat)) stat = rc\n"
    if pn == "init":
        sig = f"  subroutine {p}({'state, ' + extra + ', stat' if extra else 'state, stat'})\n{st}"
        sig += f"    real({wp}), intent(in) :: alpha\n" if extra else ""
        return sig + STAT + f"    rc = c_{name}_init{sfx}(state, {extra + ', ' if extra else ''}detail)\n{done}  end subroutine {p}\n"
    if pn == "push":
        return (f"  subroutine {p}(state, {', '.join(pargs)}, stat)\n{st}"
                f"    real({wp}), intent(in) :: {', '.join(pargs)}\n{STAT}"
                f"    rc = c_{name}_push{sfx}(state, {', '.join(pargs)}, detail)\n{done}  end subroutine {p}\n")
    if pn == "push_array":
        return (f"  subroutine {p}(state, {', '.join(a + 's' for a in pargs)}, stat)\n{st}"
                + "".join(f"    real({wp}), intent(in) :: {a}s(:)\n" for a in pargs) + STAT
                + f"    rc = c_{name}_push_array{sfx}(state, " + ", ".join(f"{a}s, int(size({a}s), c_size_t)" for a in pargs)
                + f", detail)\n{done}  end subroutine {p}\n")
    if pn == "merge":
        return (f"  subroutine {p}(state, other, stat)\n{st}    type({ty}), intent(in) :: other\n{STAT}"
                f"    rc = c_{name}_merge{sfx}(state, other, detail)\n{done}  end subroutine {p}\n")
    if pn == "count":
        return (f"  function {p}(state) result(res)\n    type({ty}), intent(in) :: state\n    integer(c_int64_t) :: res\n"
                f"    type(rm_error_detail) :: detail\n    integer(c_int32_t) :: rc\n    rc = c_{name}_count{sfx}(state, res, detail)\n  end function {p}\n")
    bd = "    integer(c_int32_t), intent(in) :: bias\n" if bias else ""
    return (f"  function {p}(state{', bias' if bias else ''}, stat) result(res)\n    type({ty}), intent(in) :: state\n{bd}"
            f"    integer(c_int32_t), intent(out), optional :: stat\n    real({wp}) :: res\n"
            f"    type(rm_error_detail) :: detail\n    integer(c_int32_t) :: rc\n"
            f"    res = ieee_value(res, ieee_quiet_nan)\n"
            f"    rc = c_{name}_{pn}{sfx}(state, {'bias, ' if bias else ''}res, detail)\n{done}  end function {p}\n")


def main() -> None:
    """Build the module text."""
    types, ifaces, procs = [], [], []
    for name, cname, extra, pargs, merge, getters in KINDS:
        for sfx in ("", "_f32"):
            ty = f"rm_{name}{sfx}"
            wp = "c_float" if sfx else "c_double"
            types += [f"  type, bind(c) :: {ty}", "    integer(c_int64_t) :: words(8) = 0", f"  end type {ty}", ""]
            ifaces += interfaces(name, f"rm_stats_{cname}", extra, pargs, merge, getters, ty, sfx, wp)
            ops = [(n, 0) for n in ("init", "push", "push_array", *(["merge"] if merge else []), "count")] + list(getters)
            procs += [wrapper(pn, bias, name, extra, pargs, ty, sfx, wp) for pn, bias in ops]
    pub = ", &\n    ".join(p.split("\n")[0].split()[1].split("(")[0] for p in procs)
    text = ("! Generated by fortran/gen/gen_streaming.py. The state is a plain record of 64 bytes owned by the caller.\n"
            "module ricemath_stats_streaming\n  use, intrinsic :: iso_c_binding\n  use, intrinsic :: ieee_arithmetic\n"
            "  use ricemath_stats_types\n  implicit none\n  private\n  public :: rm_moments, rm_moments_f32, rm_weighted, rm_weighted_f32, &\n"
            "    rm_covariance, rm_covariance_f32, rm_exponential, rm_exponential_f32, &\n    " + pub + "\n\n"
            + "\n".join(types) + "  interface\n" + "\n".join(ifaces) + "\n  end interface\n\ncontains\n\n" + "\n".join(procs)
            + "end module ricemath_stats_streaming\n")
    OUT.write_text(text)


if __name__ == "__main__":
    main()
