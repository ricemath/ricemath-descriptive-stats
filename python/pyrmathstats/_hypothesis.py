"""t tests, one-way ANOVA, Kruskal-Wallis and variance tests over the C ABI.

Each function has an f64 form and an `_f32` twin. Groups are a list of sequences; they cross the
C boundary as one flat array of values plus an array of group sizes. Inputs are copied. A result
with several values is a frozen dataclass.
"""

import ctypes as ct
from collections.abc import Callable, Sequence
from dataclasses import make_dataclass

from . import _native
from ._errors import check
from ._native import ErrorDetail

_RECORDS = {
    "TTestResult": "statistic df p_two_sided p_less p_greater estimate standard_error ci_low ci_high",
    "AnovaResult": "ss_between ss_within ss_total df_between df_within ms_between ms_within f "
    "p_value eta_squared omega_squared",
    "KruskalWallisResult": "h df p_value tie_correction",
    "FTestResult": "statistic df1 df2 p_less p_greater p_two_sided",
    "LeveneResult": "statistic df1 df2 p",
    "BartlettResult": "statistic df p",
}
RECORDS = {
    name: make_dataclass(name, [(f, float) for f in fields.split()], frozen=True)
    for name, fields in _RECORDS.items()
}
_VARIANCES = {"pooled": 0, "welch": 1}
_CENTRES = {"mean": 0, "median": 1, "trimmed": 2}
_Z, _S, _I = ct.c_size_t, ct.POINTER(ct.c_size_t), ct.c_int32


def _array(kind: type, values: Sequence[float]) -> ct.Array:
    """Return a per-call C copy of a sequence; an empty one still gives a valid pointer."""
    return (kind * max(len(values), 1))(*values)


def _code(table: dict[str, int], value: object, name: str) -> int:
    """Return the C code of a name, or an integer code unchanged."""
    if isinstance(value, str):
        if value not in table:
            message = f"{name} must be one of {sorted(table)}"
            raise ValueError(message)
        return table[value]
    return int(value)


def _flat(groups: Sequence[Sequence[float]], scalar: type) -> tuple[ct.Array, int, ct.Array, int]:
    """Return the flat values, their count, the group sizes and the number of groups."""
    values = [v for g in groups for v in g]
    sizes = [len(g) for g in groups]
    return _array(scalar, values), len(values), _array(_Z, sizes), len(sizes)


def _struct(scalar: type, name: str) -> type:
    """Return the C record of one result type and float type."""
    fields = [(f, scalar) for f in _RECORDS[name].split()]
    return type(name, (ct.Structure,), {"_fields_": fields})


def _make(base: str, suffix: str, scalar: type) -> Callable:
    """Return the public function of one C export and one float type."""
    pointer, record = ct.POINTER(scalar), None
    result_name = {
        "t_test": "TTestResult",
        "anova": "AnovaResult",
        "kruskal": "KruskalWallisResult",
        "f_test": "FTestResult",
        "levene": "LeveneResult",
        "brown": "LeveneResult",
        "bartlett": "BartlettResult",
    }
    key = next((k for k in result_name if base.startswith(k)), None)
    if key is not None:
        record = result_name[key]
    out_type = _struct(scalar, record) if record else scalar
    out_kind = ct.POINTER(out_type)

    def call(kinds: list[type], arguments: list[object]) -> object:
        out = out_type()
        function = getattr(_native.LIB, f"rm_stats_{base}{suffix}")
        function.restype = ct.c_int32
        function.argtypes = [*kinds, out_kind, ct.POINTER(ErrorDetail)]
        detail = ErrorDetail()
        check(function(*arguments, ct.byref(out), ct.byref(detail)), detail)
        if record is None:
            return out.value
        return RECORDS[record](*(getattr(out, f) for f, _ in out_type._fields_))

    def two(x: Sequence[float], y: Sequence[float], *rest: object) -> tuple:
        return (_array(scalar, x), len(x), _array(scalar, y), len(y), *rest)

    kinds_xy = [pointer, _Z, pointer, _Z]
    if base == "t_test_one_sample":

        def public(x: Sequence[float], mu0: float, confidence: float = 0.95) -> object:
            return call([pointer, _Z, scalar, scalar], [_array(scalar, x), len(x), mu0, confidence])

    elif base == "t_test_two_sample":

        def public(x, y, variances: object = "welch", confidence: float = 0.95) -> object:
            code = _code(_VARIANCES, variances, "variances")
            return call([*kinds_xy, _I, scalar], [*two(x, y), code, confidence])

    elif base == "t_test_paired":

        def public(x, y, confidence: float = 0.95) -> object:
            return call([*kinds_xy, scalar], [*two(x, y), confidence])

    elif base == "t_test_one_sample_from_summary":

        def public(mean: float, sd: float, n: int, mu0: float, confidence: float = 0.95) -> object:
            return call([scalar, scalar, _Z, scalar, scalar], [mean, sd, n, mu0, confidence])

    elif base == "t_test_two_sample_from_summary":

        def public(mean1, sd1, n1, mean2, sd2, n2, variances="welch", confidence=0.95) -> object:
            code = _code(_VARIANCES, variances, "variances")
            kinds = [scalar, scalar, _Z, scalar, scalar, _Z, _I, scalar]
            return call(kinds, [mean1, sd1, n1, mean2, sd2, n2, code, confidence])

    elif base in ("cohen_d", "hedges_g", "f_test_variances"):

        def public(x: Sequence[float], y: Sequence[float]) -> object:
            return call(kinds_xy, two(x, y))

    elif base == "anova_one_way":

        def public(groups: Sequence[Sequence[float]]) -> object:
            return call([pointer, _Z, _S, _Z], list(_flat(groups, scalar)))

    elif base == "anova_one_way_from_summary":

        def public(n: Sequence[int], mean: Sequence[float], sd: Sequence[float]) -> object:
            arguments = [_array(_Z, n), _array(scalar, mean), _array(scalar, sd), len(n)]
            return call([_S, pointer, pointer, _Z], arguments)

    elif base == "kruskal_wallis":

        def public(groups: Sequence[Sequence[float]]) -> object:
            values, count, sizes, k = _flat(groups, scalar)
            scratch, order = _array(scalar, [0.0] * (2 * count)), _array(_Z, [0] * count)
            kinds = [pointer, _Z, _S, _Z, pointer, _Z, _S, _Z]
            return call(kinds, [values, count, sizes, k, scratch, 2 * count, order, count])

    elif base == "levene":

        def public(groups: Sequence[Sequence[float]], centre: object = "mean", trim: float = 0.0):
            values, count, sizes, k = _flat(groups, scalar)
            work = _array(scalar, [0.0] * count)
            code = _code(_CENTRES, centre, "centre")
            kinds = [pointer, _Z, _S, _Z, _I, scalar, pointer, _Z]
            return call(kinds, [values, count, sizes, k, code, trim, work, count])

    elif base == "brown_forsythe":

        def public(groups: Sequence[Sequence[float]]) -> object:
            values, count, sizes, k = _flat(groups, scalar)
            work = _array(scalar, [0.0] * count)
            return call([pointer, _Z, _S, _Z, pointer, _Z], [values, count, sizes, k, work, count])

    elif base == "bartlett":

        def public(groups: Sequence[Sequence[float]]) -> object:
            return call([pointer, _Z, _S, _Z], list(_flat(groups, scalar)))

    else:

        def public(n: Sequence[int], variance: Sequence[float]) -> object:
            arguments = [_array(_Z, n), _array(scalar, variance), len(n)]
            return call([_S, pointer, _Z], arguments)

    public.__name__ = base + suffix
    public.__doc__ = f"Call rm_stats_{base}{suffix}; inputs are copied and a failure raises."
    return public


NAMES = [
    "t_test_one_sample",
    "t_test_two_sample",
    "t_test_paired",
    "t_test_one_sample_from_summary",
    "t_test_two_sample_from_summary",
    "cohen_d",
    "hedges_g",
    "anova_one_way",
    "anova_one_way_from_summary",
    "kruskal_wallis",
    "f_test_variances",
    "levene",
    "brown_forsythe",
    "bartlett",
    "bartlett_from_summary",
]
HYPOTHESIS = {
    base + suffix: _make(base, suffix, scalar)
    for base in NAMES
    for suffix, scalar in (("", ct.c_double), ("_f32", ct.c_float))
}
