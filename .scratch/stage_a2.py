"""Build and run the example programs and store their output."""

import subprocess
import sys
from pathlib import Path

sys.path.insert(0, ".scratch")
import stage_a
from examples import EX

runner = Path(".scratch/runner")
for n in EX:
    (runner / "src" / "bin" / f"{n}.rs").write_text(stage_a.prog(n))
bins = sorted(str(f) for f in (runner / "src" / "bin").glob("*.rs"))
subprocess.run(  # noqa: S603
    ["rustfmt", "--edition", "2024", *bins],  # noqa: S607
    check=True,
)
r = subprocess.run(
    ["cargo", "build", "--offline", "-q"],  # noqa: S607
    cwd=runner,
    capture_output=True,
    text=True,
    check=False,
)
print(r.stderr[-3000:])
for n in EX:
    r = subprocess.run(  # noqa: S603
        [str(runner / "target" / "debug" / n)], capture_output=True, text=True, check=False
    )
    if r.returncode != 0:
        print("FAIL", n, r.stderr)
    Path(f".scratch/out/{n}.txt").write_text(r.stdout)
    print(n, repr(r.stdout))
