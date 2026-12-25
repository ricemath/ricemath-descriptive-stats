"""Replay the oracle fixtures values.tsv and values_f32.tsv through the Python binding.

The row bound is the rule of tests/common/mod.rs: route O needs ``|y - o| <= k * eps * scale``
and route X, where the row has an ``x``, needs ``|y - x| <= k * eps * scale + |x - o|``. An
error row needs the exception class of _errors.py (and the argument name for InvalidInput).
"""

import ast
import inspect
import math
import re
import struct
import subprocess
import sys
from collections.abc import Callable, Sequence
from dataclasses import astuple, dataclass, is_dataclass
from pathlib import Path

import pyrmathstats as stats
import pytest
from pyrmathstats import _errors

ROOT = Path(__file__).resolve().parents[2]
FIXTURES = ROOT / "tests" / "fixtures"
# The unit of each file: 2^-52 for f64, 2^-23 for f32 (the fixture header gives the rule).
FILES = {"values.tsv": ("", 2.0**-52), "values_f32.tsv": ("_f32", 2.0**-23)}


@dataclass(frozen=True)
class Row:
    """One fixture row with the columns that the replay uses."""

    function: str
    variant: str
    samples: tuple[str, ...]
    field: str
    args: tuple[float, ...]
    error: str
    o: float
    scale: float
    k: float
    x: float | None


def number(text: str) -> float:
    """Read a number column; a text that is not a number gives NaN, which fails every bound."""
    try:
        return float(text)
    except ValueError:
        return math.nan


def read_samples() -> dict[str, list[float]]:
    """Read the samples of samples.tsv by name, in the order of their index."""
    samples: dict[str, list[float]] = {}
    lines = [
        line for line in (FIXTURES / "samples.tsv").read_text().splitlines() if line
    ]
    for line in [line for line in lines if not line.startswith("#")][1:]:
        name, _, value = line.split("\t")
        samples.setdefault(name, []).append(number(value))
    return samples


def read_rows(name: str) -> list[Row]:
    """Read every row of one values file and check the row count of its header."""
    lines = (FIXTURES / name).read_text().splitlines()
    declared = next(line for line in lines if line.startswith("# file:"))
    body = [line for line in lines if line and not line.startswith("#")]
    assert len(body[0].split("\t")) == 13, f"{name}: column line"
    rows = []
    for line in body[1:]:
        f = line.split("\t")
        assert len(f) == 13, f"{name}: bad row {line!r}"
        names, _, field = f[1].partition("/")
        rows.append(
            Row(
                function=f[0],
                variant=f[1],
                samples=tuple(s for s in names.split("+") if s != "-"),
                field=field or "-",
                args=tuple(number(a) for a in f[2:7] if a != "-"),
                error=f[7],
                o=number(f[8]),
                scale=number(f[10]),
                k=number(f[11]),
                x=None if f[12] == "-" else number(f[12]),
            )
        )
    assert declared.endswith(f"; {len(rows)} rows"), (
        f"{name}: {declared} != {len(rows)} rows"
    )
    return rows


def to_f32(value: float) -> float:
    """Round a binary64 value to the nearest binary32 value (Rust `T::from_f64`)."""
    try:
        return struct.unpack("<f", struct.pack("<f", value))[0]
    except OverflowError:
        return math.copysign(math.inf, value)


def call_arguments(
    function: Callable[..., object],
    row: Row,
    samples: dict[str, list[float]],
    suffix: str,
) -> dict[str, object]:
    """Map the slices and a1 .. a5 of a row to the parameters of the Python function."""
    slices = [[] if s == "empty" else samples[s].copy() for s in row.samples]
    args = list(row.args)
    size = sum(len(s) for s in slices)
    arguments: dict[str, object] = {}
    for name, parameter in inspect.signature(function).parameters.items():
        if name == "table":
            counts = [to_f32(v) if suffix else v for v in args[:4]]
            del args[:4]
            arguments[name] = [
                [int(counts[0]), int(counts[1])],
                [int(counts[2]), int(counts[3])],
            ]
        elif name == "scratch":
            # More than the largest workspace of any replayed algorithm.
            arguments[name] = [0.0] * (size * size + 3 * size + 8)
        elif name == "order":
            arguments[name] = [0] * size
        elif name == "out":
            arguments[name] = [0.0] * size
        elif name == "kind":
            # The fixture writes the quantile type 1 .. 9; the C code of that type is 0 .. 8.
            arguments[name] = int(args.pop(0)) - 1
        elif parameter.annotation is int:
            arguments[name] = int(args.pop(0))
        elif parameter.annotation is float:
            arguments[name] = args.pop(0)
        else:
            assert parameter.annotation == Sequence[float], (
                f"{name}: {parameter.annotation}"
            )
            arguments[name] = slices.pop(0)
    assert not args, f"{row.function} {row.variant}: unused arguments {args}"
    assert not slices, f"{row.function} {row.variant}: unused slices"
    return arguments


def result_field(result: object, field: str) -> float | None:
    """Return the row field: a number, an index from 0, statistic or p_value."""
    if isinstance(result, float):
        return result if field == "-" else None
    if is_dataclass(result) and not isinstance(result, type):
        return getattr(result, field, None)
    if isinstance(result, list) and field.isdigit() and int(field) < len(result):
        return result[int(field)]
    return None


def check_error(row: Row, error: stats.StatsError, at: str) -> str | None:
    """Check that an error row raised its class of _errors.py and, if any, its name."""
    if row.error == "NoValue" and isinstance(error, _errors.NoValueError):
        return None
    name = row.error.removeprefix("InvalidInput:")
    if (
        row.error != name
        and isinstance(error, _errors.InvalidInputError)
        and error.name == name
    ):
        return None
    return f"{at}: expected {row.error}, got {type(error).__name__} {error}"


def check_row(
    row: Row, samples: dict[str, list[float]], suffix: str, eps: float
) -> str | None:
    """Replay one row; return the failure text, or None when the row is within its bound."""
    function = getattr(stats, row.function + suffix)
    at = f"{row.function}{suffix} {row.variant} {row.args}"
    try:
        result = function(**call_arguments(function, row, samples, suffix))
    except stats.StatsError as error:
        return check_error(row, error, at)
    y = result_field(result, row.field)
    shown = (
        astuple(result)
        if is_dataclass(result) and not isinstance(result, type)
        else result
    )
    bound = row.k * eps * row.scale
    failure = None
    if row.error != "-":
        failure = f"expected {row.error}, got {shown}"
    elif y is None:
        failure = f"the result {shown} has no field {row.field}"
    elif not abs(y - row.o) <= bound:
        failure = f"route O: got {y!r}, oracle {row.o!r}, bound {bound!r}"
    elif row.x is not None and not abs(y - row.x) <= bound + abs(row.x - row.o):
        failure = f"route X: got {y!r}, reference {row.x!r}"
    return None if failure is None else f"{at}: {failure}"


def replay(name: str) -> tuple[int, list[str]]:
    """Replay every row of one values file; return the row count and the failures."""
    suffix, eps = FILES[name]
    samples = read_samples()
    rows = read_rows(name)
    failures = [text for row in rows if (text := check_row(row, samples, suffix, eps))]
    return len(rows), failures


def replay_fresh_points() -> int:
    """Given fresh f64 inputs, Python returns exactly the Rust result bits."""
    reference = subprocess.run(
        [
            "/usr/bin/nice",
            "-n",
            "10",
            "cargo",
            "run",
            "--offline",
            "--locked",
            "-j",
            "2",
            "--quiet",
            "-p",
            "ricemath-descriptive-stats-wasm",
            "--example",
            "fixture_results",
        ],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
    )
    rust = {}
    for line in reference.stdout.splitlines():
        columns = line.split("\t")
        if (
            len(columns) == 8
            and columns[1] == "f64"
            and columns[3].startswith("fresh_points:")
        ):
            assert columns[6] == "0", line
            index = int(columns[3].split(":")[1])
            assert index not in rust, line
            rust[index] = columns[5].split(",")
    constants = dict(
        re.findall(
            r"pub const (\w+): f64 = ([^;]+);",
            (ROOT / "src/generated/consts.rs").read_text(),
        )
    )
    path = ROOT / "tests/sverif/generated/fresh_points.tsv"
    lines = [
        line
        for line in path.read_text().splitlines()
        if line and not line.startswith("#")
    ]
    assert lines[0].split("\t") == [
        "function",
        "x",
        "y",
        "args",
        "field",
        "oracle",
        "scale",
        "k",
        "upstream",
    ]
    count = 0
    for index, line in enumerate(lines[1:]):
        name, x, y, args, field, *_ = line.split("\t")
        if name in constants:
            # These constants have no binding entry point; unit raw scales expose their multipliers.
            function = {
                "MAD_NORMAL": stats.mad_normal,
                "SN_NORMAL": stats.sn,
                "QN_NORMAL": stats.qn,
            }[name]
            actual = function([0.0, 1.0, 2.0], [0.0] * 16)
            expected = struct.pack(">d", float(constants[name].replace("_", ""))).hex()
        else:
            samples = {
                key: [] if value == "-" else list(map(float, value.split(",")))
                for key, value in (("x", x), ("y", y))
            }
            row = Row(
                name,
                str(index),
                tuple(key for key in samples if samples[key]),
                field,
                () if args == "-" else tuple(map(float, args.split(","))),
                "-",
                0,
                0,
                0,
                None,
            )
            function = getattr(stats, name)
            result = function(**call_arguments(function, row, samples, ""))
            actual = result_field(
                result, {"lo": "lower", "hi": "upper"}.get(field, field)
            )
            assert actual is not None, line
            offset = int(field) if field.isdigit() else int(field in {"p_value", "hi"})
            expected = rust.pop(index)[offset]
        assert struct.pack(">d", actual).hex() == expected, (
            f"fresh_points:{index} {line}"
        )
        count += 1
    assert not rust, "Rust fresh rows missing from Python replay"
    assert count > 300, f"only {count} fresh rows"
    return count


@pytest.mark.parametrize("name", sorted(FILES))
def test_values_rows_within_bound(
    name: str, capsys: pytest.CaptureFixture[str]
) -> None:
    """Given the C library, when Python replays a values file, then each row is in its bound."""
    if name == "values.tsv":
        fresh_count = replay_fresh_points()
        with capsys.disabled():
            print(
                f"\nfresh_points.tsv: {fresh_count} f64 rows replayed with identical Rust bits"
            )
    count, failures = replay(name)
    assert count > 3000, f"{name}: only {count} rows"
    assert not failures, (
        "\n".join(failures[:20]) + f"\n{len(failures)} of {count} rows failed"
    )
    with capsys.disabled():
        print(f"\n{name}: {count} rows replayed through Python within their bounds")


def test_error_classes_of_errors_module() -> None:
    """Given NaN and constant inputs, then InvalidInputError and NoValueError are raised."""
    constant = [2.5, 2.5, 2.5, 2.5]
    for suffix in ("", "_f32"):
        with pytest.raises(_errors.InvalidInputError) as invalid:
            getattr(stats, "mean" + suffix)([1.0, math.nan, 2.0])
        assert isinstance(invalid.value, ValueError)
        assert invalid.value.kind_name
        with pytest.raises(_errors.NoValueError) as no_value:
            getattr(stats, "skewness" + suffix)(constant, 0)
        assert isinstance(no_value.value, ArithmeticError)
        with pytest.raises(_errors.NoValueError):
            getattr(stats, "pearson" + suffix)(constant, [1.0, 2.0, 3.0, 4.0])


def test_stub_names_equal_all() -> None:
    """Given __init__.pyi, when its function names are compared with __all__, they are equal."""
    tree = ast.parse((ROOT / "python/pyrmathstats/__init__.pyi").read_text())
    names = [node.name for node in tree.body if isinstance(node, ast.FunctionDef)]
    assert len(names) == len(set(names)), "a stub name appears twice"
    assert set(names) == set(stats.__all__)
    assert len(stats.__all__) == len(set(stats.__all__))


if __name__ == "__main__":
    total = 0
    for file_name in sorted(FILES):
        rows, errors = replay(file_name)
        total += rows
        print(f"{file_name}: {rows} rows, {len(errors)} failures")
        for text in errors[:20]:
            print(text)
    print(f"total: {total} rows")
    sys.exit(0)
