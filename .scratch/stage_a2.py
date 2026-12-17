"""Build and run the example programs and store their output."""

import asyncio
import shutil
import sys
from pathlib import Path

sys.path.insert(0, ".scratch")
import stage_a

from examples import EX

RUNNER = Path(".scratch/runner")
BIN_DIR = RUNNER / "src" / "bin"


async def run(*args: str, cwd: Path | None = None) -> tuple[int, str, str]:
    """Run a program and return its exit code, stdout and stderr."""
    proc = await asyncio.create_subprocess_exec(
        *args,
        cwd=cwd,
        stdout=asyncio.subprocess.PIPE,
        stderr=asyncio.subprocess.PIPE,
    )
    out, err = await proc.communicate()
    return proc.returncode or 0, out.decode(), err.decode()


async def main() -> list[tuple[str, str]]:
    """Write the programs, format and build them, and run each one."""
    for n in EX:
        (BIN_DIR / f"{n}.rs").write_text(stage_a.prog(n))
    rustfmt = shutil.which("rustfmt") or "rustfmt"
    cargo = shutil.which("cargo") or "cargo"
    bins = sorted(str(f) for f in BIN_DIR.glob("*.rs"))
    code, _, err = await run(rustfmt, "--edition", "2024", *bins)
    if code != 0:
        raise SystemExit(err)
    _, _, err = await run(cargo, "build", "--offline", "-q", cwd=RUNNER)
    print(err[-3000:])
    results: list[tuple[str, str]] = []
    for n in EX:
        code, out, err = await run(str(RUNNER / "target" / "debug" / n))
        if code != 0:
            print("FAIL", n, err)
        results.append((n, out))
        print(n, repr(out))
    return results


for name, output in asyncio.run(main()):
    Path(f".scratch/out/{name}.txt").write_text(output)
