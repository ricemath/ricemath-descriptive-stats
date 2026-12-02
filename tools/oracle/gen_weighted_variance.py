"""Generate corrected weighted variance fixtures from exact binary-input fractions."""

import argparse
import math
import pathlib
import platform
from fractions import Fraction as Fr
from importlib.metadata import version

import numpy as np

ROOT = pathlib.Path(__file__).resolve().parents[2]


def exact(x: list[Fr], w: list[Fr], form: str) -> tuple[Fr, Fr] | None:
    """Return the exact value and C9 scale, including data and weight derivatives."""
    total = sum(w, Fr(0))
    v2 = sum((v * v for v in w), Fr(0))
    den = total - 1 if form == "frequency" else total - v2 / total
    if den <= 0:
        return None
    mean = sum((a * b for a, b in zip(x, w, strict=True)), Fr(0)) / total
    delta = [v - mean for v in x]
    ss = sum((b * a * a for a, b in zip(delta, w, strict=True)), Fr(0))
    out = ss / den
    scale = abs(out)
    for xi, wi, di in zip(x, w, delta, strict=True):
        scale += abs(xi * 2 * wi * di / den)
        derivative = Fr(1) if form == "frequency" else 1 - 2 * wi / total + v2 / (total * total)
        scale += abs(wi * (di * di * den - ss * derivative) / (den * den))
    return out, scale


def cases(bits: int) -> list[tuple[list[float], list[float]]]:
    """Cover integers, real weights, zero weights, offsets and denominator boundaries."""
    tiny = 2.0 ** (-20 if bits == 32 else -45)
    return [
        ([1, 3], [1, 1]), ([1.5, 4, 9], [1, 3, 2]),
        ([1, 4, 8], [0.25, 0.5, 1.5]), ([1, 4, 8], [0, 2, 3]),
        ([7, 7, 7], [1, 2, 3]), ([0, 0], [2, 3]),
        ([1e8, 1e8 + 1, 1e8 - 1], [1, 3, 2]),
        ([-3, 0, 8], [0.1, 0.3, 0.7]), ([1, 3], [0.5, 0.5 + tiny]),
        ([1, 3], [0.5, 0.5]), ([1, 3], [0.25, 0.25]),
        ([1, 3], [0, 2]), ([7], [2]), ([7, 7], [0, 1]),
        ([], []), ([math.nan], [-1]), ([1, 2], [1]),
        ([1, 2], [-1, 2]), ([1, 2], [0, 0]),
        ([1, 2], [math.inf, 1]), ([math.inf, 2], [1, 1]),
        ([1, 2], [math.nan, 1]),
    ]


def row(inputs: tuple[list[float], list[float]], form: str, bits: int) -> str:
    """Build one row with independent input validation and coarse NumPy route X."""
    cast = np.float32 if bits == 32 else float
    x, w = [[float(cast(v)) for v in values] for values in inputs]
    error = "-"
    if not x or not all(math.isfinite(v) for v in x):
        error = "InvalidInput:data"
    elif len(x) != len(w) or not all(math.isfinite(v) and v >= 0 for v in w) or sum(w) <= 0:
        error = "InvalidInput:weights"
    result = None if error != "-" else exact([Fr(v) for v in x], [Fr(v) for v in w], form)
    oracle, scale, coarse = "-", "-", "-"
    if error == "-" and result is None:
        error = "NoValue"
    if result is not None:
        out, bound = result
        oracle, scale = repr(float(out)), repr(float(bound))
        if form == "reliability" or all(v.is_integer() for v in w):
            val = float(np.cov(x, ddof=1, aweights=w) if form == "reliability"
                        else np.cov(x, ddof=1, fweights=w))
            if math.isfinite(val) and abs(val - float(out)) <= 1e-6 * float(bound):
                coarse = repr(val)
    slices = [",".join(map(repr, values)) or "-" for values in (x, w)]
    return "\t".join([f"weighted_variance_{form}", *slices, error, oracle, scale, "64", coarse])


def main() -> None:
    """Write both type fixtures with reproducible provenance headers."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    folder = ROOT / "tests" / "data"
    folder.mkdir(exist_ok=True)
    for bits in (64, 32):
        header = (
            "# gen_weighted_variance.py v1; "
            f"Python {platform.python_version()}; mpmath {version('mpmath')}; "
            f"numpy {np.__version__}; scipy {version('scipy')}; date {args.date}\n"
            f"# f{bits}: |y-o| <= k eps scale; eps = 2^-{23 if bits == 32 else 52}; "
            "scale = |o| + sum |v do/dv| over data and weights (exact rational derivatives).\n"
            "# O: fractions of binary inputs; X: numpy.cov ddof=1, aweights reliability, "
            "fweights integer frequency; '-' otherwise or outside 1e-6 scale.\n"
            "# function\tdata\tweights\terror\to\tscale\tk\tx\n"
        )
        rows = [row(values, form, bits) for form in ("frequency", "reliability")
                for values in cases(bits)]
        suffix = "_f32" if bits == 32 else ""
        (folder / f"weighted_variance{suffix}.tsv").write_text(
            header + "\n".join(rows) + "\n", encoding="utf-8",
        )


if __name__ == "__main__":
    main()
