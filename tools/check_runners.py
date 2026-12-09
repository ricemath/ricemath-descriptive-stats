"""Gate check: no workflow under .github/workflows/ names a retired macOS runner (standard library only).

macos-13 and macos-14 are retired by GitHub. Use macos-15-intel (x86_64) and macos-15 (arm64).
Run: python3 -I tools/check_runners.py [--self-test].
"""

import re
import sys
from pathlib import Path
from typing import NoReturn

WORKFLOWS = Path(".github/workflows")
RETIRED = re.compile(r"macos-1[34](?![0-9])")


def fail(message: str) -> NoReturn:
    """Stop the gate with one line naming the fault."""
    msg = f"gate: ERROR: retired runner: {message}"
    raise SystemExit(msg)


def retired_lines(text: str) -> list[str]:
    """Return the lines of a workflow text that name a retired macOS runner."""
    return [line for line in text.splitlines() if RETIRED.search(line)]


def self_test() -> None:
    """Check the rule on in-memory texts: retired names fail, current names pass."""
    if retired_lines("          - os: macos-13\n") != ["          - os: macos-13"]:
        fail("self-test: macos-13 not found")
    if retired_lines("          - os: macos-14\n") != ["          - os: macos-14"]:
        fail("self-test: macos-14 not found")
    if retired_lines("          - os: macos-15-intel\n          - os: macos-15\n"):
        fail("self-test: current runner names were flagged")
    if retired_lines("          - os: macos-latest\n"):
        fail("self-test: macos-latest was flagged")
    print("runner check self-test: ok")


def main() -> None:
    """Fail when a workflow file names macos-13 or macos-14."""
    if "--self-test" in sys.argv[1:]:
        self_test()
        return
    for path in sorted(WORKFLOWS.glob("*.yml")):
        for line in retired_lines(path.read_text(encoding="utf-8")):
            fail(f"{path} names a retired macOS runner: {line.strip()}")
    print("retired runners: ok")


if __name__ == "__main__":
    main()
