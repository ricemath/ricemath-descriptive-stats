"""Gate check of workflow action pins (standard library only).

Fails when a workflow pins pypa/gh-action-pypi-publish to the known-bad commit,
or when a `uses: owner/repo@<sha>` line has a sha that is not 40 lowercase hex
characters. No network: the check reads only the workflow files.

Usage: python3 -I tools/check_action_pins.py [--self-test]
"""

import re
import sys
from pathlib import Path
from typing import NoReturn

BAD_PYPI_PIN = "aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
BAD_PYPI_ACTION = "pypa/gh-action-pypi-publish@" + BAD_PYPI_PIN
USES = re.compile(r"^\s*(?:-\s*)?uses:\s*([^\s@#]+)@(\S+)")
SHA = re.compile(r"^[0-9a-f]{40}$")


def fail(message: str) -> NoReturn:
    """Stop the gate with one line naming the fault."""
    msg = f"gate: ERROR: action pins: {message}"
    raise SystemExit(msg)


def scan_text(name: str, text: str) -> list[str]:
    """Return one message per faulty line of workflow file `name`."""
    problems = []
    for number, line in enumerate(text.splitlines(), start=1):
        if BAD_PYPI_ACTION in line:
            problems.append(
                f"{name}:{number}: pins {BAD_PYPI_ACTION}, which does not exist"
            )
            continue
        match = USES.match(line)
        if match and not SHA.match(match.group(2)):
            problems.append(
                f"{name}:{number}: sha is not 40 lowercase hex: {match.group(2)}"
            )
    return problems


def self_test() -> None:
    """Check the bad pin, a short sha and a correct file."""
    bad = f"      - uses: {BAD_PYPI_ACTION} # v1.14.3\n"
    short = "      - uses: actions/checkout@1234abc # v4\n"
    good = (
        "      - uses: pypa/gh-action-pypi-publish"
        "@7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3\n"
    )
    if not scan_text("bad.yml", bad):
        fail("self-test: bad pin not caught")
    if not scan_text("short.yml", short):
        fail("self-test: short sha not caught")
    if scan_text("good.yml", good):
        fail("self-test: correct file rejected")


def main() -> int:
    """Run the self-test, then check every workflow file."""
    if "--self-test" in sys.argv[1:]:
        self_test()
        print("action pins self-test: ok")
    problems = []
    for path in sorted(Path(".github/workflows").glob("*.yml")):
        problems += scan_text(str(path), path.read_text(encoding="utf-8"))
    if problems:
        fail("; ".join(problems))
    return 0


if __name__ == "__main__":
    sys.exit(main())
