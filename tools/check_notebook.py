#!/usr/bin/env python3
"""Run the stored notebook in plain Python and compare each stored output.

Numbers agree to a relative 1e-12; other text must be equal. The guide values
(docs/guide/mean-variance-and-moments.md and median-absolute-deviation-sn-qn.md,
pearson-spearman-kendall-correlations.md, the asserts of their Rust examples) are checked too.
Jupyter is not needed. Run with PYTHONPATH=python and RICEMATH_STATS_LIB set.

Usage: python3 tools/check_notebook.py [PATH]
"""

import importlib
import json
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

gen_notebook = importlib.import_module("gen_notebook")

ROOT = gen_notebook.ROOT
TOLERANCE = 1e-12
NUMBER = re.compile(r"[-+]?(?:\d+\.?\d*|\.\d+)(?:[eE][-+]?\d+)?")
# Values the guide pages state (the Rust examples assert the same numbers), by name in the notebook.
GUIDE = {
    "average": 5.0,
    "population": 4.0,
    "sample_variance": 32.0 / 7.0,
    "raw_mad": 1.0,
    "rho": 1.0,
    "tau": 1.0,
}


def close(stored, fresh):
    """Return True when two numbers agree to the relative tolerance."""
    return stored == fresh or abs(stored - fresh) <= TOLERANCE * max(abs(stored), abs(fresh))


def same_text(stored, fresh):
    """Return None when the texts agree, else the reason they differ."""
    if stored == fresh:
        return None
    if NUMBER.sub("#", stored) != NUMBER.sub("#", fresh):
        return "text differs"
    pairs = zip(NUMBER.findall(stored), NUMBER.findall(fresh))
    for left, right in pairs:
        if not close(float(left), float(right)):
            return f"number {left} is not {right}"
    return None


def stored_text(cell):
    """Return the output text stored in a code cell, as a stream and results joined."""
    parts = []
    for output in cell.get("outputs", []):
        if output["output_type"] == "stream":
            parts.append("".join(output["text"]))
        else:
            parts.append("".join(output["data"]["text/plain"]) + "\n")
    return "".join(parts)


def main(argv):
    path = Path(argv[0]) if argv else gen_notebook.TARGET
    cells = json.loads(path.read_text(encoding="utf-8"))["cells"]
    sources = [(i, "".join(cell["source"])) for i, cell in enumerate(cells) if cell["cell_type"] == "code"]
    try:
        outputs, namespace = gen_notebook.execute(sources)
    except Exception as error:  # report the failing cell and stop
        print(f"notebook check: a cell raised {type(error).__name__}: {error}", file=sys.stderr)
        return 1
    failures = []
    for index, cell in enumerate(cells):
        if cell["cell_type"] != "code":
            continue
        printed, result = outputs[index]
        fresh = printed + ("" if result is None else result + "\n")
        reason = same_text(stored_text(cell), fresh)
        if reason is not None:
            failures.append(f"cell {index + 1} differs from its stored output: {reason}")
    for name, expected in GUIDE.items():
        value = namespace.get(name)
        if value is None or not close(float(value), expected):
            failures.append(f"guide value {name} is {value}, expected {expected}")
    for line in failures:
        print(f"notebook check: {line}", file=sys.stderr)
    if failures:
        return 1
    print(f"notebook check: {len(sources)} code cells agree; {len(GUIDE)} guide values agree")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
