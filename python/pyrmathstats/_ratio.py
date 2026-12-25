"""Ratio of two sample means with Fieller limits, over the C ABI.

Each function has an f64 form and an `_f32` twin. The result says which shape the limits have in
`kind`; a limit that does not exist is `None`, never a number.
"""

import ctypes as ct
from collections.abc import Callable
from dataclasses import make_dataclass
from enum import IntEnum

from ._analysis import _array, _call

Variances = IntEnum("Variances", {"POOLED": 0, "WELCH": 1})
RatioResult = make_dataclass(
    "RatioResult",
    [
        ("ratio", float),
        ("df", float),
        ("t_quantile", float),
        ("kind", str),
        ("lower", float | None),
        ("upper", float | None),
        ("up_to", float | None),
        ("from_", float | None),
    ],
    frozen=True,
)
_KINDS = ("bounded", "outside", "at_most", "at_least", "unlimited")
_FIELDS = ("ratio", "df", "t_quantile", "lower", "upper", "up_to", "from")
_N, _I = ct.c_size_t, ct.c_int32


def _result(scalar: type) -> type:
    """Return the C result record of the float type."""
    fields = [*((f, scalar) for f in _FIELDS), ("kind", _I)]
    return type("RatioC", (ct.Structure,), {"_fields_": fields})


def _wrap(out: ct.Structure) -> object:
    """Return the public result; a NaN limit becomes None."""
    value = {f: getattr(out, f) for f, _ in out._fields_}
    limit = {f: None if value[f] != value[f] else value[f] for f in _FIELDS[3:]}
    return RatioResult(
        value["ratio"],
        value["df"],
        value["t_quantile"],
        _KINDS[out.kind],
        limit["lower"],
        limit["upper"],
        limit["up_to"],
        limit["from"],
    )


def _make(base: str, suffix: str, scalar: type) -> Callable[..., object]:
    """Return the public function `base` with `suffix` ("" or "_f32") over `scalar`."""
    name, pointer, record = f"rm_stats_{base}{suffix}", ct.POINTER(scalar), _result(scalar)

    def public(*args: object) -> object:
        out = record()
        if base == "ratio_of_means_from_summary":
            m1, s1, n1, m2, s2, n2, variances, confidence = args
            slots = [(scalar, m1), (scalar, s1), (_N, n1), (scalar, m2), (scalar, s2), (_N, n2)]
            slots += [(_I, int(variances)), (scalar, confidence)]
        else:
            x, y = args[0], args[1]
            slots = [(pointer, _array(scalar, x)), (_N, len(x))]
            slots += [(pointer, _array(scalar, y)), (_N, len(y))]
            if base == "ratio_of_means":
                slots.append((_I, int(args[2])))
            slots.append((scalar, args[-1]))
        slots.append((ct.c_void_p, ct.byref(out)))
        _call(name, [k for k, _ in slots], [v for _, v in slots])
        return _wrap(out)

    public.__name__ = base + suffix
    public.__doc__ = (
        f"Call {name}; inputs are copied, a failure raises the package error and a limit that "
        "does not exist is None."
    )
    return public


NAMES = ["ratio_of_means", "ratio_of_means_from_summary", "ratio_of_means_paired"]
RECORDS = {"RatioResult": RatioResult, "Variances": Variances}
RATIO = {
    base + suffix: _make(base, suffix, scalar)
    for base in NAMES
    for suffix, scalar in (("", ct.c_double), ("_f32", ct.c_float))
}
assert _native.LIB is not None
