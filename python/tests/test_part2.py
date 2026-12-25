"""Given the C library, compare part 2 with Rust core replay bits and C errors."""

import inspect
import os
import struct
from dataclasses import astuple
from pathlib import Path
from unittest.mock import patch

import pyrmathstats as stats
import pytest
from pyrmathstats import _functions, _native
from pyrmathstats._errors import check

ROWS = [
    r.split("\t")
    for r in Path(os.environ["RICEMATH_STATS_RESULTS"]).read_text().splitlines()[:-1]
]
NAMES = [n.removeprefix("rm_stats_") for n in list(_native.PROTOTYPES)[36:72:2]]
OPTIONS = {
    20: ("method",),
    21: ("proportion",),
    22: ("proportion",),
    25: ("p", "kind"),
    26: ("p", "kind"),
    27: ("kind",),
    28: ("p",),
    29: ("p",),
    35: ("zero", "alternative", "method", "continuity"),
}


def _decode(number: int, text: str) -> dict[str, float | int | list[float] | list[int]]:
    values = (
        [struct.unpack(">d", bytes.fromhex(v))[0] for v in text.split(",")]
        if text != "-"
        else []
    )
    options = OPTIONS.get(number, ())
    data = values[: -len(options)] if options else values
    tail = values[-len(options) :] if options else []
    args: dict[str, float | int | list[float] | list[int]] = {
        n: v if n in {"p", "proportion"} else int(v)
        for n, v in zip(options, tail, strict=True)
    }
    if number in {24, 28, 29, 30}:
        size = int(data[0])
        first, second = ("x", "y") if number == 24 else ("data", "weights")
        if number == 29:
            first = "sorted"
        args.update({first: data[1 : size + 1], second: data[size + 1 :]})
    else:
        args["sorted" if number == 26 else "data"] = data
    if number == 20:
        args.update(order=[0] * len(data), out=[0.0] * len(data))
    if number in {23, 24, 31, 32, 33, 34, 35}:
        args["scratch"] = [0.0] * (3 * len(data) + len(data) ** 2)
    return args


@pytest.mark.parametrize("number", range(18, 36))
@pytest.mark.parametrize("precision", ["f64", "f32"])
def test_core_bits(number: int, precision: str) -> None:
    """Given Rust hex for two or more inputs, when bound, then all result bits agree."""
    successes = set()
    function = getattr(
        stats, NAMES[number - 18] + ("_f32" if precision == "f32" else "")
    )
    for _, ty, index, _, arguments, expected, status, _ in ROWS:
        if int(status) or ty != precision or int(index) != number:
            continue
        args = _decode(number, arguments)
        before = {k: list(v) for k, v in args.items() if isinstance(v, list)}
        result = function(**args)
        values = (result,) if isinstance(result, float) else result
        if isinstance(result, stats.TestResult):
            values = astuple(result)
        # Hex comes from one Rust core run; f32 bits use struct.pack("<f", v).
        pack = struct.Struct("<f" if ty == "f32" else ">d").pack
        wanted = [struct.unpack(">d", bytes.fromhex(h))[0] for h in expected.split(",")]
        assert list(map(pack, values)) == list(map(pack, wanted))
        assert all(args[k] == v for k, v in before.items())
        successes.add(arguments)
    assert len(successes) >= 2


@pytest.mark.parametrize("number", [19, 21, 25, 31, 35])
@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_error_detail(number: int, suffix: str) -> None:
    """Given an empty sample, when C fails, then the exception preserves this call's detail."""
    function = getattr(stats, NAMES[number - 18] + suffix)
    args = {"data": []}
    args.update(
        {
            19: {},
            21: {"proportion": 0.0},
            25: {"p": 0.0, "kind": 0},
            31: {"scratch": []},
            35: {
                "zero": 0,
                "alternative": 0,
                "method": 0,
                "continuity": 0,
                "scratch": [],
            },
        }[number]
    )
    with (
        patch.object(_functions, "check", wraps=check) as native,
        pytest.raises(stats.InvalidInputError) as caught,
    ):
        function(**args)
    code, detail = native.call_args.args
    error = caught.value
    assert (error.status, error.name, error.reason, error.position) == (
        code,
        detail.field.decode(),
        detail.reason.decode(),
        (code >> 8) - 1,
    )
    assert (code, error.name, error.reason, error.position) == (
        257,
        "data",
        "has too few values",
        0,
    )


def test_buffer_signatures() -> None:
    """Given buffer operations, when inspected, then argument names match the core."""
    for suffix in ("", "_f32"):
        assert list(
            inspect.signature(getattr(stats, "sort_values" + suffix)).parameters
        ) == ["data"]
        assert list(inspect.signature(getattr(stats, "rank" + suffix)).parameters) == [
            "data",
            "method",
            "order",
            "out",
        ]
