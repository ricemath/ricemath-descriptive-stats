"""Reference values for src/variance_tests.rs. Shares no code with the crate.

Writes tests/fixtures/variance_tests.tsv with the columns: kind, centre, groups, statistic,
df1, df2, p, p2. The groups are integer data: values joined by "," and groups by ";".

- levene: W in exact fractions (centre mean, median or trim:1/4, trim:1/10), p from the
  regularised incomplete beta in mpmath at 50 digits.
- bartlett: T with mpmath logarithms at 50 digits, p from the regularised incomplete gamma.
- ftest: F in an exact fraction; p = lower tail, p2 = upper tail.

The generator first confirms the tail identities against the printed values of the
NIST/SEMATECH e-Handbook (t 0.975 with 326 df = 1.9673; chi-square 0.95 with 9 df = 16.919;
F 0.95 with (9, 90) df = 1.9855; F 0.95 with (2, 12) df = 3.89; upper tail of F = 9.59 with
(2, 12) df = 0.00325), and the property that for k = 2 and the mean centre W is the square of
the pooled t statistic of the two Z samples.
"""

import hashlib
import importlib
from collections.abc import Iterable
from fractions import Fraction as Fr
from pathlib import Path
from typing import Any

# The oracle package is a runtime-only dependency, absent from the gate environment.
mp: Any = importlib.import_module("mpmath")
setattr(mp.mp, "dps", 50)  # noqa: B010


def fsum(xs: Iterable[Fr]) -> Fr:
    """Exact sum of fractions."""
    t = Fr(0)
    for x in xs:
        t += x
    return t


def f_sf(w: Any, d1: int, d2: int) -> Any:
    """Upper tail of F: I_x(d2/2, d1/2) with x = d2 / (d2 + d1 w)."""
    x = mp.mpf(d2) / (d2 + d1 * w)
    return mp.betainc(mp.mpf(d2) / 2, mp.mpf(d1) / 2, 0, x, regularized=True)


def chi_sf(t: Any, df: int) -> Any:
    """Upper tail of chi-square: Q(df/2, t/2)."""
    return mp.gammainc(mp.mpf(df) / 2, t / 2, mp.inf, regularized=True)


def t_two_sided(t: Any, df: int) -> Any:
    """Two-sided tail of Student t: I_x(df/2, 1/2) with x = df / (df + t^2)."""
    return mp.betainc(mp.mpf(df) / 2, mp.mpf(1) / 2, 0, df / (df + t * t), regularized=True)


def confirm_identities() -> None:
    """Check the tail identities against the digits printed by the handbook."""
    assert abs(t_two_sided(mp.mpf("1.9673"), 326) - mp.mpf("0.05")) < 1e-4
    assert abs(chi_sf(mp.mpf("16.919"), 9) - mp.mpf("0.05")) < 1e-4
    assert abs(f_sf(mp.mpf("1.9855"), 9, 90) - mp.mpf("0.05")) < 1e-4
    assert abs(f_sf(mp.mpf("3.89"), 2, 12) - mp.mpf("0.05")) < 1e-3
    assert abs(f_sf(mp.mpf("9.59"), 2, 12) - mp.mpf("0.00325")) < 1e-5


def centre_of(g: list[int], centre: str) -> Fr:
    """Mean, median, or trimmed mean with k = floor(n p) values cut at each end."""
    s = sorted(g)
    n = len(s)
    if centre == "mean":
        return Fr(sum(s), n)
    if centre == "median":
        return Fr(s[n // 2]) if n % 2 else Fr(s[n // 2 - 1] + s[n // 2], 2)
    p = Fr(centre.split(":")[1])
    k = int(n * p)
    inner = s[k : n - k]
    return Fr(sum(inner), len(inner))


def levene_w(groups: list[list[int]], centre: str) -> tuple[Fr, list[list[Fr]]]:
    """W as an exact fraction, and the Z samples."""
    z = [[abs(Fr(v) - centre_of(g, centre)) for v in g] for g in groups]
    k = len(groups)
    n = sum(len(g) for g in groups)
    zi = [fsum(a) / len(a) for a in z]
    zb = fsum(fsum(a) for a in z) / n
    between = fsum(len(a) * (m - zb) ** 2 for a, m in zip(z, zi, strict=True))
    within = fsum(fsum((v - m) ** 2 for v in a) for a, m in zip(z, zi, strict=True))
    return Fr(n - k, k - 1) * between / within, z


def svar(g: list[int]) -> Fr:
    """Sample variance, divisor n - 1."""
    m = Fr(sum(g), len(g))
    return fsum((Fr(v) - m) ** 2 for v in g) / (len(g) - 1)


def mpf_of(x: Fr) -> Any:
    """Convert an exact fraction to an mpmath number."""
    return mp.mpf(x.numerator) / x.denominator


def bartlett_t(groups: list[list[int]]) -> Any:
    """Bartlett T with mpmath logarithms."""
    k = len(groups)
    n = sum(len(g) for g in groups)
    v = [svar(g) for g in groups]
    sp2 = fsum((len(g) - 1) * s for g, s in zip(groups, v, strict=True)) / (n - k)
    top = (n - k) * mp.log(mpf_of(sp2)) - sum(
        (len(g) - 1) * mp.log(mpf_of(s)) for g, s in zip(groups, v, strict=True)
    )
    corr = 1 + (mp.mpf(1) / (3 * (k - 1))) * (
        sum(mp.mpf(1) / (len(g) - 1) for g in groups) - mp.mpf(1) / (n - k)
    )
    return top / corr


class Lcg:
    """A small linear congruential generator: fixed, reproducible test data."""

    def __init__(self, seed: int) -> None:
        """Start from a seed."""
        self.state = seed

    def randint(self, lo: int, hi: int) -> int:
        """Return an integer from lo to hi inclusive."""
        self.state = (self.state * 6364136223846793005 + 1442695040888963407) % 2**64
        return lo + (self.state >> 33) % (hi - lo + 1)


def make_groups(rng: Lcg, k: int, spread: list[int], size: int) -> list[list[int]]:
    """Integer groups of unequal spread; never a constant group."""
    out = []
    for i in range(k):
        n = max(2, min(50, size + rng.randint(-2, 2) * (i % 3)))
        g = [rng.randint(-spread[i % len(spread)], spread[i % len(spread)]) for _ in range(n)]
        if len(set(g)) < 2:
            g[0] += 1
        out.append(g)
    return out


def main() -> None:
    """Write the fixture file and update MANIFEST."""
    confirm_identities()
    rng = Lcg(20261224)
    rows: list[tuple[str, ...]] = []
    cases = []
    for idx in range(36):
        k = 2 + idx % 7
        size = (2, 3, 5, 8, 13, 21, 34, 50)[idx % 8]
        spread = ([5, 5], [5, 500], [3, 30, 300], [100, 1, 10000])[idx % 4]
        cases.append(make_groups(rng, k, spread, size))
    cases.extend(([[1, 2], [3, 5]], [[0, 1, 2, 3], [10, 11, 12, 13]]))
    for idx, groups in enumerate(cases):
        text = ";".join(",".join(str(v) for v in g) for g in groups)
        centre = ("mean", "median", "trim:1/4", "trim:1/10")[idx % 4]
        try:
            w, z = levene_w(groups, centre)
        except ZeroDivisionError:
            continue
        k, n = len(groups), sum(len(g) for g in groups)
        if k == 2 and centre == "mean":
            # F = t^2 for two groups: W equals the square of the pooled t of the Z samples.
            a, b = z
            na, nb = len(a), len(b)
            ma, mb = fsum(a) / na, fsum(b) / nb
            ss = fsum((v - ma) ** 2 for v in a) + fsum((v - mb) ** 2 for v in b)
            sp2 = ss / (na + nb - 2)
            t2 = (ma - mb) ** 2 / (sp2 * (Fr(1, na) + Fr(1, nb)))
            assert t2 == w, (t2, w)
        wm = mpf_of(w)
        rows.append(
            (
                "levene",
                centre,
                text,
                mp.nstr(wm, 17),
                str(k - 1),
                str(n - k),
                mp.nstr(f_sf(wm, k - 1, n - k), 17),
                "-",
            )
        )
        t = bartlett_t(groups)
        rows.append(
            (
                "bartlett",
                "-",
                text,
                mp.nstr(t, 17),
                str(k - 1),
                "-",
                mp.nstr(chi_sf(t, k - 1), 17),
                "-",
            )
        )
        if k == 2:
            f = svar(groups[0]) / svar(groups[1])
            fm, d1, d2 = mpf_of(f), len(groups[0]) - 1, len(groups[1]) - 1
            up = f_sf(fm, d1, d2)
            lo = mp.betainc(
                mp.mpf(d1) / 2, mp.mpf(d2) / 2, 0, d1 * fm / (d1 * fm + d2), regularized=True
            )
            rows.append(
                (
                    "ftest",
                    "-",
                    text,
                    mp.nstr(fm, 17),
                    str(d1),
                    str(d2),
                    mp.nstr(lo, 17),
                    mp.nstr(up, 17),
                )
            )
    assert sum(1 for r in rows if r[0] == "levene") >= 30
    out = Path(__file__).resolve().parents[2] / "tests" / "fixtures" / "variance_tests.tsv"
    head = [
        "# generator: tools/oracle/gen_variance_tests.py 1.0; date 2026-12-24",
        f"# file: variance_tests reference rows (fractions, mpmath 50 digits); {len(rows)} rows",
        "kind\tcentre\tgroups\tstatistic\tdf1\tdf2\tp\tp2",
    ]
    out.write_text("".join(t + "\n" for t in head) + "".join("\t".join(r) + "\n" for r in rows))
    manifest = out.parent / "MANIFEST"
    me = "tools/oracle/gen_variance_tests.py"
    root = out.parents[2]
    names = {"tests/fixtures/variance_tests.tsv", me}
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
