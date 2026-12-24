"""Reference values for src/censored.rs. Shares no code with the crate.

Writes tests/fixtures/censored.tsv with rows: kind, case, options, data 1, data 2, field, value.
A data string is `value:flag,value:flag,...` (flag 1 is a measured value, 0 is a limit).

- km: product-limit estimate, Greenwood variance, mean (exact fractions, from the definitions;
  the Left case is computed from its own definition, not by reflection).
- km_at, km_q: the step function and its quantile.
- iv: the interval of ln(-ln P) (mpmath).
- lr: the log-rank and Gehan sums; the variance V is the variance of the hypergeometric law,
  found by enumerating every division of the risk set (exact fractions).
- gk: the generalized Kendall score; the variance and the mean are found by enumerating all N!
  pairings of x with y (exact fractions).
"""

import hashlib
import importlib
import itertools
from fractions import Fraction as Fr
from pathlib import Path
from typing import Any

mp: Any = importlib.import_module("mpmath")
mp.mp.dps = 40
_ = mp.mp.dps

MP = Any
Rows = list[tuple[str, ...]]


def parse(s: str) -> list[tuple[Fr, bool]]:
    """Read a data string."""
    return [(Fr(a), b == "1") for a, b in (p.split(":") for p in s.split(","))]


def num(v: object) -> str:
    """Format a reference number with 17 significant digits."""
    if isinstance(v, Fr):
        return f"{float(v):.17g}"
    return mp.nstr(v, 17)


def risk(data: list[tuple[Fr, bool]], *, left: bool) -> list[tuple[Fr, int, int]]:
    """(y, n, d) at each distinct detected value in increasing order."""
    out = []
    for y in sorted({v for v, d in data if d}):
        n = sum(1 for v, _ in data if (v <= y if left else v >= y))
        d = sum(1 for v, f in data if f and v == y)
        out.append((y, n, d))
    return out


def term(n: int, d: int) -> Fr:
    """Greenwood term, 0 when n = d."""
    return Fr(0) if n == d else Fr(d, n * (n - d))


def km(data: list[tuple[Fr, bool]], *, left: bool) -> tuple[list[Fr], list[Fr], list[Fr], Fr, Fr]:
    """Values, F, variance, F below the first value, its variance."""
    st = risk(data, left=left)
    r = len(st)
    cdf, var = [], []
    for j in range(r):
        idx = range(j + 1, r) if left else range(j + 1)
        p = Fr(1)
        g = Fr(0)
        for i in idx:
            _, n, d = st[i]
            p *= 1 - Fr(d, n)
            g += term(n, d)
        cdf.append(p if left else 1 - p)
        var.append(p * p * g)
    p, g = Fr(1), Fr(0)
    for _, n, d in st:
        p *= 1 - Fr(d, n)
        g += term(n, d)
    below = (p, p * p * g) if left else (Fr(0), Fr(0))
    return [y for y, _, _ in st], cdf, var, below[0], below[1]


def km_mean(data: list[tuple[Fr, bool]], *, left: bool) -> tuple[Fr, Fr, bool]:
    """Mean, variance and restricted flag, from the Right-case definition."""
    d2 = [(-v, f) for v, f in data] if left else data
    st = risk(d2, left=False)
    top = max(v for v, _ in d2)
    ys = [y for y, _, _ in st] + [top]
    s = Fr(1)
    surv = []
    for _, n, d in st:
        s *= 1 - Fr(d, n)
        surv.append(s)
    steps = [surv[j] * (ys[j + 1] - ys[j]) for j in range(len(st))]
    mean = ys[0] + sum(steps)
    var = Fr(0)
    for j, (_, n, d) in enumerate(st):
        var += sum(steps[j:]) ** 2 * term(n, d)
    return (-mean if left else mean), var, surv[-1] > 0


def mpq(v: Fr) -> MP:
    """Convert an exact fraction to an mpmath number."""
    return mp.mpf(v.numerator) / v.denominator


def normal_p(z: MP) -> tuple[str, str, str]:
    """Two-sided, less and greater normal p-values."""

    def sf(t: MP) -> MP:
        """Upper normal tail."""
        return mp.erfc(t / mp.sqrt(2)) / 2

    return num(min(mp.mpf(1), 2 * sf(abs(z)))), num(sf(-z)), num(sf(z))


def comb_var(n1: int, n2: int, d: int) -> Fr:
    """Variance of the number of sample-1 members among d chosen from the risk set."""
    pop = [1] * n1 + [0] * n2
    counts = [sum(c) for c in itertools.combinations(pop, d)]
    m = Fr(sum(counts), len(counts))
    return Fr(sum((c - m) ** 2 for c in counts)) / len(counts)


def logrank(
    xs: list[tuple[Fr, bool]], ys: list[tuple[Fr, bool]], *, left: bool, gehan: bool
) -> tuple[Fr, Fr]:
    """Score L and variance V of the definition."""
    pooled = xs + ys
    L, V = Fr(0), Fr(0)
    for y in sorted({v for v, d in pooled if d}):
        n1 = sum(1 for v, _ in xs if (v <= y if left else v >= y))
        n2 = sum(1 for v, _ in ys if (v <= y if left else v >= y))
        d1 = sum(1 for v, f in xs if f and v == y)
        d2 = sum(1 for v, f in ys if f and v == y)
        n, d = n1 + n2, d1 + d2
        w = n if gehan else 1
        L += w * (d1 - Fr(d * n1, n))
        V += w * w * comb_var(n1, n2, d)
    return L, V


def certain(data: list[tuple[Fr, bool]], *, left: bool) -> list[list[int]]:
    """Return the matrix a_ij."""
    n = len(data)
    a = [[0] * n for _ in range(n)]
    for i in range(n):
        for j in range(n):
            vi, di = data[i]
            vj, dj = data[j]
            if vi < vj and (dj if left else di):
                a[i][j] += 1
            if vj < vi and (di if left else dj):
                a[i][j] -= 1
    return a


def kendall(
    xs: list[tuple[Fr, bool]], ys: list[tuple[Fr, bool]], *, xl: bool, yl: bool
) -> tuple[int, Fr, Fr, int, int]:
    """Score, permutation mean and variance, A2, B2."""
    a, b = certain(xs, left=xl), certain(ys, left=yl)
    n = len(xs)
    score = sum(a[i][j] * b[i][j] for i in range(n) for j in range(n))
    vals = [
        sum(a[i][j] * b[p[i]][p[j]] for i in range(n) for j in range(n))
        for p in itertools.permutations(range(n))
    ]
    mean = Fr(sum(vals), len(vals))
    var = Fr(sum((v - mean) ** 2 for v in vals)) / len(vals)
    a2 = sum(v * v for r in a for v in r)
    b2 = sum(v * v for r in b for v in r)
    return score, mean, var, a2, b2


KM_CASES = {
    "right_small": ("1:1,2:1,2:0,3:1,4:0", "right"),
    "left_small": ("1:0,2:1,2:0,3:1,4:1", "left"),
    "right_ties": ("3:1,5:1,5:0,6:1,8:1,8:1,9:0,12:0,12:1,2:0", "right"),
    "left_ties": ("3:0,5:1,5:0,6:1,8:1,8:1,9:0,12:1,2:1,2:1", "left"),
    "right_full": ("1:1,2:1,2:1,3:1,4:1", "right"),
    "left_full": ("1:1,2:1,2:1,3:1,4:1", "left"),
    "right_restricted": ("1:1,2:0,3:1,5:0,7:0", "right"),
}
LR_CASES = {
    "mixed": ("2:1,3:1,3:0,5:1,7:0", "4:1,6:1,6:0,8:1,9:1,10:0"),
    "ties": ("1:1,2:1,2:1,4:0,5:1", "2:1,3:0,3:1,6:1,6:0"),
}
GK_CASES = {
    "right_right": ("1:1,2:1,2:0,3:1,4:0,5:1", "right", "2:1,1:1,3:0,3:1,5:1,4:0", "right"),
    "left_right": ("1:0,2:1,2:1,3:1,3:0,5:1", "left", "1:1,3:1,2:0,4:1,5:0,6:1", "right"),
    "left_left": ("1:1,1:0,2:1,3:0,4:1", "left", "3:1,1:1,2:0,2:1,5:1", "left"),
    "full": ("1:1,2:1,3:1,4:1,5:1,6:1", "right", "2:1,1:1,4:1,3:1,6:1,5:1", "right"),
    "ties_full": ("1:1,2:1,2:1,3:1,4:1,4:1", "right", "1:1,1:1,2:1,3:1,3:1,5:1", "right"),
}


def build_km() -> Rows:
    """Build the reference rows of the product-limit estimate and its mean."""
    rows: Rows = []
    for case, (ds, cens) in KM_CASES.items():
        data, left = parse(ds), cens == "left"
        vals, cdf, var, b, bv = km(data, left=left)

        def add(field: str, value: str, case: str = case, cens: str = cens, ds: str = ds) -> None:
            rows.append(("km", case, cens, ds, "", field, value))

        for j in range(len(vals)):
            add(f"value[{j}]", num(vals[j]))
            add(f"cdf[{j}]", num(cdf[j]))
            add(f"var[{j}]", num(var[j]))
        add("below", num(b))
        add("below_var", num(bv))
        mean, mvar, restricted = km_mean(data, left=left)
        add("mean", num(mean))
        add("mean_var", num(mvar))
        add("restricted", "1" if restricted else "0")
        n = len(data)
        mu = sum(v for v, _ in data) / n
        add("plain_mean", num(mu))
        add("plain_var", num(sum((v - mu) ** 2 for v, _ in data) / n**2))
    return rows


def build_iv() -> Rows:
    """Build the reference rows of the interval."""
    rows: Rows = []
    for level in ("0.5", "0.9", "0.95", "0.99"):
        for cdf_s, var_s in (("0.4", "0.02"), ("0.15", "0.004"), ("0.8", "0.01")):
            z = mp.sqrt(2) * mp.erfinv(mp.mpf(level))
            f, v = mp.mpf(cdf_s), mp.mpf(var_s)
            for cens in ("right", "left"):
                p = 1 - f if cens == "right" else f
                u = z * mp.sqrt(v) / (p * abs(mp.log(p)))
                ends = [p ** mp.exp(u), p ** mp.exp(-u)]
                lo, hi = (1 - ends[1], 1 - ends[0]) if cens == "right" else (ends[0], ends[1])
                opt = f"{cens}|{level}"
                rows.extend(
                    (
                        ("iv", cdf_s, opt, cdf_s, var_s, "low", num(lo)),
                        ("iv", cdf_s, opt, cdf_s, var_s, "high", num(hi)),
                    )
                )
    return rows


def build_lr() -> Rows:
    """Build the reference rows of the two-sample tests."""
    rows: Rows = []
    for case, (xs, ys) in LR_CASES.items():
        x, y = parse(xs), parse(ys)
        for cens in ("right", "left"):
            for w in ("logrank", "gehan"):
                big_l, big_v = logrank(x, y, left=cens == "left", gehan=w == "gehan")
                z = mpq(big_l if cens == "left" else -big_l) / mp.sqrt(mpq(big_v))
                p2, pl, pg = normal_p(z)
                fields = (
                    ("score", num(big_l)),
                    ("variance", num(big_v)),
                    ("statistic", num(z)),
                    ("p_two", p2),
                    ("p_less", pl),
                    ("p_greater", pg),
                )
                rows += [("lr", case, f"{cens}|{w}", xs, ys, k, v) for k, v in fields]
    return rows


def build_gk() -> Rows:
    """Build the reference rows of the generalized Kendall statistic."""
    rows: Rows = []
    for case, (xs, xc, ys, yc) in GK_CASES.items():
        x, y = parse(xs), parse(ys)
        s, mean, var, a2, b2 = kendall(x, y, xl=xc == "left", yl=yc == "left")
        z = mpq(Fr(s)) / mp.sqrt(mpq(var))
        tau = mpq(Fr(s)) / mp.sqrt(a2 * b2)
        p2, pl, pg = normal_p(z)
        fields = (
            ("score", num(Fr(s))),
            ("variance", num(var)),
            ("perm_mean", num(mean)),
            ("tau", num(tau)),
            ("statistic", num(z)),
            ("p_two", p2),
            ("p_less", pl),
            ("p_greater", pg),
        )
        rows += [("gk", case, f"{xc}|{yc}", xs, ys, k, v) for k, v in fields]
    return rows


def build() -> Rows:
    """All reference rows."""
    return build_km() + build_iv() + build_lr() + build_gk()


def main() -> None:
    """Write the fixture file and its MANIFEST lines."""
    rows = build()
    root = Path(__file__).resolve().parents[2]
    out = root / "tests" / "fixtures" / "censored.tsv"
    head = [
        "# generator: tools/oracle/gen_censored.py 1.0; date 2026-12-24",
        f"# file: censored reference rows (exact fractions and mpmath); {len(rows)} rows",
        "kind\tcase\toptions\tdata1\tdata2\tfield\tvalue",
    ]
    out.write_text("".join(t + "\n" for t in head) + "".join("\t".join(r) + "\n" for r in rows))
    manifest = out.parent / "MANIFEST"
    me = "tools/oracle/gen_censored.py"
    names = {"tests/fixtures/censored.tsv", me}
    keep = [t for t in manifest.read_text().splitlines()
            if t.startswith("#") or t.split(None, 2)[-1] not in names]
    for path, n in ((out, len(rows)), (root / me, 0)):
        digest = hashlib.sha256(path.read_bytes()).hexdigest()
        keep.append(f"{digest}  {n}  {path.relative_to(root).as_posix()}")
    manifest.write_text("\n".join(keep) + "\n")


if __name__ == "__main__":
    main()
