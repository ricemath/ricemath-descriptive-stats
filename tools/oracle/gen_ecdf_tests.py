"""Reference values for src/ecdf_tests.rs. Shares no code with the crate.

Writes tests/fixtures/ecdf_tests.tsv with rows: kind, argument 1, argument 2, value.

- ks_volume n d value: P(D_n < d), the exact rational volume of the ordered values with
  i/n - d < u_i < (i-1)/n + d (n = 2 to 6, d rational).
- ad_sf copies x value: P(X > x) by a Bromwich integral over a long finite product
  (J terms) with a two-term bound for the rest, in mpmath.
"""

import hashlib
import importlib
import itertools
import math
import multiprocessing
from fractions import Fraction as Fr
from pathlib import Path

# The oracle package is a runtime-only dependency, absent from the gate environment.
mp = importlib.import_module("mpmath")

Poly = list[Fr]


def pint(p: Poly) -> Poly:
    """Antiderivative with a zero constant term."""
    return [Fr(0), *[c / (i + 1) for i, c in enumerate(p)]]


def pev(p: Poly, x: Fr) -> Fr:
    """Value of a polynomial at x."""
    r = Fr(0)
    for c in reversed(p):
        r = r * x + c
    return r


def ks_volume(n: int, d: Fr) -> Fr:
    """P(D_n < d) as an exact rational, by integrating piecewise polynomials."""
    lo = [max(Fr(0), Fr(i, n) - d) for i in range(1, n + 1)]
    hi = [min(Fr(1), Fr(i - 1, n) + d) for i in range(1, n + 1)]
    grid = sorted({Fr(0), Fr(1), *lo, *hi})
    cells = list(itertools.pairwise(grid))
    funcs: list[Poly] = [[Fr(1)] for _ in cells]

    def antider(fs: list[Poly]) -> list[tuple[Fr, Poly]]:
        out: list[tuple[Fr, Poly]] = []
        acc = Fr(0)
        for (a, b), p in zip(cells, fs, strict=True):
            q = pint(p)
            out.append((acc, q))
            acc += pev(q, b) - pev(q, a)
        return out

    def value_at(anti: list[tuple[Fr, Poly]], x: Fr) -> Fr:
        for (acc, q), (ca, cb) in zip(anti, cells, strict=True):
            if ca <= x <= cb:
                return acc + pev(q, x) - pev(q, ca)
        raise ValueError(x)

    for i in range(n - 1, -1, -1):
        anti = antider(funcs)
        top = value_at(anti, hi[i]) if hi[i] > 0 else Fr(0)
        new: list[Poly] = []
        for (ca, cb), (acc, q) in zip(cells, anti, strict=True):
            if cb <= lo[i]:
                new.append([top - value_at(anti, lo[i])])
            elif ca >= hi[i]:
                new.append([Fr(0)])
            else:
                base = acc - pev(q, ca)
                new.append([top - base - q[0], *[-c for c in q[1:]]])
        funcs = new
    return pev(funcs[0], Fr(0)) * math.factorial(n)


def ad_sf(copies: int, x: float, terms: int = 300) -> object:
    """P(X > x) from the transform with a finite product, Bromwich line at 1/2."""
    with mp.workdps(20):
        c = mp.mpf("0.5")

        def f(y: object) -> object:
            s = mp.mpc(c, y)
            lp = mp.mpf(0)
            for j in range(1, terms + 1):
                lp += mp.log(1 - 2 * s / (j * (j + 1)))
            lp += -2 * s / (terms + 1) - 2 * s * s / (3 * (terms + mp.mpf(1) / 2) ** 3)
            m = mp.exp(-mp.mpf(copies) / 2 * lp)
            return mp.re(mp.exp(-s * x) * m / s)

        return mp.quad(f, [0, 1, 10, 100, 600], maxdegree=7) / mp.pi


def main() -> None:
    """Write the fixture file."""
    rows: list[tuple[str, str, str, str]] = []
    for n in range(2, 7):
        for d0 in (Fr(2, 3 * n) + Fr(1, n), Fr(1, 2), Fr(7, 10)):
            d = Fr(d0)
            if Fr(1, 2 * n) < d < 1:
                v = ks_volume(n, d)
                label = f"{d.numerator}/{d.denominator}"
                rows.append(("ks_volume", str(n), label, f"{float(v):.17g}"))
    jobs = [(c, x) for c in (1, 3) for x in (0.3, 0.8, 1.5, 3.0, 6.0)]
    with multiprocessing.Pool() as pool:
        vals = pool.starmap(ad_sf, jobs)
    for (c, x), v in zip(jobs, vals, strict=True):
        rows.append(("ad_sf", str(c), repr(x), mp.nstr(v, 17)))
    out = Path(__file__).resolve().parents[2] / "tests" / "fixtures" / "ecdf_tests.tsv"
    head = [
        "# generator: tools/oracle/gen_ecdf_tests.py 1.0; date 2026-12-24",
        f"# file: ecdf_tests reference rows (exact rational and mpmath); {len(rows)} rows",
        "kind\tparam\tx\tvalue",
    ]
    body = "".join(t + "\n" for t in head) + "".join("\t".join(r) + "\n" for r in rows)
    out.write_text(body)
    manifest = out.parent / "MANIFEST"
    me = "tools/oracle/gen_ecdf_tests.py"
    root = out.parents[2]
    names = {"tests/fixtures/ecdf_tests.tsv", me}
    keep = [t for t in manifest.read_text().splitlines()
            if t.startswith("#") or t.split(None, 2)[-1] not in names]
    for path, n in ((out, len(rows)), (root / me, 0)):
        digest = hashlib.sha256(path.read_bytes()).hexdigest()
        keep.append(f"{digest}  {n}  {path.relative_to(root).as_posix()}")
    manifest.write_text("\n".join(keep) + "\n")


if __name__ == "__main__":
    main()
