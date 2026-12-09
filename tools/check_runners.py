"""Gate check: no workflow under .github/workflows/ names a retired macOS runner (standard library only).

macos-13 and macos-14 are retired by GitHub. Use macos-15-intel (x86_64) and macos-15 (arm64).
Run: python3 -I tools/check_runners.py [--self-test].
"""

import re
import sys
from pathlib import Path

WORKFLOWS = Path(".github/workflows")
RETIRED = re.compile(r"macos-1[34](?![0-9])")


def retired_lines(text: str) -> list[str]:
    """Return the lines of a workflow text that name a retired macOS runner."""
    return [line for line in text.splitlines() if RETIRED.search(line)]


def main() -> None:
    """Run the self-test with --self-test, else fail when a workflow names macos-13 or macos-14."""
    if "--self-test" in sys.argv[1:]:
        # Self-test: retired names must be flagged, current names must pass.
        checks = [
            (retired_lines("          - os: macos-13\n"), ["          - os: macos-13"], "macos-13 not found"),
            (retired_lines("          - os: macos-14\n"), ["          - os: macos-14"], "macos-14 not found"),
            (retired_lines("          - os: macos-15-intel\n          - os: macos-15\n"), [], "current runner names were flagged"),
            (retired_lines("          - os: macos-latest\n"), [], "macos-latest was flagged"),
        ]
        for got, want, message in checks:
            if got != want:
                raise SystemExit(f"gate: ERROR: retired runner: self-test: {message}")
        print("runner check self-test: ok")
        return
    for path in sorted(WORKFLOWS.glob("*.yml")):
        for line in retired_lines(path.read_text(encoding="utf-8")):
            raise SystemExit(f"gate: ERROR: retired runner: {path} names a retired macOS runner: {line.strip()}")
    print("retired runners: ok")


if __name__ == "__main__":
    main()
