"""Checks that each wheel in FOLDER carries the repository's licence files (standard library only).

Each `*.dist-info/licenses/<name>` of a wheel must equal the root file `<name>`. Line ends are
compared in one form, because Windows can change them. Stops (exit 1) on the first wheel
without a file, a differing file, or when the folder holds no wheel.

Usage: python3 -I tools/python/check_wheel_licences.py FOLDER
"""

import sys
import zipfile
from pathlib import Path

LICENCES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")
ROOT = Path(__file__).resolve().parents[2]


def normal(data: bytes) -> bytes:
    """Line ends as LF only."""
    return data.replace(b"\r\n", b"\n")


def check_wheel(wheel_path: Path) -> list[str]:
    """Problems of one wheel; an empty list when it is good."""
    problems = []
    with zipfile.ZipFile(wheel_path) as wheel:
        names = wheel.namelist()
        for name in LICENCES:
            found = [
                n
                for n in names
                if n.rsplit("/", 1)[-1] == name and "/licenses/" in n and ".dist-info/" in n
            ]
            if len(found) != 1:
                shown = found or "missing"
                problems.append(f"{wheel_path.name}: {name} in *.dist-info/licenses/ is {shown}")
                continue
            root_data = (ROOT / name).read_bytes()
            if normal(wheel.read(found[0])) != normal(root_data):
                problems.append(f"{wheel_path.name}: {found[0]} differs from the root {name}")
    return problems


def main(argv: list[str]) -> int:
    """Check every wheel of the folder in argv[1]; return the exit code."""
    if len(argv) != 2:
        print("usage: check_wheel_licences.py FOLDER", file=sys.stderr)
        return 2
    wheels = sorted(Path(argv[1]).glob("*.whl"))
    if not wheels:
        print(f"check_wheel_licences: no .whl file in {argv[1]}", file=sys.stderr)
        return 1
    problems = []
    for wheel in wheels:
        problems.extend(check_wheel(wheel))
    for problem in problems:
        print(f"check_wheel_licences: {problem}", file=sys.stderr)
    if problems:
        return 1
    count = len(wheels)
    print(f"check_wheel_licences: {count} wheel(s) carry LICENSE-MIT, LICENSE-APACHE and NOTICE")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
