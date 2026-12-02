"""Generate correlation-test routes O and X; never read library source."""

import argparse
import importlib
import importlib.util
import platform
from pathlib import Path
from typing import SupportsFloat

# Oracle packages are runtime-only dependencies, absent from the gate environment.
mp = importlib.import_module("mpmath")
np = importlib.import_module("numpy")
scipy = importlib.import_module("scipy")
stats = importlib.import_module("scipy.stats")

# Isolated Python does not put the generator directory on sys.path.
_spec = importlib.util.spec_from_file_location(
    "formulas", Path(__file__).with_name("formulas.py"))
assert _spec is not None
assert _spec.loader is not None
fm = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(fm)


def coefficient(x: list[float], y: list[float]) -> tuple:
    """Return the 60-digit coefficient and its C9 deviation scale."""
    xx, yy = [list(map(mp.mpf, z)) for z in (x, y)]
    dx, dy = [[v - mp.fsum(z) / len(z) for v in z] for z in (xx, yy)]
    sx, sy = [mp.fsum(v * v for v in z) for z in (dx, dy)]
    r = fm.pearson_o(fm.exact(x), fm.exact(y))
    denominator = mp.sqrt(sx * sy)
    gx = [b / denominator - r * a / sx for a, b in zip(dx, dy, strict=True)]
    gy = [a / denominator - r * b / sy for a, b in zip(dx, dy, strict=True)]
    scale = abs(r) + mp.fsum(abs(v * g) for z, gs in ((xx, gx), (yy, gy))
                             for v, g in zip(z, gs, strict=True))
    return r, scale


def tail(r: SupportsFloat, n: int, alternative: str) -> SupportsFloat:
    """Evaluate the Student-t tail through regularized incomplete beta."""
    value = mp.mpf(r)
    p = mp.betainc(mp.mpf(n - 2) / 2, mp.mpf("0.5"), 0, (1 - value) * (1 + value),
                   regularized=True)
    if alternative == "two-sided":
        return p
    small = (value >= 0) == (alternative == "greater")
    return p / 2 if small else 1 - p / 2


# n=3..40, endpoints, small r, directional tails and rank ties.
CASES = [
    ([0, 1, 2], [0, 1, 2], "two-sided"),
    ([0, 1, 2], [2, 1, 0], "less"),
    ([0, 1, 2], [0, 1, 2], "greater"),
    ([0, 1, 2], [2, 1, 0], "greater"),
    ([0, 1, 2], [0, 1, 2], "less"),
    ([-1, 0, 1], [1, -2, 1], "two-sided"),
    ([-1, 0, 1], [1, -2, 1.0001], "greater"),
    ([-1, 0, 1], [1.0001, -2, 1], "less"),
    ([0, 1, 2, 3], [0, 1, 2, 3.001], "two-sided"),
    ([0, 1, 2, 3], [0, -1, -2, -3.001], "two-sided"),
    ([1, 1, 2, 3, 4], [2, 3, 1, 4, 4], "greater"),
    ([1, 2, 2, 4, 5], [4, 3, 3, 2, 1], "less"),
    (list(range(10)), [(i * 7) % 11 for i in range(10)], "two-sided"),
    (list(range(20)), [(i * 13) % 23 for i in range(20)], "less"),
    (list(range(40)), [(i * 17) % 41 for i in range(40)], "greater"),
    (list(range(40)), [i + (i == 19) - (i == 20) for i in range(40)], "two-sided"),
]

def rows(dtype: type) -> list[str]:
    """Generate values, derivatives and error rows for one binary input type."""
    result = []
    references = [("pearson_test", stats.pearsonr), ("spearman_test", stats.spearmanr)]
    for function, reference in references:
        for raw_x, raw_y, alt in CASES:
            x, y = [list(map(float, np.asarray(z, dtype=dtype))) for z in (raw_x, raw_y)]
            rx, ry = (fm.rank_o(fm.exact(x), "average"),
                      fm.rank_o(fm.exact(y), "average")) if function == "spearman_test" else (x, y)
            r, sr = coefficient(rx, ry)
            sr = abs(r) if function == "spearman_test" else sr
            p = mp.mpf(tail(r, len(x), alt))
            # Endpoints have no rounding uncertainty when the existing coefficient is exact.
            size = len(x)
            derivative = mp.diff(lambda v, n=size, a=alt: tail(v, n, a), r) if abs(r) < 1 else 0
            scale = abs(p) + abs(derivative) * sr
            external = reference(x, y, alternative=alt).pvalue
            fields = [function, alt, ",".join(map(repr, x)), ",".join(map(repr, y)),
                      str(3 * len(x)), "-", mp.nstr(r, 65), mp.nstr(p, 65),
                      mp.nstr(scale, 65), "64", repr(float(external))]
            result.append("\t".join(fields))
        errors = [([], [], "x"), ([1], [1], "x"), ([1, 2], [1, 2], "x"),
                  ([float("nan"), 2, 3], [1, 2, 3], "x"),
                  ([float("inf"), 2, 3], [1, 2, 3], "x"),
                  ([1, 2, 3], [1, 2], "y"), ([1, 2, 3], [1, 2, float("nan")], "y"),
                  ([1, 2, 3], [1, 2, float("inf")], "y"),
                  ([1, 1, 1], [1, 2, 3], "NoValue"), ([1, 2, 3], [1, 1, 1], "NoValue"),
                  ([1, 2], [1], "x")]
        for x, y, error in errors:
            result.append("\t".join([function, "two-sided", ",".join(map(str, x)),
                                     ",".join(map(str, y)), str(3 * len(x)), error] + ["0"] * 5))
        if function == "spearman_test":
            result.append("spearman_test\tless\t1,2,3\t2,1,3\t8\tscratch\t0\t0\t0\t0\t0")
    return result


def main() -> None:
    """Write reproducible TSVs with explicit metadata and bounds."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[2] / "tests" / "data"
    root.mkdir(exist_ok=True)
    header = (f"# gen_correlation_tests.py version 1; date {args.date}; "
              f"Python {platform.python_version()}; "
              f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}\n"
              "# O: mpmath betainc at exact-input r, 60 digits; X: scipy.stats.pearsonr/spearmanr\n"
              "# bound: k eps scale; k=64; scale=abs(p)+abs(dp/dr)*s_r\n"
              "# C9 s_r: abs(r)+sum(abs(v*dr/dv)) for Pearson; abs(rho) for Spearman\n"
              "# exact endpoints: derivative contribution zero; X coarse bound 1e-6 (1+scale)\n"
              "# function alternative x y scratch error r p scale k external\n")
    for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
        (root / f"correlation_tests{suffix}.tsv").write_text(
            header + "\n".join(rows(dtype)) + "\n", encoding="utf-8")


if __name__ == "__main__":
    with mp.workdps(60):
        main()
