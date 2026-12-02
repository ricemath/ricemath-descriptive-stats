"""Generate two-sample Hodges-Lehmann shift fixtures from binary inputs."""

import argparse
import math
import pathlib
import platform
from fractions import Fraction
from importlib.metadata import version

import numpy as np

ROOT = pathlib.Path(__file__).resolve().parents[2]


def make_row(x: list[float], y: list[float], scratch: int, bits: int) -> str:
    """Build exact route O and coarse NumPy route X values."""
    cast = np.float32 if bits == 32 else float
    a = [float(cast(v)) for v in x]
    b = [float(cast(v)) for v in y]
    err, oracle, coarse = "-", "-", "-"
    if not a or not all(map(math.isfinite, a)):
        err = "InvalidInput:x"
    elif not b or not all(map(math.isfinite, b)):
        err = "InvalidInput:y"
    elif scratch < len(a) * len(b):
        err = "InvalidInput:scratch"
    else:
        diffs = [Fraction(u) - Fraction(v) for u in a for v in b]
        limit = Fraction(float(np.finfo("float32" if bits == 32 else "float64").max))
        if any(abs(v) > limit for v in diffs):
            err = "NoValue"
            diffs = []
        if not diffs:
            scale = max(map(abs, a + b))
            return "\t".join((
                "hodges_lehmann_shift", ",".join(map(repr, a)), ",".join(map(repr, b)),
                str(scratch), err, "-", repr(scale), "16", "-"))
        vals = sorted(diffs)
        middle = len(vals) // 2
        exact = vals[middle] if len(vals) % 2 else (vals[middle - 1] + vals[middle]) / 2
        oracle = repr(float(exact))
        external = float(np.median(np.subtract.outer(a, b)))
        scale = max(map(abs, a + b))
        if abs(external - float(oracle)) <= 1e-6 * scale:
            coarse = repr(external)
    scale = max((abs(v) for v in a + b if math.isfinite(v)), default=0.0)
    return "\t".join((
        "hodges_lehmann_shift", ",".join(map(repr, a)) or "-", ",".join(map(repr, b)) or "-",
        str(scratch), err, oracle, repr(scale), "16", coarse))


def main() -> None:
    """Write both type fixtures with provenance and accuracy rules."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    maximum = float(np.finfo(np.float64).max)
    cases = [([1], [0]), ([1, 2], [0]), ([1, 3], [0, 2]), ([3, 1], [2, 0]),
             ([1, 2, 3], [0, 1]), ([1, 2, 3, 4], [0, 2]), ([2, 2], [1, 1]),
             ([-0.0, 0.0], [0.0]), ([100000000, 100000001], [99999999, 100000000]),
             ([1, 2, 3, 4, 5], [0, 1, 2]), ([1, 2], [0, 1, 2, 3]),
             ([maximum], [-maximum]), ([math.nan], [0]), ([0], [math.nan]),
             ([1], [0])]
    for bits in (64, 32):
        rows = []
        for index, (x, y) in enumerate(cases):
            scratch = 0 if index == len(cases) - 1 else len(x) * len(y)
            if index == len(cases) - 1:
                scratch = max(0, scratch - 1)
            rows.append(make_row(x, y, scratch, bits))
        head = (f"# gen_hl_shift.py v1; Python {platform.python_version()}; "
                f"mpmath {version('mpmath')}; "
                f"numpy {np.__version__}; scipy {version('scipy')}; date {args.date}\n"
                f"# f{bits}: |y-o| <= k eps scale; eps = 2^-{23 if bits == 32 else 52}; "
                "scale = max |v| over x and y; k = 16.\n"
                "# O: exact fractions of binary inputs; "
                "X: numpy.median(numpy.subtract.outer(x, y)); "
                "'-' beyond 1e-6 scale.\n# function\tx\ty\tscratch\terror\to\tscale\tk\txref\n")
        suffix = "_f32" if bits == 32 else ""
        (ROOT / "tests" / "data" / f"hl_shift{suffix}.tsv").write_text(
            head + "\n".join(rows) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
