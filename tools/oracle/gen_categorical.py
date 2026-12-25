"""Reference values for src/categorical.rs. Shares no code with the crate.

Writes tests/fixtures/categorical.tsv with rows: kind, arguments, values.
Statistics are exact fractions (Pearson, Yates, McNemar, phi); ln and tail probabilities
(G, p-values, Cramer's V) are mpmath at 50 digits from the regularized incomplete gamma and
beta functions.

Before it writes, it checks the tail identities of the t, F and chi-square distributions
against values printed in the NIST/SEMATECH e-Handbook (read on 2026-12-24, via the task
text): t quantile 0.975 with 326 df, chi-square quantile 0.95 with 9 df, F quantile 0.95
with (9, 90) and (2, 12) df, and the F upper tail at 9.59 with (2, 12) df.
"""

import hashlib
import importlib
import math
from fractions import Fraction as Fr
from pathlib import Path
from typing import Any

# The oracle package is a runtime-only dependency, absent from the gate environment.
mp = importlib.import_module("mpmath")
setattr(mp.mp, "dps", 50)  # noqa: B010


def chi2_sf(x: object, df: int) -> Any:
    """Upper tail of chi-square: regularized upper incomplete gamma."""
    return mp.gammainc(mp.mpf(df) / 2, mp.mpf(x) / 2, mp.inf, regularized=True)


def f_sf(x: object, d1: int, d2: int) -> Any:
    """Upper tail of F: regularized incomplete beta in d2 / (d2 + d1 x)."""
    z = mp.mpf(d2) / (d2 + d1 * mp.mpf(x))
    return mp.betainc(mp.mpf(d2) / 2, mp.mpf(d1) / 2, 0, z, regularized=True)


def t_two_sided(t: object, df: int) -> Any:
    """Two-sided tail of Student t: regularized incomplete beta in df / (df + t^2)."""
    z = mp.mpf(df) / (df + mp.mpf(t) ** 2)
    return mp.betainc(mp.mpf(df) / 2, mp.mpf(1) / 2, 0, z, regularized=True)


def confirm_identities() -> None:
    """Stop when an identity disagrees with the printed handbook digits."""
    t = mp.findroot(lambda x: t_two_sided(x, 326) - mp.mpf("0.05"), 1.96)
    assert abs(float(t) - 1.9673) < 1.5e-4, t
    c = mp.findroot(lambda x: chi2_sf(x, 9) - mp.mpf("0.05"), 16)
    assert abs(float(c) - 16.919) < 1.5e-3, c
    f1 = mp.findroot(lambda x: f_sf(x, 9, 90) - mp.mpf("0.05"), 2)
    assert abs(float(f1) - 1.9855) < 1.5e-4, f1  # the handbook prints the last digit cut
    f2 = mp.findroot(lambda x: f_sf(x, 2, 12) - mp.mpf("0.05"), 3.8)
    assert abs(float(f2) - 3.89) < 1.5e-2, f2
    assert abs(float(f_sf("9.59", 2, 12)) - 0.00325) < 1.5e-5


def pearson(obs: list[int], exp: list[Fr], *, yates: bool = False) -> Fr:
    """Exact Pearson statistic as a Fraction."""
    s = Fr(0)
    for o, e in zip(obs, exp, strict=True):
        d = abs(Fr(o) - e)
        if yates:
            d = max(Fr(0), d - Fr(1, 2))
        s += d * d / e
    return s


def expected(table: list[int], r: int, c: int) -> list[Fr]:
    """Return the expected counts of a row-major table, exact."""
    n = sum(table)
    rs = [sum(table[i * c : (i + 1) * c]) for i in range(r)]
    cs = [sum(table[i * c + j] for i in range(r)) for j in range(c)]
    return [Fr(rs[i] * cs[j], n) for i in range(r) for j in range(c)]


def g_stat(obs: list[int], exp: list[Fr]) -> Any:
    """G = 2 sum O ln(O/E) at 50 digits."""
    s = mp.mpf(0)
    for o, e in zip(obs, exp, strict=True):
        if o:
            s += o * mp.log(mp.mpf(o) / mp.mpf(e.numerator) * e.denominator)
    return 2 * s


def fmt(v: object) -> str:
    """17 significant digits."""
    return mp.nstr(mp.mpf(v), 17) if not isinstance(v, float) else repr(v)


class Lcg:
    """A fixed linear congruential generator: the same cases on every run."""

    def __init__(self, seed: int) -> None:
        """Start from a seed."""
        self.state = seed

    def randint(self, lo: int, hi: int) -> int:
        """Return an integer in [lo, hi]."""
        self.state = (6364136223846793005 * self.state + 1442695040888963407) % 2**64
        return lo + (self.state >> 33) % (hi - lo + 1)


def tables(rng: "Lcg") -> list[tuple[int, int, list[int]]]:
    """Return the table cases: sizes 2 x 2 to 6 x 8, a zero cell, 1e9 counts, independence."""
    out = []
    for r, c in (
        (2, 2),
        (2, 3),
        (3, 2),
        (3, 3),
        (2, 5),
        (4, 4),
        (3, 6),
        (5, 5),
        (6, 8),
        (2, 8),
        (6, 2),
    ):
        out.extend((r, c, [rng.randint(1, 60) for _ in range(r * c)]) for _ in range(3))
    out.extend(
        (
            (2, 2, [10, 20, 30, 40]),
            (2, 3, [0, 7, 12, 9, 3, 11]),
            (3, 3, [5, 0, 9, 4, 8, 0, 2, 6, 7]),
            (2, 2, [10**9, 10**9 + 7000, 10**9 + 3000, 10**9 - 1000]),
            (3, 3, [10**9 + k * 1000 for k in range(9)]),
            (2, 2, [10, 20, 20, 40]),
            (3, 3, [2, 4, 6, 4, 8, 12, 6, 12, 18]),
            (2, 2, [1000, 2000, 3000, 6000]),
        )
    )
    return out


def mcnemar_rows() -> list[tuple[str, str, object, object, object, object]]:
    """Return the McNemar rows: chi-square form and exact form."""
    rows: list[tuple[str, str, object, object, object, object]] = []
    for n, m in (
        (0, 1),
        (0, 5),
        (1, 7),
        (2, 10),
        (5, 5),
        (3, 40),
        (30, 70),
        (100, 400),
        (480, 520),
        (0, 1000),
        (400, 600),
        (480, 521),
        (450, 600),
        (700, 800),
    ):
        b, c = m, n
        tot = b + c
        s = (b - c) ** 2 / Fr(tot)
        rows.append(
            (
                "mcnemar",
                f"{b},{c},0",
                float(s),
                1,
                chi2_sf(mp.mpf(s.numerator) / s.denominator, 1),
                0,
            )
        )
        k = min(b, c)
        if tot <= 1000:
            tail = Fr(sum(math.comb(tot, i) for i in range(k + 1)), 2**tot)
            p = min(Fr(1), 2 * tail)
            rows.append(
                ("mcnemar", f"{b},{c},1", float(k), 0, mp.mpf(p.numerator) / p.denominator, 0)
            )
        else:
            p = min(mp.mpf(1), 2 * mp.betainc(tot - k, k + 1, 0, mp.mpf(1) / 2, regularized=True))
            rows.append(("mcnemar", f"{b},{c},1", float(k), 0, p, 0))
    return rows


def main() -> None:
    """Write the fixture file."""
    confirm_identities()
    rng = Lcg(20261224)
    rows = []
    for r, c, t in tables(rng):
        exp = expected(t, r, c)
        n = sum(t)
        args = f"{r},{c},{','.join(map(str, t))}"
        x2 = pearson(t, exp)
        df = (r - 1) * (c - 1)
        me = min(exp)
        rows.append(
            (
                "indep",
                args + ",0",
                float(x2),
                df,
                chi2_sf(mp.mpf(x2.numerator) / x2.denominator, df),
                float(me),
            )
        )
        if r == c == 2:
            xy = pearson(t, exp, yates=True)
            rows.append(
                (
                    "indep",
                    args + ",1",
                    float(xy),
                    df,
                    chi2_sf(mp.mpf(xy.numerator) / xy.denominator, df),
                    float(me),
                )
            )
            a, b, cc, d = t
            phi = mp.mpf(a * d - b * cc) / mp.sqrt(mp.mpf((a + b) * (cc + d) * (a + cc) * (b + d)))
            rows.append(("phi", ",".join(map(str, t)), phi, 0, 0, 0))
        g = g_stat(t, exp)
        rows.append(("gindep", args, g, df, chi2_sf(g, df), float(me)))
        v = mp.sqrt(mp.mpf(x2.numerator) / x2.denominator / (n * min(r - 1, c - 1)))
        rows.append(("cramer", args, v, 0, 0, 0))
    for k in (3, 4, 6, 10):
        obs = [rng.randint(5, 80) for _ in range(k)]
        w = [rng.randint(1, 9) for _ in range(k)]
        n = sum(obs)
        exp = [float(Fr(n * wi, sum(w))) for wi in w]
        exps = sum(Fr(e) for e in exp)
        # the float expected values must sum to N within 1e-8: they do (error ~1e-16)
        assert abs(exps - n) < Fr(1, 10**8) * n
        ef = [Fr(e) for e in exp]
        for par in (0, 1):
            if k - 1 - par < 1:
                continue
            x2 = pearson(obs, ef)
            df = k - 1 - par
            args = f"{par};" + ",".join(map(str, obs)) + ";" + ",".join(repr(e) for e in exp)
            rows.append(
                (
                    "gof",
                    args,
                    float(x2),
                    df,
                    chi2_sf(mp.mpf(x2.numerator) / x2.denominator, df),
                    min(exp),
                )
            )
            g = g_stat(obs, ef)
            rows.append(("ggof", args, g, df, chi2_sf(g, df), min(exp)))
    rows.extend(mcnemar_rows())
    out = Path(__file__).resolve().parents[2] / "tests" / "fixtures" / "categorical.tsv"
    head = [
        "# generator: tools/oracle/gen_categorical.py 1.0; date 2026-12-24",
        f"# file: categorical reference rows (exact fractions and mpmath); {len(rows)} rows",
        "kind\targs\tstatistic\tdf\tp\tmin_expected",
    ]
    lines = ["\t".join([r[0], r[1], fmt(r[2]), str(r[3]), fmt(r[4]), fmt(r[5])]) for r in rows]
    out.write_text("".join(t + "\n" for t in head) + "".join(t + "\n" for t in lines))
    manifest = out.parent / "MANIFEST"
    me = "tools/oracle/gen_categorical.py"
    root = out.parents[2]
    names = {"tests/fixtures/categorical.tsv", me}
    keep = [
        t
        for t in manifest.read_text().splitlines()
        if t.startswith("#") or t.split(None, 2)[-1] not in names
    ]
    for path, n in ((out, len(rows)), (root / me, 0)):
        digest = hashlib.sha256(path.read_bytes()).hexdigest()
        keep.append(f"{digest}  {n}  {path.relative_to(root).as_posix()}")
    manifest.write_text("\n".join(keep) + "\n")


if __name__ == "__main__":
    main()
