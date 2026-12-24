"""Reference values for src/ecdf_tests.rs. Shares no code with the crate.

Writes tests/fixtures/ecdf_tests.tsv with rows: kind, arg1, arg2, value.
  ks_volume n d value: P(D_n < d), exact rational volume of the ordered values with
      i/n - d < u_i < (i-1)/n + d (n = 2 to 6), d a rational.
  ad_sf copies x value: P(X > x) by a Bromwich integral over a long finite product
      (J terms) with a bound for the rest, mpmath.
Run: python3 tools/oracle/gen_ecdf_tests.py
"""
import math
import pathlib
from fractions import Fraction as Fr

import mpmath as mp


def padd(p, q):
    n = max(len(p), len(q))
    return [(p[i] if i < len(p) else 0) + (q[i] if i < len(q) else 0) for i in range(n)]


def pint(p):  # antiderivative with zero constant
    return [Fr(0)] + [c / (i + 1) for i, c in enumerate(p)]


def pev(p, x):
    r = Fr(0)
    for c in reversed(p):
        r = r * x + c
    return r


def ks_volume(n, d):
    lo = [max(Fr(0), Fr(i, n) - d) for i in range(1, n + 1)]
    hi = [min(Fr(1), Fr(i - 1, n) + d) for i in range(1, n + 1)]
    grid = sorted({Fr(0), Fr(1), *lo, *hi})
    cells = list(zip(grid[:-1], grid[1:]))
    # F: list of polynomials per cell (function of u on that cell); F_{n+1} = 1.
    F = [[Fr(1)] for _ in cells]

    def antider(F):
        A, acc = [], Fr(0)
        for (a, b), p in zip(cells, F):
            q = pint(p)
            A.append((acc, q, a))
            acc += pev(q, b) - pev(q, a)
        return A, acc

    def A_at(A, x):  # value of the antiderivative from 0 at x
        for (acc, q, a), (ca, cb) in zip(A, cells):
            if ca <= x <= cb:
                return acc + pev(q, x) - pev(q, ca)
        raise ValueError

    for i in range(n - 1, -1, -1):
        A, _ = antider(F)
        top = A_at(A, hi[i]) if hi[i] > 0 else Fr(0)
        newF = []
        for (ca, cb), (acc, q, a) in zip(cells, A):
            if cb <= lo[i]:
                newF.append([top - A_at(A, lo[i])])
            elif ca >= hi[i]:
                newF.append([Fr(0)])
            else:  # lo[i] <= ca and cb <= hi[i]: top - A(u)
                base = acc - pev(q, ca)
                poly = [top - base] + [-c for c in q]
                poly[0] = top - base - q[0]
                newF.append(poly)
        F = newF
    _, total = antider(F)
    return total * math.factorial(n)


def ad_sf(copies, x, J=200, c=mp.mpf("0.5")):
    mp.mp.dps = 25

    def f(y):
        s = mp.mpc(c, y)
        lp = mp.mpf(0)
        for j in range(1, J + 1):
            lp += mp.log(1 - 2 * s / (j * (j + 1)))
        lp += -2 * s / (J + 1)
        m = mp.exp(-mp.mpf(copies) / 2 * lp)
        return mp.re(mp.exp(-s * x) * m / s)

    return mp.quad(f, [0, 1, 10, 100, 1000, 3000]) / mp.pi


def main():
    rows = []
    for n in range(2, 7):
        for d in (Fr(1, 3 * n) * 2 + Fr(1, n), Fr(1, 2), Fr(7, 10)):
            d = Fr(d)
            if Fr(1, 2 * n) < d < 1:
                v = ks_volume(n, d)
                rows.append(("ks_volume", str(n), "%d/%d" % (d.numerator, d.denominator), "%.17g" % float(v)))
    for copies in (1, 3):
        for x in (0.3, 0.8, 1.5, 3.0, 6.0):
            rows.append(("ad_sf", str(copies), repr(x), mp.nstr(ad_sf(copies, x), 17)))
    out = pathlib.Path(__file__).resolve().parents[2] / "tests" / "fixtures" / "ecdf_tests.tsv"
    out.write_text("".join("\t".join(r) + "\n" for r in rows))


main()
