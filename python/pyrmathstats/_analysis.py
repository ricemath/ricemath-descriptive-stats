"""Autocorrelation, histogram, kernel density and regression functions over the C ABI.

Each function has an f64 form and an `_f32` twin. Sequences are copied, so the caller's data are
never changed. A result with several values is a frozen dataclass.
"""

import ctypes as ct
import importlib
from collections.abc import Callable, Sequence
from dataclasses import make_dataclass
from itertools import chain

from . import _native
from ._errors import check
from ._native import ErrorDetail

_RECORDS = {
    "LineFit": "slope intercept slope_se intercept_se covariance r_squared residual_sd "
    "t_slope p_slope df",
    "OriginFit": "slope slope_se r_squared residual_sd t_slope p_slope df",
    "Band": "estimate conf_lower conf_upper pred_lower pred_upper",
    "TheilSen": "slope intercept slope_lower slope_upper",
    "FitSummary": "r_squared residual_sd df",
}
_RESULTS = {
    name: make_dataclass(name, [(f, float) for f in fields.split()], frozen=True)
    for name, fields in _RECORDS.items()
}
LineFit, OriginFit, Band, TheilSen = (
    _RESULTS[n] for n in ("LineFit", "OriginFit", "Band", "TheilSen")
)
HistogramCounts = make_dataclass(
    "HistogramCounts", [("counts", list[int]), ("inside", int)], frozen=True
)
HistogramDensity = make_dataclass(
    "HistogramDensity", [("counts", list[int]), ("density", list[float])], frozen=True
)
WeightedHistogram = make_dataclass(
    "WeightedHistogram", [("sums", list[float]), ("total", float)], frozen=True
)
PolyFit = make_dataclass(
    "PolyFit",
    [
        ("coef", list[float]),
        ("se", list[float]),
        *((n, float) for n in _RECORDS["FitSummary"].split()),
    ],
    frozen=True,
)


def _structs(scalar: type) -> dict[str, type]:
    """Return the C result records of one float type."""
    return {
        name: type(name, (ct.Structure,), {"_fields_": [(f, scalar) for f in fields.split()]})
        for name, fields in _RECORDS.items()
    }


def _array(kind: type, values: Sequence[float]) -> ct.Array:
    """Return a per-call C copy of a sequence; an empty one still gives a valid pointer."""
    return (kind * max(len(values), 1))(*values)


def _call(name: str, signature: list[type], arguments: list[object]) -> None:
    """Call one C function; the last argument is the error detail, raised as the package error."""
    function = getattr(_native.LIB, name)
    # A result record is passed by reference, so its slot takes any pointer.
    kinds = [
        ct.c_void_p if type(a).__name__ == "CArgObject" else k
        for k, a in zip(signature, arguments, strict=True)
    ]
    function.restype, function.argtypes = ct.c_int32, [*kinds, ct.POINTER(ErrorDetail)]
    detail = ErrorDetail()
    check(function(*arguments, ct.byref(detail)), detail)


class _Binding:
    """One C function family over one float type; each method is one public function."""

    def __init__(self, base: str, suffix: str, scalar: type) -> None:
        """Remember the C name, the float type and its result records."""
        self.name = f"rm_stats_{base}{suffix}"
        self.scalar, self.pointer, self.records = (
            scalar,
            ct.POINTER(scalar),
            _structs(scalar),
        )

    def run(self, signature: list[type], arguments: list[object]) -> None:
        """Call the C function; a failure raises the package error."""
        _call(self.name, signature, arguments)

    def lagged(self, data: Sequence[float], max_lag: int) -> list[float]:
        out = _array(self.scalar, [0.0] * (max_lag + 1))
        self.run(
            [self.pointer, ct.c_size_t, ct.c_size_t, self.pointer, ct.c_size_t],
            [_array(self.scalar, data), len(data), max_lag, out, max_lag + 1],
        )
        return list(out)[: max_lag + 1]

    def one(self, data: Sequence[float]) -> float:
        out = self.scalar()
        self.run(
            [self.pointer, ct.c_size_t, self.pointer],
            [_array(self.scalar, data), len(data), ct.byref(out)],
        )
        return out.value

    def ljung(self, data: Sequence[float], max_lag: int) -> float:
        out = self.scalar()
        self.run(
            [self.pointer, ct.c_size_t, ct.c_size_t, self.pointer],
            [_array(self.scalar, data), len(data), max_lag, ct.byref(out)],
        )
        return out.value

    def kde(self, data: Sequence[float], bandwidth: float, at: float) -> float:
        out = self.scalar()
        args = [_array(self.scalar, data), len(data), bandwidth, at, ct.byref(out)]
        self.run([self.pointer, ct.c_size_t, self.scalar, self.scalar, self.pointer], args)
        return out.value

    def counts(self, data: Sequence[float], edges: Sequence[float]) -> object:
        out, inside = (ct.c_size_t * max(len(edges) - 1, 1))(), ct.c_size_t()
        args = [
            _array(self.scalar, data),
            len(data),
            _array(self.scalar, edges),
            len(edges),
        ]
        self.run(
            [
                self.pointer,
                ct.c_size_t,
                self.pointer,
                ct.c_size_t,
                ct.POINTER(ct.c_size_t),
                ct.c_size_t,
                ct.POINTER(ct.c_size_t),
            ],
            [*args, out, max(len(edges) - 1, 0), ct.byref(inside)],
        )
        return HistogramCounts(list(out)[: max(len(edges) - 1, 0)], inside.value)

    def density(self, data: Sequence[float], edges: Sequence[float]) -> object:
        bins = max(len(edges) - 1, 0)
        out, dens = (ct.c_size_t * max(bins, 1))(), _array(self.scalar, [0.0] * bins)
        args = [
            _array(self.scalar, data),
            len(data),
            _array(self.scalar, edges),
            len(edges),
            out,
            bins,
            dens,
            bins,
        ]
        self.run(
            [
                self.pointer,
                ct.c_size_t,
                self.pointer,
                ct.c_size_t,
                ct.POINTER(ct.c_size_t),
                ct.c_size_t,
                self.pointer,
                ct.c_size_t,
            ],
            args,
        )
        return HistogramDensity(list(out)[:bins], list(dens)[:bins])

    def equal_counts(self, data: Sequence[float], lo: float, hi: float, bins: int) -> object:
        out, inside = (ct.c_size_t * max(bins, 1))(), ct.c_size_t()
        args = [
            _array(self.scalar, data),
            len(data),
            lo,
            hi,
            bins,
            out,
            bins,
            ct.byref(inside),
        ]
        self.run(
            [
                self.pointer,
                ct.c_size_t,
                self.scalar,
                self.scalar,
                ct.c_size_t,
                ct.POINTER(ct.c_size_t),
                ct.c_size_t,
                ct.POINTER(ct.c_size_t),
            ],
            args,
        )
        return HistogramCounts(list(out)[:bins], inside.value)

    def equal_density(self, data: Sequence[float], lo: float, hi: float, bins: int) -> object:
        out, dens = (ct.c_size_t * max(bins, 1))(), _array(self.scalar, [0.0] * bins)
        args = [
            _array(self.scalar, data),
            len(data),
            lo,
            hi,
            bins,
            out,
            bins,
            dens,
            bins,
        ]
        self.run(
            [
                self.pointer,
                ct.c_size_t,
                self.scalar,
                self.scalar,
                ct.c_size_t,
                ct.POINTER(ct.c_size_t),
                ct.c_size_t,
                self.pointer,
                ct.c_size_t,
            ],
            args,
        )
        return HistogramDensity(list(out)[:bins], list(dens)[:bins])

    def weighted(
        self, data: Sequence[float], weights: Sequence[float], edges: Sequence[float]
    ) -> object:
        bins, total = max(len(edges) - 1, 0), self.scalar()
        sums = _array(self.scalar, [0.0] * bins)
        args = [
            _array(self.scalar, data),
            len(data),
            _array(self.scalar, weights),
            len(weights),
        ]
        args += [_array(self.scalar, edges), len(edges), sums, bins, ct.byref(total)]
        self.run(
            [
                self.pointer,
                ct.c_size_t,
                self.pointer,
                ct.c_size_t,
                self.pointer,
                ct.c_size_t,
                self.pointer,
                ct.c_size_t,
                self.pointer,
            ],
            args,
        )
        return WeightedHistogram(list(sums)[:bins], total.value)

    def weighted_density(
        self, data: Sequence[float], weights: Sequence[float], edges: Sequence[float]
    ) -> list[float]:
        bins = max(len(edges) - 1, 0)
        dens = _array(self.scalar, [0.0] * bins)
        args = [
            _array(self.scalar, data),
            len(data),
            _array(self.scalar, weights),
            len(weights),
        ]
        args += [_array(self.scalar, edges), len(edges), dens, bins]
        self.run(
            [
                self.pointer,
                ct.c_size_t,
                self.pointer,
                ct.c_size_t,
                self.pointer,
                ct.c_size_t,
                self.pointer,
                ct.c_size_t,
            ],
            args,
        )
        return list(dens)[:bins]

    def pair(self, x: Sequence[float], y: Sequence[float], record: str) -> object:
        out = self.records[record]()
        self.run(
            [self.pointer, ct.c_size_t, self.pointer, ct.c_size_t, self.pointer],
            [
                _array(self.scalar, x),
                len(x),
                _array(self.scalar, y),
                len(y),
                ct.byref(out),
            ],
        )
        return _RESULTS[record](*(getattr(out, f) for f in _RECORDS[record].split()))

    def linear_fit(self, x: Sequence[float], y: Sequence[float]) -> object:
        return self.pair(x, y, "LineFit")

    def linear_fit_origin(self, x: Sequence[float], y: Sequence[float]) -> object:
        return self.pair(x, y, "OriginFit")

    def linear_fit_weighted(
        self, x: Sequence[float], y: Sequence[float], weights: Sequence[float]
    ) -> object:
        out = self.records["LineFit"]()
        args = [_array(self.scalar, x), len(x), _array(self.scalar, y), len(y)]
        self.run(
            [
                self.pointer,
                ct.c_size_t,
                self.pointer,
                ct.c_size_t,
                self.pointer,
                ct.c_size_t,
                self.pointer,
            ],
            [*args, _array(self.scalar, weights), len(weights), ct.byref(out)],
        )
        return LineFit(*(getattr(out, f) for f in _RECORDS["LineFit"].split()))

    def linear_band(
        self, x: Sequence[float], y: Sequence[float], at: float, level: float
    ) -> object:
        out = self.records["Band"]()
        args = [
            _array(self.scalar, x),
            len(x),
            _array(self.scalar, y),
            len(y),
            at,
            level,
            ct.byref(out),
        ]
        self.run(
            [
                self.pointer,
                ct.c_size_t,
                self.pointer,
                ct.c_size_t,
                self.scalar,
                self.scalar,
                self.pointer,
            ],
            args,
        )
        return Band(*(getattr(out, f) for f in _RECORDS["Band"].split()))

    def fitted(self, inputs: list[object], types: list[type], p: int, n: int) -> object:
        work_len = n * p + n + 3 * p
        work, coef, se, out = (
            _array(self.scalar, [0.0] * work_len),
            _array(self.scalar, [0.0] * p),
            _array(self.scalar, [0.0] * p),
            self.records["FitSummary"](),
        )
        args = [*inputs, work, work_len, coef, p, se, p, ct.byref(out)]
        self.run(
            [
                *types,
                self.pointer,
                ct.c_size_t,
                self.pointer,
                ct.c_size_t,
                self.pointer,
                ct.c_size_t,
                self.pointer,
            ],
            args,
        )
        return PolyFit(list(coef)[:p], list(se)[:p], out.r_squared, out.residual_sd, out.df)

    def poly_fit(
        self, x: Sequence[float], y: Sequence[float], degree: int, center: float
    ) -> object:
        inputs = [
            _array(self.scalar, x),
            len(x),
            _array(self.scalar, y),
            len(y),
            degree,
            center,
        ]
        return self.fitted(
            inputs,
            [
                self.pointer,
                ct.c_size_t,
                self.pointer,
                ct.c_size_t,
                ct.c_size_t,
                self.scalar,
            ],
            degree + 1,
            len(x),
        )

    def multi_fit(self, design: Sequence[Sequence[float]], y: Sequence[float]) -> object:
        columns = len(design[0]) if design else 0
        flat = list(chain.from_iterable(design))
        inputs = [
            _array(self.scalar, flat),
            len(flat),
            columns,
            _array(self.scalar, y),
            len(y),
        ]
        return self.fitted(
            inputs,
            [self.pointer, ct.c_size_t, ct.c_size_t, self.pointer, ct.c_size_t],
            columns,
            len(y),
        )

    def theil_sen(self, x: Sequence[float], y: Sequence[float], level: float) -> object:
        n = len(x)
        work_len = max(n * max(n - 1, 0) // 2, n)
        out, work = self.records["TheilSen"](), _array(self.scalar, [0.0] * work_len)
        args = [
            _array(self.scalar, x),
            n,
            _array(self.scalar, y),
            len(y),
            level,
            work,
            work_len,
            ct.byref(out),
        ]
        self.run(
            [
                self.pointer,
                ct.c_size_t,
                self.pointer,
                ct.c_size_t,
                self.scalar,
                self.pointer,
                ct.c_size_t,
                self.pointer,
            ],
            args,
        )
        return TheilSen(*(getattr(out, f) for f in _RECORDS["TheilSen"].split()))


_METHODS = {
    "autocorrelation_biased": "lagged",
    "autocorrelation_unbiased": "lagged",
    "autocovariance_biased": "lagged",
    "autocovariance_unbiased": "lagged",
    "ljung_box": "ljung",
    "bandwidth_scott": "one",
    "bandwidth_silverman": "one",
    "bin_width_freedman_diaconis": "one",
    "bin_width_scott": "one",
    "bin_width_sturges": "one",
    "kde_gaussian": "kde",
    "kde_gaussian_cdf": "kde",
    "histogram_counts": "counts",
    "histogram_density": "density",
    "histogram_weighted_density": "weighted_density",
    "histogram_equal_counts": "equal_counts",
    "histogram_equal_density": "equal_density",
    "histogram_weighted": "weighted",
}


def _make(base: str, suffix: str, scalar: type) -> Callable[..., object]:
    """Return the public function `base` with `suffix` ("" or "_f32") over `scalar`."""
    binding = _Binding(base, suffix, scalar)
    function = getattr(binding, _METHODS.get(base, base))

    def public(*args: object) -> object:
        return function(*args)

    public.__name__ = public.__qualname__ = base + suffix
    public.__doc__ = (
        f"Call {binding.name}; inputs are copied and a failure raises the package error."
    )
    return public


RECORDS = {
    "LineFit": LineFit,
    "OriginFit": OriginFit,
    "Band": Band,
    "TheilSen": TheilSen,
    "PolyFit": PolyFit,
    "HistogramCounts": HistogramCounts,
    "HistogramDensity": HistogramDensity,
    "WeightedHistogram": WeightedHistogram,
}
NAMES = [
    *_METHODS,
    "linear_band",
    "linear_fit",
    "linear_fit_origin",
    "linear_fit_weighted",
    "multi_fit",
    "poly_fit",
    "theil_sen",
]
ANALYSIS = {
    base + suffix: _make(base, suffix, scalar)
    for base in NAMES
    for suffix, scalar in (("", ct.c_double), ("_f32", ct.c_float))
}

# _samples needs this module's helpers, so it is loaded after they exist.
_samples = importlib.import_module("._samples", __package__)
ANALYSIS.update(_samples.SAMPLES)
RECORDS.update(_samples.RECORDS)
