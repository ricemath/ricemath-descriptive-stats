"""Write tests/fixtures/buffers.tsv: the buffer length rows. Run from the repository root.

    python3 -I tools/oracle/gen_buffers.py --date YYYY-MM-DD

Run it after tools/oracle/gen_fixtures.py (that generator rewrites the MANIFEST). This
generator needs the standard library only. It reads the sample lengths of
tests/fixtures/samples.tsv, writes one row per buffer length (the length that the spec
needs, one less, and zero), and adds the sha256 of buffers.tsv and of this file to
tests/fixtures/MANIFEST. The needed lengths are the rules of the stub docs of src/ (no code
of the crate is called):

    mad, mad_normal: scratch n               sn: scratch 2 n
    qn: scratch n (n - 1) / 2                hodges_lehmann: scratch n (n + 1) / 2
    spearman, kendall_tau_b_merge: scratch 3 n
    hodges_lehmann_shift: scratch m n        mann_whitney (asymptotic): scratch m + n
    wilcoxon (asymptotic): scratch n         rank: order n and out n

A row with a shorter buffer expects InvalidInput with the buffer name; a row with the needed
length expects a value (error `-`).
"""

from __future__ import annotations

import argparse
import hashlib
import operator
from pathlib import Path

VERSION = "1.0"
ROOT = Path(__file__).resolve().parents[2]
FIX = ROOT / "tests" / "fixtures"
NAME = "buffers.tsv"
SELF = "tools/oracle/gen_buffers.py"
COLUMNS = "function\tx\ty\tbuffer\tlength\terror"

# (function, sample x, sample y or "empty", buffer, rule of the needed length).
CASES = [
    ("mad", "ten", "empty", "scratch", lambda m, _n: m),
    ("mad_normal", "ten", "empty", "scratch", lambda m, _n: m),
    ("sn", "ten", "empty", "scratch", lambda m, _n: 2 * m),
    ("qn", "ten", "empty", "scratch", lambda m, _n: m * (m - 1) // 2),
    ("hodges_lehmann", "ten", "empty", "scratch", lambda m, _n: m * (m + 1) // 2),
    ("spearman", "cor_a.x", "cor_a.y", "scratch", lambda m, _n: 3 * m),
    ("kendall_tau_b_merge", "cor_a.x", "cor_a.y", "scratch", lambda m, _n: 3 * m),
    ("hodges_lehmann_shift", "mw_a.x", "mw_a.y", "scratch", operator.mul),
    ("mann_whitney", "mw_a.x", "mw_a.y", "scratch", operator.add),
    ("wilcoxon", "wx_a", "empty", "scratch", lambda m, _n: m),
    ("rank", "ten", "empty", "order", lambda m, _n: m),
    ("rank", "ten", "empty", "out", lambda m, _n: m),
]


def sample_lengths() -> dict[str, int]:
    """Count the rows of each sample of tests/fixtures/samples.tsv."""
    counts: dict[str, int] = {"empty": 0}
    lines = (FIX / "samples.tsv").read_text(encoding="utf-8").splitlines()
    for line in [t for t in lines if not t.startswith("#")][1:]:
        name = line.split("\t", 1)[0]
        counts[name] = counts.get(name, 0) + 1
    return counts


def rows() -> list[str]:
    """Return the data rows: needed length (value), one less and zero (error)."""
    counts = sample_lengths()
    out = []
    for fun, x, y, buffer, rule in CASES:
        need = rule(counts[x], counts[y])
        assert need > 0, f"{fun}: no buffer needed"
        for length, error in ((need, "-"), (need - 1, f"InvalidInput:{buffer}"),
                              (0, f"InvalidInput:{buffer}")):
            out.append("\t".join([fun, x, y, buffer, str(length), error]))
    return out


def update_manifest(paths: list[tuple[Path, int]]) -> None:
    """Replace the MANIFEST lines of the given files, keep every other line."""
    manifest = FIX / "MANIFEST"
    names = {p.relative_to(ROOT).as_posix() for p, _ in paths}
    keep = [t for t in manifest.read_text(encoding="utf-8").splitlines()
            if t.startswith("#") or t.split(None, 2)[-1] not in names]
    for path, n in paths:
        digest = hashlib.sha256(path.read_bytes()).hexdigest()
        keep.append(f"{digest}  {n}  {path.relative_to(ROOT).as_posix()}")
    manifest.write_text("\n".join(keep) + "\n", encoding="utf-8")


def main() -> None:
    """Write buffers.tsv and its MANIFEST lines."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    args = ap.parse_args()
    data = rows()
    head = [f"# generator: {SELF} {VERSION}; date {args.date}",
            f"# file: buffer length rows (scratch, order, out); {len(data)} rows",
            ("# x, y: samples of samples.tsv (y empty for one slice); length: the buffer "
             "length; the other buffers of the call have their needed length; "
             "mann_whitney and wilcoxon: two-sided, asymptotic, no continuity; "
             "rank: average ties; error: - (a value) or InvalidInput:<buffer>"),
            COLUMNS]
    (FIX / NAME).write_text("\n".join(head + data) + "\n", encoding="utf-8")
    update_manifest([(FIX / NAME, len(data)), (ROOT / SELF, 0)])
    print(f"{NAME}: {len(data)} rows")


if __name__ == "__main__":
    main()
