"""Print the signature of each public function in src/*.rs."""

import re
from pathlib import Path

PATTERN = re.compile(
    r"^\s*(?:pub )?(?:const )?fn (\w+)(<[^{;]*?>)?\(([^)]*)\)\s*(->[^{;]*)?[{;]",
    re.MULTILINE | re.DOTALL,
)

for f in sorted(Path("src").glob("*.rs")):
    if "generated" in str(f):
        continue
    t = f.read_text().split("#[cfg(test)]")[0]
    for m in PATTERN.finditer(t):
        print(f, re.sub(r"\s+", " ", m.group(0)).strip()[:240])
