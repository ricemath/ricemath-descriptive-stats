#!/usr/bin/env python3
"""Fresh oracle points for SVERIF-2 (a fixture generator, like tools/oracle/).

Usage: python3 -I tools/sverif/fresh_points.py [--upstream-src PATH]
Writes tests/sverif/generated/fresh_points.tsv. Reference values come from the
oracle module tools/oracle/formulas.py (route O) only; no value is typed by hand.
Status: written but not yet run: the session that wrote it could not start
python3 or cargo.
"""
import datetime
import random
import sys
from fractions import Fraction as Fr
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
import formulas as F  # noqa: E402
import mpmath as mp  # noqa: E402

mp.mp.dps = 60


def fixture_lines():
    seen = set()
    for name in ("values.tsv", "values_f32.tsv", "samples.tsv"):
        for line in (ROOT / "tests/fixtures" / name).read_text().splitlines():
            if not line.startswith("#"):
                seen.add(line)
    return seen


def main():
    upstream = "none"
    if "--upstream-src" in sys.argv:
        upstream = "given"
    rng = random.Random(20261206)
    rows = []
    for n in (3, 5, 8, 13, 21):
        x = [rng.uniform(-50, 50) for _ in range(n)]
        y = [rng.uniform(-50, 50) for _ in range(n)]
        xs = [Fr(v) for v in x]
        ys = [Fr(v) for v in y]
        xl = ",".join(repr(v) for v in x)
        yl = ",".join(repr(v) for v in y)
        rows.append(("mean", xl, "-", "-", F.moment_o("mean", xs, 0)))
        rows.append(("variance", xl, "-", "0", F.moment_o("variance", xs, 0)))
        rows.append(("variance", xl, "-", "1", F.moment_o("variance", xs, 1)))
        rows.append(("median", xl, "-", "-", F.mpf(F.median_o(xs))))
        for kind in range(1, 10):
            p = Fr(rng.randint(1, 999), 1000)
            rows.append(("quantile", xl, "-", f"{float(p)!r}/{kind}",
                         F.mpf(F.quantile_o(xs, p, kind))))
        rows.append(("mad", xl, "-", "-", F.mpf(F.mad_o(xs))))
        rows.append(("hodges_lehmann", xl, "-", "-", F.mpf(F.hodges_lehmann_o(xs))))
        rows.append(("pearson", xl, yl, "-", F.pearson_o(xs, ys)))
        rows.append(("spearman", xl, yl, "-", F.spearman(xs, ys, "O")))
        rows.append(("kendall_tau_b", xl, yl, "-", F.kendall(xs, ys, "O")))
    known = fixture_lines()
    out = ROOT / "tests/sverif/generated/fresh_points.tsv"
    out.parent.mkdir(parents=True, exist_ok=True)
    head = (f"# generator: tools/sverif/fresh_points.py {datetime.date.today()} "
            f"mpmath {mp.__version__} upstream {upstream}\n")
    lines = ["function\tx\ty\targ\toracle\tupstream"]
    for fn, xl, yl, arg, o in rows:
        if any(xl in k for k in known):
            continue
        lines.append(f"{fn}\t{xl}\t{yl}\t{arg}\t{mp.nstr(o, 17)}\t-")
    out.write_text(head + "\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
