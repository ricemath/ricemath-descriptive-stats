"""t tests, one-way ANOVA, Kruskal-Wallis and variance tests over the C ABI.

Each function has an f64 form and an `_f32` twin. Groups are a list of sequences; they cross the
C boundary as one flat array of values plus an array of group sizes. Inputs are copied. A result
with several values is a frozen dataclass.
"""

import ctypes as ct
from collections.abc import Callable, Sequence
from dataclasses import make_dataclass
from typing import Any, TypeAlias

from . import _native
from ._errors import check
from ._native import ErrorDetail

Dyn: TypeAlias = Any

_T_FIELDS = "statistic df p_two_sided p_less p_greater estimate standard_error ci_low ci_high"
_RECORDS = {
    "TTestResult": _T_FIELDS,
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
_Z: Dyn = ct.c_size_t
_S: Dyn = ct.POINTER(ct.c_size_t)
_I: Dyn = ct.c_int32
Groups = Sequence[Sequence[float]]
Summary = tuple[float, float, int]


def _code(table: dict[str, int], value: Dyn, name: str) -> int:
    """Return the C code of a name, or an integer code unchanged."""
    if isinstance(value, str):
        if value not in table:
            message = f"{name} must be one of {sorted(table)}"
            raise ValueError(message)
        return table[value]
    return int(value)


class _Binding:
    """The C functions of this module over one float type."""

    def __init__(self, suffix: str, scalar: Dyn) -> None:
        """Remember the C name suffix and the float type."""
        self.suffix, self.scalar, self.pointer = suffix, scalar, ct.POINTER(scalar)

    def array(self, kind: Dyn, values: Sequence[float]) -> Dyn:
        """Return a per-call C copy of a sequence; an empty one still gives a valid pointer."""
        return (kind * max(len(values), 1))(*values)

    def flat(self, groups: Groups) -> list[Dyn]:
        """Return the flat values, their count, the group sizes and the number of groups."""
        values = [v for g in groups for v in g]
        sizes = [len(g) for g in groups]
        return [self.array(self.scalar, values), len(values), self.array(_Z, sizes), len(sizes)]

    def run(self, base: str, record: str | None, kinds: list[Dyn], arguments: list[Dyn]) -> Dyn:
        """Call one C function with a fresh result and detail; a failure raises."""
        fields = [(f, self.scalar) for f in _RECORDS[record].split()] if record else None
        out: Dyn = (
            type(record, (ct.Structure,), {"_fields_": fields})() if record else self.scalar()
        )
        function = getattr(_native.LIB, f"rm_stats_{base}{self.suffix}")
        function.restype = ct.c_int32
        function.argtypes = [*kinds, ct.POINTER(type(out)), ct.POINTER(ErrorDetail)]
        detail = ErrorDetail()
        check(function(*arguments, ct.byref(out), ct.byref(detail)), detail)
        if record is None:
            return out.value
        return RECORDS[record](*(getattr(out, f) for f in _RECORDS[record].split()))

    def two(self, x: Sequence[float], y: Sequence[float]) -> tuple[list[Dyn], list[Dyn]]:
        """Return the C types and values of two samples."""
        kinds = [self.pointer, _Z, self.pointer, _Z]
        return kinds, [self.array(self.scalar, x), len(x), self.array(self.scalar, y), len(y)]

    def work(self, groups: Groups) -> tuple[list[Dyn], list[Dyn]]:
        """Return the types and values of groups plus a scratch buffer of the total size."""
        values, count, sizes, k = self.flat(groups)
        kinds = [self.pointer, _Z, _S, _Z, self.pointer, _Z]
        return kinds, [values, count, sizes, k, self.array(self.scalar, [0.0] * count), count]


def _one_sample(b: Dyn, x: Sequence[float], mu0: float, confidence: float = 0.95) -> Dyn:
    kinds = [b.pointer, _Z, b.scalar, b.scalar]
    arguments = [b.array(b.scalar, x), len(x), mu0, confidence]
    return b.run("t_test_one_sample", "TTestResult", kinds, arguments)


def _two_sample(b: Dyn, x: Dyn, y: Dyn, variances: Dyn = "welch", confidence: float = 0.95) -> Dyn:
    kinds, arguments = b.two(x, y)
    kinds += [_I, b.scalar]
    arguments += [_code(_VARIANCES, variances, "variances"), confidence]
    return b.run("t_test_two_sample", "TTestResult", kinds, arguments)


def _paired(b: Dyn, x: Dyn, y: Dyn, confidence: float = 0.95) -> Dyn:
    kinds, arguments = b.two(x, y)
    return b.run("t_test_paired", "TTestResult", [*kinds, b.scalar], [*arguments, confidence])


def _one_summary(b: Dyn, summary: Summary, mu0: float, confidence: float = 0.95) -> Dyn:
    kinds = [b.scalar, b.scalar, _Z, b.scalar, b.scalar]
    arguments = [*summary, mu0, confidence]
    return b.run("t_test_one_sample_from_summary", "TTestResult", kinds, arguments)


def _two_summary(
    b: Dyn, first: Summary, second: Summary, variances: Dyn = "welch", confidence: float = 0.95
) -> Dyn:
    kinds = [b.scalar, b.scalar, _Z, b.scalar, b.scalar, _Z, _I, b.scalar]
    arguments = [*first, *second, _code(_VARIANCES, variances, "variances"), confidence]
    return b.run("t_test_two_sample_from_summary", "TTestResult", kinds, arguments)


def _effect(base: str) -> Callable[..., Dyn]:
    def call(b: Dyn, x: Dyn, y: Dyn) -> Dyn:
        kinds, arguments = b.two(x, y)
        return b.run(base, None, kinds, arguments)

    return call


def _f_test(b: Dyn, x: Dyn, y: Dyn) -> Dyn:
    kinds, arguments = b.two(x, y)
    return b.run("f_test_variances", "FTestResult", kinds, arguments)


def _groups(base: str, record: str) -> Callable[..., Dyn]:
    def call(b: Dyn, groups: Groups) -> Dyn:
        return b.run(base, record, [b.pointer, _Z, _S, _Z], b.flat(groups))

    return call


def _anova_summary(b: Dyn, n: Sequence[int], mean: Sequence[float], sd: Sequence[float]) -> Dyn:
    arguments = [b.array(_Z, n), b.array(b.scalar, mean), b.array(b.scalar, sd), len(n)]
    kinds = [_S, b.pointer, b.pointer, _Z]
    return b.run("anova_one_way_from_summary", "AnovaResult", kinds, arguments)


def _kruskal(b: Dyn, groups: Groups) -> Dyn:
    values, count, sizes, k = b.flat(groups)
    scratch = b.array(b.scalar, [0.0] * (2 * count))
    order = b.array(_Z, [0] * count)
    kinds = [b.pointer, _Z, _S, _Z, b.pointer, _Z, _S, _Z]
    arguments = [values, count, sizes, k, scratch, 2 * count, order, count]
    return b.run("kruskal_wallis", "KruskalWallisResult", kinds, arguments)


def _levene(b: Dyn, groups: Groups, centre: Dyn = "mean", trim: float = 0.0) -> Dyn:
    kinds, arguments = b.work(groups)
    kinds.insert(4, _I)
    kinds.insert(5, b.scalar)
    arguments[4:4] = [_code(_CENTRES, centre, "centre"), trim]
    return b.run("levene", "LeveneResult", kinds, arguments)


def _brown_forsythe(b: Dyn, groups: Groups) -> Dyn:
    kinds, arguments = b.work(groups)
    return b.run("brown_forsythe", "LeveneResult", kinds, arguments)


def _bartlett_summary(b: Dyn, n: Sequence[int], variance: Sequence[float]) -> Dyn:
    arguments = [b.array(_Z, n), b.array(b.scalar, variance), len(n)]
    kinds = [_S, b.pointer, _Z]
    return b.run("bartlett_from_summary", "BartlettResult", kinds, arguments)


FUNCTIONS: dict[str, Callable[..., Dyn]] = {
    "t_test_one_sample": _one_sample,
    "t_test_two_sample": _two_sample,
    "t_test_paired": _paired,
    "t_test_one_sample_from_summary": _one_summary,
    "t_test_two_sample_from_summary": _two_summary,
    "cohen_d": _effect("cohen_d"),
    "hedges_g": _effect("hedges_g"),
    "anova_one_way": _groups("anova_one_way", "AnovaResult"),
    "anova_one_way_from_summary": _anova_summary,
    "kruskal_wallis": _kruskal,
    "f_test_variances": _f_test,
    "levene": _levene,
    "brown_forsythe": _brown_forsythe,
    "bartlett": _groups("bartlett", "BartlettResult"),
    "bartlett_from_summary": _bartlett_summary,
}


def _make(base: str, suffix: str, scalar: Dyn) -> Callable[..., Dyn]:
    """Return the public function of one name and one float type."""
    binding, function = _Binding(suffix, scalar), FUNCTIONS[base]

    def public(*args: Dyn, **kwargs: Dyn) -> Dyn:
        return function(binding, *args, **kwargs)

    public.__name__ = base + suffix
    public.__doc__ = f"Call rm_stats_{base}; inputs are copied and a failure raises."
    return public


HYPOTHESIS = {
    base + suffix: _make(base, suffix, scalar)
    for base in FUNCTIONS
    for suffix, scalar in (("", ct.c_double), ("_f32", ct.c_float))
}
