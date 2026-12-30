"""Print the GIL state before and after the import of the package, as JSON, in a fresh process."""

import json
import sys


def state() -> bool | None:
    """Return the GIL state, or None when this Python cannot tell."""
    probe = getattr(sys, "_is_gil_enabled", None)
    return None if probe is None else bool(probe())


def compare(before: bool | None, after: bool | None, free_threaded: bool) -> str | None:
    """Return the fault of a pair of states, or None when the pair is right."""
    if free_threaded and (before is not False or after is not False):
        return f"free-threaded Python: the lock is on ({before}, {after})"
    if before != after:
        return f"the import changed the lock ({before}, {after})"
    return None


def main() -> None:
    """Read the state, import the package, read the state again."""
    before = state()
    import pyrmathstats  # noqa: F401, PLC0415 (the import is the thing under test)

    print(json.dumps({"before": before, "after": state()}))


if __name__ == "__main__":
    main()
