"""Sample tests (Kolmogorov-Smirnov, Kuiper, Anderson-Darling) and data with upper limits.

Each function has an f64 form and an `_f32` twin over the C ABI. Sequences are copied, so the
caller's data are never changed (the C one-sample tests reorder their input: the copy is reordered).
A flag sequence holds 1 for a measured value and 0 for a limit; another value is an invalid input.
"""

import ctypes as ct
from collections.abc import Callable, Sequence
from dataclasses import make_dataclass
from enum import IntEnum

from . import _native
from ._analysis import _array, _call
from ._functions import Interval, TestResult

Censoring = IntEnum("Censoring", {"RIGHT": 0, "LEFT": 1})
CensoredWeight = IntEnum("CensoredWeight", {"LOGRANK": 0, "GEHAN": 1})
AdKSample = make_dataclass(
    "AdKSample",
    [(f, float) for f in ("statistic", "mean", "variance", "p_value")],
    frozen=True,
)
KaplanMeier = make_dataclass(
    "KaplanMeier",
    [
        ("values", list[float]),
        ("cdf", list[float]),
        ("variance", list[float]),
        ("below_first", float),
        ("below_first_variance", float),
    ],
    frozen=True,
)
KaplanMeierMean = make_dataclass(
    "KaplanMeierMean",
    [("mean", float), ("variance", float), ("restricted", bool)],
    frozen=True,
)
LogrankResult = make_dataclass(
    "LogrankResult",
    [(f, float) for f in ("score", "variance", "statistic", "p_value")],
    frozen=True,
)
CensoredKendall = make_dataclass(
    "CensoredKendall",
    [(f, float) for f in ("tau", "score", "variance", "statistic", "p_value")],
    frozen=True,
)
_N, _I = ct.c_size_t, ct.c_int32


def _record(name: str, scalar: type, fields: str, first: type | None = None) -> type:
    """Return a C result record; `first` is a leading size_t field when given."""
    columns = [("steps", first)] if first else []
    return type(
        name,
        (ct.Structure,),
        {"_fields_": [*columns, *((f, scalar) for f in fields.split())]},
    )


class _Sample:
    """One C function family over one float type; each method is one public function."""

    def __init__(self, base: str, suffix: str, scalar: type) -> None:
        """Remember the C name and the float type."""
        self.name, self.scalar, self.pointer = (
            f"rm_stats_{base}{suffix}",
            scalar,
            ct.POINTER(scalar),
        )

    def _run(self, name: str, slots: list[tuple[type, object]]) -> None:
        _call(name, [k for k, _ in slots], [v for _, v in slots])

    def _vec(self, values: Sequence[float]) -> tuple[ct.Array, int]:
        return _array(self.scalar, values), len(values)

    def _flags(self, values: Sequence[int]) -> tuple[ct.Array, int]:
        return (ct.c_uint8 * max(len(values), 1))(*[int(v) for v in values]), len(
            values
        )

    def _work_len(self, n: int) -> int:
        function = _native.LIB.rm_stats_ks_one_sample_work_len
        function.restype, function.argtypes = _N, [_N]
        return function(n)

    def _result(
        self, fields: str, slots: list[tuple[type, object]], factory: type
    ) -> object:
        out = _record("Out", self.scalar, fields)()
        self._run(self.name, [*slots, (ct.c_void_p, ct.byref(out))])
        return factory(*(getattr(out, f) for f in fields.split()))

    def _test(self, slots: list[tuple[type, object]]) -> object:
        return self._result("statistic p_value", slots, TestResult)

    def _scalar(self, slots: list[tuple[type, object]]) -> float:
        out = self.scalar()
        self._run(self.name, [*slots, (self.pointer, ct.byref(out))])
        return out.value

    def _pair(
        self, x: Sequence[float], y: Sequence[float]
    ) -> list[tuple[type, object]]:
        (xa, xn), (ya, yn) = self._vec(x), self._vec(y)
        return [(self.pointer, xa), (_N, xn), (self.pointer, ya), (_N, yn)]

    def _scratch(self, length: int) -> list[tuple[type, object]]:
        return [(self.pointer, _array(self.scalar, [0.0] * length)), (_N, length)]

    def kolmogorov_sf(self, x: float) -> float:
        return self._scalar([(self.scalar, x)])

    def kuiper_sf(self, x: float) -> float:
        return self._scalar([(self.scalar, x)])

    def kolmogorov_exact_sf(self, n: int, d: float) -> float:
        slots = [(_N, n), (self.scalar, d), *self._scratch(self._work_len(n))]
        return self._scalar(slots)

    def anderson_darling_sf(self, x: float, copies: int) -> float:
        return self._scalar([(self.scalar, x), (_N, copies)])

    def anderson_darling_sf_at(self, x: float, copies: int, c: float) -> float:
        return self._scalar([(self.scalar, x), (_N, copies), (self.scalar, c)])

    def _cdf(self, values: Sequence[float]) -> list[tuple[type, object]]:
        array, n = self._vec(values)
        return [(self.pointer, array), (_N, n)]

    def kuiper_one_sample(self, cdf_values: Sequence[float]) -> object:
        return self._test(self._cdf(cdf_values))

    def anderson_darling_one_sample(self, cdf_values: Sequence[float]) -> object:
        return self._test(self._cdf(cdf_values))

    def ks_one_sample(self, cdf_values: Sequence[float], method: int) -> object:
        n = len(cdf_values)
        slots = [
            *self._cdf(cdf_values),
            (_I, int(method)),
            *self._scratch(self._work_len(n)),
        ]
        return self._test(slots)

    def ks_two_sample(
        self, x: Sequence[float], y: Sequence[float], method: int
    ) -> object:
        slots = [
            *self._pair(x, y),
            (_I, int(method)),
            *self._scratch(len(x) + 2 * len(y) + 1),
        ]
        return self._test(slots)

    def kuiper_two_sample(self, x: Sequence[float], y: Sequence[float]) -> object:
        return self._test([*self._pair(x, y), *self._scratch(len(x) + len(y))])

    def anderson_darling_k_sample(
        self, data: Sequence[float], sizes: Sequence[int]
    ) -> object:
        array, n = self._vec(data)
        count = (_N * max(len(sizes), 1))(*sizes)
        slots = [
            (self.pointer, array),
            (_N, n),
            (ct.POINTER(_N), count),
            (_N, len(sizes)),
        ]
        slots += self._scratch(2 * len(data))
        return self._result("statistic mean variance p_value", slots, AdKSample)

    def _censored(
        self, values: Sequence[float], detected: Sequence[int]
    ) -> list[tuple[type, object]]:
        (array, n), (flags, _) = self._vec(values), self._flags(detected)
        return [(self.pointer, array), (_N, n), (ct.POINTER(ct.c_uint8), flags)]

    def _order(self, length: int) -> list[tuple[type, object]]:
        return [(ct.POINTER(_N), (_N * max(length, 1))()), (_N, length)]

    def kaplan_meier(
        self, values: Sequence[float], detected: Sequence[int], censoring: int
    ) -> object:
        n = len(values)
        outs = [_array(self.scalar, [0.0] * n) for _ in range(3)]
        slots = [
            *self._censored(values, detected),
            (_I, int(censoring)),
            *self._order(n),
        ]
        slots += [(self.pointer, o) for o in outs] + [(_N, n)]
        record = _record("Out", self.scalar, "below_first below_first_variance", _N)()
        self._run(self.name, [*slots, (ct.c_void_p, ct.byref(record))])
        steps = record.steps
        v, c, w = (list(o)[:steps] for o in outs)
        return KaplanMeier(v, c, w, record.below_first, record.below_first_variance)

    def _steps(
        self, values: Sequence[float], cdf: Sequence[float]
    ) -> list[tuple[type, object]]:
        return [
            (self.pointer, _array(self.scalar, values)),
            (self.pointer, _array(self.scalar, cdf)),
            (_N, len(values)),
        ]

    def kaplan_meier_at(
        self,
        t: float,
        values: Sequence[float],
        cdf: Sequence[float],
        below_first: float,
    ) -> float:
        slots = [
            (self.scalar, t),
            *self._steps(values, cdf),
            (self.scalar, below_first),
        ]
        return self._scalar(slots)

    def kaplan_meier_quantile(
        self,
        p: float,
        values: Sequence[float],
        cdf: Sequence[float],
        below_first: float,
    ) -> float:
        return self.kaplan_meier_at(p, values, cdf, below_first)

    def kaplan_meier_mean(
        self, values: Sequence[float], detected: Sequence[int], censoring: int
    ) -> object:
        slots = [
            *self._censored(values, detected),
            (_I, int(censoring)),
            *self._order(len(values)),
        ]
        out = type(
            "Out",
            (ct.Structure,),
            {
                "_fields_": [
                    ("mean", self.scalar),
                    ("variance", self.scalar),
                    ("restricted", _I),
                ]
            },
        )()
        self._run(self.name, [*slots, (ct.c_void_p, ct.byref(out))])
        return KaplanMeierMean(out.mean, out.variance, bool(out.restricted))

    def kaplan_meier_interval(
        self, cdf: float, variance: float, censoring: int, level: float
    ) -> object:
        slots = [
            (self.scalar, cdf),
            (self.scalar, variance),
            (_I, int(censoring)),
            (self.scalar, level),
        ]
        return self._result("lower upper", slots, Interval)

    def logrank_test(
        self,
        x: Sequence[float],
        x_detected: Sequence[int],
        y: Sequence[float],
        y_detected: Sequence[int],
        censoring: int,
        weight: int,
        alternative: int,
    ) -> object:
        slots = [
            *self._censored(x, x_detected),
            *self._censored(y, y_detected),
            (_I, int(censoring)),
            (_I, int(weight)),
            (_I, int(alternative)),
            *self._order(len(x) + len(y)),
        ]
        return self._result("score variance statistic p_value", slots, LogrankResult)

    def generalized_kendall(
        self,
        x: Sequence[float],
        x_detected: Sequence[int],
        x_censoring: int,
        y: Sequence[float],
        y_detected: Sequence[int],
        y_censoring: int,
        alternative: int,
    ) -> object:
        slots = [
            *self._censored(x, x_detected),
            (_I, int(x_censoring)),
            *self._censored(y, y_detected),
            (_I, int(y_censoring)),
            (_I, int(alternative)),
        ]
        return self._result(
            "tau score variance statistic p_value", slots, CensoredKendall
        )


NAMES = [
    "kolmogorov_sf",
    "kuiper_sf",
    "kolmogorov_exact_sf",
    "anderson_darling_sf",
    "anderson_darling_sf_at",
    "kuiper_one_sample",
    "anderson_darling_one_sample",
    "ks_one_sample",
    "ks_two_sample",
    "kuiper_two_sample",
    "anderson_darling_k_sample",
    "kaplan_meier",
    "kaplan_meier_at",
    "kaplan_meier_quantile",
    "kaplan_meier_mean",
    "kaplan_meier_interval",
    "logrank_test",
    "generalized_kendall",
]


def _make(base: str, suffix: str, scalar: type) -> Callable[..., object]:
    """Return the public function `base` with `suffix` ("" or "_f32") over `scalar`."""
    sample = _Sample(base, suffix, scalar)
    function = getattr(sample, base)

    def public(*args: object) -> object:
        return function(*args)

    public.__name__ = public.__qualname__ = base + suffix
    public.__doc__ = (
        f"Call {sample.name}; inputs are copied and a failure raises the package error."
    )
    return public


RECORDS = {
    "Censoring": Censoring,
    "CensoredWeight": CensoredWeight,
    "AdKSample": AdKSample,
    "KaplanMeier": KaplanMeier,
    "KaplanMeierMean": KaplanMeierMean,
    "LogrankResult": LogrankResult,
    "CensoredKendall": CensoredKendall,
}
SAMPLES = {
    base + suffix: _make(base, suffix, scalar)
    for base in NAMES
    for suffix, scalar in (("", ct.c_double), ("_f32", ct.c_float))
}
