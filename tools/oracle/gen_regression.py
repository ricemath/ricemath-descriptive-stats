"""Generate regression fixtures from exact rational least squares (mpmath for t and normal tails).

Shares no code with the crate. Data are dyadic rationals made by a seeded generator, so the same
inputs are exact in f32 and f64. Rows: function, x, y, aux, error, outputs (name:o:scale:k;...).
"""

import argparse
import math
import pathlib
import platform
from collections.abc import Iterable
from fractions import Fraction as Fr
from importlib.metadata import version
from typing import Any

import mpmath as mp

mp.mp.dps = 60
ROOT = pathlib.Path(__file__).resolve().parents[2]
STATE = [20261224]
Num = Fr | float | int
MP = Any
Rats = list
Cols = list


def randint(lo: int, hi: int) -> int:
    """Draw a deterministic integer in [lo, hi] (64-bit linear congruential generator)."""
    STATE[0] = (STATE[0] * 6364136223846793005 + 1442695040888963407) % (1 << 64)
    return lo + (STATE[0] >> 20) % (hi - lo + 1)


def dy(lo: int, hi: int, den: int = 16) -> Fr:
    """Draw a random dyadic rational in [lo/den, hi/den]."""
    return Fr(randint(lo, hi), den)


def fmt(v: Num) -> str:
    """Format a float or Fraction as a float literal."""
    return repr(float(v))


def lst(vals: Iterable[Num]) -> str:
    """Comma list of floats ('-' when empty)."""
    return ",".join(fmt(v) for v in vals) or "-"


def mpf(q: Num | MP) -> MP:
    """Convert a rational (or number) to an mpf."""
    if isinstance(q, Fr):
        return mp.mpf(q.numerator) / q.denominator
    return mp.mpf(q)


def msqrt(q: Any) -> MP:
    """Square root of a nonnegative rational."""
    return mp.sqrt(mpf(q))


def tail(t2: Any, df: Any) -> MP:
    """Two-sided Student t tail from the exact t^2: I_{df/(df+t^2)}(df/2, 1/2)."""
    x = mp.mpf(df) / (df + mpf(t2))
    return mp.betainc(mp.mpf(df) / 2, mp.mpf(1) / 2, 0, x, regularized=True)


def tquant(df: int, level: Fr) -> MP:
    """Find the t with two-sided tail 1 - level (root of the exact tail function)."""
    target = 1 - mpf(level)

    def f(t: MP) -> MP:
        return (
            mp.betainc(
                mp.mpf(df) / 2, mp.mpf(1) / 2, 0, df / (df + t * t), regularized=True
            )
            - target
        )

    lo, hi = mp.mpf(0), mp.mpf(1000)
    for _ in range(200):
        mid = (lo + hi) / 2
        if f(mid) > 0:
            lo = mid
        else:
            hi = mid
    return (lo + hi) / 2


def item(name: str, o: Num | MP, scale: Num | MP, k: int) -> str:
    """One output: name:o:scale:k."""
    return f"{name}:{mp.nstr(mpf(o), 25)}:{mp.nstr(mpf(scale), 17)}:{k}"


def line_stats(x: Rats, y: Rats, w: Rats) -> dict[str, Any]:
    """Exact weighted least squares line."""
    tot = sum(w, Fr(0))
    xb = sum((a * c for a, c in zip(x, w, strict=True)), Fr(0)) / tot
    yb = sum((b * c for b, c in zip(y, w, strict=True)), Fr(0)) / tot
    sxx = sum((c * (a - xb) ** 2 for a, c in zip(x, w, strict=True)), Fr(0))
    sxy = sum((c * (a - xb) * (b - yb) for a, b, c in zip(x, y, w, strict=True)), Fr(0))
    syy = sum((c * (b - yb) ** 2 for b, c in zip(y, w, strict=True)), Fr(0))
    slope = sxy / sxx
    ssr = sum(
        (c * (b - yb - slope * (a - xb)) ** 2 for a, b, c in zip(x, y, w, strict=True)),
        Fr(0),
    )
    nz = sum(1 for c in w if c > 0)
    return {
        "tot": tot,
        "xb": xb,
        "yb": yb,
        "sxx": sxx,
        "sxy": sxy,
        "syy": syy,
        "slope": slope,
        "ssr": ssr,
        "nz": nz,
    }


def kfac(y: Rats, ssr: Any) -> MP:
    """Case factor K = 1 + |y| / |residual| (conditioning of the fit)."""
    ny = msqrt(sum((v * v for v in y), Fr(0)))
    nr = msqrt(ssr)
    return 1 + (ny / nr if nr > 0 else mp.mpf(10) ** 6)


def line_outputs(x: Rats, y: Rats, w: Rats) -> list[str]:
    """Build the outputs of linear_fit (weighted) from exact values."""
    s = line_stats(x, y, w)
    df = s["nz"] - 2
    sigma2 = s["ssr"] / df
    var_b = sigma2 / s["sxx"]
    t2 = s["slope"] ** 2 / var_b
    kf = kfac(y, s["ssr"])
    t = msqrt(t2) * (1 if s["slope"] >= 0 else -1)
    icp = s["yb"] - s["slope"] * s["xb"]
    cond_s = (
        sum((abs(b) * abs(a - s["xb"]) for a, b in zip(x, y, strict=True)), Fr(0))
        / s["sxx"]
    )
    isc = (abs(s["yb"]) + abs(s["slope"] * s["xb"]) + cond_s * abs(s["xb"])) * kf
    ise = msqrt(sigma2 / s["tot"] + var_b * s["xb"] ** 2)
    cov = mpf(-s["xb"] * var_b)
    p = tail(t2, df)
    return [
        item("slope", mpf(s["slope"]), (abs(mpf(s["slope"])) + mpf(cond_s)) * kf, 64),
        item("intercept", mpf(icp), isc, 64),
        item("slope_se", msqrt(var_b), msqrt(var_b) * kf, 64),
        item("intercept_se", ise, ise * kf, 64),
        item("covariance", cov, abs(cov) * kf, 64),
        item("r_squared", 1 - mpf(s["ssr"] / s["syy"]), 1, 64),
        item("residual_sd", msqrt(sigma2), msqrt(sigma2) * kf, 64),
        item("t_slope", t, abs(t) * kf, 64),
        item("p_slope", p, p * (1 + mpf(t2)) * kf, 64),
        item("df", df, df, 4),
    ]


def row(fn: str, x: Rats, y: Rats, *rest: Any) -> str:
    """One TSV row; rest is (aux, error, outputs)."""
    aux, error, outs = rest
    return "\t".join([fn, lst(x), lst(y), aux, error, ";".join(outs) or "-"])


def simple_data(n: int, x0: int = 1, step: int = 1) -> tuple[Rats, Rats]:
    """Noisy line data: x integers, y dyadic."""
    x = [Fr(x0 + step * i) for i in range(n)]
    a, b = dy(-400, 400), dy(-64, 64)
    y = [a + b * (xi - x[0]) + dy(-24, 24) for xi in x]
    return x, y


def rows() -> list[str]:
    """All rows."""
    out = []
    for n, x0 in ((8, 1), (20, 2000), (3, 5), (40, -20), (200, 1)):
        x, y = simple_data(n, x0)
        out.append(row("linear_fit", x, y, "-", "-", line_outputs(x, y, [Fr(1)] * n)))
    for fx, fy, err in (
        ([1, 2], [1, 2], "InvalidInput:x"),
        ([1, 1, 1], [1, 2, 3], "InvalidInput:x"),
        ([1, 2, 3], [1, 2], "InvalidInput:y"),
        ([1, math.nan, 3], [1, 2, 3], "InvalidInput:x"),
        ([1, 2, 3], [1, math.inf, 3], "InvalidInput:y"),
        ([1, 2, 3], [2, 2, 2], "NoValue"),
    ):
        out.append(row("linear_fit", fx, fy, "-", err, []))
    for n, x0, zero in ((8, 1, False), (15, 1990, False), (9, 3, True)):
        x, y = simple_data(n, x0)
        w = [dy(1, 64, 16) for _ in range(n)]
        if zero:
            w[2] = w[5] = Fr(0)
        out.append(row("linear_fit_weighted", x, y, lst(w), "-", line_outputs(x, y, w)))
    x, y = simple_data(6)
    for w, err in (
        ([1, 1, 1, -1, 1, 1], "InvalidInput:weights"),
        ([1, 1, 1], "InvalidInput:weights"),
        ([0, 0, 0, 0, 0, 0], "InvalidInput:weights"),
        ([1, 1, 0, 0, 0, 0], "InvalidInput:x"),
        ([1, 1, math.nan, 1, 1, 1], "InvalidInput:weights"),
    ):
        out.append(row("linear_fit_weighted", x, y, lst(w), err, []))
    out.extend(
        f"fit_work_len\t-\t-\t{n},{p}\t-\t{item('len', n * p + n + 3 * p, 1, 0)}"
        for n, p in ((10, 3), (1, 1), (100, 5))
    )
    out.extend(
        f"theil_sen_work_len\t-\t-\t{n}\t-\t{item('len', max(n * (n - 1) // 2, n), 1, 0)}"
        for n in (2, 5, 40)
    )
    out += origin_rows()
    out += band_rows()
    out += qr_rows()
    out += sen_rows()
    return out


def origin_rows() -> list[str]:
    """Regression through the origin."""
    out = []
    for n in (2, 7, 30):
        x, y = simple_data(n, 1)
        sxx = sum((a * a for a in x), Fr(0))
        sl = sum((a * b for a, b in zip(x, y, strict=True)), Fr(0)) / sxx
        syy = sum((b * b for b in y), Fr(0))
        ssr = sum(((b - sl * a) ** 2 for a, b in zip(x, y, strict=True)), Fr(0))
        df = n - 1
        sig2 = ssr / df
        var_b = sig2 / sxx
        t2 = sl**2 / var_b if var_b > 0 else Fr(0)
        t = msqrt(t2) * (1 if sl >= 0 else -1)
        kf = kfac(y, ssr)
        p = tail(t2, df)
        outs = [
            item("slope", mpf(sl), abs(mpf(sl)) * kf, 64),
            item("slope_se", msqrt(var_b), msqrt(var_b) * kf, 64),
            item("r_squared", 1 - mpf(ssr / syy), 1, 64),
            item("residual_sd", msqrt(sig2), msqrt(sig2) * kf, 64),
            item("t_slope", t, abs(t) * kf, 64),
            item("p_slope", p, p * (1 + mpf(t2)) * kf, 64),
            item("df", df, df, 4),
        ]
        if ssr > 0:
            out.append(row("linear_fit_origin", x, y, "-", "-", outs))
    for fx, fy, err in (
        ([0, 0], [1, 2], "InvalidInput:x"),
        ([1], [1], "InvalidInput:x"),
        ([1, 2], [0, 0], "NoValue"),
        ([1, 2], [1, math.nan], "InvalidInput:y"),
    ):
        out.append(row("linear_fit_origin", fx, fy, "-", err, []))
    return out


def band_rows() -> list[str]:
    """Confidence and prediction bands."""
    out = []
    for n, x0 in ((8, 1), (20, 2000)):
        x, y = simple_data(n, x0)
        s = line_stats(x, y, [Fr(1)] * n)
        df = n - 2
        sig = msqrt(s["ssr"] / df)
        kf = kfac(y, s["ssr"])
        for lv0, at in (
            (Fr(9, 10), x[0] + Fr(5, 2)),
            (Fr(95, 100), x[-1] + 7),
            (Fr(99, 100), x[0] - Fr(1, 4)),
        ):
            lv = Fr(float(lv0))
            est = s["yb"] + s["slope"] * (at - s["xb"])
            h = Fr(1, n) + (at - s["xb"]) ** 2 / s["sxx"]
            q = tquant(df, lv) * sig
            conf, pred = q * msqrt(h), q * msqrt(1 + h)
            m = mpf(est)
            sc = (abs(m) + pred) * kf
            outs = [
                item("estimate", m, sc, 64),
                item("conf_lower", m - conf, sc, 128),
                item("conf_upper", m + conf, sc, 128),
                item("pred_lower", m - pred, sc, 128),
                item("pred_upper", m + pred, sc, 128),
            ]
            out.append(row("linear_band", x, y, f"{fmt(at)},{fmt(lv)}", "-", outs))
    x, y = simple_data(6)
    for aux, err in (
        ("2.0,0.0", "InvalidInput:level"),
        ("2.0,1.0", "InvalidInput:level"),
        ("2.0,nan", "InvalidInput:level"),
        ("nan,0.9", "InvalidInput:at"),
        ("inf,0.9", "InvalidInput:at"),
    ):
        out.append(row("linear_band", x, y, aux, err, []))
    return out


def ls_exact(cols: Cols, y: Rats) -> tuple[Rats, Cols, Fr, Fr]:
    """Exact least squares by rational Gauss-Jordan on the normal equations (exact, no rounding)."""
    n, p = len(y), len(cols)
    a = [
        [sum((cols[i][r] * cols[j][r] for r in range(n)), Fr(0)) for j in range(p)]
        + [Fr(int(i == j)) for j in range(p)]
        for i in range(p)
    ]
    for c in range(p):
        piv = next(r for r in range(c, p) if a[r][c] != 0)
        a[c], a[piv] = a[piv], a[c]
        d = a[c][c]
        a[c] = [v / d for v in a[c]]
        for r in range(p):
            if r != c and a[r][c] != 0:
                f = a[r][c]
                a[r] = [u - f * v for u, v in zip(a[r], a[c], strict=True)]
    inv = [row_[p:] for row_ in a]
    xty = [sum((cols[i][r] * y[r] for r in range(n)), Fr(0)) for i in range(p)]
    beta = [sum((inv[i][j] * xty[j] for j in range(p)), Fr(0)) for i in range(p)]
    res = [
        y[r] - sum((beta[i] * cols[i][r] for i in range(p)), Fr(0)) for r in range(n)
    ]
    ssr = sum((v * v for v in res), Fr(0))
    yb = sum(y, Fr(0)) / n
    sst = sum(((v - yb) ** 2 for v in y), Fr(0))
    return beta, inv, ssr, sst


def cond(cols: Cols) -> MP:
    """2-norm condition number of the column-normalised design matrix (mpmath SVD)."""
    nrm = [mp.sqrt(sum(mpf(v) ** 2 for v in c)) for c in cols]
    m = mp.matrix(len(cols[0]), len(cols))
    for j, c in enumerate(cols):
        for i, v in enumerate(c):
            m[i, j] = mpf(v) / nrm[j]
    sv = mp.svd_r(m, compute_uv=False)
    return max(sv) / min(sv)


def qr_outputs(cols: Cols, y: Rats) -> list[str]:
    """Coefficient, se, r_squared and sd outputs of a QR fit."""
    n, p = len(y), len(cols)
    beta, inv, ssr, sst = ls_exact(cols, y)
    sig2 = ssr / (n - p)
    kf = kfac(y, ssr) * cond(cols)
    outs = [item(f"c{j}", mpf(b), abs(mpf(b)) * kf, 16) for j, b in enumerate(beta)]
    outs += [
        item(f"se{j}", msqrt(sig2 * inv[j][j]), msqrt(sig2 * inv[j][j]) * kf, 16)
        for j in range(p)
    ]
    outs += [
        item("r_squared", 1 - mpf(ssr / sst), kf, 16),
        item("residual_sd", msqrt(sig2), msqrt(sig2) * kf, 16),
        item("df", n - p, n - p, 4),
    ]
    return outs


def qr_rows() -> list[str]:
    """Polynomial and multiple regression rows."""
    out = []
    for n, x0, deg in (
        (12, 1, 2),
        (20, 2000, 2),
        (15, 1, 3),
        (9, 3, 1),
        (25, 1990, 3),
        (6, 0, 4),
    ):
        x = [Fr(x0 + i) for i in range(n)]
        centre = Fr(round(float(sum(x, Fr(0)) / n) * 4), 4)
        cs = [dy(-64, 64) for _ in range(deg + 1)]
        y = [
            sum((c * (xi - centre) ** j for j, c in enumerate(cs)), Fr(0)) + dy(-16, 16)
            for xi in x
        ]
        cols = [[(xi - centre) ** j for xi in x] for j in range(deg + 1)]
        out.append(
            row("poly_fit", x, y, f"{deg},{fmt(centre)}", "-", qr_outputs(cols, y))
        )
    n = 14
    t = [Fr(i) for i in range(n)]
    c3 = [ti + Fr(randint(-8, 8), 4096) for ti in t]
    y = [dy(-100, 100) + 2 * ti - c + dy(-8, 8) for ti, c in zip(t, c3, strict=True)]
    cols = [[Fr(1)] * n, t, c3]
    flat = [cols[j][i] for i in range(n) for j in range(3)]
    out.append(row("multi_fit", [], y, f"3|{lst(flat)}", "-", qr_outputs(cols, y)))
    n = 18
    cols = [[Fr(1)] * n] + [[dy(-80, 80) for _ in range(n)] for _ in range(3)]
    y = [dy(-50, 50) for _ in range(n)]
    flat = [cols[j][i] for i in range(n) for j in range(4)]
    out.append(row("multi_fit", [], y, f"4|{lst(flat)}", "-", qr_outputs(cols, y)))
    x = [Fr(i) for i in range(6)]
    y = [dy(-9, 9) for _ in x]
    out.extend(
        (
            row("poly_fit", x, y, "5,0.0", "InvalidInput:x", []),
            row("poly_fit", x, y, "2,nan", "InvalidInput:center", []),
        )
    )
    out.extend(
        (
            row("poly_fit", x, y[:5], "2,0.0", "InvalidInput:y", []),
            row("poly_fit", [Fr(3)] * 6, y, "2,0.0", "NoValue", []),
        )
    )
    out.append(row("poly_fit", x, [Fr(2)] * 6, "2,0.0", "NoValue", []))
    out.extend(
        (
            row("multi_fit", [], y, "2|1.0,2.0,3.0", "InvalidInput:design", []),
            row("multi_fit", [], y, "0|-", "InvalidInput:design", []),
        )
    )
    dup = [v for i in range(6) for v in (Fr(1), Fr(i), Fr(2 * i))]
    out.extend(
        (
            row("multi_fit", [], y, f"3|{lst(dup)}", "NoValue", []),
            row("multi_fit", [], y[:2], "2|1.0,2.0,3.0,4.0", "InvalidInput:y", []),
        )
    )
    return out


def sen_rows() -> list[str]:
    """Theil-Sen rows (exact slopes; z from mpmath at the exact level)."""
    out = []
    cases = []
    for n, lv in (
        (9, Fr(9, 10)),
        (15, Fr(95, 100)),
        (30, Fr(99, 100)),
        (12, Fr(1, 2)),
        (2, Fr(9, 10)),
    ):
        x = [Fr(i) + (Fr(randint(0, 3), 4) if n > 2 else 0) for i in range(n)]
        y = [dy(-100, 100) + 3 * xi for xi in x]
        cases.append((x, y, lv))
    x = [Fr(v) for v in (1, 1, 2, 3, 3, 4, 5, 6, 7, 8)]
    cases.append((x, [dy(-40, 40) + 2 * xi for xi in x], Fr(9, 10)))
    x = [Fr(v) for v in range(8)]
    y = [2 * xi + 1 for xi in x]
    y[-1] = Fr(900)
    cases.append((x, y, Fr(8, 10)))
    for x, y, lv0 in cases:
        lv = Fr(float(lv0))
        n = len(x)
        sl = sorted(
            (y[j] - y[i]) / (x[j] - x[i])
            for i in range(n)
            for j in range(i + 1, n)
            if x[j] != x[i]
        )
        m = len(sl)
        mid = sl[m // 2] if m % 2 else (sl[m // 2 - 1] + sl[m // 2]) / 2
        z = mp.sqrt(2) * mp.erfinv(mpf(lv))
        c = z * mp.sqrt(mp.mpf(n * (n - 1) * (2 * n + 5)) / 18)
        lo_v = (m - c) / 2
        assert lo_v < 0 or abs(lo_v - mp.nint(lo_v)) > 1e-6, (
            "index too close to an integer"
        )
        lo = min(max(0, int(mp.floor(lo_v))), m - 1)
        res = sorted(b - mid * a for a, b in zip(x, y, strict=True))
        icp = res[n // 2] if n % 2 else (res[n // 2 - 1] + res[n // 2]) / 2
        scale_i = max(abs(v) for v in y) + abs(mpf(mid)) * max(abs(v) for v in x)
        outs = [
            item("slope", mpf(mid), abs(mpf(mid)), 4),
            item("intercept", mpf(icp), scale_i, 16),
            item("slope_lower", mpf(sl[lo]), abs(mpf(sl[lo])), 4),
            item("slope_upper", mpf(sl[m - 1 - lo]), abs(mpf(sl[m - 1 - lo])), 4),
        ]
        out.append(row("theil_sen", x, y, fmt(lv), "-", outs))
    x = [Fr(i) for i in range(5)]
    y = [dy(-9, 9) for _ in x]
    out.append(row("theil_sen", [Fr(2)] * 5, y, "0.9", "InvalidInput:x", []))
    out.extend(
        (
            row("theil_sen", x, y, "1.0", "InvalidInput:level", []),
            row("theil_sen", x, y, "0.0", "InvalidInput:level", []),
        )
    )
    out.extend(
        (
            row("theil_sen", x[:1], y[:1], "0.9", "InvalidInput:x", []),
            row("theil_sen", x, y[:4], "0.9", "InvalidInput:y", []),
        )
    )
    out.append(
        row(
            "theil_sen",
            [Fr(1), Fr(2), math.nan, Fr(4), Fr(5)],
            y,
            "0.9",
            "InvalidInput:x",
            [],
        )
    )
    return out


def main() -> None:
    """Write the fixture with its provenance header."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    header = (
        f"# gen_regression.py v1; Python {platform.python_version()}; "
        f"mpmath {version('mpmath')}; date {args.date}\n"
        "# |y-o| <= k eps scale; eps = 2^-52 (f64) or 2^-23 (f32); "
        "scale = |o| K with K = 1 + |y|/|residual|"
        " (times cond of the column-normalised design for QR rows); "
        "data are dyadic, exact in both types.\n"
        "# O: exact rationals (Gauss-Jordan on exact normal equations; "
        "mpmath betainc for t tails, erfinv for z).\n"
        "# function\tx\ty\taux\terror\toutputs(name:o:scale:k)\n"
    )
    folder = ROOT / "tests" / "data"
    folder.mkdir(exist_ok=True)
    (folder / "regression.tsv").write_text(
        header + "\n".join(rows()) + "\n", encoding="utf-8"
    )


if __name__ == "__main__":
    main()
