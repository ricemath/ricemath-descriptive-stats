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
_Z, _S, _I = ct.c_size_t, ct.POINTER(ct.c_size_t), ct.c_int32
Groups = Sequence[Sequence[float]]
Summary = tuple[float, float, int]


def _code(table: dict[str, int], value: object, name: str) -> int:
    """Return the C code of a name, or an integer code unchanged."""
    if isinstance(value, str):
        if value not in table:
            message = f"{name} must be one of {sorted(table)}"
            raise ValueError(message)
        return table[value]
    return int(value)


class _Binding:
    """The C functions of this module over one float type; each method is one public function."""

    def __init__(self, suffix: str, scalar: type) -> None:
        """Remember the C name suffix and the float type."""
        self.suffix, self.scalar, self.pointer = suffix, scalar, ct.POINTER(scalar)

    def array(self, kind: type, values: Sequence[float]) -> ct.Array:
        """Return a per-call C copy of a sequence; an empty one still gives a valid pointer."""
        return (kind * max(len(values), 1))(*values)

    def flat(self, groups: Groups) -> list[object]:
        """Return the flat values, their count, the group sizes and the number of groups."""
        values = [v for g in groups for v in g]
        sizes = [len(g) for g in groups]
        return [self.array(self.scalar, values), len(values), self.array(_Z, sizes), len(sizes)]

    def run(
        self, base: str, record: str | None, kinds: list[type], arguments: list[object]
    ) -> object:
        """Call one C function with a fresh result and detail; a failure raises."""
        fields = [(f, self.scalar) for f in _RECORDS[record].split()] if record else None
        out = type(record, (ct.Structure,), {"_fields_": fields})() if record else self.scalar()
        function = getattr(_native.LIB, f"rm_stats_{base}{self.suffix}")
        function.restype = ct.c_int32
        function.argtypes = [*kinds, ct.POINTER(type(out)), ct.POINTER(ErrorDetail)]
        detail = ErrorDetail()
        check(function(*arguments, ct.byref(out), ct.byref(detail)), detail)
        if record is None:
            return out.value
        return RECORDS[record](*(getattr(out, f) for f, _ in out._fields_))

    def xy(self, base: str, record: str | None, x: Sequence[float], y: Sequence[float]) -> object:
        """Run a function of two samples."""
        kinds = [self.pointer, _Z, self.pointer, _Z]
        arguments = [self.array(self.scalar, x), len(x), self.array(self.scalar, y), len(y)]
        return self.run(base, record, kinds, arguments)

    def t_test_one_sample(self, x: Sequence[float], mu0: float, confidence: float = 0.95) -> object:
        kinds = [self.pointer, _Z, self.scalar, self.scalar]
        arguments = [self.array(self.scalar, x), len(x), mu0, confidence]
        return self.run("t_test_one_sample", "TTestResult", kinds, arguments)

    def t_test_two_sample(
        self,
        x: Sequence[float],
        y: Sequence[float],
        variances: object = "welch",
        confidence: float = 0.95,
    ) -> object:
        kinds = [self.pointer, _Z, self.pointer, _Z, _I, self.scalar]
        arguments = [self.array(self.scalar, x), len(x), self.array(self.scalar, y), len(y)]
        arguments += [_code(_VARIANCES, variances, "variances"), confidence]
        return self.run("t_test_two_sample", "TTestResult", kinds, arguments)

    def t_test_paired(
        self, x: Sequence[float], y: Sequence[float], confidence: float = 0.95
    ) -> object:
        kinds = [self.pointer, _Z, self.pointer, _Z, self.scalar]
        arguments = [self.array(self.scalar, x), len(x), self.array(self.scalar, y), len(y)]
        return self.run("t_test_paired", "TTestResult", kinds, [*arguments, confidence])

    def t_test_one_sample_from_summary(
        self, summary: Summary, mu0: float, confidence: float = 0.95
    ) -> object:
        kinds = [self.scalar, self.scalar, _Z, self.scalar, self.scalar]
        return self.run(
            "t_test_one_sample_from_summary", "TTestResult", kinds, [*summary, mu0, confidence]
        )

    def t_test_two_sample_from_summary(
        self,
        first: Summary,
        second: Summary,
        variances: object = "welch",
        confidence: float = 0.95,
    ) -> object:
        kinds = [self.scalar, self.scalar, _Z, self.scalar, self.scalar, _Z, _I, self.scalar]
        arguments = [*first, *second, _code(_VARIANCES, variances, "variances"), confidence]
        return self.run("t_test_two_sample_from_summary", "TTestResult", kinds, arguments)

    def cohen_d(self, x: Sequence[float], y: Sequence[float]) -> float:
        return self.xy("cohen_d", None, x, y)

    def hedges_g(self, x: Sequence[float], y: Sequence[float]) -> float:
        return self.xy("hedges_g", None, x, y)

    def f_test_variances(self, x: Sequence[float], y: Sequence[float]) -> object:
        return self.xy("f_test_variances", "FTestResult", x, y)

    def anova_one_way(self, groups: Groups) -> object:
        kinds = [self.pointer, _Z, _S, _Z]
        return self.run("anova_one_way", "AnovaResult", kinds, self.flat(groups))

    def anova_one_way_from_summary(
        self, n: Sequence[int], mean: Sequence[float], sd: Sequence[float]
    ) -> object:
        arguments = [self.array(_Z, n), self.array(self.scalar, mean)]
        arguments += [self.array(self.scalar, sd), len(n)]
        kinds = [_S, self.pointer, self.pointer, _Z]
        return self.run("anova_one_way_from_summary", "AnovaResult", kinds, arguments)

    def kruskal_wallis(self, groups: Groups) -> object:
        values, count, sizes, k = self.flat(groups)
        scratch = self.array(self.scalar, [0.0] * (2 * count))
        order = self.array(_Z, [0] * count)
        kinds = [self.pointer, _Z, _S, _Z, self.pointer, _Z, _S, _Z]
        arguments = [values, count, sizes, k, scratch, 2 * count, order, count]
        return self.run("kruskal_wallis", "KruskalWallisResult", kinds, arguments)

    def levene(self, groups: Groups, centre: object = "mean", trim: float = 0.0) -> object:
        values, count, sizes, k = self.flat(groups)
        work = self.array(self.scalar, [0.0] * count)
        kinds = [self.pointer, _Z, _S, _Z, _I, self.scalar, self.pointer, _Z]
        arguments = [values, count, sizes, k, _code(_CENTRES, centre, "centre"), trim, work, count]
        return self.run("levene", "LeveneResult", kinds, arguments)

    def brown_forsythe(self, groups: Groups) -> object:
        values, count, sizes, k = self.flat(groups)
        work = self.array(self.scalar, [0.0] * count)
        kinds = [self.pointer, _Z, _S, _Z, self.pointer, _Z]
        return self.run(
            "brown_forsythe", "LeveneResult", kinds, [values, count, sizes, k, work, count]
        )

    def bartlett(self, groups: Groups) -> object:
        kinds = [self.pointer, _Z, _S, _Z]
        return self.run("bartlett", "BartlettResult", kinds, self.flat(groups))

    def bartlett_from_summary(self, n: Sequence[int], variance: Sequence[float]) -> object:
        arguments = [self.array(_Z, n), self.array(self.scalar, variance), len(n)]
        return self.run(
            "bartlett_from_summary", "BartlettResult", [_S, self.pointer, _Z], arguments
        )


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


def _make(base: str, suffix: str, scalar: type) -> Callable[..., object]:
    """Return the public function of one name and one float type."""
    public = getattr(_Binding(suffix, scalar), base)
    public.__func__.__doc__ = f"Call rm_stats_{base}; inputs are copied and a failure raises."
    return public


HYPOTHESIS = {
    base + suffix: _make(base, suffix, scalar)
    for base in NAMES
    for suffix, scalar in (("", ct.c_double), ("_f32", ct.c_float))
}
