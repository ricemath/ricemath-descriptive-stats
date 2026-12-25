"""Running statistics for values that arrive one at a time; the state is a C struct owned by the object."""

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
        self._state = _State()

    def _get(self, name: str, *extra: object, kind: type = ct.c_double) -> float:
        out = kind()
        _call(f"rm_stats_{self._prefix}_{name}", ct.byref(self._state), *extra, ct.byref(out))
        return out.value

    def _do(self, name: str, *args: object) -> None:
        _call(f"rm_stats_{self._prefix}_{name}", ct.byref(self._state), *args)

    def _push_pairs(self, first: Sequence[float], second: Sequence[float]) -> None:
        """Push two parallel arrays."""
        (b1, n1), (b2, n2) = _array(first), _array(second)
        self._do("push_array", b1, n1, b2, n2)

    def merge(self, other: "_Base") -> None:
        """Add the values of another object of the same class."""
        self._do("merge", ct.byref(other._state))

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
        self._do("push_array", buffer, n)

    def mean(self) -> float:
        """Return the mean."""
        return self._get("mean")

    def variance(self) -> float:
        """Return the sample variance (divisor n - 1)."""
        return self._get("variance")

    def variance_population(self) -> float:
        """Return the population variance (divisor n)."""
        return self._get("variance_population")

    def standard_deviation(self) -> float:  # noqa
        """Return the sample standard deviation."""
        return self._get("standard_deviation")

    def standard_error(self) -> float:  # noqa
        """Return the standard error of the mean."""
        return self._get("standard_error")

    def min(self) -> float:
        """Return the smallest value."""
        return self._get("min")

    def max(self) -> float:
        """Return the largest value."""
        return self._get("max")

    def skewness(self, bias: int = 0) -> float:  # noqa
        """Return the skewness; bias 0 is biased, 1 is corrected."""
        return self._get("skewness", ct.c_int32(bias))

    def kurtosis(self, bias: int = 0) -> float:  # noqa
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

    def correlation(self) -> float:  # noqa
        """Return the Pearson correlation."""
        return self._get("correlation")

    def slope(self) -> float:
        """Return the least squares slope of y on x."""
        return self._get("slope")

    def intercept(self) -> float:  # noqa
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
        raise NotImplementedError("ExponentialMoments has no merge")

    def push(self, x: float) -> None:
        """Add one finite value."""
        self._do("push", ct.c_double(x))

    def push_array(self, data: Sequence[float]) -> None:
        """Add the values in order."""
        buffer, n = _array(data)
        self._do("push_array", buffer, n)

    def mean(self) -> float:
        """Return the exponentially weighted mean."""
        return self._get("mean")

    def variance(self) -> float:
        """Return the exponentially weighted variance."""
        return self._get("variance")

    def standard_deviation(self) -> float:  # noqa
        """Return the exponentially weighted standard deviation."""
        return self._get("standard_deviation")
