"""Replay every Rust fixture row through Python with equal bits and error fields."""

import inspect
import math
import os
import struct
from dataclasses import astuple, dataclass, is_dataclass
from pathlib import Path
from types import ModuleType

import pyrmathstats as stats
import pytest
from pyrmathstats import _analysis, _counts, _hypothesis
from test_bdd_pyo3_errors import _native

# Declaration order is the numbered protocol in wasm/src/lib.rs. Each entry gives
# the trailing option names and the positions of options that use integer codes.
FUNCTIONS = {
    "pearson_test": (("alternative",), (0,)),
    "spearman_test": (("alternative",), (0,)),
    "pearson": ((), ()),
    "spearman": ((), ()),
    "kendall_tau_b": ((), ()),
    "kendall_tau_b_merge": ((), ()),
    "fisher_exact": (("alternative",), (0,)),
    "fisher_conditional_odds_ratio": ((), ()),
    "fisher_odds_ratio_interval": (("confidence", "alternative"), (1,)),
    "mann_whitney": (("alternative", "method", "continuity"), (0, 1, 2)),
    "mean": ((), ()),
    "variance": (("bias",), (0,)),
    "skewness": (("bias",), (0,)),
    "kurtosis": (("bias",), (0,)),
    "weighted_mean": ((), ()),
    "weighted_variance": ((), ()),
    "weighted_variance_frequency": ((), ()),
    "weighted_variance_reliability": ((), ()),
    "sort_values": ((), ()),
    "median": ((), ()),
    "rank": (("method",), (0,)),
    "trimmed_mean": (("proportion",), ()),
    "winsorized_mean": (("proportion",), ()),
    "hodges_lehmann": ((), ()),
    "hodges_lehmann_shift": ((), ()),
    "quantile": (("p", "kind"), (1,)),
    "quantile_sorted": (("p", "kind"), (1,)),
    "iqr": (("kind",), (0,)),
    "weighted_quantile": (("p",), ()),
    "weighted_quantile_sorted": (("p",), ()),
    "weighted_median": ((), ()),
    "mad": ((), ()),
    "mad_normal": ((), ()),
    "sn": ((), ()),
    "qn": ((), ()),
    "wilcoxon": (("zero", "alternative", "method", "continuity"), (0, 1, 2, 3)),
}


@dataclass(frozen=True)
class ReplayRow:
    """One packed call and its Rust result; hex words always represent f64 bits."""

    precision: str
    number: int
    case: str
    arguments: tuple[str, ...]
    results: tuple[str, ...]
    status: int
    field: str


def bit_list(text: str) -> tuple[str, ...]:
    """Decode an empty list marker or a comma-separated list of bit patterns."""
    return () if text == "-" else tuple(text.split(","))


def equal_result_bits(actual: tuple[str, ...], expected: tuple[str, ...]) -> bool:
    """Match every bit except that any NaN sign and payload represent the same result."""
    if len(actual) != len(expected):
        return False
    return all(
        left == right
        or all(math.isnan(struct.unpack(">d", bytes.fromhex(word))[0]) for word in (left, right))
        for left, right in zip(actual, expected, strict=True)
    )


def decode_line(line: str) -> ReplayRow:
    """Decode and validate one R line for replay or concurrent callers."""
    tag, precision, number, case, arguments, results, status, field = line.split("\t")
    assert tag == "R", f"unexpected replay tag: {tag}"
    assert precision in {"f32", "f64"}, f"unexpected precision: {precision}"
    return ReplayRow(
        precision,
        int(number),
        case,
        bit_list(arguments),
        bit_list(results),
        int(status),
        field,
    )


def read_rows() -> tuple[list[ReplayRow], int]:
    """Read the required Rust output, including its independently declared row count."""
    path = os.environ.get("RICEMATH_STATS_RESULTS")
    assert path, "RICEMATH_STATS_RESULTS must name the Rust fixture_results.tsv file"
    lines = Path(path).read_text(encoding="utf-8").splitlines()
    assert lines, "empty Rust replay"
    assert lines[-1].startswith("END "), "missing END count in Rust replay"
    return [decode_line(line) for line in lines[:-1]], int(lines[-1].removeprefix("END "))


def decode_arguments(row: ReplayRow) -> tuple[str, dict[str, object]]:
    """Unpack slices, uint64 table bits, option codes, and caller-owned buffers."""
    name = tuple(FUNCTIONS)[row.number]
    options, integers = FUNCTIONS[name]
    function_name = name + ("_f32" if row.precision == "f32" else "")
    parameters = inspect.signature(getattr(stats, function_name)).parameters
    values = [struct.unpack(">d", bytes.fromhex(word))[0] for word in row.arguments]
    data = values[: -len(options)] if options else values
    tail = values[-len(options) :] if options else []
    arguments: dict[str, object] = {
        option: int(value) if index in integers else value
        for index, (option, value) in enumerate(zip(options, tail, strict=True))
    }
    if "table" in parameters:
        counts = [int(word, 16) for word in row.arguments[:4]]
        arguments["table"] = [counts[:2], counts[2:]]
    elif "y" in parameters or "weights" in parameters:
        size = int(data[0])
        first = next(iter(parameters))
        second = "y" if "y" in parameters else "weights"
        arguments.update({first: data[1 : size + 1], second: data[size + 1 :]})
    else:
        arguments[next(iter(parameters))] = data
    if "scratch" in parameters:
        # More than the largest workspace needed by any replayed algorithm.
        arguments["scratch"] = [0.0] * (len(data) ** 2 + 3 * len(data))
    if "order" in parameters:
        arguments.update(order=[0] * len(data), out=[0.0] * len(data))
    return function_name, arguments


def compare_call(row: ReplayRow, module: ModuleType = stats) -> str | None:
    """Compare one call of `module` (default: the package); return a diagnostic on a difference."""
    name, arguments = decode_arguments(row)
    status, field, bits = 0, "-", ()
    try:
        result = getattr(module, name)(**arguments)
        if is_dataclass(result):
            if isinstance(result, type):
                return f"{row.case} {name}: unexpected class result {result}"
            values = astuple(result)
        else:
            values = result
        if isinstance(values, float):
            values = (values,)
        # f32 results are widened to f64 by Rust and Python alike. Comparing the
        # widened bits preserves signed zero and every finite value without tolerance.
        bits = tuple(struct.pack(">d", value).hex() for value in values)
    except module.StatsError as error:
        status, field = error.status, error.name or "-"
    actual = status, field, bits
    expected = row.status, row.field, row.results
    if (status, field) != (row.status, row.field) or not equal_result_bits(bits, row.results):
        return f"{row.case} {name}: Rust {expected}; Python {actual}"
    return None


def test_fixture_rows_replay() -> None:
    """Given Rust rows, when Python replays each call, then bits and error details agree."""
    rows, _ = read_rows()
    differences = []
    for row in rows:
        difference = compare_call(row)
        if difference is not None:
            differences.append(difference)
    assert not differences, "\n".join(differences[:10]) + f"\n{len(differences)} differences"


def pyo3_module() -> ModuleType:
    """Return the pyo3 module: the one of the installed wheel, else the one the gate built."""
    return _native()


def test_fixture_rows_replay_pyo3() -> None:
    """Given the pyo3 module, when it replays each row, then f64 and f32 bits are equal."""
    module = pyo3_module()
    rows, _ = read_rows()
    assert {row.precision for row in rows} == {"f32", "f64"}
    differences = [d for d in (compare_call(row, module) for row in rows) if d is not None]
    assert not differences, "\n".join(differences[:10]) + f"\n{len(differences)} differences"


STREAMING = {"RunningMoments", "RunningWeighted", "RunningCovariance", "ExponentialMoments"}


def test_every_function_covered() -> None:
    """Given Rust output, when counted, then END agrees and every function has an entry."""
    rows, count = read_rows()
    assert len(rows) == count, f"R count {len(rows)} differs from END {count}"
    assert count > 0, "Rust replay contains no R lines"
    # Check both precisions, including functions that return only error rows.
    expected = {
        (precision, number) for precision in ("f32", "f64") for number in range(len(FUNCTIONS))
    }
    assert {(row.precision, row.number) for row in rows} == expected
    for name in FUNCTIONS:
        assert callable(getattr(stats, name))
        assert callable(getattr(stats, name + "_f32"))
    covered = {name + suffix for name in FUNCTIONS for suffix in ("", "_f32")}
    assert set(stats.__all__) - covered == (
        set(_analysis.ANALYSIS) | set(_hypothesis.HYPOTHESIS) | set(_counts.COUNTS)
    )
    assert set(stats.__all__) - covered == set(_analysis.ANALYSIS) | set(_counts.COUNTS) | STREAMING
    assert covered <= set(stats.__all__)


def test_missing_results_environment(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given no results variable, when rows are read, then fail and name the variable."""
    monkeypatch.delenv("RICEMATH_STATS_RESULTS", raising=False)
    with pytest.raises(AssertionError, match="RICEMATH_STATS_RESULTS"):
        read_rows()


def test_fisher_exact_nan_rows() -> None:
    """Given zero-margin Fisher rows, when replayed, then all 18 NaN results agree."""
    rows, _ = read_rows()
    fisher_exact_nan_rows = [
        row
        for row in rows
        if tuple(FUNCTIONS)[row.number] == "fisher_exact"
        and row.status == 0
        and any(math.isnan(struct.unpack(">d", bytes.fromhex(word))[0]) for word in row.results)
    ]
    for precision in ("f32", "f64"):
        cases = [row.case for row in fisher_exact_nan_rows if row.precision == precision]
        assert len(cases) == 9, f"fisher_exact NaN rows for {precision}: {cases}"
    for row in fisher_exact_nan_rows:
        assert compare_call(row) is None, f"fisher_exact NaN row: {row.precision} {row.case}"


@pytest.mark.parametrize(
    ("actual", "expected", "matches"),
    [
        (("7ff8000000000001",), ("fff8000000000002",), True),
        (("7ff0000000000000",), ("7ff8000000000001",), False),
        (("0000000000000000",), ("8000000000000000",), False),
        (("3ff0000000000000",), ("3ff0000000000001",), False),
        (("3ff0000000000000",), ("3ff0000000000000",), True),
        ((), ("0000000000000000",), False),
    ],
)
def test_result_bit_comparison(
    actual: tuple[str, ...], expected: tuple[str, ...], *, matches: bool
) -> None:
    """Given synthetic result bits, when compared, then only NaN payloads may differ."""
    assert equal_result_bits(actual, expected) is matches
