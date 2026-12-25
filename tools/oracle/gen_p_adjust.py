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
from fractions import Fraction

ROOT = pathlib.Path(__file__).resolve().parents[2]
OUT = ROOT / "tests" / "fixtures" / "p_adjust_cases.tsv"
MANIFEST = ROOT / "tests" / "fixtures" / "MANIFEST"
GEN = "tools/oracle/gen_p_adjust.py"
METHODS = ["bonferroni", "sidak", "holm", "holm_sidak", "hochberg", "bh", "by"]
SIDAK_METHODS = ("sidak", "holm_sidak")
STEP_DOWN = ("holm", "holm_sidak")
ALPHAS = [0.001, 0.01, 0.05, 0.1, 0.2]
ONE = Fraction(1)
SEED = 20261224
SKIPPED: list[tuple[int, str, float]] = []
MASK64 = (1 << 64) - 1


class Rng:
    """A splitmix64 generator: fixed by the seed, with the few calls this generator needs."""

    def __init__(self, seed: int) -> None:
        """Start the state at the seed."""
        self.state = seed & MASK64

    def next_u64(self) -> int:
        """Return the next 64-bit value."""
        self.state = (self.state + 0x9E3779B97F4A7C15) & MASK64
        z = self.state
        z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & MASK64
        z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & MASK64
        return z ^ (z >> 31)

    def random(self) -> float:
        """Return a float in [0, 1) with 53 bits."""
        return (self.next_u64() >> 11) / float(1 << 53)

    def randint(self, lo: int, hi: int) -> int:
        """Return an integer in [lo, hi]."""
        return lo + self.next_u64() % (hi - lo + 1)

    def choice(self, seq: list[float]) -> float:
        """Return one element of seq."""
        return seq[self.randint(0, len(seq) - 1)]


def harmonic(m: int) -> Fraction:
    """Return the harmonic number c(m) = sum of 1/i for i = 1..m, in exact fractions."""
    return sum((Fraction(1, i) for i in range(1, m + 1)), Fraction(0))


def limit(method: str, k: int, m: int, a: Fraction) -> Fraction:
    """Return the right side of the step rule of `method` for the sorted position k."""
    if method == "bonferroni":
        return a / m
    if method in ("holm", "hochberg"):
        return a / (m + 1 - k)
    if method == "bh":
        return Fraction(k) * a / m
    if method == "by":
        return Fraction(k) * a / (m * harmonic(m))
    raise ValueError(method)


def passes(method: str, k: int, m: int, pk: Fraction, a: Fraction) -> bool:
    """Return True when the sorted p-value pk at position k meets the step rule."""
    if method == "sidak":
        return (1 - pk) ** m >= 1 - a
    if method == "holm_sidak":
        return (1 - pk) ** (m + 1 - k) >= 1 - a
    return pk <= limit(method, k, m, a)


def rule_set(p: list[float], alpha: Fraction, method: str) -> list[bool]:
    """Return the rejected flags (input order) by the step rule applied to the p-values."""
    m = len(p)
    order = sorted(range(m), key=lambda i: (p[i], i))
    pv = [Fraction(p[i]) for i in order]
    count = 0
    for k in range(1, m + 1):
        if passes(method, k, m, pv[k - 1], alpha):
            count = k
        elif method in STEP_DOWN:
            break
    flags = [False] * m
    for r in range(count):
        flags[order[r]] = True
    return flags


def raw_value(method: str, j: int, m: int, x: Fraction) -> Fraction:
    """Return the unadjusted-by-cumulation value of the sorted position j, cut at 1."""
    if method == "bonferroni":
        v = m * x
    elif method in ("holm", "hochberg"):
        v = (m - j + 1) * x
    elif method == "bh":
        v = m * x / j
    elif method == "by":
        v = m * harmonic(m) * x / j
    else:
        raise ValueError(method)
    return min(ONE, v)


def adjusted(p: list[float | Fraction], method: str) -> list[Fraction]:
    """Return the adjusted p-values by the formulas, in exact fractions, in the input order."""
    m = len(p)
    order = sorted(range(m), key=lambda i: (p[i], i))
    pv = [Fraction(p[i]) for i in order]
    raw = [raw_value(method, j, m, pv[j - 1]) for j in range(1, m + 1)]
    if method == "holm":
        adj = []
        run = Fraction(0)
        for v in raw:
            run = max(run, v)
            adj.append(run)
    elif method in ("hochberg", "bh", "by"):
        adj = [ONE] * m
        run = ONE
        for i in reversed(range(m)):
            run = min(run, raw[i])
            adj[i] = run
    else:
        adj = raw
    out = [ONE] * m
    for r in range(m):
        out[order[r]] = adj[r]
    return out


def sidak_float(p: list[float], method: str) -> list[float]:
    """Return the Sidak forms of `method` in float, in the input order (boundary check only)."""
    m = len(p)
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
    out = [0.0] * m
    for r in range(m):
        out[order[r]] = vals[r]
    return out


def near_boundary(p: list[float], alpha: float, method: str) -> bool:
    """Return True when an adjusted value lies within 1e-12 of alpha.

    Such a row is skipped, so that rounding cannot change the set. Sidak forms use float;
    the other forms are exact.
    """
    if method in SIDAK_METHODS:
        vals = sidak_float(p, method)
        return any(abs(v - alpha) < 1e-12 for v in vals)
    adj = adjusted(p, method)
    return any(abs(float(v) - alpha) < 1e-12 for v in adj)


def random_list(rng: Rng) -> list[float]:
    """Return a random list of 1 to 60 p-values with ties, zeros and ones."""
    m = rng.randint(1, 60)
    pool = [0.0, 1.0, 0.05, 0.01, 0.2, 0.001]
    vals: list[float] = []
    for _ in range(m):
        c = rng.random()
        if c < 0.08:
            vals.append(rng.choice(pool))
        elif c < 0.2 and vals:
            vals.append(rng.choice(vals))
        else:
            vals.append(round(rng.random(), rng.randint(3, 12)))
    return vals


def case_lines(rng: Rng, lid: int) -> list[str]:
    """Return the P and R rows of one random list, skipping boundary alphas."""
    p = random_list(rng)
    lines = [f"P\t{lid}\t" + " ".join(repr(float(v)) for v in p)]
    for method in METHODS:
        for alpha in ALPHAS:
            if near_boundary(p, alpha, method):
                SKIPPED.append((lid, method, alpha))
                continue
            flags = rule_set(p, Fraction(alpha), method)
            bits = "".join("1" if f else "0" for f in flags)
            lines.append(f"R\t{lid}\t{method}\t{alpha!r}\t{bits}")
    return lines


def hand_lines() -> list[str]:
    """Return the H rows of the hand case, checked against the stated values."""
    hand = [Fraction("0.01"), Fraction("0.04"), Fraction("0.03"), Fraction("0.005")]
    expect = {
        "bonferroni": [Fraction(4, 100), Fraction(16, 100), Fraction(12, 100), Fraction(2, 100)],
        "holm": [Fraction(3, 100), Fraction(6, 100), Fraction(6, 100), Fraction(2, 100)],
        "bh": [Fraction(2, 100), Fraction(4, 100), Fraction(4, 100), Fraction(2, 100)],
    }
    lines = []
    for method, want in expect.items():
        got = adjusted(hand, method)
        if got != want:
            msg = f"hand case {method}: {got} != {want}"
            raise AssertionError(msg)
        lines.append(f"H\t{method}\t" + " ".join(repr(float(v)) for v in got))
    return lines


def write_manifest(rows: int) -> None:
    """Replace the p_adjust line of the fixture manifest with the new digest."""
    digest = hashlib.sha256(OUT.read_bytes()).hexdigest()
    entry = f"{digest}  {rows}  tests/fixtures/p_adjust_cases.tsv\n"
    kept = [
        ln
        for ln in MANIFEST.read_text(encoding="ascii").splitlines(keepends=True)
        if "tests/fixtures/p_adjust_cases.tsv" not in ln
    ]
    kept.append(entry)
    MANIFEST.write_text("".join(kept), encoding="ascii")


def main() -> None:
    """Write the fixture file and its manifest line."""
    rng = Rng(SEED)
    lines = [
        (
            f"# generator: {GEN} seed {SEED}; "
            "rows P (p-values), R (rejected flags, 1 = rejected, input order), H (hand case, exact)"
        ),
        "kind\tid\tfields",
    ]
    for lid in range(200):
        lines.extend(case_lines(rng, lid))
    lines.extend(hand_lines())
    OUT.write_text("\n".join(lines) + "\n", encoding="ascii")
    rows = sum(1 for ln in lines if ln.startswith(("P\t", "R\t", "H\t")))
    write_manifest(rows)
    print("wrote", OUT, "rows", rows, "skipped at alpha boundary", len(SKIPPED))


if __name__ == "__main__":
    main()
