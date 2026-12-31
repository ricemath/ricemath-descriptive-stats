#!/usr/bin/env bash
set -euo pipefail

python3 - <<'PY'
import pathlib, re, sys

ROOT = pathlib.Path(".")
PAT = re.compile(r"\b(not on|not yet on|not in)\b.*\b(NuGet|Maven Central|npm|CPAN|PyPI|crates\.io)\b", re.I)

pages = [ROOT / "README.md", *sorted(ROOT.glob("docs/*.md")), *sorted(ROOT.glob("*/README.md"))]
if (ROOT / "wasm/js/README.md").exists():
    pages.append(ROOT / "wasm/js/README.md")

bad = []
for p in pages:
    if not p.exists():
        continue
    for i, line in enumerate(p.read_text(encoding="utf-8").splitlines(), 1):
        # Platform availability tables (e.g. python/README.md) stay as they are.
        if line.lstrip().startswith("|"):
            continue
        if PAT.search(line):
            bad.append(f"{p}:{i}: {line.strip()}")

if bad:
    print("ERROR: user pages claim a package is absent from a registry:", file=sys.stderr)
    for b in bad:
        print(f"  {b}", file=sys.stderr)
    sys.exit(1)
print("OK: no user page claims a package is absent from a registry")
PY
