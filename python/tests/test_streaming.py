"""Replay the streaming reference rows through the Python classes and test invalid input."""

from pathlib import Path

import pytest
from pyrmathstats import _streaming as stats

DATA = Path(__file__).resolve().parents[2] / "tests" / "data" / "streaming.tsv"


def rows(kind: str) -> list[list[str]]:
    """Return the tab-separated rows of one kind."""
    return [r.split("\t") for r in DATA.read_text().splitlines() if r.startswith(kind)]


def nums(text: str) -> list[float]:
    """Parse a comma list."""
    return [float(v) for v in text.split(",")]


def close(a: float, b: float, tol: float, floor: float = 0.0) -> bool:
    """Relative closeness as the Rust test, with a floor for ratios near zero."""
    return abs(a - b) <= tol * max(abs(b), floor)


def test_moments_replay() -> None:
    """Push, push_array and merge agree with the exact rows."""
    for row in rows("moments"):
        xs, n, mean, m2 = nums(row[2]), float(row[3]), float(row[4]), float(row[5])
        one, parts, rest = stats.RunningMoments(), stats.RunningMoments(), stats.RunningMoments()
        for x in xs:
            one.push(x)
        k = len(xs) // 2
        parts.push_array(xs[:k])
        rest.push_array(xs[k:])
        parts.merge(rest)
        for m, tol in ((one, 1e-12), (parts, 1e-13)):
            assert m.count() == n
            assert close(m.mean(), mean, tol)
            assert close(m.variance_population(), m2 / n, tol)
            assert m.min() == float(row[8])
            assert m.max() == float(row[9])
            if n >= 2:
                assert close(m.variance(), m2 / (n - 1), tol)


def test_weighted_covariance_exponential_replay() -> None:
    """The other three types agree with the exact rows."""
    for row in rows("weighted"):
        w = stats.RunningWeighted()
        w.push_array(nums(row[2]), nums(row[3]))
        assert close(w.sum_of_weights(), float(row[4]), 1e-13)
        assert close(w.mean(), float(row[5]), 1e-13)
        assert close(w.variance(), float(row[6]) / float(row[4]), 1e-12)
    for row in rows("cov"):
        c = stats.RunningCovariance()
        c.push_array(nums(row[2]), nums(row[3]))
        sxx, sxy = float(row[6]), float(row[8])
        assert close(c.slope(), sxy / sxx, 1e-12, 1.0)
        assert close(c.covariance(), sxy / (c.count() - 1), 1e-12, 1.0)
    for row in rows("ewm"):
        e = stats.ExponentialMoments(float(row[2]))
        e.push_array(nums(row[3]))
        assert close(e.mean(), float(row[4]), 1e-13, 1.0)


def test_invalid_input_raises() -> None:
    """A nonfinite value, an empty state and a bad alpha raise the library errors."""
    m = stats.RunningMoments()
    with pytest.raises(ValueError, match="finite"):
        m.push(float("nan"))
    with pytest.raises(ValueError, match="too few"):
        m.mean()
    with pytest.raises(ValueError, match="alpha"):
        stats.ExponentialMoments(0.0)
