"""Reference values for the p-value adjustments (standard library only).

Run: python3 -I tools/oracle/gen_p_adjust.py
Writes tests/fixtures/p_adjust_cases.tsv and adds its sha256 line to tests/fixtures/MANIFEST.

The rejection sets come from each step rule applied directly to the p-values, in exact
fractions (Fraction of each float is exact). The adjusted values of the hand case come from
the adjusted-p formulas in exact fractions. The generator shares no code with the crate.
Sidak thresholds are irrational: the rule `p <= 1 - (1 - a)^(1/n)` is tested as
`(1 - p)^n >= 1 - a` in exact fractions, which is the same inequality for 0 <= p <= 1.
"""
import hashlib
import pathlib
import random
from fractions import Fraction

ROOT = pathlib.Path(__file__).resolve().parents[2]
OUT = ROOT / "tests" / "fixtures" / "p_adjust_cases.tsv"
MANIFEST = ROOT / "tests" / "fixtures" / "MANIFEST"
GEN = "tools/oracle/gen_p_adjust.py"
METHODS = ["bonferroni", "sidak", "holm", "holm_sidak", "hochberg", "bh", "by"]
ALPHAS = [0.001, 0.01, 0.05, 0.1, 0.2]


def harmonic(m):
    return sum(Fraction(1, i) for i in range(1, m + 1))


def rule_set(p, alpha, method):
    """Rejected original indices, by the step rule applied to the p-values directly."""
    m = len(p)
    a = Fraction(alpha)
    order = sorted(range(m), key=lambda i: (p[i], i))
    pv = [Fraction(p[i]) for i in order]

    def leq_thresh(k, pk):
        # k is 1-based sorted position; pk exact p-value.
        if method == "bonferroni":
            return pk <= a / m
        if method == "sidak":
            return (1 - pk) ** m >= 1 - a
        if method == "holm":
            return pk <= a / (m + 1 - k)
        if method == "holm_sidak":
            return (1 - pk) ** (m + 1 - k) >= 1 - a
        if method == "hochberg":
            return pk <= a / (m + 1 - k)
        if method == "bh":
            return pk <= Fraction(k) * a / m
        if method == "by":
            return pk <= Fraction(k) * a / (m * harmonic(m))
        raise ValueError(method)

    step_down = method in ("holm", "holm_sidak")
    count = 0
    for k in range(1, m + 1):
        if leq_thresh(k, pv[k - 1]):
            count = k
        elif step_down:
            break
    flags = [False] * m
    for r in range(count):
        flags[order[r]] = True
    return flags


def adjusted(p, method):
    """Adjusted p-values by the formulas, in exact fractions, in the input order."""
    m = len(p)
    order = sorted(range(m), key=lambda i: (p[i], i))
    pv = [p[i] if isinstance(p[i], Fraction) else Fraction(p[i]) for i in order]
    one = Fraction(1)
    raw = []
    for j in range(1, m + 1):
        x = pv[j - 1]
        if method == "bonferroni":
            v = m * x
        elif method == "holm":
            v = (m - j + 1) * x
        elif method == "hochberg":
            v = (m - j + 1) * x
        elif method == "bh":
            v = m * x / j
        elif method == "by":
            v = m * harmonic(m) * x / j
        else:
            raise ValueError(method)
        raw.append(min(one, v))
    adj = [one] * m
    if method in ("holm",):
        run = Fraction(0)
        for i in range(m):
            run = max(run, raw[i])
            adj[i] = run
    elif method in ("hochberg", "bh", "by"):
        run = one
        for i in reversed(range(m)):
            run = min(run, raw[i])
            adj[i] = run
    else:
        adj = raw
    out = [one] * m
    for r in range(m):
        out[order[r]] = adj[r]
    return out


def near_boundary(p, alpha, method):
    """True when an adjusted value lies within 1e-12 of alpha (the row is then skipped, so that
    rounding cannot change the set). Sidak forms use float; the other forms are exact."""
    m = len(p)
    if method in ("sidak", "holm_sidak"):
        order = sorted(range(m), key=lambda i: (p[i], i))
        vals = []
        for j in range(1, m + 1):
            n = m if method == "sidak" else m - j + 1
            vals.append(1.0 - (1.0 - p[order[j - 1]]) ** n)
        if method == "holm_sidak":
            run = 0.0
            for i, v in enumerate(vals):
                run = max(run, v)
                vals[i] = run
        return any(abs(v - alpha) < 1e-12 for v in vals)
    adj = adjusted(p, method)
    return any(abs(float(v) - alpha) < 1e-12 for v in adj)


def random_list(rng):
    m = rng.randint(1, 60)
    pool = [0.0, 1.0, 0.05, 0.01, 0.2, 0.001]
    vals = []
    for _ in range(m):
        c = rng.random()
        if c < 0.08:
            vals.append(rng.choice(pool))
        elif c < 0.2 and vals:
            vals.append(rng.choice(vals))
        else:
            vals.append(round(rng.random(), rng.randint(3, 12)))
    return vals


SKIPPED = []


def main():
    rng = random.Random(20261224)
    lines = [
        f"# generator: {GEN} seed 20261224; rows P (p-values), R (rejected flags, 1 = rejected, input order), H (hand case, exact)",
    ]
    lines.append("kind\tid\tfields")
    cases = []
    for lid in range(200):
        p = random_list(rng)
        cases.append(p)
        lines.append("P\t%d\t%s" % (lid, " ".join(repr(float(v)) for v in p)))
        for method in METHODS:
            for alpha in ALPHAS:
                if near_boundary(p, alpha, method):
                    SKIPPED.append((lid, method, alpha))
                    continue
                flags = rule_set(p, alpha, method)
                bits = "".join("1" if f else "0" for f in flags)
                lines.append("R\t%d\t%s\t%r\t%s" % (lid, method, alpha, bits))
    hand = [Fraction("0.01"), Fraction("0.04"), Fraction("0.03"), Fraction("0.005")]
    expect = {
        "bonferroni": [Fraction(4, 100), Fraction(16, 100), Fraction(12, 100), Fraction(2, 100)],
        "holm": [Fraction(3, 100), Fraction(6, 100), Fraction(6, 100), Fraction(2, 100)],
        "bh": [Fraction(2, 100), Fraction(4, 100), Fraction(4, 100), Fraction(2, 100)],
    }
    for method, want in expect.items():
        got = adjusted(hand, method)
        assert got == want, (method, got, want)
        lines.append("H\t%s\t%s" % (method, " ".join(repr(float(v)) for v in got)))
    OUT.write_text("\n".join(lines) + "\n", encoding="ascii")
    digest = hashlib.sha256(OUT.read_bytes()).hexdigest()
    size = OUT.stat().st_size
    rows = sum(1 for ln in lines if ln.startswith(("P\t", "R\t", "H\t")))
    entry = f"{digest}  {rows}  tests/fixtures/p_adjust_cases.tsv\n"
    kept = [ln for ln in MANIFEST.read_text(encoding="ascii").splitlines(keepends=True)
            if "tests/fixtures/p_adjust_cases.tsv" not in ln]
    kept.append(entry)
    MANIFEST.write_text("".join(kept), encoding="ascii")
    print("wrote", OUT, "rows", rows, "skipped at alpha boundary", len(SKIPPED))


if __name__ == "__main__":
    main()
