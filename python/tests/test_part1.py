"""Given the C library, verify Python signatures, core bits, and per-call errors."""

import ast
import ctypes as ct
import inspect
import math
import os
import struct
import subprocess
import sys
from dataclasses import FrozenInstanceError, astuple
from pathlib import Path

import pytest
import ricemath_stats as stats
from ricemath_stats import _native
from ricemath_stats._errors import check

ROOT = Path(__file__).resolve().parents[2]
ROWS = Path(os.environ["RICEMATH_STATS_RESULTS"]).read_text().splitlines()[:-1]
NAMES = stats.__all__[::2]


def _decode(number: int, text: str) -> dict:
    raw = [bytes.fromhex(v) for v in text.split(",")] if text != "-" else []
    values = [struct.unpack(">d", v)[0] for v in raw]
    names = list(inspect.signature(getattr(stats, NAMES[number])).parameters)
    options = [
        n for n in names if n in ("alternative", "bias", "method", "continuity", "confidence")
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
        _, ty, index, _, arguments, expected, status, field = line.split("\t")
        if ty != precision or int(index) != number:
            continue
        function = getattr(stats, NAMES[number] + ("_f32" if ty == "f32" else ""))
        if int(status):
            with pytest.raises(stats.StatsError) as caught:
                function(**_decode(number, arguments))
            assert (caught.value.status, caught.value.name or "-") == (int(status), field)
            continue
        result = function(**_decode(number, arguments))
        values = (result,) if isinstance(result, float) else astuple(result)
        # Hex comes from one native Rust core run; f32 values use struct.pack("<f", value).
        rounded = (
            [struct.unpack("<f", struct.pack("<f", v))[0] for v in values]
            if ty == "f32"
            else values
        )
        bits = [struct.pack(">d", math.nan if math.isnan(v) else v).hex() for v in rounded]
        assert ",".join(bits) == expected
        successes.add(arguments)
    assert len(successes) >= 2


@pytest.mark.parametrize("name", ["pearson", "fisher_exact", "mann_whitney", "mean"])
def test_error_detail(name: str) -> None:
    """Given bad inputs, when called, then Python preserves C status, texts and position."""
    arguments = {
        "pearson": ([math.nan], [1.0]),
        "fisher_exact": ([[1, 2], [3, 4]], -1),
        "mann_whitney": ([math.nan], [1.0], 0, 1, 0, [0.0] * 4),
        "mean": ([math.nan],),
    }[name]
    params = _native.PROTOTYPES["rm_stats_" + name][1]
    values = dict(zip(inspect.signature(getattr(stats, name)).parameters, arguments, strict=True))
    native = []
    for param, kind in params[:-2]:
        if param.endswith("_len"):
            native.append(len(values[param[:-4]]))
        elif isinstance(values[param], list):
            data = values[param]
            data = [v for row in data for v in row] if param == "table" else data
            native.append((kind._type_ * len(data))(*data))
        else:
            native.append(values[param])
    output, detail = dict(params)["out"]._type_(), _native.ErrorDetail()
    code = getattr(_native.LIB, "rm_stats_" + name)(*native, ct.byref(output), ct.byref(detail))
    with pytest.raises(stats.InvalidInputError) as caught:
        getattr(stats, name)(*arguments)
    error = caught.value
    assert (error.status, error.name, error.reason, error.position) == (
        code,
        detail.field.decode(),
        detail.reason.decode(),
        (code >> 8) - 1,
    )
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
    with pytest.raises(FrozenInstanceError):
        stats.pearson_test([1, 2, 4], [2, 5, 3], 0).statistic = 0
    with pytest.raises(stats.NoValueError):
        stats.pearson([1, 1], [2, 3])
    detail = _native.ErrorDetail(
        set=31, expected=2, found=1, index=3, expected_value=4, found_value=5
    )
    with pytest.raises(stats.InvalidInputError) as caught:
        check(1, detail)
    assert [getattr(caught.value, n) for n, _ in _native.ErrorDetail._fields_[2:7]] == [
        2,
        1,
        3,
        4,
        5,
    ]
    assert caught.value.position is None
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
