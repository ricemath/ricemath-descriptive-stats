"""The import of the package does not turn the GIL on (the module says gil_used = false)."""

import json
import subprocess
import sys
import sysconfig
from pathlib import Path

from gil_probe import compare

PROBE = Path(__file__).with_name("gil_probe.py")


def test_probe_in_fresh_process() -> None:
    """Given a fresh process, when the probe imports the package, then the two states are right."""
    out = subprocess.check_output([sys.executable, str(PROBE)], text=True)
    seen = json.loads(out)
    free = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))
    assert compare(seen["before"], seen["after"], free) is None, seen
    if free:
        assert seen == {"before": False, "after": False}


def test_compare_accepts_equal_pair() -> None:
    """Given two equal states of a Python with a lock, when compared, then there is no fault."""
    assert compare(True, True, False) is None
    assert compare(None, None, False) is None


def test_compare_finds_a_wrong_pair() -> None:
    """Given a pair that differs, or a free-threaded pair with a lock, then each is a fault."""
    assert compare(False, True, False) is not None
    assert compare(False, True, True) is not None
    assert compare(True, True, True) is not None
    assert compare(None, None, True) is not None
