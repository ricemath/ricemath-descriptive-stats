"""Generate weighted inverted-CDF quantile rows from exact binary-input fractions."""

import argparse
import math
import pathlib
import platform
from fractions import Fraction as Fr
from importlib.metadata import version

import numpy as np

ROOT = pathlib.Path(__file__).resolve().parents[2]
FUNCTIONS = ("weighted_quantile", "weighted_quantile_sorted", "weighted_median")


def cases(bits: int) -> list[tuple[list[float], list[float], float]]:
    """Cover jumps, endpoints, zero weights, real weights, ties and invalid inputs."""
    maximum = float(np.finfo(np.float32 if bits == 32 else np.float64).max)
    return [
        *[([4, 1, 3, 2], [1, 2, 3, 4], p) for p in (0, 0.25, 0.5, 1, 0.1)],
        ([1, 2, 3, 4], [0, 2, 3, 0], 0), ([1, 2, 3, 4], [0, 2, 3, 0], 1),
        ([8, 1, 4], [0, 0, 2], 0.5), ([1, 4, 8], [0.1, 0.3, 0.7], 0.5),
        ([3, 1, 3, 1], [2, 1, 1, 2], 0.5), ([0.0, -0.0], [1, 1], 0),
        *[([1, 2, 3], [1, 2, 7], p) for p in (0.1, 0.3)],
        ([7], [2], 1), ([], [], 0.5), ([math.nan], [-1], 0.5),
        ([math.inf], [1], 0.5), ([1, 2], [1], 0.5), ([1, 2], [-1, 2], 0.5),
        ([1, 2], [math.nan, 1], 0.5), ([1, 2], [math.inf, 1], 0.5),
        ([1, 2], [0, 0], 0.5), ([1, 2], [maximum, maximum], 0.5),
        *[([1, 2], [1, 1], p) for p in (-0.1, 1.1, math.nan, math.inf)],
    ]


def row(inputs: tuple[list[float], list[float], float], function: str, bits: int) -> str | None:
    """Build route O with fractions and route X by calling NumPy only for values."""
    cast = np.float32 if bits == 32 else float
    data, weights, probability = inputs
    x, w = [[float(cast(v)) for v in values] for values in (data, weights)]
    p = 0.5 if function == "weighted_median" else float(cast(probability))
    def key(pair: tuple[float, float]) -> tuple[float, float]:
        return pair[0], math.copysign(1, pair[0])

    if function == "weighted_quantile_sorted" and len(x) == len(w) and x:
        x, w = map(list, zip(*sorted(zip(x, w, strict=True), key=key), strict=True))
    error, oracle, scale, coarse = "-", "-", "-", "-"
    total = sum((Fr(v) for v in w if math.isfinite(v)), Fr(0))
    maximum = float(np.finfo(np.float32 if bits == 32 else np.float64).max)
    if not x or not all(math.isfinite(v) for v in x):
        error = "InvalidInput:data"
    elif (len(x) != len(w) or any(not math.isfinite(v) or v < 0 for v in w)
          or not 0 < total <= Fr(maximum)):
        error = "InvalidInput:weights"
    elif not math.isfinite(p) or not 0 <= p <= 1:
        error = "InvalidInput:p"
    else:
        target, cumulative = Fr(p) * total, Fr(0)
        pairs = sorted(zip(x, w, strict=True), key=key)
        real = any(not v.is_integer() for v in w)
        for value, weight in pairs:
            cumulative += Fr(weight)
            if real and abs(cumulative - target) <= total / 2**30:
                return None
            if weight > 0 and cumulative >= target:
                oracle = repr(value)
                break
        bound = max(map(abs, x))
        scale = repr(bound)
        external = float(np.quantile(x, p, method="inverted_cdf", weights=w))
        if abs(external - float(oracle)) <= 1e-6 * bound:
            coarse = repr(external)
    values = [",".join(map(repr, v)) or "-" for v in (x, w)]
    return "\t".join([function, *values, repr(p), error, oracle, scale, "16", coarse])


def main() -> None:
    """Write both float tables with versions, date, scale and route definitions."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    for bits in (64, 32):
        header = (
            "# gen_weighted_quantile.py v1; "
            f"Python {platform.python_version()}; mpmath {version('mpmath')}; "
            f"numpy {np.__version__}; scipy {version('scipy')}; date {args.date}\n"
            f"# f{bits}: |y-o| <= k eps scale; eps = 2^-{23 if bits == 32 else 52}; "
            "scale = max |x|; k = 16.\n"
            "# O: exact fractions of binary inputs; real-weight rows skip boundaries within "
            "2^-30 W; X: numpy.quantile inverted_cdf, weights=w; '-' beyond 1e-6 scale.\n"
            "# function\tdata\tweights\tp\terror\to\tscale\tk\tx\n"
        )
        rows = [line for f in FUNCTIONS for inputs in cases(bits)
                if (line := row(inputs, f, bits)) is not None]
        suffix = "_f32" if bits == 32 else ""
        (ROOT / "tests" / "data" / f"weighted_quantile{suffix}.tsv").write_text(
            header + "\n".join(rows) + "\n", encoding="utf-8",
        )


if __name__ == "__main__":
    main()
