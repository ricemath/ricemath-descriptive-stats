"""Fresh oracle points for SVERIF-2 (a fixture generator, like tools/oracle/).

Usage: python3 -I tools/sverif/fresh_points.py [--upstream-src PATH]
Writes tests/sverif/generated/fresh_points.tsv. Reference values come from the
oracle module tools/oracle/formulas.py (route O) only; no value is typed by hand.
"""

import datetime
import importlib
import sys
from collections.abc import Iterator
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
formulas = importlib.import_module("formulas")
mp = importlib.import_module("mpmath")

MODULUS = 2**31 - 1
MULTIPLIER = 48271
SEED = 20261206
SPAN = 100000
HALF = 50


def stream(seed: int) -> Iterator[int]:
    """Yield a deterministic pseudo-random integer sequence (Park-Miller)."""
    state = seed
    while True:
        state = state * MULTIPLIER % MODULUS
        yield state


def fixture_lines() -> set[str]:
    """Return every data line of the fixture files."""
    seen: set[str] = set()
    for name in ("values.tsv", "values_f32.tsv", "samples.tsv"):
        for line in (ROOT / "tests/fixtures" / name).read_text().splitlines():
            if not line.startswith("#"):
                seen.add(line)
    return seen


def draw(source: Iterator[int], count: int) -> list[float]:
    """Draw count floats in the open range -50 to 50."""
    return [next(source) % SPAN / 1000.0 - HALF for _ in range(count)]


def build_rows(source: Iterator[int]) -> list[tuple]:
    """Build one oracle row per function and sample size."""
    rows: list[tuple] = []
    for n in (3, 5, 8, 13, 21):
        x = draw(source, n)
        y = draw(source, n)
        xs = [Fraction(v) for v in x]
        ys = [Fraction(v) for v in y]
        xl = ",".join(repr(v) for v in x)
        yl = ",".join(repr(v) for v in y)
        rows.append(("mean", xl, "-", "-", formulas.moment_o("mean", xs, 0)))
        for ddof in (0, 1):
            rows.append(("variance", xl, "-", str(ddof), formulas.moment_o("variance", xs, ddof)))
        rows.append(("median", xl, "-", "-", formulas.mpf(formulas.median_o(xs))))
        for kind in range(1, 10):
            p = Fraction(next(source) % 999 + 1, 1000)
            value = formulas.mpf(formulas.quantile_o(xs, p, kind))
            rows.append(("quantile", xl, "-", f"{float(p)!r}/{kind}", value))
        rows.extend(
            (
                ("mad", xl, "-", "-", formulas.mpf(formulas.mad_o(xs))),
                ("hodges_lehmann", xl, "-", "-", formulas.mpf(formulas.hodges_lehmann_o(xs))),
            )
        )
        rows.extend(
            (
                ("pearson", xl, yl, "-", formulas.pearson_o(xs, ys)),
                ("spearman", xl, yl, "-", formulas.spearman(xs, ys, "O")),
                ("kendall_tau_b", xl, yl, "-", formulas.kendall(xs, ys, "O")),
            )
        )
    return rows


def main() -> None:
    """Write the fresh points file."""
    upstream = "given" if "--upstream-src" in sys.argv else "none"
    rows = build_rows(stream(SEED))
    known = fixture_lines()
    out = ROOT / "tests/sverif/generated/fresh_points.tsv"
    out.parent.mkdir(parents=True, exist_ok=True)
    today = datetime.datetime.now(tz=datetime.UTC).date()
    head = (
        f"# generator: tools/sverif/fresh_points.py {today} "
        f"mpmath {mp.__version__} upstream {upstream}\n"
    )
    lines = ["function\tx\ty\targ\toracle\tupstream"]
    for fn, xl, yl, arg, oracle in rows:
        if any(xl in k for k in known):
            continue
        lines.append(f"{fn}\t{xl}\t{yl}\t{arg}\t{mp.nstr(oracle, 17)}\t-")
    out.write_text(head + "\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
