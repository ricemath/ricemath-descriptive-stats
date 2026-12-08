"""Gate check: no workflow file under .github/workflows/ names a retired macOS runner.

The runners macos-13 and macos-14 are retired by GitHub; a job on them never starts.
Standard library only: python3 -I tools/check_wheels_runners.py [--self-test].
"""

import re
import sys
import tempfile
from pathlib import Path
from typing import NoReturn

WORKFLOWS = Path(".github/workflows")
RETIRED = re.compile(r"macos-1[34](?![0-9A-Za-z-])")


def fail(message: str) -> NoReturn:
    """Stop the gate with one line naming the fault."""
    msg = f"gate: ERROR: wheels runners: {message}"
    raise SystemExit(msg)


def retired_lines(path: Path) -> list[str]:
    """Return the lines of one workflow file that name a retired runner."""
    text = path.read_text(encoding="utf-8")
    return [f"{path}:{number}" for number, line in enumerate(text.splitlines(), 1)
            if RETIRED.search(line)]


def check(folder: Path) -> list[str]:
    """Return every retired runner reference under folder, one entry per line."""
    found: list[str] = []
    for path in sorted(folder.glob("*.yml")):
        found.extend(retired_lines(path))
    return found


def self_test() -> None:
    """Check that retired runners fail and current runners pass, on temporary files."""
    with tempfile.TemporaryDirectory() as directory:
        folder = Path(directory)
        (folder / "good.yml").write_text("os: macos-15-intel\nos: macos-15\n", encoding="utf-8")
        if check(folder):
            fail("self-test: current runners were reported")
        (folder / "bad.yml").write_text("os: macos-13\n", encoding="utf-8")
        if len(check(folder)) != 1:
            fail("self-test: macos-13 was not reported")
        (folder / "bad.yml").write_text("os: macos-14\n", encoding="utf-8")
        if len(check(folder)) != 1:
            fail("self-test: macos-14 was not reported")
    print("wheels runners: self-test ok")


def main() -> None:
    """Run the self-test, then fail on any retired runner in the workflow folder."""
    if "--self-test" in sys.argv[1:]:
        self_test()
    if not WORKFLOWS.is_dir():
        return
    found = check(WORKFLOWS)
    if found:
        fail("retired runner macos-13 or macos-14 named: " + ", ".join(found))
    print("wheels runners: ok")


if __name__ == "__main__":
    main()
