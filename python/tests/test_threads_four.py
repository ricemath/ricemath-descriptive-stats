"""Four threads give the same bits as one thread; the GIL state does not change on import."""

import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

from test_replay import read_rows
from test_threads import outcome


def test_four_threads_equal_one_thread() -> None:
    """Given the replay rows, when four threads run them, then each result has the serial bits."""
    rows, count = read_rows()
    assert len(rows) == count > 0
    serial = [outcome(row) for row in rows]
    with ThreadPoolExecutor(max_workers=4) as pool:
        results = list(pool.map(outcome, rows))
    assert results == serial


def test_import_keeps_gil_state() -> None:
    """Given a GIL state before the import, when pyrmathstats loads, then the state is the same."""
    if not hasattr(sys, "_is_gil_enabled"):
        return
    subprocess.check_output(
        [
            sys.executable,
            "-c",
            (
                "import sys\n"
                "before = sys._is_gil_enabled()\n"
                "import pyrmathstats\n"
                "assert sys._is_gil_enabled() == before, 'import changed the GIL state'\n"
            ),
        ]
    )
