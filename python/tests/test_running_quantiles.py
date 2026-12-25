"""The ctypes forms of the running histogram and quantile sketch against exact values."""

import math

import pytest
from pyrmathstats import _streaming as stats
from pyrmathstats._errors import InvalidInputError

EDGES = [-400.0 + 10.0 * i for i in range(101)]


def values(n: int) -> list[float]:
    """Return n deterministic values in (-400, 600)."""
    state = 12345
    out = []
    for _ in range(n):
        state = (state * 6364136223846793005 + 1442695040888963407) % 2**64
        out.append(1.0 + 999.0 * ((state >> 32) + 0.5) / 4294967296.0 - 400.0)
    return out


def exact(sorted_values: list[float], q: float) -> float:
    """Return the order statistic of rank ceil(q n), at least 1."""
    return sorted_values[max(math.ceil(q * len(sorted_values)), 1) - 1]


def test_replay_counts_and_quantiles() -> None:
    """Histogram counts equal a direct count; sketch quantiles are within the stated error."""
    data = values(5000)
    histogram = stats.RunningHistogram(EDGES)
    histogram.push_array(data)
    want = [sum(1 for v in data if EDGES[i] <= v < EDGES[i + 1]) for i in range(100)]
    assert histogram.counts() == want
    sketch = stats.QuantileSketch(0.01, 1e-3, 2048)
    sketch.push_array(data)
    ordered = sorted(data)
    for q in (0.01, 0.5, 0.95, 0.99):
        value, holds = sketch.quantile(q)
        assert holds
        assert abs(value - exact(ordered, q)) <= 0.01 * abs(exact(ordered, q))
        lower, upper = histogram.quantile_bins(q)
        assert lower <= exact(ordered, q) <= upper


def test_merge_is_equal_to_one_pass() -> None:
    """Two parts merged give the counts and quantiles of the whole array."""
    data = values(3000)
    whole, left, right = (stats.RunningHistogram(EDGES) for _ in range(3))
    whole.push_array(data)
    left.push_array(data[:1000])
    right.push_array(data[1000:])
    left.merge(right)
    assert left.counts() == whole.counts()
    a, b, c = (stats.QuantileSketch(0.01, 1e-3, 512) for _ in range(3))
    a.push_array(data)
    b.push_array(data[:1000])
    c.push_array(data[1000:])
    b.merge(c)
    assert b.quantile(0.5) == a.quantile(0.5)


def test_skip_forms_and_errors() -> None:
    """The skip form equals the usual form on the clean array; bad input raises, never crashes."""
    clean = values(500)
    dirty = [*clean[:100], math.nan, *clean[100:], math.inf]
    usual, skipping = stats.RunningHistogram(EDGES), stats.RunningHistogram(EDGES)
    usual.push_array(clean)
    assert skipping.push_array_skipping(dirty) == 2
    assert skipping.counts() == usual.counts()
    with pytest.raises(InvalidInputError):
        stats.RunningHistogram(EDGES).push_array(dirty)
    with pytest.raises(InvalidInputError):
        stats.QuantileSketch(0.01, 1e-3, 64).quantile(0.5)
    with pytest.raises(InvalidInputError):
        stats.QuantileSketch(2.0, 1e-3, 64)
    with pytest.raises(InvalidInputError):
        stats.RunningHistogram([1.0, 1.0, 2.0])
