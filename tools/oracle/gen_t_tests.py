"""Generate t-test reference rows with mpmath at 50 digits; shares no code with the crate."""

import argparse
import importlib
import platform
from fractions import Fraction
from pathlib import Path
from typing import Any, SupportsFloat

mp: Any = importlib.import_module("mpmath")
mp.mp.dps = 50
CONFS = ["0.9", "0.95", "0.99", "0.5"]
SIZES = [2, 3, 5, 8, 12, 20, 35, 60, 100, 200]
PAIRS = [
    (2, 2),
    (2, 200),
    (200, 2),
    (3, 7),
    (7, 3),
    (10, 10),
    (20, 35),
    (50, 50),
    (100, 30),
    (200, 200),
    (5, 60),
    (60, 5),
]


def real(f: Fraction) -> SupportsFloat:
    """Return an exact fraction as an mpmath number."""
    return mp.mpf(f.numerator) / f.denominator


def two_sided(t: SupportsFloat, df: SupportsFloat) -> SupportsFloat:
    """P(|T| >= |t|) from the regularized incomplete beta I_{df/(df+t^2)}(df/2, 1/2)."""
    t, df = mp.mpf(t), mp.mpf(df)
    return mp.betainc(df / 2, mp.mpf(1) / 2, 0, df / (df + t * t), regularized=True)


def tails(
    t: SupportsFloat, df: SupportsFloat
) -> tuple[SupportsFloat, SupportsFloat, SupportsFloat]:
    """Return p_two_sided, p_less and p_greater without subtracting a tiny tail from 1."""
    half = two_sided(t, df) / 2
    less, greater = (half, 1 - half) if t < 0 else (1 - half, half)
    return 2 * min(less, greater), less, greater


def quantile(conf: str, df: SupportsFloat) -> SupportsFloat:
    """Return the t quantile at (1 + conf)/2 by root finding on the two-sided tail."""
    target = 1 - mp.mpf(conf)
    return mp.findroot(
        lambda q: two_sided(q, df) - target,
        (mp.mpf(0), mp.mpf(10) ** 6),
        solver="illinois",
        tol=mp.mpf(10) ** -40,
        maxsteps=500,
    )


def confirm_handbook() -> None:
    """Check the identities against the NIST/SEMATECH values read on 2026-12-24."""
    assert abs(quantile("0.95", 326) - mp.mpf("1.9673")) < 5e-5

    def chi2_cdf(x: SupportsFloat, k: int) -> SupportsFloat:
        return mp.gammainc(mp.mpf(k) / 2, 0, mp.mpf(x) / 2, regularized=True)

    def f_cdf(x: SupportsFloat, a: int, b: int) -> SupportsFloat:
        x = mp.mpf(x)
        return mp.betainc(mp.mpf(a) / 2, mp.mpf(b) / 2, 0, a * x / (a * x + b), regularized=True)

    chi = mp.findroot(lambda x: chi2_cdf(x, 9) - mp.mpf("0.95"), 16.9)
    f1 = mp.findroot(lambda x: f_cdf(x, 9, 90) - mp.mpf("0.95"), 1.98)
    f2 = mp.findroot(lambda x: f_cdf(x, 2, 12) - mp.mpf("0.95"), 3.9)
    # The handbook prints truncated or rounded digits, so the bounds are one printed unit.
    assert abs(chi - mp.mpf("16.919")) < 5e-4
    assert abs(f1 - mp.mpf("1.9855")) < 1e-4
    assert abs(f2 - mp.mpf("3.89")) < 5e-3
    assert abs((1 - f_cdf("9.59", 2, 12)) - mp.mpf("0.00325")) < 5e-6


def sample(n: int, seed: int, spread: int, shift: int) -> list[Fraction]:
    """Return dyadic values k/16, exactly representable, from integer arithmetic."""
    return [Fraction(((i * 37 + seed * 11) % 61 - 30) * spread + shift * 16, 16) for i in range(n)]


def stats(v: list[Fraction]) -> tuple[int, Fraction, Fraction]:
    """Return the count, the mean and the variance with divisor n - 1, as exact fractions."""
    n = len(v)
    m = sum(v) / n
    return n, m, sum((a - m) ** 2 for a in v) / (n - 1)


def join(v: list[Fraction]) -> str:
    """Write values as exact float text, comma separated."""
    return ",".join(repr(float(a)) for a in v)


def row(function: str, inputs: tuple[str, str, str, str], conf: str, out: dict) -> str:
    """Write one row: inputs, then the reference values at 40 digits."""
    fields = [function, *inputs, conf]
    if "df" in out:
        p2, pl, pg = tails(out["t"], out["df"])
        hw = quantile(conf, out["df"]) * out["se"]
        values = [
            out["t"],
            out["df"],
            p2,
            pl,
            pg,
            out["est"],
            out["se"],
            out["est"] - hw,
            out["est"] + hw,
        ]
        fields += [mp.nstr(v, 40) for v in values]
    else:
        fields += [mp.nstr(out["value"], 40)] + ["-"] * 8
    return "\t".join(fields)


def one(x: list[Fraction], mu0: SupportsFloat) -> dict:
    """Return the reference values of the one-sample test."""
    n, m, v = stats(x)
    se = mp.sqrt(real(v) / n)
    return {"t": (real(m) - mu0) / se, "df": mp.mpf(n - 1), "est": real(m), "se": se}


def pooled_sd(x: list[Fraction], y: list[Fraction]) -> SupportsFloat:
    """Return the pooled standard deviation."""
    n1, _, v1 = stats(x)
    n2, _, v2 = stats(y)
    return mp.sqrt(real(((n1 - 1) * v1 + (n2 - 1) * v2) / (n1 + n2 - 2)))


def two_numbers(s1: tuple, s2: tuple, variances: str) -> dict:
    """Return the two-sample reference values from (mean, variance, n) of each group."""
    (m1, a, n1), (m2, b, n2) = s1, s2
    est = m1 - m2
    if variances == "welch":
        sa, sb = a / n1, b / n2
        se = mp.sqrt(sa + sb)
        df = (sa + sb) ** 2 / (sa**2 / (n1 - 1) + sb**2 / (n2 - 1))
    else:
        df = mp.mpf(n1 + n2 - 2)
        se = mp.sqrt(((n1 - 1) * a + (n2 - 1) * b) / df * (mp.mpf(1) / n1 + mp.mpf(1) / n2))
    return {"t": est / se, "df": df, "est": est, "se": se}


def triple(x: list[Fraction]) -> tuple:
    """Return (mean, variance, n) of exact data as mpmath numbers."""
    n, m, v = stats(x)
    return real(m), real(v), n


def two(x: list[Fraction], y: list[Fraction], variances: str) -> dict:
    """Return the two-sample reference values from data."""
    return two_numbers(triple(x), triple(y), variances)


def one_rows() -> list[str]:
    """One-sample rows: sizes 2 to 200 and shifts of 0 to 40 standard errors."""
    out = []
    for i, n in enumerate(SIZES):
        x = sample(n, i, 1 + i % 3, 0)
        se = mp.sqrt(real(stats(x)[2]) / n)
        for j, shift in enumerate((0, 1, 5, 40)):
            mu0 = Fraction(int(mp.nint(-shift * se * 16)), 16)
            out.append(
                row(
                    "t_test_one_sample",
                    (join(x), "-", repr(float(mu0)), "-"),
                    CONFS[(i + j) % 4],
                    one(x, real(mu0)),
                )
            )
    for i, n in enumerate(SIZES):
        x = sample(n, i + 3, 2, 0)
        y = [a + Fraction((k * 5) % 7 - 3, 16) + Fraction(i % 4, 2) for k, a in enumerate(x)]
        d = [a - b for a, b in zip(x, y, strict=True)]
        out.append(
            row("t_test_paired", (join(x), join(y), "0.0", "-"), CONFS[i % 4], one(d, mp.mpf(0)))
        )
    return out


def two_rows() -> list[str]:
    """Two-sample rows, both variance models, and the effect sizes."""
    out = []
    for i, (n1, n2) in enumerate(PAIRS):
        for j, (s1, s2, shift) in enumerate(((1, 1, 0), (1, 3, 1), (6, 1, 3), (1, 1, 30))):
            x, y = sample(n1, i, s1, shift), sample(n2, i + 5, s2, 0)
            out += [
                row(
                    "t_test_two_sample",
                    (join(x), join(y), "0.0", v),
                    CONFS[(i + j) % 4],
                    two(x, y, v),
                )
                for v in ("pooled", "welch")
            ]
            d = (real(stats(x)[1]) - real(stats(y)[1])) / pooled_sd(x, y)
            g = d * (1 - mp.mpf(3) / (4 * (n1 + n2) - 9))
            out.append(row("cohen_d", (join(x), join(y), "0.0", "-"), "0.95", {"value": d}))
            out.append(row("hedges_g", (join(x), join(y), "0.0", "-"), "0.95", {"value": g}))
    return out


def summary_rows() -> list[str]:
    """Summary-number rows; sd is irrational, written at 40 digits and rounded by the reader."""
    out = []

    def text(s: tuple) -> str:
        return f"{mp.nstr(s[0], 40)},{mp.nstr(mp.sqrt(s[1]), 40)},{s[2]}"

    for i, n in enumerate((2, 9, 40, 150)):
        x, y = sample(n, i + 1, 2, 0), sample(n + 3, i + 9, 1, 1)
        mu0 = mp.mpf("0.25") * (i + 1)
        out.append(
            row(
                "t_test_one_sample_from_summary",
                (text(triple(x)), "-", mp.nstr(mu0, 20), "-"),
                "0.95",
                one(x, mu0),
            )
        )
        out += [
            row(
                "t_test_two_sample_from_summary",
                (text(triple(x)), text(triple(y)), "0.0", v),
                "0.95",
                two(x, y, v),
            )
            for v in ("pooled", "welch")
        ]
    # NIST AUTO83B: the summary numbers of the handbook page.
    s1 = (mp.mpf("20.14458"), mp.mpf("6.41470") ** 2, 249)
    s2 = (mp.mpf("30.48101"), mp.mpf("6.10771") ** 2, 79)
    out += [
        row(
            "t_test_two_sample_from_summary",
            ("20.14458,6.41470,249", "30.48101,6.10771,79", "0.0", v),
            "0.95",
            two_numbers(s1, s2, v),
        )
        for v in ("pooled", "welch")
    ]
    return out


def main() -> None:
    """Write tests/data/t_tests.tsv."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    confirm_handbook()
    root = Path(__file__).resolve().parents[2] / "tests" / "data"
    root.mkdir(exist_ok=True)
    header = (
        f"# gen_t_tests.py version 1; date {args.date}; Python {platform.python_version()}; "
        f"mpmath {mp.__version__}\n"
        "# O: mpmath 50 digits; p from regularized incomplete beta; quantile by root finding\n"
        "# tolerance: statistic, df 1e-12; p 1e-10 relative; estimate, se, ci 1e-10 "
        "(scale |est| + half width)\n"
        "# function x y mu0 variances confidence statistic df p_two p_less p_greater "
        "est se ci_low ci_high\n"
    )
    body = "\n".join(one_rows() + two_rows() + summary_rows())
    (root / "t_tests.tsv").write_text(header + body + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
