"""Print the GIL state before and after the import of the package, as JSON, in a fresh process."""

import importlib
import json
import sys

LOCKED, FREE, UNKNOWN = "locked", "free", "unknown"  # the GIL state; also the kind of Python


def state() -> str:
    """Return `locked` or `free`, or `unknown` when this Python cannot tell."""
    probe = getattr(sys, "_is_gil_enabled", None)
    if probe is None:
        return UNKNOWN
    return LOCKED if probe() else FREE


def compare(before: str, after: str, build: str) -> str | None:
    """Return the fault of a pair of states, or None when the pair is right.

    `build` is `free` for a free-threaded Python and `locked` for a Python with a lock.
    """
    if build == FREE and (before, after) != (FREE, FREE):
        return f"free-threaded Python: the lock is on ({before}, {after})"
    if before != after:
        return f"the import changed the lock ({before}, {after})"
    return None


def main() -> None:
    """Read the state, import the package, read the state again."""
    before = state()
    importlib.import_module("pyrmathstats")  # the import is the thing under test

    print(json.dumps({"before": before, "after": state()}))


if __name__ == "__main__":
    main()
