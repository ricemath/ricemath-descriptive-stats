"""Chi-square, G and McNemar tests, association measures and adjusted p-values over the C ABI.

Each function has an f64 form and an `_f32` twin. Tables are sequences of rows of counts and are
copied to row-major C arrays. A failure raises the package error.
"""

import ctypes as ct
from collections.abc import Callable, Sequence
from dataclasses import make_dataclass
from itertools import chain

from ._errors import check
from ._native import LIB, ErrorDetail

CategoricalTest = make_dataclass(
    "CategoricalTest",
    [("statistic", float), ("df", float), ("p_value", float), ("min_expected", float)],
    frozen=True,
)
TestResult = make_dataclass("TestResult", [("statistic", float), ("p_value", float)], frozen=True)
_METHODS = {
    "bonferroni": 0,
    "sidak": 1,
    "holm": 2,
    "holm-sidak": 3,
    "hochberg": 4,
    "bh": 5,
    "by": 6,
}
_FIELDS = ("statistic", "df", "p_value", "min_expected")
_U64, _SIZE, _I32 = ct.c_uint64, ct.c_size_t, ct.c_int32


def method_code(method: str) -> int:
    """Return the C code of a method name; capitals and underscores are accepted."""
    key = method.strip().lower().replace("_", "-") if isinstance(method, str) else None
    if key not in _METHODS:
        message = f"method must be one of {', '.join(_METHODS)}"
        raise ValueError(message)
    return _METHODS[key]


def _array(kind: type[ct._SimpleCData], values: Sequence) -> ct.Array:
    """Return a per-call C copy of a sequence; an empty one still gives a valid pointer."""
    return (kind * max(len(values), 1))(*values)


def _counts(values: Sequence[int]) -> ct.Array:
    """Copy counts; a value that is not an integer from 0 to 2^64 - 1 is an error."""
    if any(not isinstance(v, int) or isinstance(v, bool) or not 0 <= v < 2**64 for v in values):
        message = "counts must be integers from 0 to 2^64 - 1"
        raise ValueError(message)
    return _array(_U64, values)


def _grid(table: Sequence[Sequence[int]]) -> tuple[ct.Array, int, int]:
    """Copy a table of rows to a row-major C array with its row and column counts."""
    rows = [list(r) for r in table]
    cols = len(rows[0]) if rows else 0
    if any(len(r) != cols for r in rows):
        message = "table rows must have the same length"
        raise ValueError(message)
    return _counts(list(chain.from_iterable(rows))), len(rows), cols


def _call(name: str, args: list, argtypes: list) -> None:
    """Call one export with the detail struct last and raise on a nonzero status."""
    function = getattr(LIB, name)
    function.restype, function.argtypes = _I32, [*argtypes, ct.POINTER(ErrorDetail)]
    detail = ErrorDetail()
    check(function(*args, ct.byref(detail)), detail)


def _result(fields: Sequence[str], scalar: type) -> tuple[type, type]:
    """Return a C result struct of the fields and a pointer type to it."""
    struct = type("Out", (ct.Structure,), {"_fields_": [(f, scalar) for f in fields]})
    return struct, ct.POINTER(struct)


def _make_adjust(name: str, ptr: type, scalar: type, base: str) -> Callable:
    """Build `p_adjust` or `reject` of one float type."""

    def p_adjust(p: Sequence[float], method: str = "holm") -> object:
        code, pv = method_code(method), _array(scalar, p)
        out, work = _array(scalar, [0] * len(p)), _array(_SIZE, [0] * len(p))
        types = [ptr, _SIZE, _I32, ptr, _SIZE, ct.POINTER(_SIZE), _SIZE]
        _call(name, [pv, len(p), code, out, len(p), work, len(p)], types)
        return list(out)[: len(p)]

    def reject(p: Sequence[float], alpha: float, method: str = "holm") -> object:
        code, pv = method_code(method), _array(scalar, p)
        flags, work, count = (
            _array(ct.c_uint8, [0] * len(p)),
            _array(_SIZE, [0] * len(p)),
            _SIZE(),
        )
        types = [ptr, _SIZE, scalar, _I32, ct.POINTER(ct.c_uint8), _SIZE]
        types += [ct.POINTER(_SIZE), _SIZE, ct.POINTER(_SIZE)]
        args = [pv, len(p), alpha, code, flags, len(p), work, len(p), ct.byref(count)]
        _call(name, args, types)
        return [bool(f) for f in list(flags)[: len(p)]]

    return p_adjust if base == "p_adjust" else reject


def _make(base: str, suffix: str, scalar: type) -> Callable:
    """Build one public function of the base name for one float type."""
    name, ptr = f"rm_stats_{base}{suffix}", ct.POINTER(scalar)

    def gof(
        observed: Sequence[int],
        expected: Sequence[float],
        estimated_parameters: int = 0,
    ) -> object:
        o, e = _counts(observed), _array(scalar, expected)
        struct, pointer = _result(_FIELDS, scalar)
        out = struct()
        types = [ct.POINTER(_U64), _SIZE, ptr, _SIZE, _SIZE, pointer]
        args = [o, len(observed), e, len(expected), estimated_parameters, ct.byref(out)]
        _call(name, args, types)
        return CategoricalTest(*(getattr(out, f) for f in _FIELDS))

    def uniform(observed: Sequence[int]) -> object:
        struct, pointer = _result(_FIELDS, scalar)
        out = struct()
        args = [_counts(observed), len(observed), ct.byref(out)]
        _call(name, args, [ct.POINTER(_U64), _SIZE, pointer])
        return CategoricalTest(*(getattr(out, f) for f in _FIELDS))

    def independence(table: Sequence[Sequence[int]], *, yates: bool = False) -> object:
        t, r, c = _grid(table)
        struct, pointer = _result(_FIELDS, scalar)
        out = struct()
        args = [
            t,
            r,
            c,
            *([int(yates)] if base == "chi_square_independence" else []),
        ]
        types = [ct.POINTER(_U64), _SIZE, _SIZE]
        types += [_I32] if base == "chi_square_independence" else []
        _call(name, [*args, ct.byref(out)], [*types, pointer])
        return CategoricalTest(*(getattr(out, f) for f in _FIELDS))

    def scalar_of_table(table: Sequence[Sequence[int]]) -> object:
        t, r, c = _grid(table)
        out = scalar()
        _call(
            name,
            [t, r, c, ct.byref(out)],
            [ct.POINTER(_U64), _SIZE, _SIZE, ptr],
        )
        return out.value

    def expected_counts(table: Sequence[Sequence[int]]) -> object:
        t, r, c = _grid(table)
        out = _array(scalar, [0] * (r * c))
        _call(
            name,
            [t, r, c, out, r * c],
            [ct.POINTER(_U64), _SIZE, _SIZE, ptr, _SIZE],
        )
        return [[out[i * c + j] for j in range(c)] for i in range(r)]

    def phi(a: int, b: int, c: int, d: int) -> object:
        _counts([a, b, c, d])
        out = scalar()
        _call(name, [a, b, c, d, ct.byref(out)], [_U64] * 4 + [ptr])
        return out.value

    def mcnemar(b: int, c: int, *, exact: bool = False) -> object:
        _counts([b, c])
        struct, pointer = _result(("statistic", "p_value"), scalar)
        out = struct()
        _call(
            name,
            [b, c, int(exact), ct.byref(out)],
            [_U64, _U64, _I32, pointer],
        )
        return TestResult(out.statistic, out.p_value)

    table = {
        "chi_square_gof": gof,
        "g_test_gof": gof,
        "chi_square_gof_uniform": uniform,
        "chi_square_independence": independence,
        "g_test_independence": independence,
        "cramers_v": scalar_of_table,
        "expected_counts": expected_counts,
        "phi_coefficient": phi,
        "mcnemar": mcnemar,
    }
    public = table.get(base) or _make_adjust(name, ptr, scalar, base)
    public.__name__ = f"{base}{suffix}"
    public.__doc__ = f"Call {name}; inputs are copied and a failure raises the package error."
    return public


NAMES = [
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
]
COUNTS = {
    base + suffix: _make(base, suffix, scalar)
    for base in NAMES
    for suffix, scalar in (("", ct.c_double), ("_f32", ct.c_float))
}
RECORDS = {"CategoricalTest": CategoricalTest}
