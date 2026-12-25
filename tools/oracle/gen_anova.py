"""Generate one-way ANOVA and Kruskal-Wallis fixtures: exact fractions, mpmath for the tails.

Shares no code with the crate. Data are dyadic rationals made by a seeded generator, so they are
exact in f32 and f64. Before it writes, the generator confirms the tail identities against the
digits printed in the NIST/SEMATECH e-Handbook (read on 2026-12-24 through the work packet of the
row) and confirms the two statements about H in exact fractions.
Rows: kind, groups (values joined by ',' and groups by ';'), then the reference values.
"""

import hashlib
from fractions import Fraction as Fr
from importlib.metadata import version
from itertools import chain
from numbers import Real
from pathlib import Path

import gen_regression as gr
import mpmath as mp

# gen_regression sets the working precision (60 digits) when it is imported.
gr.STATE[0] = 20261225
randint = gr.randint


def mpf(q: Fr) -> Real:
    """Convert a rational to an mpf."""
    return mp.mpf(q.numerator) / q.denominator


def f_sf(f: Fr, d1: int, d2: int) -> Real:
    """Upper tail of F: I_x(d2/2, d1/2) with x = d2 / (d2 + d1 f)."""
    x = mp.mpf(d2) / (mp.mpf(d2) + d1 * mpf(f))
    return mp.betainc(mp.mpf(d2) / 2, mp.mpf(d1) / 2, 0, x, regularized=True)


def chi_sf(h: Fr, df: int) -> Real:
    """Upper tail of chi-square: Q(df/2, h/2)."""
    return mp.gammainc(mp.mpf(df) / 2, mpf(h) / 2, mp.inf, regularized=True)


def t_two_sided(t: Real, df: int) -> Real:
    """Two-sided Student t tail: I_{df/(df+t^2)}(df/2, 1/2)."""
    return mp.betainc(
        mp.mpf(df) / 2, mp.mpf(1) / 2, 0, mp.mpf(df) / (mp.mpf(df) + t * t), regularized=True
    )


def confirm_identities() -> None:
    """Check the tail routes against digits printed in the NIST/SEMATECH e-Handbook."""
    assert abs(t_two_sided(mp.mpf("1.9673"), 326) - mp.mpf("0.05")) < 2e-4
    assert abs(chi_sf(Fr(16919, 1000), 9) - mp.mpf("0.05")) < 1e-5
    assert abs(f_sf(Fr(19855, 10000), 9, 90) - mp.mpf("0.05")) < 1e-4
    assert abs(f_sf(Fr(389, 100), 2, 12) - mp.mpf("0.05")) < 1e-3
    assert abs(f_sf(Fr(959, 100), 2, 12) - mp.mpf("0.00325")) < 5e-6


def anova(groups: list[list[Fr]]) -> tuple[Fr, Fr, Fr]:
    """Exact (SSB, SSW, F) of the groups."""
    zero = Fr(0)
    k, n_all = len(groups), sum(len(g) for g in groups)
    means = [sum(g, zero) / len(g) for g in groups]
    grand = sum((sum(g, zero) for g in groups), zero) / n_all
    ssb = sum((len(g) * (m - grand) ** 2 for g, m in zip(groups, means, strict=True)), zero)
    ssw = sum(
        (sum(((y - m) ** 2 for y in g), zero) for g, m in zip(groups, means, strict=True)),
        zero,
    )
    f = (ssb / (k - 1)) / (ssw / (n_all - k)) if ssw else Fr(-1)
    return ssb, ssw, f


def midranks(values: list[Fr]) -> list[Fr]:
    """Mid-ranks of the values."""
    out = []
    for v in values:
        below = sum(1 for u in values if u < v)
        equal = sum(1 for u in values if u == v)
        out.append(Fr(2 * below + equal + 1, 2))
    return out


def kruskal(groups: list[list[Fr]]) -> tuple[Fr, Fr]:
    """Exact (H with ties, tie correction); confirms the statements about H."""
    zero = Fr(0)
    pooled = list(chain.from_iterable(groups))
    n_all = len(pooled)
    ranks = midranks(pooled)
    sums, at = [], 0
    for g in groups:
        sums.append(sum(ranks[at : at + len(g)], zero))
        at += len(g)
    mid = Fr(n_all + 1, 2)
    num = (n_all - 1) * sum(
        (len(g) * (s / len(g) - mid) ** 2 for g, s in zip(groups, sums, strict=True)), zero
    )
    den = sum(((r - mid) ** 2 for r in ranks), zero)
    h = num / den
    nist = Fr(12, n_all * (n_all + 1)) * sum(
        (s * s / len(g) for g, s in zip(groups, sums, strict=True)), zero
    ) - 3 * (n_all + 1)
    ties = 0
    for v in set(pooled):
        t = pooled.count(v)
        ties += t**3 - t
    corr = 1 - Fr(ties, n_all**3 - n_all)
    assert h * corr == nist, "H with ties must equal the NIST form divided by the correction"
    assert den == corr * Fr(n_all * (n_all * n_all - 1), 12)
    if ties == 0:
        assert h == nist
    return h, corr


def make_case(i: int) -> list[list[Fr]]:
    """Case i: 2 to 8 groups of 1 to 60 values; some with an offset of 1e9, some with many ties."""
    k = 2 + i % 7
    offset = Fr(10**9) if i % 3 == 0 else Fr(0)
    spread = 4 if i % 4 == 0 else 400
    sizes = [randint(1, 60) for _ in range(k)]
    if sum(sizes) <= k:
        sizes[0] += 2
    shifts = [Fr(randint(0, 40), 16) for _ in range(k)]
    return [
        [offset + shifts[j] + Fr(randint(0, spread), 16) for _ in range(sizes[j])] for j in range(k)
    ]


def text(groups: list[list[Fr]]) -> str:
    """Write groups as text: exact binary floats, ',' inside a group, ';' between groups."""
    return ";".join(",".join(repr(float(v)) for v in g) for g in groups)


def summary_text(groups: list[list[Fr]]) -> str:
    """Write counts, means and sample standard deviations as 'n,n;mean,mean;sd,sd'."""
    ns = [len(g) for g in groups]
    zero = Fr(0)
    means = [sum(g, zero) / len(g) for g in groups]
    sds = [
        mp.sqrt(mpf(sum(((y - m) ** 2 for y in g), zero) / (len(g) - 1)))
        if len(g) > 1
        else mp.mpf(0)
        for g, m in zip(groups, means, strict=True)
    ]
    return ";".join(
        [
            ",".join(map(str, ns)),
            ",".join(repr(float(m)) for m in means),
            ",".join(repr(float(s)) for s in sds),
        ]
    )


def main() -> None:
    """Write the fixture file and its MANIFEST lines."""
    confirm_identities()
    rows = []
    for i in range(40):
        groups = make_case(i)
        n_all, k = sum(len(g) for g in groups), len(groups)
        ssb, ssw, f = anova(groups)
        if ssw and n_all > k:
            p = f_sf(f, k - 1, n_all - k)
            rows.append(
                (
                    "anova_one_way",
                    text(groups),
                    f"{float(ssb):.17g}",
                    f"{float(ssw):.17g}",
                    f"{float(f):.17g}",
                    mp.nstr(p, 17),
                )
            )
        if ssw and n_all > k and i % 3 != 0:
            rows.append(
                (
                    "anova_one_way_from_summary",
                    summary_text(groups),
                    f"{float(ssb):.17g}",
                    f"{float(ssw):.17g}",
                    f"{float(f):.17g}",
                    mp.nstr(f_sf(f, k - 1, n_all - k), 17),
                )
            )
        if len(set(chain.from_iterable(groups))) > 1:
            h, corr = kruskal(groups)
            rows.append(
                (
                    "kruskal_wallis",
                    text(groups),
                    f"{float(h):.17g}",
                    f"{float(corr):.17g}",
                    mp.nstr(chi_sf(h, k - 1), 17),
                    "-",
                )
            )
    out = Path(__file__).resolve().parents[2] / "tests" / "fixtures" / "anova.tsv"
    head = [
        f"# generator: tools/oracle/gen_anova.py 1.0; date 2026-12-25; mpmath {version('mpmath')}",
        f"# file: anova and kruskal reference rows (exact fractions, mpmath); {len(rows)} rows",
        "function\tgroups\tv1\tv2\tv3\tv4",
    ]
    out.write_text("".join(t + "\n" for t in head) + "".join("\t".join(r) + "\n" for r in rows))
    manifest = out.parent / "MANIFEST"
    me = "tools/oracle/gen_anova.py"
    root = out.parents[2]
    names = {"tests/fixtures/anova.tsv", me}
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
