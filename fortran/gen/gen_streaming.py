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


def main() -> None:
    """Build the module text."""
    types, ifaces, procs = [], [], []
    for kind in KINDS:
        name, cname, extra, pargs, merge, getters = kind
        for sfx in ("", "_f32"):
            ty = f"rm_{name}{sfx}"
            wp = "c_float" if sfx else "c_double"
            types += [f"  type, bind(c) :: {ty}", "    integer(c_int64_t) :: words(8) = 0", f"  end type {ty}", ""]
            c = f"rm_stats_{cname}"
            d = "type(rm_error_detail), intent(inout) :: detail"
            decl = f"type({ty}), intent(inout) :: state"
            ifaces.append(f"    integer(c_int32_t) function c_{name}_init{sfx}(state, {extra + ', ' if extra else ''}detail) &\n"
                          f"        bind(c, name='{c}_init{sfx}')\n      import\n      {decl}\n"
                          + (f"      real({wp}), value :: alpha\n" if extra else "") + f"      {d}\n    end function")
            pd = "\n".join(f"      real({wp}), value :: {a}" for a in pargs)
            ifaces.append(f"    integer(c_int32_t) function c_{name}_push{sfx}(state, {', '.join(pargs)}, detail) &\n"
                          f"        bind(c, name='{c}_push{sfx}')\n      import\n      {decl}\n{pd}\n      {d}\n    end function")
            arr = "".join(f"      real({wp}), intent(in) :: {a}(*)\n      integer(c_size_t), value :: {a}_len\n" for a in pargs)
            ifaces.append(f"    integer(c_int32_t) function c_{name}_push_array{sfx}(state, "
                          + ", ".join(f"{a}, {a}_len" for a in pargs) + f", detail) &\n"
                          f"        bind(c, name='{c}_push_array{sfx}')\n      import\n      {decl}\n{arr}      {d}\n    end function")
            if merge:
                ifaces.append(f"    integer(c_int32_t) function c_{name}_merge{sfx}(state, other, detail) &\n"
                              f"        bind(c, name='{c}_merge{sfx}')\n      import\n      {decl}\n"
                              f"      type({ty}), intent(in) :: other\n      {d}\n    end function")
            ifaces.append(f"    integer(c_int32_t) function c_{name}_count{sfx}(state, out, detail) &\n"
                          f"        bind(c, name='{c}_count{sfx}')\n      import\n      type({ty}), intent(in) :: state\n"
                          f"      integer(c_int64_t), intent(out) :: out\n      {d}\n    end function")
            for g, bias in getters:
                bd = "      integer(c_int32_t), value :: bias\n" if bias else ""
                ba = "bias, " if bias else ""
                ifaces.append(f"    integer(c_int32_t) function c_{name}_{g}{sfx}(state, {ba}out, detail) &\n"
                              f"        bind(c, name='{c}_{g}{sfx}')\n      import\n      type({ty}), intent(in) :: state\n{bd}"
                              f"      real({wp}), intent(out) :: out\n      {d}\n    end function")
            # wrappers
            tb = [("init", None), ("push", None), ("push_array", None)] + ([("merge", None)] if merge else []) + [("count", None)] + [(g, b) for g, b in getters]
            pre = f"rm_{name}{sfx}"
            for pn, bias in tb:
                p = f"{pre}_{pn}"
                if pn == "init":
                    args = (f"state, {extra}, stat" if extra else "state, stat")
                    sig = f"  subroutine {p}({args})\n    type({ty}), intent(inout) :: state\n"
                    if extra:
                        sig += f"    real({wp}), intent(in) :: alpha\n"
                    sig += "    integer(c_int32_t), intent(out), optional :: stat\n    type(rm_error_detail) :: detail\n    integer(c_int32_t) :: rc\n"
                    call = f"c_{name}_init{sfx}(state, {extra + ', ' if extra else ''}detail)"
                    sig += f"    rc = {call}\n    if (present(stat)) stat = rc\n  end subroutine {p}\n"
                elif pn == "push":
                    sig = (f"  subroutine {p}(state, {', '.join(pargs)}, stat)\n    type({ty}), intent(inout) :: state\n"
                           f"    real({wp}), intent(in) :: {', '.join(pargs)}\n    integer(c_int32_t), intent(out), optional :: stat\n"
                           f"    type(rm_error_detail) :: detail\n    integer(c_int32_t) :: rc\n"
                           f"    rc = c_{name}_push{sfx}(state, {', '.join(pargs)}, detail)\n    if (present(stat)) stat = rc\n  end subroutine {p}\n")
                elif pn == "push_array":
                    sig = (f"  subroutine {p}(state, {', '.join(a + 's' for a in pargs)}, stat)\n    type({ty}), intent(inout) :: state\n"
                           + "".join(f"    real({wp}), intent(in) :: {a}s(:)\n" for a in pargs)
                           + "    integer(c_int32_t), intent(out), optional :: stat\n    type(rm_error_detail) :: detail\n    integer(c_int32_t) :: rc\n"
                           + f"    rc = c_{name}_push_array{sfx}(state, "
                           + ", ".join(f"{a}s, int(size({a}s), c_size_t)" for a in pargs) + ", detail)\n"
                           + f"    if (present(stat)) stat = rc\n  end subroutine {p}\n")
                elif pn == "merge":
                    sig = (f"  subroutine {p}(state, other, stat)\n    type({ty}), intent(inout) :: state\n    type({ty}), intent(in) :: other\n"
                           f"    integer(c_int32_t), intent(out), optional :: stat\n    type(rm_error_detail) :: detail\n    integer(c_int32_t) :: rc\n"
                           f"    rc = c_{name}_merge{sfx}(state, other, detail)\n    if (present(stat)) stat = rc\n  end subroutine {p}\n")
                elif pn == "count":
                    sig = (f"  function {p}(state) result(res)\n    type({ty}), intent(in) :: state\n    integer(c_int64_t) :: res\n"
                           f"    type(rm_error_detail) :: detail\n    integer(c_int32_t) :: rc\n    rc = c_{name}_count{sfx}(state, res, detail)\n  end function {p}\n")
                else:
                    ba = ", bias" if bias else ""
                    bd = "    integer(c_int32_t), intent(in) :: bias\n" if bias else ""
                    cb = "bias, " if bias else ""
                    sig = (f"  function {p}(state{ba}, stat) result(res)\n    type({ty}), intent(in) :: state\n{bd}"
                           f"    integer(c_int32_t), intent(out), optional :: stat\n    real({wp}) :: res\n"
                           f"    type(rm_error_detail) :: detail\n    integer(c_int32_t) :: rc\n"
                           f"    res = ieee_value(res, ieee_quiet_nan)\n"
                           f"    rc = c_{name}_{pn}{sfx}(state, {cb}res, detail)\n    if (present(stat)) stat = rc\n  end function {p}\n")
                procs.append(sig)
    names = []
    for p in procs:
        first = p.split("\n")[0].split()
        names.append(first[1] if first[0] != "function" else first[1])
    pub = ", &\n    ".join(n.split("(")[0] for n in names)
    text = ("! Generated by fortran/gen/gen_streaming.py. The state is a plain record of 64 bytes owned by the caller.\n"
            "module ricemath_stats_streaming\n  use, intrinsic :: iso_c_binding\n  use, intrinsic :: ieee_arithmetic\n"
            "  use ricemath_stats_types\n  implicit none\n  private\n  public :: rm_moments, rm_moments_f32, rm_weighted, rm_weighted_f32, &\n"
            "    rm_covariance, rm_covariance_f32, rm_exponential, rm_exponential_f32, &\n    " + pub + "\n\n"
            + "\n".join(types) + "  interface\n" + "\n".join(ifaces) + "\n  end interface\n\ncontains\n\n" + "\n".join(procs)
            + "end module ricemath_stats_streaming\n")
    OUT.write_text(text)


if __name__ == "__main__":
    main()
