"""Replay tests/fixtures/ecdf_tests.tsv and censored.tsv through the Python binding.

The tolerances are those of the Rust tests (tests/ecdf_tests.rs, tests/censored.rs).
"""

from collections.abc import Callable
from pathlib import Path

import pyrmathstats as stats
import pytest

FIXTURES = Path(__file__).resolve().parents[2] / "tests" / "fixtures"


def rows(file: str, kind: str) -> list[list[str]]:
    """Return the fields of the rows of one kind."""
    lines = [x for x in (FIXTURES / file).read_text().splitlines() if x and x[0] != "#"]
    return [x.split("\t") for x in lines if x.split("\t")[0] == kind]


def frac(text: str) -> float:
    """Read a number or a fraction."""
    top, _, bottom = text.partition("/")
    return float(top) / float(bottom) if bottom else float(top)


def data(text: str) -> tuple[list[float], list[int]]:
    """Read `value:flag,...` into values and flags."""
    pairs = [p.split(":") for p in text.split(",")]
    return [float(a) for a, _ in pairs], [int(b) for _, b in pairs]


def side(name: str) -> int:
    """Return 1 for a left option, else 0."""
    return 1 if name.startswith("left") else 0


def close(got: float, want: float, tol: float) -> None:
    """Check the relative-plus-absolute bound."""
    assert abs(got - want) <= tol * (1.0 + abs(want)), (got, want)


@pytest.mark.parametrize("row", rows("ecdf_tests.tsv", "ks_volume"))
def test_ks_volume(row: list[str]) -> None:
    """Given a reference row, when the exact law runs, then it matches the volume."""
    n = int(row[1])
    close(1.0 - stats.kolmogorov_exact_sf(n, frac(row[2])), float(row[3]), 1e-12)


@pytest.mark.parametrize("row", rows("ecdf_tests.tsv", "ad_sf"))
def test_ad_sf(row: list[str]) -> None:
    """Given a reference row, when the limit law runs, then it matches the integral."""
    close(stats.anderson_darling_sf(float(row[2]), int(row[1])), float(row[3]), 1e-8)
    close(
        stats.anderson_darling_sf_at(float(row[2]), int(row[1]), 0.5),
        float(row[3]),
        1e-8,
    )


@pytest.mark.parametrize("row", rows("censored.tsv", "iv"))
def test_interval(row: list[str]) -> None:
    """Given a reference row, when the interval runs, then it matches the bound."""
    option, level = row[2].split("|")
    got = stats.kaplan_meier_interval(float(row[3]), float(row[4]), side(option), float(level))
    close(got.lower if row[5] == "low" else got.upper, float(row[6]), 1e-12)


def groups(kind: str) -> dict[str, list[list[str]]]:
    """Group the rows of one kind by case and option."""
    out: dict[str, list[list[str]]] = {}
    for r in rows("censored.tsv", kind):
        out.setdefault(r[1] + "|" + r[2], []).append(r)
    return out


@pytest.mark.parametrize("group", list(groups("km").values()))
def test_kaplan_meier(group: list[list[str]]) -> None:
    """Given a data set, when the estimate runs, then steps and mean match."""
    want = {r[5]: float(r[6]) for r in group}
    values, flags = data(group[0][3])
    censoring = side(group[0][2])
    fit = stats.kaplan_meier(values, flags, censoring)
    for k, (v, c, w) in enumerate(zip(fit.values, fit.cdf, fit.variance, strict=True)):
        close(v, want[f"value[{k}]"], 1e-13)
        close(c, want[f"cdf[{k}]"], 1e-13)
        close(w, want[f"var[{k}]"], 1e-13)
    close(fit.below_first, want["below"], 1e-13)
    mean = stats.kaplan_meier_mean(values, flags, censoring)
    close(mean.mean, want["mean"], 1e-13)
    close(mean.variance, want["mean_var"], 1e-13)
    assert mean.restricted == bool(want["restricted"])
    f32 = stats.kaplan_meier_f32(values, flags, censoring)
    assert len(f32.values) == len(fit.values)


@pytest.mark.parametrize("group", list(groups("lr").values()))
def test_logrank(group: list[list[str]]) -> None:
    """Given two samples, when the test runs, then it matches and a bad flag fails."""
    want = {r[5]: float(r[6]) for r in group}
    x, xd = data(group[0][3])
    y, yd = data(group[0][4])
    option = group[0][2]
    weight = 1 if option.endswith("gehan") else 0
    got = stats.logrank_test(x, xd, y, yd, side(option), weight, 0)
    close(got.score, want["score"], 1e-13)
    close(got.variance, want["variance"], 1e-13)
    close(got.statistic, want["statistic"], 1e-13)
    close(got.p_value, want["p_two"], 1e-12)
    with pytest.raises(stats.InvalidInputError) as error:
        stats.logrank_test(x, [2, *xd[1:]], y, yd, 0, 0, 0)
    assert error.value.name == "x_detected"


@pytest.mark.parametrize("group", list(groups("gk").values()))
def test_generalized_kendall(group: list[list[str]]) -> None:
    """Given two samples, when the test runs, then it matches the reference."""
    want = {r[5]: float(r[6]) for r in group}
    x, xd = data(group[0][3])
    y, yd = data(group[0][4])
    first, second = group[0][2].split("|")
    got = stats.generalized_kendall(x, xd, side(first), y, yd, side(second), 0)
    close(got.tau, want["tau"], 1e-13)
    close(got.score, want["score"], 1e-13)
    close(got.variance, want["variance"], 1e-13)
    close(got.p_value, want["p_two"], 1e-12)


def test_tests_and_limits() -> None:
    """Given small samples, when each test runs, then the result is sensible."""
    a, b = [1.0, 2.0, 2.5], [3.0, 4.0, 0.5, 2.2]
    assert 0 < stats.ks_two_sample(a, b, 1).p_value <= 1
    assert 0 < stats.ks_two_sample(a, b, 0).p_value <= 1
    assert stats.kuiper_two_sample(a, b).statistic > 0
    cdf = [0.1, 0.4, 0.8, 0.95]
    assert stats.kuiper_one_sample(cdf).statistic > 0
    assert stats.anderson_darling_one_sample(cdf).p_value > 0
    assert stats.ks_one_sample(cdf, 0).statistic > 0
    assert cdf == [0.1, 0.4, 0.8, 0.95]
    assert stats.anderson_darling_k_sample([1.0, 2.0, 3.5, 4.0, 5.0, 0.2, 6.0], [3, 4]).variance > 0
    assert stats.kolmogorov_sf(1.0) > 0
    assert stats.kuiper_sf_f32(1.0) > 0
    assert stats.kaplan_meier_at(1.5, [1.0, 2.0], [0.2, 0.5], 0.0) == 0.2
    assert stats.kaplan_meier_quantile(0.3, [1.0, 2.0], [0.2, 0.5], 0.0) > 0


@pytest.mark.parametrize(
    "call",
    [
        lambda: stats.kolmogorov_sf(-1.0),
        lambda: stats.ks_two_sample([1.0], [2.0], 9),
        lambda: stats.kaplan_meier_interval(0.4, 0.02, 7, 0.5),
    ],
)
def test_invalid_input(call: Callable[[], object]) -> None:
    """Given an invalid input, when the call runs, then InvalidInputError is raised."""
    with pytest.raises(stats.InvalidInputError):
        call()
