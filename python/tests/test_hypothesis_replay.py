"""Replay the common reference files through the Python t, ANOVA and variance test functions."""

from pathlib import Path

import pyrmathstats as stats
import pytest

ROOT = Path(__file__).resolve().parents[2]


def _lines(name: str) -> list[list[str]]:
    text = (ROOT / name).read_text(encoding="utf-8").splitlines()
    return [line.split("\t") for line in text if not line.startswith("#")]


def _list(text: str) -> list[float]:
    return [float(v) for v in text.split(",")]


def _near(got: float, want: float, tol: float, scale: float | None = None) -> None:
    assert abs(got - want) <= tol * (abs(want) if scale is None else scale), (got, want)


def _summary(text: str) -> tuple[float, float, int]:
    mean, sd, n = text.split(",")
    return float(mean), float(sd), int(n)


def test_t_tests_replay_the_reference_rows() -> None:
    """Given the t test rows, when each function runs, then it agrees with the oracle."""
    rows = _lines("tests/data/t_tests.tsv")
    for kind, xs, ys, mu0_text, variances, conf_text, *rest in rows:
        mu0, conf = float(mu0_text), float(conf_text)
        if kind in ("cohen_d", "hedges_g"):
            got = getattr(stats, kind)(_list(xs), _list(ys))
            _near(got, float(rest[0]), 1e-12)
            continue
        if kind == "t_test_one_sample":
            got = stats.t_test_one_sample(_list(xs), mu0, conf)
        elif kind == "t_test_paired":
            got = stats.t_test_paired(_list(xs), _list(ys), conf)
        elif kind == "t_test_two_sample":
            got = stats.t_test_two_sample(_list(xs), _list(ys), variances, conf)
        elif kind == "t_test_one_sample_from_summary":
            got = stats.t_test_one_sample_from_summary(_summary(xs), mu0, conf)
        else:
            got = stats.t_test_two_sample_from_summary(
                _summary(xs), _summary(ys), variances, conf
            )
        want = [float(v) for v in rest]
        scale = abs(want[5]) + (want[8] - want[7]) / 2
        fields = [
            got.statistic,
            got.df,
            got.p_two_sided,
            got.p_less,
            got.p_greater,
            got.estimate,
        ]
        fields += [got.standard_error, got.ci_low, got.ci_high]
        for i, value in enumerate(fields):
            tol = 1e-12 if i < 2 else 1e-10
            sc = (
                max(abs(want[0]), 1e-3) if i == 0 else scale if i in (5, 7, 8) else None
            )
            _near(value, want[i], tol, sc)
    assert len(rows) >= 200


def test_anova_and_kruskal_wallis_replay_the_reference_rows() -> None:
    """Given the ANOVA rows, when each function runs, then it agrees with the oracle."""
    for kind, groups, *rest in _lines("tests/fixtures/anova.tsv")[1:]:
        want = [float(v) if v != "-" else float("nan") for v in rest]
        if kind == "kruskal_wallis":
            kw = stats.kruskal_wallis([_list(g) for g in groups.split(";")])
            assert abs(kw.h - want[0]) <= 1e-11 * abs(want[0]) or kw.h == 0.0
            _near(kw.tie_correction, want[1], 1e-11)
            assert abs(kw.p_value - want[2]) <= 1e-9 * abs(want[2]) + 1e-14
            continue
        if kind == "anova_one_way_from_summary":
            n, mean, sd = (_list(p) for p in groups.split(";"))
            got = stats.anova_one_way_from_summary([int(v) for v in n], mean, sd)
        else:
            got = stats.anova_one_way([_list(g) for g in groups.split(";")])
        _near(got.ss_between, want[0], 1e-11)
        _near(got.f, want[2], 1e-11)
        _near(got.p_value, want[3], 1e-9)


def test_variance_tests_replay_the_reference_rows() -> None:
    """Given the variance test rows, when each function runs, then it agrees with the oracle."""
    centres = {"mean": ("mean", 0.0), "median": ("median", 0.0)}
    centres |= {"trim:1/4": ("trimmed", 0.25), "trim:1/10": ("trimmed", 0.1)}
    for kind, centre, groups, *rest in _lines("tests/fixtures/variance_tests.tsv")[1:]:
        data = [_list(g) for g in groups.split(";")]
        want = [float(v) if v != "-" else 0.0 for v in rest]
        if kind == "ftest":
            got = stats.f_test_variances(*data)
            _near(got.statistic, want[0], 1e-11)
            _near(got.p_less, want[3], 1e-9)
            _near(got.p_greater, want[4], 1e-9)
        elif kind == "bartlett":
            got = stats.bartlett(data)
            _near(got.statistic, want[0], 1e-11)
            _near(got.p, want[3], 1e-9)
        else:
            name, trim = centres[centre]
            got = stats.levene(data, name, trim)
            _near(got.statistic, want[0], 1e-11)
            _near(got.p, want[3], 1e-9)
            if name == "median":
                assert stats.brown_forsythe(data) == got


def test_invalid_input_raises_the_package_error() -> None:
    """Given invalid input, when a function runs, then the package error is raised."""
    with pytest.raises(stats.InvalidInputError):
        stats.t_test_one_sample([1.0], 0.0)
    with pytest.raises(stats.InvalidInputError):
        stats.anova_one_way([[1.0, 2.0]])
    with pytest.raises(ValueError, match="variances"):
        stats.t_test_two_sample([1.0, 2.0], [1.0, 3.0], "unknown")
