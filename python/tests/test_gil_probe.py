"""The import of the package does not turn the GIL on (the module says gil_used = false)."""

import json
import subprocess
import sys
import sysconfig
from pathlib import Path

from gil_probe import FREE, LOCKED, UNKNOWN, compare


def test_probe_in_fresh_process() -> None:
    """Given a fresh process, when the probe imports the package, then the two states are right."""
    probe = Path(__file__).with_name("gil_probe.py")
    out = subprocess.check_output(
        [sys.executable, "-"], input=probe.read_text(encoding="utf-8"), text=True
    )
    seen = json.loads(out)
    build = FREE if sysconfig.get_config_var("Py_GIL_DISABLED") else LOCKED
    assert compare(seen["before"], seen["after"], build) is None, seen
    if build == FREE:
        assert seen == {"before": FREE, "after": FREE}


def test_compare_accepts_equal_pair() -> None:
    """Given two equal states of a Python with a lock, when compared, then there is no fault."""
    assert compare(LOCKED, LOCKED, LOCKED) is None
    assert compare(UNKNOWN, UNKNOWN, LOCKED) is None


def test_compare_finds_a_wrong_pair() -> None:
    """Given a pair that differs, or a free-threaded pair with a lock, then each is a fault."""
    assert compare(FREE, LOCKED, LOCKED) is not None
    assert compare(FREE, LOCKED, FREE) is not None
    assert compare(LOCKED, LOCKED, FREE) is not None
    assert compare(UNKNOWN, UNKNOWN, FREE) is not None
