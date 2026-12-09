"""Gate check: python/pyproject.toml states the version of the root Cargo.toml.

Standard library only.
Run: python3 -I tools/check_versions.py [--self-test | ROOT].
"""

import sys
import tomllib
from pathlib import Path


def mismatch(cargo: str, pyproject: str) -> str:
    """Return why the two manifest texts disagree, or an empty string when they agree."""
    crate = tomllib.loads(cargo)["package"]["version"]
    python = tomllib.loads(pyproject)["project"]["version"]
    if crate == python:
        return ""
    return f"python/pyproject.toml has {python}, the root Cargo.toml has {crate}"


def fail(detail: str) -> None:
    """Stop the gate with a message that names the version problem."""
    message = f"gate: ERROR: version: {detail}"
    raise SystemExit(message)


def main() -> None:
    """Run the self-test with --self-test, else compare the manifests under ROOT."""
    arguments = sys.argv[1:]
    if arguments == ["--self-test"]:
        cargo = '[package]\nversion = "1.2.3"\n'
        if mismatch(cargo, '[project]\nversion = "1.2.3"\n'):
            fail("self-test: equal versions were flagged")
        if not mismatch(cargo, '[project]\nversion = "1.2.4"\n'):
            fail("self-test: different versions were not found")
        print("version check self-test: ok")
        return
    root = Path(arguments[0] if arguments else ".")
    detail = mismatch(
        (root / "Cargo.toml").read_text(encoding="utf-8"),
        (root / "python" / "pyproject.toml").read_text(encoding="utf-8"),
    )
    if detail:
        fail(detail)
    print("version: ok")


if __name__ == "__main__":
    main()
