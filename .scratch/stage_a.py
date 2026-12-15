"""Write one Rust example program per entry of examples.EX."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from examples import EX


def prog(name: str) -> str:
    """Return the Rust source of the example program called name."""
    imp, body, fall = EX[name]
    items = sorted([i.strip() for i in imp.split(",")], key=lambda n: (n[0].islower(), n))
    names = items[0] if len(items) == 1 else "{" + ", ".join(items) + "}"
    use = "use ricemath_descriptive_stats::" + names + ";"
    head = "fn main() -> Result<(), ricemath_descriptive_stats::Error> {" if fall else "fn main() {"
    lines = [use, "", head] + ["    " + b for b in body] + (["    Ok(())"] if fall else []) + ["}"]
    return "\n".join(lines) + "\n"


if __name__ == "__main__":
    for n in EX:
        Path(f".scratch/runner/src/bin/{n}.rs").write_text(prog(n))
