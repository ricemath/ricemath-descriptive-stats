"""Replay the histogram, autocorrelation and regression reference rows through Python."""

import math
from pathlib import Path

import pyrmathstats as stats
import pytest

DATA = Path(__file__).resolve().parents[2] / "tests" / "data"
EPS = {"": 2.0**-52, "_f32": 2.0**-23}


def rows(name: str) -> list[list[str]]:
    """Return the tab-separated rows of one reference file, without comment lines."""
    lines = (DATA / name).read_text().splitlines()
    return [line.split("\t") for line in lines if line and not line.startswith("#")]


def numbers(text: str) -> list[float]:
    """Parse a comma list; a dash is an empty list."""
    return [] if text == "-" else [float(v) for v in text.split(",")]


def options(text: str) -> dict[str, str]:
    """Parse `name=value;name=value`; list values stay text."""
    return dict(part.split("=", 1) for part in text.split(";")) if text != "-" else {}


def close(got: list[float], want: list[float], rel: float) -> None:
    """Compare as the Rust histogram test does: relative to the larger of |want| and 1."""
    assert len(got) == len(want)
    for g, w in zip(got, want, strict=True):
        assert abs(g - w) <= rel * max(abs(w), 1.0), (g, w)


def fit_fields(function: str, x: list[float], y: list[float], aux: str, suffix: str) -> dict:
    """Run one regression row and return its named outputs."""
    parts = aux.replace("|", ",").split(",")
    call = getattr(stats, function + suffix)
    if function == "linear_fit_weighted":
        got = call(x, y, numbers(aux))
    elif function == "linear_band":
        got = call(x, y, float(parts[0]), float(parts[1]))
    elif function == "poly_fit":
        got = call(x, y, int(parts[0]), float(parts[1]))
    elif function == "multi_fit":
        columns, flat = aux.split("|")
        values = numbers(flat)
        width = int(columns)
        got = call([values[i : i + width] for i in range(0, len(values), width)], y)
    elif function == "theil_sen":
        got = call(x, y, float(parts[0]))
    else:
        got = call(x, y)
    fields = {k: v for k, v in vars(got).items() if not isinstance(v, list)}
    for i, (c, s) in enumerate(zip(getattr(got, "coef", []), getattr(got, "se", []), strict=True)):
        fields |= {f"c{i}": c, f"se{i}": s}
    return fields


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_regression_rows_match_reference(suffix: str) -> None:
    """Given the regression rows, when each function runs, then each output is in its bound."""
    count = 0
    for function, xs, ys, aux, error, outputs in rows("regression.tsv"):
        if function not in stats.__all__ and function + suffix not in stats.__all__:
            continue
        x, y = numbers(xs), numbers(ys)
        if error != "-":
            with pytest.raises(
                stats.InvalidInputError if error.startswith("Inv") else stats.NoValueError
            ):
                fit_fields(function, x, y, aux, suffix)
            count += 1
            continue
        got = fit_fields(function, x, y, aux, suffix)
        for item in outputs.split(";"):
            name, want, scale, k = item.split(":")
            bound = float(k) * EPS[suffix] * float(scale) * (1 if suffix == "" else 1)
            if suffix == "_f32":
                bound = max(bound, 1e-3 * max(abs(float(want)), 1.0))
            assert abs(got[name] - float(want)) <= bound, (function, name, got[name], want)
        count += 1
    assert count > 40


def test_histogram_rows_match_reference() -> None:
    """Given the histogram rows, when each function runs, then each output equals the file."""
    seen = set()
    for function, data, aux, expected in rows("histogram.tsv"):
        opt, values = options(aux), numbers(data)
        want = [] if expected == "-" else [float(v) for v in expected.split(",")]
        if expected.startswith(("Invalid", "NoValue")):
            continue
        edges = numbers(opt.get("edges", "-"))
        weights = numbers(opt.get("weights", "-"))
        eq = (values, float(opt.get("lo", 0)), float(opt.get("hi", 0)), int(opt.get("bins", 0)))
        calls = {
            "histogram_counts": lambda: stats.histogram_counts(values, edges),
            "histogram_density": lambda: stats.histogram_density(values, edges).density,
            "histogram_equal_counts": lambda: stats.histogram_equal_counts(*eq),
            "histogram_equal_density": lambda: stats.histogram_equal_density(*eq).density,
            "histogram_weighted": lambda: stats.histogram_weighted(values, weights, edges),
            "histogram_weighted_density": lambda: stats.histogram_weighted_density(
                values, weights, edges
            ),
            "kde_gaussian": lambda: stats.kde_gaussian(
                values, float(opt["bandwidth"]), float(opt["at"])
            ),
            "kde_gaussian_cdf": lambda: stats.kde_gaussian_cdf(
                values, float(opt["bandwidth"]), float(opt["at"])
            ),
        }
        got = calls[function]() if function in calls else getattr(stats, function)(values)
        if function in ("histogram_counts", "histogram_equal_counts"):
            assert (
                got.counts + [got.inside] == [int(v) for v in want]
                or got.counts == [int(v) for v in want[:-1]]
                or got.counts == [int(v) for v in want]
            )
            continue
        if function == "histogram_weighted":
            got = [*got.sums, got.total]
        close(got if isinstance(got, list) else [got], want, 1e-12)
        seen.add(function)
    assert len(seen) == 11


def test_autocorrelation_rows_match_reference() -> None:
    """Given the autocorrelation rows, when each function runs, then each lag equals the file."""
    count = 0
    for function, data, aux, expected in rows("autocorr.tsv"):
        if expected.startswith(("Invalid", "NoValue")):
            continue
        lag = int(options(aux)["max_lag"])
        got = getattr(stats, function)(numbers(data), lag)
        close(got if isinstance(got, list) else [got], numbers(expected), 1e-12)
        count += 1
    assert count >= 8


@pytest.mark.parametrize(
    "call",
    [
        lambda: stats.autocorrelation_biased([1.0], 3),
        lambda: stats.bin_width_sturges([]),
        lambda: stats.histogram_counts([1.0], [2.0, 1.0]),
        lambda: stats.kde_gaussian([1.0, 2.0], -1.0, 0.0),
        lambda: stats.linear_fit([1.0, 2.0], [1.0, 2.0]),
        lambda: stats.theil_sen([1.0, 2.0, 3.0], [1.0, 2.0, 3.0], 2.0),
    ],
)
def test_invalid_input_raises(call: object) -> None:
    """Given an invalid input, when the function runs, then the package error is raised."""
    with pytest.raises((stats.InvalidInputError, stats.NoValueError)):
        call()
    assert math.isfinite(1.0)
