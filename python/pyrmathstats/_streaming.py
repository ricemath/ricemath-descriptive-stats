"""Running statistics for values that arrive one at a time; the object owns a C struct."""

import ctypes as ct
from collections.abc import Sequence

from ._errors import check
from ._native import LIB, ErrorDetail

_Words = ct.c_uint64 * 8


class _State(ct.Structure):
    """A C state of 64 bytes: opaque words."""

    _fields_ = [("words", _Words)]


def _call(name: str, *args: object) -> None:
    """Call one C export with a fresh error detail and raise on a nonzero status."""
    detail = ErrorDetail()
    check(getattr(LIB, name)(*args, ct.byref(detail)), detail)


def _array(values: Sequence[float]) -> tuple[ct.Array, int]:
    """Copy the values to C double storage."""
    items = list(values)
    return (ct.c_double * len(items))(*items), len(items)


class _Base:
    """Shared plumbing: the prefix of the C names and the owned state."""

    _prefix = ""

    def __init__(self) -> None:
        """Make the state; subclasses call the C `init`."""
        self.state = _State()

    def _get(self, name: str, *extra: object, kind: type = ct.c_double) -> float:
        out = kind()
        _call(f"rm_stats_{self._prefix}_{name}", ct.byref(self.state), *extra, ct.byref(out))
        return out.value

    def _do(self, name: str, *args: object) -> None:
        _call(f"rm_stats_{self._prefix}_{name}", ct.byref(self.state), *args)

    def _push_pairs(self, first: Sequence[float], second: Sequence[float]) -> None:
        """Push two parallel arrays."""
        (b1, n1), (b2, n2) = _array(first), _array(second)
        self._do("push_array", b1, n1, b2, n2)

    def merge(self, other: "_Base") -> None:
        """Add the values of another object of the same class."""
        self._do("merge", ct.byref(other.state))

    def count(self) -> int:
        """Return the number of values pushed."""
        return int(self._get("count", kind=ct.c_uint64))


class RunningMoments(_Base):
    """Running mean, variance, skewness, kurtosis, minimum and maximum."""

    _prefix = "running_moments"

    def __init__(self) -> None:
        """Start an empty stream."""
        super().__init__()
        self._do("init")

    def push(self, x: float) -> None:
        """Add one finite value."""
        self._do("push", ct.c_double(x))

    def push_array(self, data: Sequence[float]) -> None:
        """Add the values in order."""
        buffer, n = _array(data)
        self._do("push_array", buffer, ct.c_size_t(n))

    def mean(self) -> float:
        """Return the mean."""
        return self._get("mean")

    def variance(self) -> float:
        """Return the sample variance (divisor n - 1)."""
        return self._get("variance")

    def variance_population(self) -> float:
        """Return the population variance (divisor n)."""
        return self._get("variance_population")

    def standard_deviation(self) -> float:
        """Return the sample standard deviation."""
        return self._get("standard_deviation")

    def standard_error(self) -> float:
        """Return the standard error of the mean."""
        return self._get("standard_error")

    def min(self) -> float:
        """Return the smallest value."""
        return self._get("min")

    def max(self) -> float:
        """Return the largest value."""
        return self._get("max")

    def skewness(self, bias: int = 0) -> float:
        """Return the skewness; bias 0 is biased, 1 is corrected."""
        return self._get("skewness", ct.c_int32(bias))

    def kurtosis(self, bias: int = 0) -> float:
        """Return the excess kurtosis; bias 0 is biased, 1 is corrected."""
        return self._get("kurtosis", ct.c_int32(bias))


class RunningWeighted(_Base):
    """Running weighted mean and variance."""

    _prefix = "running_weighted"

    def __init__(self) -> None:
        """Start an empty stream."""
        super().__init__()
        self._do("init")

    def push(self, x: float, w: float) -> None:
        """Add one value with its weight."""
        self._do("push", ct.c_double(x), ct.c_double(w))

    def push_array(self, x: Sequence[float], w: Sequence[float]) -> None:
        """Add values with their weights."""
        self._push_pairs(x, w)

    def sum_of_weights(self) -> float:
        """Return the sum of the weights."""
        return self._get("sum_of_weights")

    def mean(self) -> float:
        """Return the weighted mean."""
        return self._get("mean")

    def variance(self) -> float:
        """Return the weighted variance."""
        return self._get("variance")


class RunningCovariance(_Base):
    """Running covariance, correlation and least squares line of pairs."""

    _prefix = "running_covariance"

    def __init__(self) -> None:
        """Start an empty stream."""
        super().__init__()
        self._do("init")

    def push(self, x: float, y: float) -> None:
        """Add one pair."""
        self._do("push", ct.c_double(x), ct.c_double(y))

    def push_array(self, x: Sequence[float], y: Sequence[float]) -> None:
        """Add pairs."""
        self._push_pairs(x, y)

    def covariance(self) -> float:
        """Return the sample covariance."""
        return self._get("covariance")

    def correlation(self) -> float:
        """Return the Pearson correlation."""
        return self._get("correlation")

    def slope(self) -> float:
        """Return the least squares slope of y on x."""
        return self._get("slope")

    def intercept(self) -> float:
        """Return the least squares intercept of y on x."""
        return self._get("intercept")


class ExponentialMoments(_Base):
    """Exponentially weighted mean and variance."""

    _prefix = "exponential_moments"

    def __init__(self, alpha: float) -> None:
        """Start an empty stream with the smoothing factor alpha, above 0 and at most 1."""
        super().__init__()
        self._do("init", ct.c_double(alpha))

    def merge(self, other: "_Base") -> None:
        """Not offered: the exponential state has no merge."""
        msg = "ExponentialMoments has no merge"
        raise NotImplementedError(msg)

    def push(self, x: float) -> None:
        """Add one finite value."""
        self._do("push", ct.c_double(x))

    def push_array(self, data: Sequence[float]) -> None:
        """Add the values in order."""
        buffer, n = _array(data)
        self._do("push_array", buffer, ct.c_size_t(n))

    def mean(self) -> float:
        """Return the exponentially weighted mean."""
        return self._get("mean")

    def variance(self) -> float:
        """Return the exponentially weighted variance."""
        return self._get("variance")

    def standard_deviation(self) -> float:
        """Return the exponentially weighted standard deviation."""
        return self._get("standard_deviation")


class RunningHistogram(_Base):
    """Counts in fixed bins; one call adds a whole array. The object keeps its buffers."""

    _prefix = "running_histogram"

    def __init__(self, edges: Sequence[float]) -> None:
        """Start a histogram with strictly increasing `edges` (one more than the number of bins)."""
        super().__init__()
        self._edges, n = _array(edges)
        self.counts_buffer = (ct.c_uint64 * max(n - 1, 0))()
        self._do(
            "init",
            self._edges,
            ct.c_size_t(n),
            self.counts_buffer,
            ct.c_size_t(len(self.counts_buffer)),
        )

    def push_array(self, data: Sequence[float]) -> None:
        """Add finite values; a non-finite value raises and adds nothing."""
        buffer, n = _array(data)
        self._do("push_array", buffer, ct.c_size_t(n))

    def push_array_skipping(self, data: Sequence[float]) -> int:
        """Add the finite values and return the number of values that were not finite."""
        buffer, n = _array(data)
        skipped = ct.c_size_t()
        self._do("push_array_skipping", buffer, ct.c_size_t(n), ct.byref(skipped))
        return int(skipped.value)

    def counts(self) -> list[int]:
        """Return the count of each bin."""
        return [int(c) for c in self.counts_buffer]

    def quantile_bins(self, q: float) -> tuple[float, float]:
        """Return the lower and upper edge of the bin that holds the quantile `q`."""
        out = (ct.c_double * 2)()
        _call("rm_stats_running_histogram_quantile_bins", ct.byref(self.state), ct.c_double(q), out)
        return out[0], out[1]

    def count(self) -> int:
        """Return the number of values in the bins."""
        return sum(self.counts())


class _SketchState(ct.Structure):
    """A C state of 128 bytes: opaque words."""

    _fields_ = [("words", ct.c_uint64 * 16)]


class _Quantile(ct.Structure):
    """The C result of a sketch quantile."""

    _fields_ = [("value", ct.c_double), ("bound_holds", ct.c_int32)]


class QuantileSketch(_Base):
    """Quantiles with a relative error bound; one call adds a whole array."""

    _prefix = "running_sketch"

    def __init__(self, relative_error: float, min_abs: float, bins: int) -> None:
        """Start a sketch with `bins` bins for each sign."""
        super().__init__()
        self.state = _SketchState()
        self._pos = (ct.c_uint64 * bins)()
        self._neg = (ct.c_uint64 * bins)()
        self._do(
            "init",
            ct.c_double(relative_error),
            ct.c_double(min_abs),
            self._pos,
            ct.c_size_t(bins),
            self._neg,
            ct.c_size_t(bins),
        )

    def push_array(self, data: Sequence[float]) -> None:
        """Add finite values; a non-finite value raises and adds nothing."""
        buffer, n = _array(data)
        self._do("push_array", buffer, ct.c_size_t(n))

    def push_array_skipping(self, data: Sequence[float]) -> int:
        """Add the finite values and return the number of values that were not finite."""
        buffer, n = _array(data)
        skipped = ct.c_size_t()
        self._do("push_array_skipping", buffer, ct.c_size_t(n), ct.byref(skipped))
        return int(skipped.value)

    def quantile(self, q: float) -> tuple[float, bool]:
        """Return the quantile `q` and whether the relative error bound holds for it."""
        out = _Quantile()
        _call(
            "rm_stats_running_sketch_quantile", ct.byref(self.state), ct.c_double(q), ct.byref(out)
        )
        return out.value, bool(out.bound_holds)
