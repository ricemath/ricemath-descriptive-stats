"""Compare concurrent C calls with serial calls over all Rust replay arguments."""

import struct
from concurrent.futures import ThreadPoolExecutor
from dataclasses import astuple, is_dataclass
from time import monotonic

import pyrmathstats as stats
from test_replay import FUNCTIONS, ReplayRow, decode_arguments, read_rows


def outcome(row: ReplayRow) -> tuple:
    """Capture exact result bits or the exception class, status and argument name."""
    name, arguments = decode_arguments(row)
    try:
        result = getattr(stats, name)(**arguments)
    except stats.StatsError as error:
        return type(error), error.status, error.name
    if is_dataclass(result):
        assert not isinstance(result, type), "a statistical call must return a value"
        values = astuple(result)
    else:
        values = result
    if isinstance(values, float):
        values = (values,)
    return tuple(struct.pack(">d", value) for value in values)


def test_threads_equal_serial_bits() -> None:
    """Given eight threads, when all calls repeat four times, then serial bits agree in 20 s."""
    start = monotonic()
    rows, count = read_rows()
    assert len(rows) == count > 0
    assert {(row.precision, row.number) for row in rows} == {
        (precision, number)
        for precision in ("f32", "f64")
        for number in range(len(FUNCTIONS))
    }
    serial = [outcome(row) for row in rows]
    # The C library has no state; each call makes its own detail struct and
    # ctypes releases the lock (the GIL) during CDLL calls. Buffers are per call.
    with ThreadPoolExecutor(max_workers=8) as pool:
        for actual, expected in zip(
            pool.map(outcome, rows * 4), serial * 4, strict=True
        ):
            assert actual == expected
    assert monotonic() - start < 20, "thread replay exceeded 20 seconds"
