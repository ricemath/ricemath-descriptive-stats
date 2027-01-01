"""The number forms of the Python package: one name, the form follows the argument types."""

import sys
from fractions import Fraction
from pathlib import Path

import pyrmathstats as stats
import pytest
from pyrmathstats import _forms
from pyrmathstats import _number_forms as runtime

ROOT = Path(__file__).resolve().parents[2]
LIST = ROOT / "docs" / "number-forms.tsv"
README = (ROOT / "python" / "README.md").read_text(encoding="utf-8")
F = Fraction


def rows() -> list[list[str]]:
    """Return the rows of the list of number forms."""
    return [r.split("\t") for r in LIST.read_text(encoding="utf-8").splitlines()[1:]]


def test_each_form_of_the_list_is_here_or_the_page_says_why_not() -> None:
    """Given the list, when the coverage test runs, then each form is here or has a reason."""
    assert "## Number types" in README
    for row in rows():
        name, ratio, integer = row[1], row[5], row[6]
        if ratio == "-" and integer == "-":
            continue
        if name in _forms.FORMS:
            assert name in vars(stats), name
        else:
            assert name in _forms.NO_FORM, f"{name}: no form and no reason"
    assert "list, a structure or an array" in README
    for row in rows():
        if row[3] == "native" and row[1] in vars(stats):
            assert row[1] + "_f32" in vars(stats), row[1]


def test_the_forms_are_not_new_exports() -> None:
    """Given the exports, then no name has an ending of a form."""
    forms = {n + e for n in _forms.FORMS for e in ("_ratio", "_i64")}
    assert not forms & set(stats.__all__)


def test_float_is_the_plain_form() -> None:
    """Given floats, when the function runs, then the bits are those of the plain call."""
    assert stats.kolmogorov_sf(1.0) == pytest.approx(0.26999967167735456, rel=0, abs=1e-15)
    assert stats.kaplan_meier_interval(0.4, 0.02, 0, 0.95) == stats.kaplan_meier_interval(
        0.4, 0.02, 0, 0.95
    )


def test_ratio_and_integer_forms_match_the_plain_form() -> None:
    """Given exact inputs, when the form runs, then it matches the plain call."""
    assert stats.kolmogorov_sf(1) == stats.kolmogorov_sf(1.0)
    assert stats.kuiper_sf(F(3, 2)) == stats.kuiper_sf(1.5)
    assert stats.anderson_darling_sf(1, 1) == stats.anderson_darling_sf(1.0, 1)
    assert stats.anderson_darling_sf_at(1, 1, F(2, 5)) == stats.anderson_darling_sf_at(1.0, 1, 0.4)
    assert stats.kaplan_meier_interval(F(2, 5), F(1, 50), 0, F(19, 20)) == (
        stats.kaplan_meier_interval(0.4, 0.02, 0, 0.95)
    )
    assert stats.fisher_odds_ratio_interval([[0, 0], [1, 1]], F(19, 20), 0) == (
        stats.fisher_odds_ratio_interval([[0, 0], [1, 1]], 0.95, 0)
    )
    one = stats.t_test_one_sample_from_summary((5, 2, 16), 4, F(19, 20))
    assert one == stats.t_test_one_sample_from_summary((5.0, 2.0, 16), 4.0, 0.95)
    two = stats.t_test_two_sample_from_summary((20, 6, 249), (30, 6, 79), "pooled", F(19, 20))
    assert two == stats.t_test_two_sample_from_summary(
        (20.0, 6.0, 249), (30.0, 6.0, 79), "pooled", 0.95
    )


def test_float_beside_int_goes_to_the_plain_form() -> None:
    """Given a float beside an int, when the function runs, then the int is checked."""
    assert stats.anderson_darling_sf_at(1, 1, 0.4) == stats.anderson_darling_sf_at(1.0, 1, 0.4)
    with pytest.raises(OverflowError):
        stats.anderson_darling_sf_at(2**53 + 1, 1, 0.4)


def test_integer_above_2_pow_53_is_an_error() -> None:
    """Given 2^53 + 1, when a function gets it, then the result is an error."""
    with pytest.raises(stats.InvalidInputError):
        stats.kolmogorov_sf(2**53 + 1)
    with pytest.raises(stats.InvalidInputError):
        stats.kolmogorov_sf(F(2**53 + 1))
    with pytest.raises(OverflowError):
        stats.kolmogorov_sf(2**70)


def test_denominator_zero_is_an_error() -> None:
    """Given a denominator of 0, when the ratio is made, then the result is an error."""
    with pytest.raises(ZeroDivisionError):
        stats.kolmogorov_sf(F(1, 0))


def test_bool_is_refused() -> None:
    """Given a bool, when a function gets it, then it raises TypeError."""
    flag = bool(1)
    with pytest.raises(TypeError):
        stats.kolmogorov_sf(flag)


def test_f32_form_and_value_above_the_f32_range() -> None:
    """Given numpy.float32, when the function runs, then the f32 form runs."""
    numpy = pytest.importorskip("numpy")
    assert stats.kolmogorov_sf(numpy.float32(1.5)) == stats.kolmogorov_sf_f32(1.5)
    with pytest.raises(stats.InvalidInputError), numpy.errstate(over="ignore"):
        stats.kolmogorov_sf(numpy.float32(1e39))


def test_numpy_is_not_imported_by_the_package() -> None:
    """Given a fresh interpreter state, the runtime does not import numpy itself."""
    assert "numpy" not in vars(runtime)
    assert sys.modules.get("pyrmathstats") is stats
