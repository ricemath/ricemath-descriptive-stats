"""Generate histogram, density and autocorrelation fixtures (exact rationals, mpmath at 60 digits).

Shares no code with the crate. Data are dyadic rationals made by a seeded generator, so the same
inputs are exact in f32 and f64. Writes tests/data/histogram.tsv and tests/data/autocorr.tsv.
Row: function, data, aux (key=list;...), expected (comma list; counts are integers).
Tolerance (in the tests): |y - o| <= 1e-12 max(1, |o|) in f64 and 1e-6 max(1, |o|) in f32.
"""

import argparse
import math
import pathlib
import platform
from fractions import Fraction as Fr
from typing import Any

import mpmath as mp

mp.mp.dps = 60
ROOT = pathlib.Path(__file__).resolve().parents[2]
STATE = [20261224]
type Num = Any  # exact rational, float or mpmath number
HEAD = "# gen_histogram.py v1; Python {}; mpmath {}; date 2026-12-24\n"
COLS = "# function\tdata\taux\texpected\n"


def randint(lo: int, hi: int) -> int:
    """Draw a deterministic integer in [lo, hi] (64-bit linear congruential generator)."""
    STATE[0] = (STATE[0] * 6364136223846793005 + 1442695040888963407) % (1 << 64)
    return lo + (STATE[0] >> 20) % (hi - lo + 1)


def dy(lo: int, hi: int, den: int = 16) -> Fr:
    """Draw a dyadic rational in [lo, hi] with denominator `den`."""
    return Fr(randint(lo * den, hi * den), den)


def fmt(v: Num) -> str:
    """Format an exact or mpmath number with 40 significant digits."""
    if isinstance(v, int):
        return str(v)
    return mp.nstr(mp.mpf(v.numerator) / v.denominator if isinstance(v, Fr) else v, 40)


def lst(vals: list[Num]) -> str:
    """Comma list of formatted numbers."""
    return ",".join(fmt(v) for v in vals)


def row(fn: str, data: list[Any], aux: dict[str, Any], out: list[Any]) -> str:
    """One fixture row."""
    a = ";".join(f"{k}={lst(v) if isinstance(v, list) else fmt(v)}" for k, v in aux.items()) or "-"
    return f"{fn}\t{lst(data)}\t{a}\t{lst(out)}"


def bin_of(edges: list[Fr], x: Fr) -> int | None:
    """Bin index by the rule: [e_i, e_i+1), last bin closed."""
    if x < edges[0] or x > edges[-1]:
        return None
    if x == edges[-1]:
        return len(edges) - 2
    return max(i for i in range(len(edges) - 1) if edges[i] <= x)


def binned(data: list[Fr], edges: list[Fr], w: list[Fr] | None = None) -> list[Fr]:
    """Exact (weighted) counts per bin."""
    out = [Fr(0)] * (len(edges) - 1)
    for i, x in enumerate(data):
        b = bin_of(edges, x)
        if b is not None:
            out[b] += w[i] if w else 1
    return out


def dens(sums: list[Fr], edges: list[Fr]) -> list[Fr]:
    """Density from bin sums."""
    total = sum(sums)
    return [s / (total * (edges[i + 1] - edges[i])) for i, s in enumerate(sums)]


def hist_rows() -> list[str]:
    """Histogram rows."""
    rows = []
    for k in range(6):
        edges = [Fr(0)]
        for _ in range(randint(2, 6)):
            edges.append(edges[-1] + dy(1, 3, 4))
        data = [dy(-1, int(edges[-1]) + 2) for _ in range(randint(8, 30))]
        data += [edges[randint(0, len(edges) - 1)] for _ in range(3)]
        w = [dy(0, 4, 4) for _ in data]
        w[0] += 1
        cnt = binned(data, edges)
        rows.append(
            row("histogram_counts", data, {"edges": edges}, [*(int(c) for c in cnt), int(sum(cnt))])
        )
        if sum(cnt):
            rows.append(row("histogram_density", data, {"edges": edges}, dens(cnt, edges)))
        ws = binned(data, edges, w)
        rows.append(row("histogram_weighted", data, {"edges": edges, "weights": w}, [*ws, sum(ws)]))
        if sum(ws):
            rows.append(
                row(
                    "histogram_weighted_density",
                    data,
                    {"edges": edges, "weights": w},
                    dens(ws, edges),
                )
            )
        bins = [1, 2, 3, 4, 5, 8][k]
        width = dy(1, 3, 4)
        lo = dy(-2, 2, 4)
        eq = [lo + width * i for i in range(bins + 1)]
        ed = (
            [lo + dy(-1, 0, 4) + Fr(randint(0, int(bins * width * 4 + 8)), 4) for _ in range(20)]
            + eq[:2]
            + eq[-1:]
        )
        c2 = binned(ed, eq)
        aux = {"lo": lo, "hi": eq[-1], "bins": bins}
        rows.append(row("histogram_equal_counts", ed, aux, [*(int(c) for c in c2), int(sum(c2))]))
        if sum(c2):
            rows.append(row("histogram_equal_density", ed, aux, dens(c2, eq)))
    return rows


def quantile7(xs: list[Fr], p: Fr) -> Fr:
    """Type 7 quantile of sorted xs, exact."""
    h = (len(xs) - 1) * p
    j = math.floor(h)
    g = h - j
    return xs[j] + g * (xs[min(j + 1, len(xs) - 1)] - xs[j])


def sd(xs: list[Fr]) -> Num:
    """Sample standard deviation (mpmath)."""
    n = len(xs)
    m = sum(xs) / n
    return mp.sqrt(
        mp.mpf(sum((x - m) ** 2 for x in xs).numerator)
        / sum((x - m) ** 2 for x in xs).denominator
        / (n - 1)
    )


def rule_rows() -> list[str]:
    """Bin width and bandwidth rows, and the kernel density rows."""
    rows = []
    for _ in range(8):
        n = randint(5, 40)
        xs = [dy(-8, 8) for _ in range(n)]
        s = sd(xs)
        srt = sorted(xs)
        k = (n - 1).bit_length() + 1
        rows.append(row("bin_width_sturges", xs, {}, [(srt[-1] - srt[0]) / k]))
        rows.append(row("bin_width_scott", xs, {}, [mp.cbrt(24 * mp.sqrt(mp.pi)) * s / mp.cbrt(n)]))
        q = quantile7(srt, Fr(3, 4)) - quantile7(srt, Fr(1, 4))
        rows.append(
            row(
                "bin_width_freedman_diaconis",
                xs,
                {},
                [2 * mp.mpf(q.numerator) / q.denominator / mp.cbrt(n)],
            )
        )
        rows.append(row("bandwidth_scott", xs, {}, [s * mp.mpf(n) ** (-mp.mpf(1) / 5)]))
        rows.append(
            row(
                "bandwidth_silverman",
                xs,
                {},
                [(mp.mpf(4) / 3) ** (mp.mpf(1) / 5) * s * mp.mpf(n) ** (-mp.mpf(1) / 5)],
            )
        )
        h = dy(1, 3, 8)
        for at in (dy(-9, 9), srt[0], srt[-1], dy(-30, 30)):
            z = [
                (mp.mpf(at.numerator) / at.denominator - mp.mpf(x.numerator) / x.denominator)
                / (mp.mpf(h.numerator) / h.denominator)
                for x in xs
            ]
            pdf = sum(mp.exp(-t * t / 2) for t in z) / (
                n * mp.mpf(h.numerator) / h.denominator * mp.sqrt(2 * mp.pi)
            )
            cdf = sum(mp.ncdf(t) for t in z) / n
            aux = {"bandwidth": h, "at": at}
            rows.append(row("kde_gaussian", xs, aux, [pdf]))
            rows.append(row("kde_gaussian_cdf", xs, aux, [cdf]))
    return rows


def acov(xs: list[Fr], k: int, *, biased: bool) -> Fr:
    """Exact autocovariance."""
    n = len(xs)
    m = sum(xs) / n
    s = sum((xs[t] - m) * (xs[t + k] - m) for t in range(n - k))
    return s / (n if biased else n - k)


def auto_rows() -> list[str]:
    """Autocovariance, autocorrelation and Ljung-Box rows."""
    rows = []
    for _ in range(8):
        n = randint(4, 30)
        xs = [dy(-6, 6) for _ in range(n)]
        if len(set(xs)) < 2:
            continue
        lag = randint(1, n - 1)
        for biased, tag in ((True, "biased"), (False, "unbiased")):
            cov = [acov(xs, k, biased=biased) for k in range(lag + 1)]
            rows.append(row(f"autocovariance_{tag}", xs, {"max_lag": lag}, cov))
            rows.append(
                row(f"autocorrelation_{tag}", xs, {"max_lag": lag}, [c / cov[0] for c in cov])
            )
        c = [acov(xs, k, biased=True) for k in range(lag + 1)]
        q = n * (n + 2) * sum((c[k] / c[0]) ** 2 / (n - k) for k in range(1, lag + 1))
        rows.append(row("ljung_box", xs, {"max_lag": lag}, [q]))
    return rows


def main() -> None:
    """Write the two data files."""
    parser = argparse.ArgumentParser()
    parser.parse_args()
    head = HEAD.format(platform.python_version(), mp.__version__) + COLS
    out = ROOT / "tests" / "data"
    (out / "histogram.tsv").write_text(
        head + "\n".join(hist_rows() + rule_rows()) + "\n", encoding="utf-8"
    )
    (out / "autocorr.tsv").write_text(head + "\n".join(auto_rows()) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
