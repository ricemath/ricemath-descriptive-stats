"""One public name, four forms: the form follows the types of the real arguments.

All `float`: the plain function, with the bits it had before. An `int` or a `Fraction` with no
`float`: the ratio form of the C library (the integer form when every real is an `int`). A `float`
beside an `int` or a `Fraction`: the plain function, and each `int` must be exact in a float.
`numpy.float32` in all of them: the `f32` function. `bool` is refused. The table in `_forms` is
written by tools/gen_python_forms.py from docs/number-forms.tsv.
"""

import ctypes as ct
import functools
import itertools
from collections.abc import Callable, MutableMapping
from fractions import Fraction
from typing import Any

from . import _errors
from ._forms import FORMS, NO_FORM
from ._native import LIB, ErrorDetail

__all__ = ["FORMS", "NO_FORM", "install"]


class _Ratio(ct.Structure):
    _fields_ = [("num", ct.c_int64), ("den", ct.c_int64)]


_INT64 = 2**63
_FIELDS = {
    "Interval": ["lower", "upper"],
    "TTestResult": [
        *("statistic", "df", "p_two_sided", "p_less", "p_greater"),
        *("estimate", "standard_error", "ci_low", "ci_high"),
    ],
}
_CODES = {
    "variances": {"pooled": 0, "welch": 1},
    "alternative": {"two_sided": 0, "less": 1, "greater": 2},
    "censoring": {"right": 0, "left": 1},
}


def _is_f32(value: object) -> bool:
    """Tell a `numpy.float32` with no import of numpy."""
    kind = type(value)
    return kind.__module__ == "numpy" and kind.__name__ == "float32"


def _leaves(args: tuple, kinds: list[str]) -> list[Any]:
    """Return the flat argument list; a tuple of a summary is opened, a table is kept."""
    flat: list[object] = []
    for arg in args:
        slot = kinds[len(flat)] if len(flat) < len(kinds) else "size"
        if isinstance(arg, (tuple, list)) and slot != "table":
            flat.extend(arg)
        else:
            flat.append(arg)
    return flat


def _rebuild(args: tuple, flat: list[Any], kinds: list[str]) -> list[Any]:
    """Put the converted leaves back into the shape of the original arguments."""
    out, at = [], 0
    for arg in args:
        if isinstance(arg, (tuple, list)) and kinds[at] != "table":
            out.append(type(arg)(flat[at : at + len(arg)]))
            at += len(arg)
        else:
            out.append(flat[at])
            at += 1
    return out


def _float(value: int | Fraction) -> float:
    """Return an int as a float that holds it exactly, or raise."""
    result = float(value)
    if isinstance(value, int) and int(result) != value:
        message = f"the integer {value} is not exact in a float"
        raise OverflowError(message)
    return result


def _ratio(value: float | Fraction) -> _Ratio:
    """Return a C ratio of an int or a Fraction."""
    fraction = Fraction(value)
    if not (-_INT64 <= fraction.numerator < _INT64 and fraction.denominator < _INT64):
        message = f"{value} does not fit a ratio of two 64-bit integers"
        raise OverflowError(message)
    return _Ratio(fraction.numerator, fraction.denominator)


def _integer(value: int) -> int:
    """Return an int that fits 64 bits, or raise."""
    if not -_INT64 <= value < _INT64:
        message = f"{value} does not fit a 64-bit integer"
        raise OverflowError(message)
    return value


def _code(slot: str, value: object) -> int:
    table = _CODES.get(slot, {})
    if isinstance(value, str):
        if value not in table:
            message = f"{slot} must be one of {sorted(table)}"
            raise ValueError(message)
        return table[value]
    return int(value)  # type: ignore[call-overload]


def _call_c(
    name: str, flat: list[Any], form: tuple, records: dict[str, Any], suffix: str
) -> object:
    """Call `rm_stats_<name>_<suffix>` and return its result."""
    names, kinds, out = form
    function = getattr(LIB, f"rm_stats_{name}_{suffix}")
    record = records.get(out)
    fields = _FIELDS.get(out, [])
    struct_type = None
    if record is not None:
        struct_type = type("Out", (ct.Structure,), {"_fields_": [(f, ct.c_double) for f in fields]})
    values: list[Any] = []
    types: list[object] = []
    for slot, kind, value in zip(names, kinds, flat, strict=True):
        if kind == "real":
            types.append(_Ratio if suffix == "ratio" else ct.c_int64)
            values.append(_ratio(value) if suffix == "ratio" else _integer(value))
        elif kind == "size":
            types.append(ct.c_size_t)
            values.append(value)
        elif kind == "code":
            types.append(ct.c_int32)
            values.append(_code(slot, value))
        else:
            cells = list(itertools.chain.from_iterable(value))
            if len(cells) != 4 or any(not isinstance(c, int) or not 0 <= c < 2**64 for c in cells):
                message = "table must contain four uint64 counts in two rows"
                raise ValueError(message)
            types.append(ct.POINTER(ct.c_uint64))
            values.append((ct.c_uint64 * 4)(*cells))
    result = struct_type() if struct_type is not None else ct.c_double()
    detail = ErrorDetail()
    function.restype = ct.c_int32
    function.argtypes = [*types, ct.POINTER(type(result)), ct.POINTER(ErrorDetail)]
    _errors.check(function(*values, ct.byref(result), ct.byref(detail)), detail)
    if record is None:
        return result.value
    return record(*(getattr(result, f) for f in fields))


def _wrap(name: str, plain: Callable, namespace: MutableMapping[str, Any]) -> Callable:
    form = FORMS[name]
    names, kinds, _ = form
    f32 = namespace.get(name + "_f32")

    @functools.wraps(plain)
    def public(*args: object, **kwargs: object) -> object:
        if kwargs:
            bound = dict(zip(names, _leaves(args, kinds), strict=False))
            if set(kwargs) <= set(names) and not set(kwargs) & set(bound):
                args = (*_leaves(args, kinds), *(kwargs[n] for n in names[len(bound) :]))
                kwargs = {}
        if kwargs:
            return plain(*args, **kwargs)
        flat = _leaves(args, kinds)
        reals = [v for k, v in zip(kinds, flat, strict=False) if k == "real"]
        if any(isinstance(v, bool) for v in reals):
            message = "a bool is not a number here"
            raise TypeError(message)
        if len(flat) > len(kinds) or all(isinstance(v, float) for v in reals):
            return plain(*args)
        if reals and f32 is not None and all(_is_f32(v) for v in reals):
            return f32(*args)
        if (
            len(flat) == len(kinds)
            and any(isinstance(v, (int, Fraction)) for v in reals)
            and not any(isinstance(v, float) or _is_f32(v) for v in reals)
        ):
            exact = all(isinstance(v, int) for v in reals)
            records = {k: namespace[k] for k in _FIELDS}
            return _call_c(name, flat, form, records, "i64" if exact else "ratio")
        flat = [
            (_float(v) if isinstance(v, (int, Fraction)) else float(v)) if k == "real" else v
            for k, v in zip(kinds, flat, strict=False)
        ]
        return plain(*_rebuild(args, flat, kinds))

    public.__annotations__ = dict(getattr(plain, "__annotations__", {}))
    return public


def install(namespace: MutableMapping[str, Any]) -> None:
    """Replace each public name that has a form by the function that looks at its types."""
    for name in FORMS:
        if name in namespace:
            namespace[name] = _wrap(name, namespace[name], namespace)
