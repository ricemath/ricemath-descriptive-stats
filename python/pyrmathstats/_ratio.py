"""Ratio of two sample means with Fieller limits, over the C ABI.

Each function has an f64 form and an `_f32` twin. The result says which shape the limits have in
`kind`; a limit that does not exist is `None`, never a number.
"""

import ctypes as ct
from collections.abc import Callable, Sequence
from dataclasses import dataclass
from enum import IntEnum
from typing import Any, cast

from ._analysis import _array, _call

Variances = IntEnum("Variances", {"POOLED": 0, "WELCH": 1})


@dataclass(frozen=True)
class RatioResult:
    """The ratio, its degrees of freedom, the shape of the limits and the limits."""

    ratio: float
    df: float
    t_quantile: float
    kind: str
    lower: float | None
    upper: float | None
    up_to: float | None
    from_: float | None


_KINDS = ("bounded", "outside", "at_most", "at_least", "unlimited")
_FIELDS = ("ratio", "df", "t_quantile", "lower", "upper", "up_to", "from")
_N, _I = ct.c_size_t, ct.c_int32


def _result(scalar: type) -> type:
    """Return the C result record of the float type."""
    fields: list[Any] = [*((f, scalar) for f in _FIELDS), ("kind", _I)]
    return type("RatioC", (ct.Structure,), {"_fields_": fields})


def _wrap(out: ct.Structure) -> RatioResult:
    """Return the public result; a NaN limit becomes None."""
    value = {f: getattr(out, f) for f in _FIELDS}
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


def _make(base: str, suffix: str, scalar: type) -> Callable[..., RatioResult]:
    """Return the public function `base` with `suffix` ("" or "_f32") over `scalar`."""
    name, pointer, record = (
        f"rm_stats_{base}{suffix}",
        ct.POINTER(scalar),
        _result(scalar),
    )

    def public(*args: float | Sequence[float]) -> RatioResult:
        """Call the C function; a limit that does not exist is None."""
        out = record()
        if base == "ratio_of_means_from_summary":
            m1, s1, n1, m2, s2, n2, variances, confidence = cast(
                "tuple[float, ...]", args
            )
            slots = [
                (scalar, m1),
                (scalar, s1),
                (_N, int(n1)),
                (scalar, m2),
                (scalar, s2),
            ]
            slots += [(_N, int(n2)), (_I, int(variances)), (scalar, confidence)]
        else:
            x, y = cast("Sequence[float]", args[0]), cast("Sequence[float]", args[1])
            slots = [(pointer, _array(scalar, x)), (_N, len(x))]
            slots += [(pointer, _array(scalar, y)), (_N, len(y))]
            if base == "ratio_of_means":
                slots.append((_I, int(cast("float", args[2]))))
            slots.append((scalar, cast("float", args[-1])))
        slots.append((ct.c_void_p, ct.byref(out)))
        _call(name, [k for k, _ in slots], [v for _, v in slots])
        return _wrap(out)

    public.__name__ = base + suffix
    return public


NAMES = ["ratio_of_means", "ratio_of_means_from_summary", "ratio_of_means_paired"]
RECORDS = {"RatioResult": RatioResult, "Variances": Variances}
RATIO = {
    base + suffix: _make(base, suffix, scalar)
    for base in NAMES
    for suffix, scalar in (("", ct.c_double), ("_f32", ct.c_float))
}
