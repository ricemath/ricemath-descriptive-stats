"""Given the C library, verify Python signatures, core bits, and per-call errors."""

import ast
import ctypes as ct
import inspect
import math
import os
import struct
import subprocess
import sys
from dataclasses import astuple
from pathlib import Path

import pytest
import ricemath_stats as stats
from ricemath_stats import _functions, _native
from ricemath_stats._errors import check

ROOT = Path(__file__).resolve().parents[2]
ROWS = Path(os.environ["RICEMATH_STATS_RESULTS"]).read_text().splitlines()[:-1]
NAMES = stats.__all__[::2]


def _decode(number: int, text: str) -> dict:
    raw = [bytes.fromhex(v) for v in text.split(",")] if text != "-" else []
    values = [struct.unpack(">d", v)[0] for v in raw]
    names = list(inspect.signature(getattr(stats, NAMES[number])).parameters)
    options = [
        n for n in names if n in ["alternative", "bias", "method", "continuity", "confidence"]
    ]
    tail = values[-len(options) :] if options else []
    data = values[: -len(options)] if options else values
    args = dict(zip(options, tail, strict=True))
    if 6 <= number <= 8:
        counts = [int.from_bytes(v, "big") for v in raw[:4]]
        args["table"] = [counts[:2], counts[2:]]
    elif number <= 5 or number == 9 or number >= 14:
        n = int(data[0])
        first, second = ("data", "weights") if number >= 14 else ("x", "y")
        args.update({first: data[1 : n + 1], second: data[n + 1 :]})
    else:
        args["data"] = data
    for name in options:
        if name != "confidence":
            args[name] = int(args[name])
    if "scratch" in names:
        args["scratch"] = [0.0] * (3 * len(args["x"]) + len(args["x"]) * len(args["y"]))
    return args


@pytest.mark.parametrize("number", range(18))
@pytest.mark.parametrize("precision", ["f64", "f32"])
def test_core_bits(number: int, precision: str) -> None:
    """Given Rust replay hex, when called in either precision, then every result matches."""
    successes = set()
    for line in ROWS:
        _, ty, index, _, arguments, expected, status, _ = line.split("\t")
        if ty != precision or int(index) != number:
            continue
        function = getattr(stats, NAMES[number] + ("_f32" if ty == "f32" else ""))
        if int(status):
            continue
        result = function(**_decode(number, arguments))
        values = (result,) if isinstance(result, float) else astuple(result)
        # Hex comes from one Rust core run; f32 bits are compared via struct.pack("<f", v).
        fmt = "<f" if ty == "f32" else ">d"
        wanted = [struct.unpack(">d", bytes.fromhex(h))[0] for h in expected.split(",")]
        actual = [math.nan if math.isnan(v) else v for v in values]
        assert [struct.pack(fmt, v) for v in actual] == [struct.pack(fmt, v) for v in wanted]
        successes.add(arguments)
    assert len(successes) >= 2


@pytest.mark.parametrize("number", [2, 6, 9, 10])
def test_error_detail(number: int, monkeypatch: pytest.MonkeyPatch) -> None:
    """Given invalid input, when C returns, then the exception copies this call's detail."""
    observed = {}

    def capture(code: int, detail: _native.ErrorDetail) -> None:
        observed.update(status=code, name=detail.field.decode(), reason=detail.reason.decode())
        check(code, detail)

    monkeypatch.setattr(_functions, "check", capture)
    row = next(
        line.split("\t")
        for line in ROWS
        if line.split("\t")[1:3] == ["f64", str(number)] and int(line.split("\t")[6]) & 255 == 1
    )
    with pytest.raises(stats.InvalidInputError) as caught:
        getattr(stats, NAMES[number])(**_decode(number, row[4]))
    error = caught.value
    assert {key: getattr(error, key) for key in observed} == observed
    assert error.position == (error.status >> 8) - 1
    assert error.kind == 1
    assert isinstance(error, ValueError)


def test_interface() -> None:
    """Given the package, when inspected, then stubs, version and immutable results agree."""
    tree = ast.parse((ROOT / "python/ricemath_stats/__init__.pyi").read_text())
    signatures = {
        node.name: [p.arg for p in node.args.args]
        for node in tree.body
        if isinstance(node, ast.FunctionDef)
    }
    for name in stats.__all__:
        assert list(inspect.signature(getattr(stats, name)).parameters) == signatures[name]
    assert f'version = "{stats.__version__}"' in (ROOT / "Cargo.toml").read_text()
    with pytest.raises(stats.NoValueError):
        stats.pearson([1, 1], [2, 3])
    assert ct.sizeof(_native.ErrorDetail) == 208


def test_missing_library(tmp_path: Path) -> None:
    """Given an absent explicit library, when imported, then loading fails with both paths."""
    missing = str(tmp_path / "absent.so")
    result = subprocess.run(
        [sys.executable, "-c", "import ricemath_stats"],
        env={**os.environ, "RICEMATH_STATS_LIB": missing},
        capture_output=True,
        text=True,
        check=False,
        timeout=5,
    )
    assert result.returncode != 0
    assert all(s in result.stderr for s in ("LibraryNotFoundError", missing, "target/release"))
