"""Generate Kendall merge fixtures from exact pair counts, with scipy route X."""

import argparse
import math
import pathlib
import platform
from fractions import Fraction as Fr
from importlib import import_module
from importlib.metadata import version

mp = import_module("mpmath")
np = import_module("numpy")
stats = import_module("scipy.stats")

ROOT = pathlib.Path(__file__).resolve().parents[2]


def cases() -> list[tuple[list[float], list[float], bool]]:
    """Cover ties, signed zeros, offsets, merge boundaries, and validation order."""
    pairs = [
        ([1, 2], [3, 4]), ([1, 2], [4, 3]), ([1, 2, 3], [3, 1, 2]),
        ([1, 1, 2, 3], [4, 2, 1, 3]), ([1, 2, 3, 4], [2, 2, 1, 3]),
        ([1, 1, 2, 2, 3], [2, 2, 1, 3, 3]),
        ([-0.0, 0.0, 1, 2], [2, 1, -0.0, 0.0]),
        ([1, 2, 3, 4], [2, 4, 1, 3]),
        ([1e8 + 8 * i for i in range(7)], [1e8 + 8 * i for i in (2, 6, 1, 5, 0, 4, 3)]),
        (list(range(40)), list(range(40))),
        (list(range(40)), list(reversed(range(40)))),
        ([i % 5 for i in range(31)], [(i * 7) % 9 for i in range(31)]),
        ([i % 3 for i in range(17)], [i % 4 for i in range(17)]),
        ([3, 1, 3, 1, 2, 2], [2, 1, 2, 1, 3, 3]),
        ([], []), ([1], [1]), ([math.nan, 2], [1, 2]),
        ([1, 2], [math.nan, 2]), ([1, 2], [1]),
        ([math.inf, 2], [1, 2]), ([1, 2], [1, -math.inf]),
        ([1, 1], [1, 2]), ([1, 2], [1, 1]),
    ]
    return [(*pair, False) for pair in pairs] + [([1, 2], [1, 2], True)]


def row(inputs: tuple[list[float], list[float], bool], bits: int) -> str:
    """Evaluate route O independently using exact binary-input fractions and 60 digits."""
    cast = np.float32 if bits == 32 else float
    x, y = [[float(cast(v)) for v in values] for values in inputs[:2]]
    short = inputs[2]
    error, oracle, scale, coarse = "-", "-", "-", "-"
    if len(x) < 2 or not all(map(math.isfinite, x)):
        error = "InvalidInput:x"
    elif len(y) != len(x) or not all(map(math.isfinite, y)):
        error = "InvalidInput:y"
    elif short:
        error = "InvalidInput:scratch"
    else:
        pairs = [(i, j) for i in range(len(x)) for j in range(i + 1, len(x))]
        xx, yy = [Fr(v) for v in x], [Fr(v) for v in y]
        products = [(xx[i] - xx[j]) * (yy[i] - yy[j]) for i, j in pairs]
        diff = sum((v > 0) - (v < 0) for v in products)
        fx = sum(xx[i] != xx[j] for i, j in pairs)
        fy = sum(yy[i] != yy[j] for i, j in pairs)
        if 0 in (fx, fy):
            error = "NoValue"
        else:
            with mp.workdps(60):
                out = mp.mpf(diff) / mp.sqrt(fx * fy)
                oracle, scale = mp.nstr(out, 62), mp.nstr(abs(out), 62)
            coarse = repr(float(stats.kendalltau(x, y, variant="b").statistic))
    slices = [",".join(map(repr, values)) or "-" for values in (x, y)]
    return "\t".join(["kendall_tau_b_merge", *slices, str(3 * len(x) - int(short)),
                      error, oracle, scale, "16", coarse])


def main() -> None:
    """Write reproducible f64/f32 fixtures with provenance and scale rules."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    for bits in (64, 32):
        header = (
            "# gen_kendall_merge.py v1; "
            f"Python {platform.python_version()}; mpmath {version('mpmath')}; "
            f"numpy {np.__version__}; scipy {version('scipy')}; date {args.date}\n"
            f"# f{bits}: |y-o| <= k eps scale; eps = 2^-{23 if bits == 32 else 52}; "
            "scale = |o|; k = 16 (C9). O: exact fraction pair counts, mpmath 60 digits.\n"
            "# X: scipy.stats.kendalltau(variant='b'), coarse bound 1e-6 scale.\n"
            "# function\tx\ty\tscratch\terror\to\tscale\tk\tx_external\n"
        )
        suffix = "_f32" if bits == 32 else ""
        (ROOT / "tests" / "data" / f"kendall_merge{suffix}.tsv").write_text(
            header + "\n".join(row(values, bits) for values in cases()) + "\n", encoding="utf-8",
        )


if __name__ == "__main__":
    main()
