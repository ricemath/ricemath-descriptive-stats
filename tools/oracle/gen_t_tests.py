"""Generate t-test reference rows with mpmath at 50 digits; shares no code with the crate."""

import argparse
import importlib
import platform
from fractions import Fraction
from pathlib import Path

mp = importlib.import_module("mpmath")
mp.mp.dps = 50


def two_sided(t, df):
    """P(|T| >= |t|) from the regularized incomplete beta I_{df/(df+t^2)}(df/2, 1/2)."""
    t, df = mp.mpf(t), mp.mpf(df)
    return mp.betainc(df / 2, mp.mpf(1) / 2, 0, df / (df + t * t), regularized=True)


def tails(t, df):
    """Return p_two_sided, p_less, p_greater without subtracting a tiny tail from 1."""
    half = two_sided(t, df) / 2
    less, greater = (half, 1 - half) if t < 0 else (1 - half, half)
    return 2 * min(less, greater), less, greater


def quantile(conf, df):
    """The t quantile at (1 + conf)/2 by root finding on the two-sided tail."""
    target = 1 - mp.mpf(conf)
    return mp.findroot(lambda q: two_sided(q, df) - target, (mp.mpf(0), mp.mpf(10) ** 6),
                       solver="illinois", tol=mp.mpf(10) ** -40, maxsteps=500)


def confirm_handbook():
    """Check the identities against the NIST/SEMATECH values read on 2026-12-24."""
    assert abs(quantile("0.95", 326) - mp.mpf("1.9673")) < 5e-5
    def chi2_cdf(x, k):
        return mp.gammainc(mp.mpf(k) / 2, 0, mp.mpf(x) / 2, regularized=True)
    q = mp.findroot(lambda x: chi2_cdf(x, 9) - mp.mpf("0.95"), 16.9)
    assert abs(q - mp.mpf("16.919")) < 5e-4
    def f_cdf(x, a, b):
        x = mp.mpf(x)
        return mp.betainc(mp.mpf(a) / 2, mp.mpf(b) / 2, 0, a * x / (a * x + b), regularized=True)
    assert abs(mp.findroot(lambda x: f_cdf(x, 9, 90) - mp.mpf("0.95"), 1.98) - mp.mpf("1.9855")) < 1e-4
    assert abs(mp.findroot(lambda x: f_cdf(x, 2, 12) - mp.mpf("0.95"), 3.9) - mp.mpf("3.89")) < 5e-3
    assert abs((1 - f_cdf("9.59", 2, 12)) - mp.mpf("0.00325")) < 5e-6


def sample(n, seed, spread, shift):
    """Dyadic values k/16, exactly representable, from integer arithmetic."""
    return [Fraction(((i * 37 + seed * 11) % 61 - 30) * spread + shift * 16, 16) for i in range(n)]


def stats(v):
    n = len(v)
    m = sum(v) / n
    return n, m, sum((a - m) ** 2 for a in v) / (n - 1)


def fl(v):
    return repr(float(v))


def row(kind, a, b, mu0, var, conf, out):
    q = quantile(conf, out["df"]) if "df" in out else mp.mpf(0)
    fields = [kind, a, b, mu0, var, conf]
    if "df" in out:
        p2, pl, pg = tails(out["t"], out["df"])
        hw = q * out["se"]
        fields += [mp.nstr(out["t"], 40), mp.nstr(out["df"], 40), mp.nstr(p2, 40),
                   mp.nstr(pl, 40), mp.nstr(pg, 40), mp.nstr(out["est"], 40),
                   mp.nstr(out["se"], 40), mp.nstr(out["est"] - hw, 40),
                   mp.nstr(out["est"] + hw, 40)]
    else:
        fields += [mp.nstr(out["value"], 40)] + ["-"] * 8
    return "\t".join(fields)


def one(x, mu0):
    n, m, v = stats(x)
    se = mp.sqrt(mp.mpf(v.numerator) / v.denominator / n)
    est = mp.mpf(m.numerator) / m.denominator
    return {"t": (est - mu0) / se, "df": mp.mpf(n - 1), "est": est, "se": se}


def two(x, y, variances):
    n1, m1, v1 = stats(x)
    n2, m2, v2 = stats(y)
    a, b = mp.mpf(v1.numerator) / v1.denominator, mp.mpf(v2.numerator) / v2.denominator
    est = mp.mpf((m1 - m2).numerator) / (m1 - m2).denominator
    if variances == "welch":
        sa, sb = a / n1, b / n2
        se, df = mp.sqrt(sa + sb), (sa + sb) ** 2 / (sa ** 2 / (n1 - 1) + sb ** 2 / (n2 - 1))
    else:
        df = mp.mpf(n1 + n2 - 2)
        se = mp.sqrt(((n1 - 1) * a + (n2 - 1) * b) / df * (mp.mpf(1) / n1 + mp.mpf(1) / n2))
    return {"t": est / se, "df": df, "est": est, "se": se}


def join(v):
    return ",".join(fl(a) for a in v)


def rows():
    """The reference rows: one, paired, two (both models), summary forms and effect sizes."""
    out = []
    sizes = [2, 3, 5, 8, 12, 20, 35, 60, 100, 200]
    confs = ["0.9", "0.95", "0.99", "0.5"]
    for i, n in enumerate(sizes):
        x = sample(n, i, 1 + i % 3, 0)
        for j, shift in enumerate((0, 1, 5, 40)):
            mu0 = mp.mpf(0) - shift * mp.sqrt(sum((a - sum(x) / n) ** 2 for a in x).numerator
                                              / mp.mpf(sum((a - sum(x) / n) ** 2 for a in x).denominator) / (n * (n - 1)))
            mu0 = Fraction(int(mp.nint(mu0 * 16)), 16)
            out.append(row("t_test_one_sample", join(x), "-", fl(mu0), "-", confs[(i + j) % 4],
                           one(x, mp.mpf(mu0.numerator) / mu0.denominator)))
    for i, n in enumerate(sizes):
        x = sample(n, i + 3, 2, 0)
        y = [a + Fraction(((k * 5) % 7 - 3), 16) + Fraction(i % 4, 2) for k, a in enumerate(x)]
        d = [a - b for a, b in zip(x, y)]
        out.append(row("t_test_paired", join(x), join(y), "0.0", "-", confs[i % 4], one(d, mp.mpf(0))))
    pairs = [(2, 2), (2, 200), (200, 2), (3, 7), (7, 3), (10, 10), (20, 35), (50, 50), (100, 30),
             (200, 200), (5, 60), (60, 5)]
    for i, (n1, n2) in enumerate(pairs):
        for j, (s1, s2, shift) in enumerate(((1, 1, 0), (1, 3, 1), (6, 1, 3), (1, 1, 30))):
            x = sample(n1, i, s1, shift)
            y = sample(n2, i + 5, s2, 0)
            for variances in ("pooled", "welch"):
                if variances == "pooled" and j == 0 and False:
                    continue
                out.append(row("t_test_two_sample", join(x), join(y), "0.0", variances, confs[(i + j) % 4],
                               two(x, y, variances)))
            for kind in ("cohen_d", "hedges_g"):
                n1_, m1, v1 = stats(x)
                n2_, m2, v2 = stats(y)
                sp = mp.sqrt((mp.mpf(((n1_ - 1) * v1 + (n2_ - 1) * v2).numerator)
                             / ((n1_ - 1) * v1 + (n2_ - 1) * v2).denominator) / (n1_ + n2_ - 2))
                d = mp.mpf((m1 - m2).numerator) / (m1 - m2).denominator / sp
                if kind == "hedges_g":
                    d *= 1 - mp.mpf(3) / (4 * (n1_ + n2_) - 9)
                out.append(row(kind, join(x), join(y), "0.0", "-", "0.95", {"value": d}))
    # summary forms: sd is irrational, written at 40 digits and rounded by the reader
    for i, n in enumerate((2, 9, 40, 150)):
        x = sample(n, i + 1, 2, 0)
        _, m, v = stats(x)
        sd = mp.sqrt(mp.mpf(v.numerator) / v.denominator)
        mean = mp.mpf(m.numerator) / m.denominator
        mu0 = mp.mpf("0.25") * (i + 1)
        t = one(x, mu0)
        out.append(row("t_test_one_sample_from_summary", f"{mp.nstr(mean, 40)},{mp.nstr(sd, 40)},{n}", "-",
                       mp.nstr(mu0, 20), "-", "0.95", t))
        y = sample(n + 3, i + 9, 1, 1)
        _, m2, v2 = stats(y)
        sd2 = mp.sqrt(mp.mpf(v2.numerator) / v2.denominator)
        mean2 = mp.mpf(m2.numerator) / m2.denominator
        for variances in ("pooled", "welch"):
            out.append(row("t_test_two_sample_from_summary", f"{mp.nstr(mean, 40)},{mp.nstr(sd, 40)},{n}",
                           f"{mp.nstr(mean2, 40)},{mp.nstr(sd2, 40)},{n + 3}", "0.0", variances,
                           "0.95", two(x, y, variances)))
    # NIST AUTO83B, summary numbers of the page, pooled and Welch from the same numbers
    s1, s2 = (mp.mpf("20.14458"), mp.mpf("6.41470"), 249), (mp.mpf("30.48101"), mp.mpf("6.10771"), 79)
    for variances in ("pooled", "welch"):
        a, b = s1[1] ** 2, s2[1] ** 2
        est = s1[0] - s2[0]
        if variances == "welch":
            sa, sb = a / 249, b / 79
            se, df = mp.sqrt(sa + sb), (sa + sb) ** 2 / (sa ** 2 / 248 + sb ** 2 / 78)
        else:
            df = mp.mpf(326)
            se = mp.sqrt((248 * a + 78 * b) / df * (mp.mpf(1) / 249 + mp.mpf(1) / 79))
        out.append(row("t_test_two_sample_from_summary", "20.14458,6.41470,249", "30.48101,6.10771,79", "0.0", variances,
                       "0.95", {"t": est / se, "df": df, "est": est, "se": se}))
    return out


def main():
    """Write tests/data/t_tests.tsv."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    confirm_handbook()
    root = Path(__file__).resolve().parents[2] / "tests" / "data"
    root.mkdir(exist_ok=True)
    header = (f"# gen_t_tests.py version 1; date {args.date}; Python {platform.python_version()}; "
              f"mpmath {mp.__version__}\n"
              "# O: mpmath 50 digits; p from regularized incomplete beta; quantile by root finding\n"
              "# tolerance: statistic, df 1e-12; p 1e-10 relative; estimate, se, ci 1e-10 (scale |est| + half width)\n"
              "# function x y mu0 variances confidence statistic df p_two p_less p_greater est se ci_low ci_high\n")
    (root / "t_tests.tsv").write_text(header + "\n".join(rows()) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
