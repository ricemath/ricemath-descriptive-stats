"""Generate conditional odds ratio references without calling the Rust implementation."""

import argparse
import datetime as dt
import math
import pathlib
import platform
from importlib import import_module
from typing import Any

import numpy as np

mp = import_module("mpmath")
scipy = import_module("scipy")
odds_ratio = import_module("scipy.stats.contingency").odds_ratio
# Optional oracle packages are loaded at runtime; their scalar type is not bundled.
OracleFloat = Any
ROOT = pathlib.Path(__file__).resolve().parents[2]
TABLES = [(8, 2, 1, 5), (1, 9, 11, 3), (3, 3, 3, 3), (0, 2, 3, 4),
          (2, 0, 3, 4), (2, 3, 0, 4), (2, 3, 4, 0), (250, 250, 250, 250),
          (0, 0, 2, 3), (0, 0, 0, 0)]


def reference(
    table: tuple[int, int, int, int], *, tail: bool | None = None, target: OracleFloat | int = 0,
) -> tuple[OracleFloat, OracleFloat]:
    """Solve an exact-weight expectation or inclusive tail at 60 digits."""
    a, b, c, d = table
    r1, r2, c1 = a + b, c + d, a + c
    low, high = max(0, c1 - r2), min(r1, c1)
    if low == high:
        return (mp.nan if tail is None else mp.mpf(0 if tail else mp.inf)), mp.mpf(1)
    if (tail is None and a == low) or (tail is True and a == low):
        return mp.mpf(0), mp.mpf(1)
    if (tail is None and a == high) or (tail is False and a == high):
        return mp.inf, mp.mpf(1)
    counts = list(range(low, high + 1))
    exact = [math.comb(r1, t) * math.comb(r2, c1 - t) for t in counts]
    values = [t if tail is None else int(t >= a if tail else t <= a) for t in counts]
    target = mp.mpf(a if tail is None else target)

    def moments(theta: OracleFloat) -> tuple[OracleFloat, OracleFloat]:
        """Return F and dF/dlog(psi) from independent exact weights."""
        psi = mp.exp(theta)
        power = mp.mpf(1)
        weights = []
        for coefficient in exact:
            weights.append(coefficient * power)
            power *= psi
        normalizer = mp.fsum(weights)
        mean = mp.fsum(w * t for w, t in zip(weights, counts, strict=True)) / normalizer
        value = mp.fsum(w * g for w, g in zip(weights, values, strict=True)) / normalizer
        derivative = mp.fsum(w * g * (t - mean) for w, g, t in
                             zip(weights, values, counts, strict=True)) / normalizer
        return value, derivative

    root = mp.findroot(lambda theta: moments(theta)[0] - target, (-100, 100),
                       solver="bisect", maxsteps=240, tol=mp.mpf("1e-55"))
    result = mp.exp(root)
    condition = 1 + sum(abs(mp.loggamma(n + 1)) for n in
                        (a, b, c, d, r1, r2, c1, b + d, r1 + r2))
    return result, abs(result * condition * target / moments(root)[1])


def encode(
    fields: list[str],
    outputs: list[tuple[OracleFloat, OracleFloat]], xs: list[float],
) -> str:
    """Check scipy values and serialize one reference row."""
    for (value, bound), x in zip(outputs, xs, strict=True):
        assert (mp.isnan(value) and math.isnan(x)) or value == x or (
            mp.isfinite(value) and abs(value - x) <= mp.mpf("1e-6") * bound)
    fields += [mp.nstr(v, 62) for pair in outputs for v in pair]
    if len(outputs) == 1:
        fields += ["nan", "1"]
    fields += [repr(x) for x in xs]
    if len(xs) == 1:
        fields += ["nan"]
    return "\t".join(fields)


def generate(date: dt.date, *, single: bool) -> None:
    """Write both functions, oracle bounds, scipy checks and error cases."""
    rows = []
    for index, cells in enumerate(TABLES):
        table = np.array(cells).reshape(2, 2)
        external = odds_ratio(table, kind="conditional")
        confidence = (0.9, 0.95, 0.99)[index % 3]
        if single:
            confidence = float(np.float32(confidence))
        alternative = ("two-sided", "less", "greater")[index % 3]
        alpha = (1 - mp.mpf(confidence)) / (2 if alternative == "two-sided" else 1)
        estimate, scale = reference(cells)
        interval = external.confidence_interval(confidence_level=confidence,
                                                alternative=alternative)
        bounds = [reference(cells, tail=True, target=alpha),
                  reference(cells, tail=False, target=alpha)]
        if alternative == "less":
            bounds[0] = mp.mpf(0), mp.mpf(1)
        if alternative == "greater":
            bounds[1] = mp.inf, mp.mpf(1)
        for function, outputs in (("fisher_conditional_odds_ratio", [(estimate, scale)]),
                                  ("fisher_odds_ratio_interval", bounds)):
            xs = [external.statistic] if len(outputs) == 1 else list(interval)
            rows.append(encode([function, *map(str, cells), repr(confidence), alternative, "ok"],
                               outputs, xs))
    limit = 1 << (24 if single else 53)
    for function in ("fisher_conditional_odds_ratio", "fisher_odds_ratio_interval"):
        errors = [(limit, 0, 0, 0), ((1 << 64) - 1, 1, 0, 0)]
        rows.extend("\t".join([function, *map(str, cells), "0.95", "less", "table",
                               "nan", "1", "nan", "1", "nan", "nan"]) for cells in errors)
    rows.extend(f"fisher_odds_ratio_interval\t1\t2\t3\t4\t{confidence}\tless\tconfidence"
                "\tnan\t1\tnan\t1\tnan\tnan" for confidence in ("0", "1", "nan"))
    header = (f"# gen_odds_ratio.py v1; date={date}; Python={platform.python_version()}; "
              f"mpmath={mp.__version__}; numpy={np.__version__}; scipy={scipy.__version__}\n"
              "# O: exact integer weights, mpmath findroot at 60 digits; "
              "X: scipy conditional odds_ratio\n"
              "# bound: k=64, eps=type epsilon, scale=|o|(1+sum|ln Gamma|)*|F|/|dF/dln psi|\n"
              "# F is the mean or inclusive tail; nine factorials: a,b,c,d,r1,r2,c1,c2,N\n"
              "# function a b c d confidence alternative error o scale "
              "upper upper_scale x x_upper\n")
    path = ROOT / "tests" / "data" / ("odds_ratio_f32.tsv" if single else "odds_ratio.tsv")
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(header + "\n".join(rows) + "\n", encoding="utf-8")


def main() -> None:
    """Require an explicit generation date for reproducibility."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", type=dt.date.fromisoformat, required=True)
    args = parser.parse_args()
    with mp.workdps(60):
        generate(args.date, single=False)
        generate(args.date, single=True)


if __name__ == "__main__":
    main()
