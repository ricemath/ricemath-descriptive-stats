"""Given the C library, verify Python signatures, core bits, and per-call errors."""

import ast
import inspect
import math
import os
import struct
import subprocess
import sys
from dataclasses import astuple
from pathlib import Path
from unittest.mock import patch

import pyrmathstats as stats
import pytest
from pyrmathstats import _functions, _native
from pyrmathstats._errors import check

ROOT = Path(__file__).resolve().parents[2]
ROWS = [
    r.split("\t")
    for r in Path(os.environ["RICEMATH_STATS_RESULTS"]).read_text().splitlines()[:-1]
]
NAMES = stats.__all__[::2]


def _decode(number: int, text: str) -> dict:
    raw = [bytes.fromhex(v) for v in text.split(",")] if text != "-" else []
    values = [struct.unpack(">d", v)[0] for v in raw]
    names = list(inspect.signature(getattr(stats, NAMES[number])).parameters)
    opts = [
        n
        for n in names
        if n in {"alternative", "bias", "method", "continuity", "confidence"}
    ]
    tail = values[-len(opts) :] if opts else []
    data = values[: -len(opts)] if opts else values
    args: dict = {
        n: v if n == "confidence" else int(v) for n, v in zip(opts, tail, strict=True)
    }
    if 6 <= number <= 8:
        counts = [int.from_bytes(v, "big") for v in raw[:4]]
        args["table"] = [counts[:2], counts[2:]]
    elif number <= 5 or number == 9 or number >= 14:
        n = int(data[0])
        first, second = ("data", "weights") if number >= 14 else ("x", "y")
        args.update({first: data[1 : n + 1], second: data[n + 1 :]})
    else:
        args["data"] = data
    if "scratch" in names:
        args["scratch"] = [0.0] * (3 * len(data) + len(data) ** 2)
    return args


@pytest.mark.parametrize("number", range(18))
@pytest.mark.parametrize("precision", ["f64", "f32"])
def test_core_bits(number: int, precision: str) -> None:
    """Given Rust replay hex, when called in either precision, then every result matches."""
    successes = set()
    for _, ty, index, _, arguments, expected, status, _ in ROWS:
        if int(status) or ty != precision or int(index) != number:
            continue
        function = getattr(stats, NAMES[number] + ("_f32" if ty == "f32" else ""))
        result = function(**_decode(number, arguments))
        values = (result,) if isinstance(result, float) else astuple(result)
        # Hex comes from one Rust core run; f32 bits are compared via struct.pack("<f", v).
        pack = struct.Struct("<f" if ty == "f32" else ">d").pack
        wanted = [struct.unpack(">d", bytes.fromhex(h))[0] for h in expected.split(",")]
        values = [math.nan if math.isnan(v) else v for v in values]
        assert list(map(pack, values)) == list(map(pack, wanted))
        successes.add(arguments)
    assert len(successes) >= 2


@pytest.mark.parametrize("number", [2, 6, 9, 10])
def test_error_detail(number: int) -> None:
    """Given invalid input, when C returns, then the exception copies this call's detail."""
    row = next(
        r for r in ROWS if r[1:3] == ["f64", str(number)] and int(r[6]) & 255 == 1
    )
    with (
        patch.object(_functions, "check", wraps=check) as native,
        pytest.raises(stats.InvalidInputError) as caught,
    ):
        getattr(stats, NAMES[number])(**_decode(number, row[4]))
    code, detail = native.call_args.args
    error = caught.value
    assert (error.status, error.position) == (code, (code >> 8) - 1)
    assert (error.name, error.reason) == (detail.field.decode(), detail.reason.decode())
    assert isinstance(error, ValueError)


def test_interface() -> None:
    """Given the package, when inspected, then stubs and version agree."""
    nodes = ast.parse((ROOT / "python/pyrmathstats/__init__.pyi").read_text()).body
    sigs = {
        n.name: [p.arg for p in n.args.args]
        for n in nodes
        if isinstance(n, ast.FunctionDef)
    }
    for option in (_functions.Alternative, _functions.Bias, _functions.Method):
        assert [int(v) for v in option] == list(range(len(option)))
    for name in stats.__all__:
        if name not in _functions.FUNCTIONS:
            continue  # the analysis functions are checked in test_missing_functions.py
        function = getattr(stats, name)
        assert getattr(stats, function.__name__).__doc__
        assert list(function.__annotations__)[:-1] == list(
            function.__signature__.parameters
        )
        assert list(inspect.signature(function).parameters) == sigs[name]
    for name, (result, params) in _native.PROTOTYPES.items():
        function = getattr(_native.LIB, name)
        assert (function.restype, function.argtypes) == (
            result,
            [kind for _, kind in params],
        )
    assert f'version = "{stats.__version__}"' in (ROOT / "Cargo.toml").read_text()


def test_missing_library(tmp_path: Path) -> None:
    """Given an absent explicit library, when imported, then loading fails with both paths."""
    path = str(tmp_path / "absent.so")
    with pytest.raises(subprocess.CalledProcessError) as caught:
        subprocess.check_output(
            [sys.executable, "-c", "import pyrmathstats"],
            env=os.environ | {"RICEMATH_STATS_LIB": path},
            stderr=subprocess.STDOUT,
            text=True,
            timeout=5,
        )
    assert all(
        s in caught.value.stdout
        for s in ("LibraryNotFoundError", path, "target/release")
    )
