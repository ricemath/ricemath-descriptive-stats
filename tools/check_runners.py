"""Gate check: no workflow under .github/workflows/ names a retired macOS runner.

Standard library only. macos-13 and macos-14 are retired by GitHub.
Use macos-15-intel (x86_64) and macos-15 (arm64) instead.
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


def fail(detail: str) -> None:
    """Stop the gate with a message that names the retired runner problem."""
    message = f"gate: ERROR: retired runner: {detail}"
    raise SystemExit(message)


def main() -> None:
    """Run the self-test with --self-test, else fail when a workflow names a retired runner."""
    if "--self-test" in sys.argv[1:]:
        # Self-test: retired names must be flagged, current names must pass.
        checks = [
            (retired_lines("          - os: macos-13\n"),
             ["          - os: macos-13"], "macos-13 not found"),
            (retired_lines("          - os: macos-14\n"),
             ["          - os: macos-14"], "macos-14 not found"),
            (retired_lines("          - os: macos-15-intel\n          - os: macos-15\n"),
             [], "current runner names were flagged"),
            (retired_lines("          - os: macos-latest\n"),
             [], "macos-latest was flagged"),
        ]
        for got, want, message in checks:
            if got != want:
                fail(f"self-test: {message}")
        print("runner check self-test: ok")
        return
    for path in sorted(WORKFLOWS.glob("*.yml")):
        for line in retired_lines(path.read_text(encoding="utf-8")):
            fail(f"{path} names a retired macOS runner: {line.strip()}")
    print("retired runners: ok")


if __name__ == "__main__":
    main()
