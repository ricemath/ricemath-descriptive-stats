"""Replay tests/data/ratio.tsv through the Python ratio of means (ctypes form and compiled form)."""

import importlib.util
import itertools
import os
import sys
from collections.abc import Mapping
from pathlib import Path
from typing import Any

import pyrmathstats as stats
import pytest
from pyrmathstats import _ratio
from pyrmathstats._ratio import RatioResult

DATA = Path(__file__).resolve().parents[2] / "tests" / "data" / "ratio.tsv"
ROWS = [
    line.split("\t")
    for line in DATA.read_text().splitlines()
    if line and not line.startswith("#")
]


def _compiled() -> dict:
    """Return the functions of the compiled (pyo3) module that the gate built."""
    path = os.environ.get("RICEMATH_STATS_PYO3_LIB")
    if path is None:
        return {}
    name = "pyrmathstats._native_pyo3"
    if name not in sys.modules:
        spec = importlib.util.spec_from_file_location(name, path)
        assert spec is not None
        assert spec.loader is not None
        module = importlib.util.module_from_spec(spec)
        sys.modules[name] = module
        spec.loader.exec_module(module)
    return vars(sys.modules[name])


FORMS: dict[str, Mapping[str, Any]] = {"ctypes": _ratio.RATIO, "public": vars(stats)}
if _compiled():
    FORMS["compiled"] = _compiled()


def numbers(text: str) -> list[float]:
    """Read a comma list."""
    return [float(p) for p in text.split(",")]


def call(table: Mapping[str, Any], fields: list[str], suffix: str = "") -> RatioResult:
    """Call the function of the row in one form."""
    x, y = numbers(fields[1]), numbers(fields[2])
    confidence, variances = float(fields[4]), int(fields[3] == "welch")
    name = fields[0] + suffix
    if fields[0] == "ratio_of_means_paired":
        return table[name](x, y, confidence)
    if fields[0] == "ratio_of_means":
        return table[name](x, y, variances, confidence)
    return table[name](
        x[0], x[1], int(x[2]), y[0], y[1], int(y[2]), variances, confidence
    )


def check(got: RatioResult, fields: list[str], tol: float) -> None:
    """Compare kind and limits with the oracle row."""
    assert got.kind == fields[5]
    ratio = float(fields[6])
    assert got.ratio == pytest.approx(ratio, rel=1e-6 if tol > 1e-6 else 1e-12)
    if fields[5] == "unlimited":
        assert (got.lower, got.upper, got.up_to, got.from_) == (None, None, None, None)
        return
    want = float(fields[9]), float(fields[10])
    have = (got.lower, got.upper) if fields[5] == "bounded" else (got.up_to, got.from_)
    absent = (
        (got.up_to, got.from_) if fields[5] == "bounded" else (got.lower, got.upper)
    )
    assert absent == (None, None)
    scale = max(abs(want[0]), abs(want[1]), abs(ratio))
    for g, w in zip(have, want, strict=True):
        assert g is not None
        assert abs(g - w) <= tol * scale, (g, w, fields)


@pytest.mark.parametrize("form", list(FORMS))
def test_oracle_rows_f64(form: str) -> None:
    """Given each oracle row, when it is replayed in Python, then the limits agree."""
    for fields in ROWS:
        check(call(FORMS[form], fields), fields, 1e-9)


@pytest.mark.parametrize("form", list(FORMS))
def test_oracle_rows_f32(form: str) -> None:
    """Given each oracle row of ordinary size, when it is replayed in f32, then it agrees."""
    for fields in ROWS:
        if any(abs(v) > 1e15 for col in fields[1:3] for v in numbers(col)):
            continue
        check(call(FORMS[form], fields, "_f32"), fields, 2e-3)


def test_absent_limit_is_none_and_kinds_are_named() -> None:
    """Given a case with no limit, when Python returns it, then the limit is None."""
    seen = {fields[5] for fields in ROWS}
    assert "unlimited" in seen
    for form in FORMS.values():
        result = form["ratio_of_means_from_summary"](
            10.0, 40.0, 3, 5.0, 40.0, 3, 0, 0.95
        )
        assert result.kind == "unlimited"
        assert (result.lower, result.upper, result.up_to, result.from_) == (None,) * 4


def test_summary_and_raw_forms_agree() -> None:
    """Given the same data, when raw and summary forms run, then the limits agree."""
    pairs = 0
    for first, second in itertools.pairwise(ROWS):
        if first[0] != "ratio_of_means" or second[0] != "ratio_of_means_from_summary":
            continue
        if first[3:6] != second[3:6]:
            continue
        a, b = call(_ratio.RATIO, first), call(_ratio.RATIO, second)
        assert a.kind == b.kind
        for g, h in (
            (a.lower, b.lower),
            (a.upper, b.upper),
            (a.up_to, b.up_to),
            (a.from_, b.from_),
        ):
            assert (g is None) == (h is None)
            if g is not None:
                assert g == pytest.approx(h, rel=1e-7)
        pairs += 1
    assert pairs > 0


def test_errors_raise_the_package_error() -> None:
    """Given a zero mean or a bad code, when the ratio runs, then the package error is raised."""
    cases = [
        (
            "ratio_of_means_from_summary",
            (1.0, 1.0, 5, 0.0, 1.0, 5, 0, 0.95),
            "NoValueError",
        ),
        (
            "ratio_of_means_from_summary",
            (1.0, 1.0, 5, 2.0, 1.0, 5, 9, 0.95),
            "InvalidInputError",
        ),
        (
            "ratio_of_means_paired",
            ([1.0, 2.0, 3.0], [1.0, 2.0], 0.95),
            "InvalidInputError",
        ),
    ]
    for form in FORMS.values():
        for name, args, error in cases:
            with pytest.raises(
                Exception, match=r"\w"
            ) as info:  # the class differs by form
                form[name](*args)
            assert type(info.value).__name__ == error


def test_result_carries_df_and_t_quantile() -> None:
    """The result exposes the degrees of freedom and the t quantile as floats."""
    result = RatioResult(1.0, 2.0, 3.0, "bounded", 0.5, 1.5, None, None)
    assert (result.df, result.t_quantile) == (2.0, 3.0)
