"""Generate the check values of the streaming moments in exact fractions (standard library only).

The generator shares no code with the crate. It writes tests/data/streaming.tsv (f64 inputs) and
tests/data/streaming_f32.tsv (inputs rounded to f32, sets of 1000 values). Row kinds:
  moments id data n mean m2 m3 m4 min max splits
  weighted id x w sum_w mean m2
  cov id x y mean_x mean_y sxx syy sxy
  ewm id alpha data mean variance
The merge rule is derived in spec/streaming.yaml. The generator applies it to exact fractions at 3
split points and asserts that it equals the sums of the whole data set; it also asserts that the
recurrence of the exponential moments equals the direct weighted sums.
"""

import argparse
import math
import struct
from fractions import Fraction as Fr
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


class Rng:
    """A small deterministic generator (splitmix64); the data only need to be reproducible."""

    def __init__(self, seed: int) -> None:
        """Start from an integer seed."""
        self.state = seed

    def unit(self) -> float:
        """Return a double in [0, 1)."""
        self.state = (self.state + 0x9E3779B97F4A7C15) % 2**64
        z = self.state
        z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) % 2**64
        z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) % 2**64
        return ((z ^ (z >> 31)) >> 11) / 2**53

    def uniform(self, lo: float, hi: float) -> float:
        """Return a double in [lo, hi)."""
        return lo + (hi - lo) * self.unit()

    def gauss(self) -> float:
        """Return an approximately standard normal double (12 uniforms)."""
        return sum(self.unit() for _ in range(12)) - 6

    def expo(self) -> float:
        """Return an exponential double with mean 1."""
        return -math.log(1 - self.unit())


def to_f32(v: float) -> float:
    """Round a double to the nearest f32 and back."""
    return struct.unpack("f", struct.pack("f", v))[0]


def central(xs: list[Fr]) -> tuple[int, Fr, Fr, Fr, Fr]:
    """Count, mean and the central sums M2, M3, M4."""
    n = len(xs)
    mean = sum(xs, Fr(0)) / n
    return (n, mean, *(sum(((x - mean) ** k for x in xs), Fr(0)) for k in (2, 3, 4)))


def merge(a: tuple, b: tuple) -> tuple:
    """Join two (n, mean, M2, M3, M4) with the shifts p = delta nb / n and q = delta na / n."""
    (na, ma, a2, a3, a4), (nb, mb, b2, b3, b4) = a, b
    n = na + nb
    delta = mb - ma
    p, q = delta * nb / n, delta * na / n
    m2 = a2 + b2 + na * p**2 + nb * q**2
    m3 = a3 + b3 + 3 * (q * b2 - p * a2) + nb * q**3 - na * p**3
    m4 = a4 + b4 + 4 * (q * b3 - p * a3) + 6 * (p**2 * a2 + q**2 * b2) + na * p**4 + nb * q**4
    return n, ma + p, m2, m3, m4


def num(v: Fr) -> str:
    """Return the correctly rounded double of an exact fraction."""
    return repr(float(v))


def values(rng: Rng, kind: str, n: int, *, f32: bool) -> list[float]:
    """Make one data set; every value is a double (or an f32) that the reader parses exactly."""
    if kind == "uniform":
        raw = [rng.uniform(-5, 5) for _ in range(n)]
    elif kind == "offset":
        raw = [1e9 + rng.uniform(-1, 1) for _ in range(n)]
    elif kind == "equal":
        raw = [rng.uniform(-3, 3)] * n
    elif kind == "skewed":
        raw = [rng.expo() for _ in range(n)]
    else:
        raw = [rng.gauss() ** 3 for _ in range(n)]
    return [to_f32(v) if f32 else v for v in raw]


def moments_row(idx: int, xs: list[float]) -> str:
    """One moments row, with a check of the merge rule at 3 split points."""
    fr = [Fr(v) for v in xs]
    whole = central(fr)
    n = len(xs)
    splits = sorted({n // 4, n // 2, 3 * n // 4})
    for s in splits:
        if 0 < s < n:
            assert merge(central(fr[:s]), central(fr[s:])) == whole
            assert merge(central(fr[s:]), central(fr[:s])) == whole
    cols = [str(n), *(num(v) for v in whole[1:])]
    cols += [repr(min(xs)), repr(max(xs)), ",".join(map(str, splits))]
    return "\t".join(["moments", str(idx), ",".join(map(repr, xs)), *cols])


def weighted_row(idx: int, xs: list[float], ws: list[float]) -> str:
    """One weighted row: sum of weights, weighted mean and weighted central sum."""
    fx, fw = [Fr(v) for v in xs], [Fr(v) for v in ws]
    sw = sum(fw, Fr(0))
    mean = sum((a * b for a, b in zip(fx, fw, strict=True)), Fr(0)) / sw
    m2 = sum((w * (x - mean) ** 2 for x, w in zip(fx, fw, strict=True)), Fr(0))
    return "\t".join(
        [
            "weighted",
            str(idx),
            ",".join(map(repr, xs)),
            ",".join(map(repr, ws)),
            num(sw),
            num(mean),
            num(m2),
        ]
    )


def cov_row(idx: int, xs: list[float], ys: list[float]) -> str:
    """One covariance row: both means and the sums sxx, syy, sxy."""
    fx, fy = [Fr(v) for v in xs], [Fr(v) for v in ys]
    n = len(xs)
    mx, my = sum(fx, Fr(0)) / n, sum(fy, Fr(0)) / n
    sxx = sum(((a - mx) ** 2 for a in fx), Fr(0))
    syy = sum(((b - my) ** 2 for b in fy), Fr(0))
    sxy = sum(((a - mx) * (b - my) for a, b in zip(fx, fy, strict=True)), Fr(0))
    return "\t".join(
        [
            "cov",
            str(idx),
            ",".join(map(repr, xs)),
            ",".join(map(repr, ys)),
            *(num(v) for v in (mx, my, sxx, syy, sxy)),
        ]
    )


def ewm_row(idx: int, alpha: float, xs: list[float]) -> str:
    """One exponential row from the direct weighted sums; the recurrence is asserted equal."""
    a, fx = Fr(alpha), [Fr(v) for v in xs]
    n = len(fx)
    # Weights: alpha (1 - a)^j for the j-th newest value, (1 - a)^(n - 1) for the first value.
    w = [a * (1 - a) ** j for j in range(n)][::-1]
    w[0] = (1 - a) ** (n - 1)
    assert sum(w, Fr(0)) == 1
    mean = sum((x * c for x, c in zip(fx, w, strict=True)), Fr(0))
    var = sum((c * (x - mean) ** 2 for x, c in zip(fx, w, strict=True)), Fr(0))
    rm, rv = fx[0], Fr(0)
    for x in fx[1:]:
        d = x - rm
        rm = rm + a * d
        rv = (1 - a) * (rv + a * d * d)
    assert (rm, rv) == (mean, var)
    return "\t".join(["ewm", str(idx), repr(alpha), ",".join(map(repr, xs)), num(mean), num(var)])


def build(*, f32: bool) -> list[str]:
    """All rows of one file."""
    rng = Rng(20261224 + int(f32))
    rows = []
    if f32:
        for i, kind in enumerate(["uniform", "uniform", "skewed", "skewed", "heavy", "heavy"]):
            rows.append(moments_row(i, values(rng, kind, 1000, f32=True)))
        return rows
    sizes = [1, 2, 3, 4, 5, 8, 13, 20, 50, 100, 300, 1000, 2000]
    kinds = ["uniform", "offset", "equal", "skewed", "heavy"]
    for i in range(60):
        n = 1 if i == 0 else sizes[i % len(sizes)]
        rows.append(moments_row(i, values(rng, kinds[i % len(kinds)], n, f32=False)))
    for i in range(8):
        n = [2, 3, 5, 10, 50, 200, 500, 1000][i]
        xs = values(rng, "uniform", n, f32=False)
        ws = [rng.uniform(0.25, 4) for _ in range(n)]
        rows.append(weighted_row(i, xs, ws))
        ys = [2 * x + rng.uniform(-1, 1) for x in xs]
        rows.append(cov_row(i, xs, ys))
    for i, alpha in enumerate([0.5, 0.25, 0.1, 1.0, 0.0625]):
        rows.append(ewm_row(i, alpha, values(rng, "uniform", [1, 2, 7, 50, 300][i], f32=False)))
    return rows


def main() -> None:
    """Write both files."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    for name, f32 in (("streaming.tsv", False), ("streaming_f32.tsv", True)):
        head = f"# generator: tools/oracle/gen_streaming.py exact fractions, {date}\n"
        (ROOT / "tests/data" / name).write_text(head + "\n".join(build(f32=f32)) + "\n")


if __name__ == "__main__":
    main()
