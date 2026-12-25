"""Generate reference rows for the ratio of two means with mpmath at 50 digits.

Shares no code with the crate. The limits are the roots of the quadratic of the not-refused
set, solved with the plain discriminant at 50 digits (the high precision replaces the algebra
that the crate uses against cancellation).
"""

import argparse
import importlib
import platform
from fractions import Fraction
from pathlib import Path
from typing import Any

MPNum = Any  # mpmath numbers are untyped

mp: Any = importlib.import_module("mpmath")
mp.mp.__setattr__("dps", 50)
CONFS = ["0.9", "0.95", "0.99", "0.5"]
PAIRS = [(2, 2), (3, 7), (7, 3), (10, 10), (20, 35), (50, 50), (5, 60), (12, 12)]
BIG = 10**150


def two_sided(t: MPNum, df: MPNum) -> MPNum:
    """P(|T| >= t) from the regularized incomplete beta."""
    t, df = mp.mpf(t), mp.mpf(df)
    return mp.betainc(df / 2, mp.mpf(1) / 2, 0, df / (df + t * t), regularized=True)


def quantile(conf: str, df: MPNum) -> MPNum:
    """Return the t quantile at (1 + conf)/2 by root finding on the two-sided tail."""
    target = 1 - mp.mpf(conf)
    return mp.findroot(
        lambda q: two_sided(q, df) - target,
        (mp.mpf(0), mp.mpf(10) ** 6),
        solver="illinois",
        tol=mp.mpf(10) ** -40,
        maxsteps=500,
    )


def sample(n: int, seed: int, spread: int) -> list[Fraction]:
    """Return dyadic values k/16 from integer arithmetic."""
    return [Fraction(((i * 37 + seed * 11) % 61 - 30) * spread, 16) for i in range(n)]


def stats(v: list[Fraction]) -> tuple[int, Fraction, Fraction]:
    """Return the count, the mean and the variance (divisor n - 1) as exact fractions."""
    n = len(v)
    m = sum(v) / n
    return n, m, sum((a - m) ** 2 for a in v) / (n - 1)


def as_float(v: list[Fraction]) -> list[Fraction]:
    """Round each value to the float that the replay reads, as an exact fraction."""
    return [Fraction(float(a)) for a in v]


def join(v: list[Fraction]) -> str:
    """Write values as float text, comma separated."""
    return ",".join(repr(float(a)) for a in v)


def solve(mx: MPNum, my: MPNum, sx2: MPNum, sy2: MPNum, c: MPNum, df: MPNum, conf: str) -> tuple:
    """Return (kind, t, lower, upper, margin_ok) from the means and their variances."""
    t = quantile(conf, df)
    t2 = t * t
    a, b, cc = my * my - t2 * sy2, mx * my - t2 * c, mx * mx - t2 * sx2
    d = b * b - a * cc
    q = my * my * sx2 - 2 * c * mx * my + mx * mx * sy2
    if a > 0:
        ok = t * mp.sqrt(sy2) < mp.mpf("0.9") * abs(my)
        root = mp.sqrt(max(d, 0))
        r = sorted([(b - root) / a, (b + root) / a])
        return "bounded", t, r[0], r[1], ok
    ok = t * mp.sqrt(sy2) > mp.mpf("1.1") * abs(my) and abs(d) > mp.mpf("0.05") * t2 * q
    if d <= 0:
        return "unlimited", t, None, None, ok
    root = mp.sqrt(d)
    r = sorted([(b - root) / a, (b + root) / a])
    return "outside", t, r[0], r[1], ok


def line(
    function: str, x: str, y: str, variances: str, conf: str, res: tuple, ratio: MPNum, df: MPNum
) -> str:
    """Write one row."""
    kind, t, lo, hi, _ = res
    nums = [ratio, df, t] + ([lo, hi] if lo is not None else ["-", "-"])
    cells = [c if isinstance(c, str) else mp.nstr(c, 40) for c in nums]
    return "\t".join([function, x, y, variances, conf, kind, *cells])


def summary_text(v: list[Fraction]) -> tuple[str, tuple]:
    """Return the summary text of a sample and the float-rounded numbers the replay reads."""
    n, m, var = stats(v)
    mean_s, sd_s = (
        mp.nstr(mp.mpf(m.numerator) / m.denominator, 40),
        mp.nstr(mp.sqrt(mp.mpf(var.numerator) / var.denominator), 40),
    )
    mean_f, sd_f = float(mean_s), float(sd_s)
    return f"{mean_s},{sd_s},{n}", (mp.mpf(mean_f), mp.mpf(sd_f) ** 2, n)


def two_core(s1: tuple, s2: tuple, variances: str, conf: str) -> tuple:
    """Return the solution of the two-sample case from (mean, variance, n) of each group."""
    (mx, v1, n1), (my, v2, n2) = s1, s2
    if variances == "pooled":
        df = mp.mpf(n1 + n2 - 2)
        sp2 = ((n1 - 1) * v1 + (n2 - 1) * v2) / df
        sx2, sy2 = sp2 / n1, sp2 / n2
    else:
        r = mx / my
        a, b = v1 / n1, r * r * v2 / n2
        df = (a + b) ** 2 / (a * a / (n1 - 1) + b * b / (n2 - 1))
        sx2, sy2 = v1 / n1, v2 / n2
    return solve(mx, my, sx2, sy2, 0, df, conf), mx / my, df


def exact(v: list[Fraction]) -> tuple:
    """Return (mean, variance, n) as mpmath numbers from exact fractions."""
    n, m, var = stats(v)
    return mp.mpf(m.numerator) / m.denominator, mp.mpf(var.numerator) / var.denominator, n


def offset(v: list[Fraction], k: float, n: int) -> list[Fraction]:
    """Shift a sample so its mean is about k standard errors from 0."""
    _, m, var = stats(v)
    se = mp.sqrt(mp.mpf(var.numerator) / var.denominator / n)
    return [a + Fraction(int(mp.nint(k * se * 16)), 16) - m for a in v]


def two_rows() -> list[str]:
    """Two-sample rows from data, pooled and Welch."""
    out = []
    for i, (n1, n2) in enumerate(PAIRS):
        for j, (kx, ky) in enumerate(
            ((50, 40), (3, 6), (50, 0.3), (0.5, 0.3), (2, 1.2), (30, 0.5))
        ):
            for scale in (1, BIG) if (n1 <= 35 and n2 <= 35 and j in (0, 2)) else (1,):
                x = as_float([a * scale for a in offset(sample(n1, i, 1 + i % 3), kx, n1)])
                y = as_float(
                    [a * scale for a in offset(sample(n2, i + 5, 1 + (i + j) % 2), ky, n2)]
                )
                if sum(y) == 0:
                    continue
                for v in ("pooled", "welch"):
                    res, ratio, df = two_core(exact(x), exact(y), v, CONFS[(i + j) % 4])
                    if res[4]:
                        out.append(
                            line(
                                "ratio_of_means",
                                join(x),
                                join(y),
                                v,
                                CONFS[(i + j) % 4],
                                res,
                                ratio,
                                df,
                            )
                        )
                    sx, px = summary_text(x)
                    sy, py = summary_text(y)
                    res, ratio, df = two_core(px, py, v, CONFS[(i + j) % 4])
                    if res[4]:
                        out.append(
                            line(
                                "ratio_of_means_from_summary",
                                sx,
                                sy,
                                v,
                                CONFS[(i + j) % 4],
                                res,
                                ratio,
                                df,
                            )
                        )
    return out


def real(q: Fraction) -> MPNum:
    """Return an exact fraction as an mpmath number."""
    return mp.mpf(q.numerator) / q.denominator


def paired_rows() -> list[str]:
    """Paired rows: y follows x, so the covariance is large."""
    out = []
    for i, n in enumerate((3, 5, 8, 12, 20, 35)):
        for j, (kx, ky) in enumerate(((60, 40), (4, 0.4), (1, 0.3), (50, 0.2))):
            x = offset(sample(n, i + 3, 2), kx, n)
            e = [Fraction((k * 5) % 7 - 3, 16) * (1 + j) for k in range(n)]
            y = offset([a / 3 + b for a, b in zip(x, e, strict=True)], ky, n)
            x, y = as_float(x), as_float(y)
            if sum(y) == 0:
                continue
            nn, mx, vx = stats(x)
            _, my, vy = stats(y)
            cov = sum((a - mx) * (b - my) for a, b in zip(x, y, strict=True)) / (nn - 1)
            conf = CONFS[(i + j) % 4]
            res = solve(
                real(mx),
                real(my),
                real(vx) / nn,
                real(vy) / nn,
                real(cov) / nn,
                mp.mpf(nn - 1),
                conf,
            )
            if res[4]:
                out.append(
                    line(
                        "ratio_of_means_paired",
                        join(x),
                        join(y),
                        "-",
                        conf,
                        res,
                        real(mx) / real(my),
                        mp.mpf(nn - 1),
                    )
                )
    return out


def main() -> None:
    """Write tests/data/ratio.tsv."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    rows = two_rows() + paired_rows()
    kinds = {r.split("\t")[5] for r in rows}
    assert kinds == {"bounded", "outside", "unlimited"}, kinds
    root = Path(__file__).resolve().parents[2] / "tests" / "data"
    root.mkdir(exist_ok=True)
    header = (
        f"# gen_ratio.py version 1; date {args.date}; Python {platform.python_version()}; "
        f"mpmath {mp.__version__}\n"
        "# O: mpmath 50 digits; roots of (my^2 - t^2 vy) r^2 - 2 (mx my - t^2 c) r + (mx^2 - t^2 vx); "
        "inputs are the float values the replay reads\n"
        "# rows near a change of kind (margin below 10 per cent) are left out\n"
        "# tolerance: limits 1e-9 relative to max(|lower|, |upper|, |ratio|) for f64, 1e-3 for f32\n"
        "# function x y variances confidence kind ratio df t lower upper\n"
    )
    (root / "ratio.tsv").write_text(header + "\n".join(rows) + "\n", encoding="utf-8")
    print(len(rows), "rows;", {k: sum(r.split("\t")[5] == k for r in rows) for k in kinds})


if __name__ == "__main__":
    main()
