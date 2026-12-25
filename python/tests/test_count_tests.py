"""Replay the categorical and p-value adjustment reference rows through Python."""

from pathlib import Path

import pyrmathstats as stats
import pytest

FIXTURES = Path(__file__).resolve().parents[2] / "tests" / "fixtures"
METHODS = {"holm_sidak": "holm-sidak"}


def rows(name: str, kind: str) -> list[list[str]]:
    """Return the tab-separated rows of one kind, without comment lines."""
    lines = (FIXTURES / name).read_text().splitlines()
    return [
        r
        for r in (line.split("\t") for line in lines if not line.startswith("#"))
        if r[0] == kind
    ]


def counts(text: str) -> list[int]:
    """Parse a comma list of counts."""
    return [int(v) for v in text.split(",")]


def table(text: str) -> list[list[int]]:
    """Parse the rows, columns and cells of a table row into a list of rows."""
    v = counts(text)
    return [v[2 + i * v[1] : 2 + (i + 1) * v[1]] for i in range(v[0])]


def stat_close(got: float, want: float) -> bool:
    """Statistic tolerance of the Rust test."""
    return abs(got - want) <= 1e-12 * max(abs(want), 1e-300)


def p_close(got: float, want: float) -> bool:
    """P-value tolerance of the Rust test."""
    return abs(got - want) <= 1e-10 * abs(want) + 1e-300


def test_tables_match_reference() -> None:
    """Given the table rows, when each test runs, then it matches the reference."""
    for r in rows("categorical.tsv", "indep"):
        v = counts(r[1])
        t = table(",".join(map(str, v[:-1])))
        got = stats.chi_square_independence(t, yates=v[-1] == 1)
        assert stat_close(got.statistic, float(r[2])), r[1]
        assert p_close(got.p_value, float(r[4])), r[1]
    for r in rows("categorical.tsv", "gindep"):
        got = stats.g_test_independence(table(r[1]))
        assert stat_close(got.statistic, float(r[2])), r[1]
        assert p_close(got.p_value, float(r[4])), r[1]
    for r in rows("categorical.tsv", "cramer"):
        assert stat_close(stats.cramers_v(table(r[1])), float(r[2])), r[1]
    for r in rows("categorical.tsv", "phi"):
        assert stat_close(stats.phi_coefficient(*counts(r[1])), float(r[2])), r[1]


def test_gof_and_mcnemar_match_reference() -> None:
    """Given the goodness-of-fit and McNemar rows, when run, then they match the reference."""
    for kind, function in (("gof", stats.chi_square_gof), ("ggof", stats.g_test_gof)):
        for r in rows("categorical.tsv", kind):
            par, o, e = r[1].split(";")
            got = function(counts(o), [float(x) for x in e.split(",")], int(par))
            assert stat_close(got.statistic, float(r[2])), r[1]
            assert p_close(got.p_value, float(r[4])), r[1]
    for r in rows("categorical.tsv", "mcnemar"):
        b, c, exact = counts(r[1])
        got = stats.mcnemar(b, c, exact=exact == 1)
        assert stat_close(got.statistic, float(r[2])), r[1]
        assert abs(got.p_value - float(r[4])) <= 1e-10 * float(r[4]) + 1e-300, r[1]


def test_expected_counts_uniform_and_f32() -> None:
    """Given a small table, when run in both precisions, then the values agree."""
    assert stats.expected_counts([[10, 20], [30, 40]]) == [[12.0, 18.0], [28.0, 42.0]]
    assert stats.chi_square_gof_uniform([10, 20, 30]).statistic == pytest.approx(10.0)
    assert stats.chi_square_gof_uniform_f32([10, 20, 30]).statistic == pytest.approx(
        10.0, abs=1e-5
    )


def test_p_adjust_and_reject_match_reference() -> None:
    """Given the adjustment rows, when run for every method name, then the sets match."""
    lines = (FIXTURES / "p_adjust_cases.tsv").read_text().splitlines()
    lists: list[list[float]] = []
    hand = [0.01, 0.04, 0.03, 0.005]
    for line in lines:
        f = line.split("\t")
        if f[0] == "P":
            lists.append([float(x) for x in f[2].split()])
        elif f[0] == "R" and int(f[1]) < 30:
            p, method = lists[int(f[1])], METHODS.get(f[2], f[2])
            want = [c == "1" for c in f[4]]
            assert stats.reject(p, float(f[3]), method) == want
            assert [a <= float(f[3]) for a in stats.p_adjust(p, method)] == want
        elif f[0] == "H":
            got = stats.p_adjust(hand, METHODS.get(f[1], f[1]).upper())
            assert got == pytest.approx([float(x) for x in f[2].split()], abs=1e-12)


def test_invalid_input_raises() -> None:
    """Given invalid input, when called, then the package error is raised."""
    with pytest.raises(stats.InvalidInputError):
        stats.chi_square_independence([[5]])
    with pytest.raises(stats.InvalidInputError):
        stats.p_adjust([0.5, 1.5], "holm")
    with pytest.raises(ValueError, match="method"):
        stats.p_adjust([0.5], "nope")
    with pytest.raises(ValueError, match="counts"):
        stats.mcnemar(-1, 2)
