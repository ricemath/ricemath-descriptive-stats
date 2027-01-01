"""Fresh oracle points for SVERIF (a fixture generator, like tools/oracle/).

Usage: python3 -I tools/sverif/fresh_points.py
Writes tests/sverif/generated/fresh_points.tsv: fresh inputs for each of the 36 public
functions. Reference values and C9 scales come from the oracle modules of tools/oracle/
(route O: gen_fixtures.run, formulas.py and the per-function generators); no value is typed
by hand. A row whose input list occurs in a line of tests/fixtures/ is dropped.

Columns: function, x, y (data slices, '-' none), args (numeric arguments in the order of the
signature, option codes as in tests/common/mod.rs, '-' none), field ('-', an index, statistic,
p_value, lo, hi), oracle, scale, k, upstream (the route X value of gen_fixtures.run: the numpy or
scipy call that PROVENANCE.md names, in float64, repr; '-' where the function has no route X).
"""

import datetime as dt
import importlib
import sys
from collections.abc import Iterator
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
formulas = importlib.import_module("formulas")
mp = importlib.import_module("mpmath")
np = importlib.import_module("numpy")
scipy = importlib.import_module("scipy")
gen = importlib.import_module("gen_fixtures")
hl_shift = importlib.import_module("gen_hl_shift")
wvar = importlib.import_module("gen_weighted_variance")
wquant = importlib.import_module("gen_weighted_quantile")
ctests = importlib.import_module("gen_correlation_tests")
odds = importlib.import_module("gen_odds_ratio")

MODULUS = 2**31 - 1
MULTIPLIER = 48271
SEED = 20261207
SPAN = 100000
HALF = 50
SIZES = (3, 5, 8, 13)
K_OF = {"skewness": 64, "kurtosis": 64, "weighted_variance": 64, "mann_whitney": 64,
        "wilcoxon": 64, "fisher_exact": 64, "pearson": 64}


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


def ints(source: Iterator[int], count: int, low: int, high: int) -> list[float]:
    """Draw count integers from low to high as floats."""
    return [float(low + next(source) % (high - low + 1)) for _ in range(count)]


def joined(values: list[float]) -> str:
    """Join a list as the TSV does ('-' for none)."""
    return ",".join(repr(v) for v in values) or "-"


Row = tuple[str, list[float], list[float], list[float], str, object, object, int, float | None]


def base_rows(fun: str, data: list[list[float]], a: list[float]) -> list[Row]:
    """Rows of one gen_fixtures.run call (the 25 root functions)."""
    res = gen.run(fun, data, a, 53)
    x = data[0] if data else []
    y = data[1] if len(data) > 1 else []
    k = K_OF.get(fun, 16)
    return [(fun, x, y, a, field, o, scale, k, xv)
            for field, (o, _s, scale, xv) in res.fields.items()]


def one_sample(src: Iterator[int], n: int) -> list[Row]:
    """Build the rows of the one-sample root functions at one size."""
    x = draw(src, n)
    rows: list[Row] = []
    for fun in ("sort_values", "median", "mean", "hodges_lehmann", "mad", "mad_normal", "sn",
                "qn"):
        rows += base_rows(fun, [x], [])
    rows += base_rows("rank", [ints(src, n, 1, 4)], [float(n % 5)])
    for kind in range(1, 10):
        p = (next(src) % 999 + 1) / 1000
        rows += base_rows("quantile", [x], [p, float(kind)])
        rows += base_rows("quantile_sorted", [sorted(x)], [p, float(kind)])
        rows += base_rows("iqr", [x], [float(kind)])
    for fun in ("variance", "skewness", "kurtosis"):
        for bias in (0.0, 1.0):
            if not (fun == "kurtosis" and bias and n < 4):
                rows += base_rows(fun, [x], [bias])
    prop = (next(src) % 49 + 1) / 100
    rows += base_rows("trimmed_mean", [x], [prop])
    rows += base_rows("winsorized_mean", [x], [prop])
    rows += base_rows("wilcoxon", [x], [0.0, float(n % 3), 0.0, 0.0])
    rows += base_rows("wilcoxon", [x], [float(n % 3), 0.0, 1.0, 1.0])
    return rows


def two_sample(src: Iterator[int], n: int) -> list[Row]:
    """Build the rows of the two-slice functions at one size."""
    x, y = draw(src, n), draw(src, n)
    w = ints(src, n, 1, 5)
    rows: list[Row] = []
    for fun in ("pearson", "spearman", "kendall_tau_b"):
        rows += base_rows(fun, [x, y], [])
    for fun in ("weighted_mean", "weighted_variance"):
        rows += base_rows(fun, [x, w], [])
    yy = draw(src, n + 2)
    rows += base_rows("mann_whitney", [x, yy], [float(n % 3), 0.0, 0.0])
    rows += base_rows("mann_whitney", [x, yy], [float(n % 3), 1.0, 1.0])
    xs, ys = formulas.exact(x), formulas.exact(y)
    rows.append(("kendall_tau_b_merge", x, y, [], "-", formulas.kendall(xs, ys, "O"), 1, 16, None))
    hl = hl_shift.make_row(x, yy, n * (n + 2), 64).split("\t")
    rows.append(("hodges_lehmann_shift", x, yy, [], "-", hl[5], hl[6], 16, None))
    for form in ("frequency", "reliability"):
        out, scale = wvar.exact(formulas.exact(x), formulas.exact(w), form)
        rows.append((f"weighted_variance_{form}", x, w, [], "-", out, scale, 64, None))
    p = (next(src) % 999 + 1) / 1000
    for fun in wquant.FUNCTIONS:
        c = wquant.row((x, w, p), fun, 64).split("\t")
        args = [] if fun == "weighted_median" else [p]
        rows.append((fun, [float(v) for v in c[1].split(",")],
                     [float(v) for v in c[2].split(",")], args, "-", c[5], c[6], 16, None))
    rows += correlation_tests(x, y, n % 3)
    return rows


def correlation_tests(x: list[float], y: list[float], alt: int) -> list[Row]:
    """pearson_test and spearman_test by the formulas of gen_correlation_tests."""
    rows: list[Row] = []
    name = gen.ALTS[alt]
    size = len(x)
    for fun in ("pearson_test", "spearman_test"):
        rx, ry = ([float(v) for v in formulas.rank_o(formulas.exact(z), "average")]
                  for z in (x, y)) if fun == "spearman_test" else (x, y)
        r, sr = ctests.coefficient(rx, ry)
        sr = abs(r) if fun == "spearman_test" else sr
        p = mp.mpf(ctests.tail(r, len(x), name))
        der = mp.diff(lambda v: ctests.tail(v, size, name), r)
        rows.append((fun, x, y, [float(alt)], "statistic", r, sr, 64, None))
        rows.append((fun, x, y, [float(alt)], "p_value", p, abs(p) + abs(der) * sr, 64, None))
    return rows


def tables(src: Iterator[int], count: int = 6) -> list[Row]:
    """fisher_exact, the conditional odds ratio and its interval at fresh 2x2 tables."""
    rows: list[Row] = []
    for i in range(count):
        cells = [int(v) for v in ints(src, 4, 1, 40)]
        cf = [float(v) for v in cells]
        rows += base_rows("fisher_exact", [], [*cf, float(i % 3)])
        est, scale = odds.reference(tuple(cells))
        rows.append(("fisher_conditional_odds_ratio", [], [], cf, "-", est, scale, 64, None))
        conf = (0.9, 0.95)[i % 2]
        alt = i % 3
        alpha = (1 - mp.mpf(conf)) / (2 if alt == 0 else 1)
        lo = (mp.mpf(0), mp.mpf(1)) if alt == 1 else odds.reference(
            tuple(cells), tail=True, target=alpha)
        hi = (mp.inf, mp.mpf(1)) if alt == 2 else odds.reference(
            tuple(cells), tail=False, target=alpha)
        for field, (v, s) in (("lo", lo), ("hi", hi)):
            rows.append(("fisher_odds_ratio_interval", [], [], [*cf, conf, float(alt)], field,
                         v, s, 64, None))
    return rows


def text(v: object) -> str:
    """17 significant digits of an oracle value or scale."""
    if isinstance(v, str):
        return v
    if isinstance(v, Fraction):
        v = formulas.mpf(v)
    return mp.nstr(mp.mpf(v), 17)


def upstream(v: float | None) -> str:
    """Return the upstream column: the route X value, or '-' when there is none."""
    return "-" if v is None else repr(v)


def main() -> None:
    """Write the fresh points file."""
    gen.make_consts()
    src = stream(SEED)
    rows: list[Row] = []
    for n in SIZES:
        rows += one_sample(src, n)
        rows += two_sample(src, n)
    rows += tables(src)
    rows += [(name, [], [], [], "-", o, o, 1, None) for name, (o, _s) in gen.CONSTS.items()]
    # Keep the original stream and its rows intact. Six more independent samples
    # give every slice function ten inputs; four more tables complete the Fisher set.
    extra = stream(SEED + 1)
    for n in (3, 5, 8, 13, 5, 8):
        rows += one_sample(extra, n)
        rows += two_sample(extra, n)
    rows += tables(extra, 4)
    known = fixture_lines()
    out = ROOT / "tests/sverif/generated/fresh_points.tsv"
    out.parent.mkdir(parents=True, exist_ok=True)
    today = dt.datetime.now(tz=dt.UTC).date()
    head = (
        f"# generator: tools/sverif/fresh_points.py {today} "
        f"mpmath {mp.__version__} numpy {np.__version__} scipy {scipy.__version__} "
        "upstream route X\n"
    )
    lines = ["function\tx\ty\targs\tfield\toracle\tscale\tk\tupstream"]
    for fn, x, y, a, field, oracle, scale, k, xv in rows:
        xl = joined(x)
        if x and any(xl in line for line in known):
            continue
        lines.append(f"{fn}\t{xl}\t{joined(y)}\t{joined(a)}\t{field}\t{text(oracle)}\t"
                     f"{text(scale)}\t{k}\t{upstream(xv)}")
    out.write_text(head + "\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
