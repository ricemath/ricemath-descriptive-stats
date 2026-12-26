"""Scenarios of the pyo3 API: every public function of the ctypes layer, in pyo3, with parity."""

import array
import ast
import ctypes
import inspect
import math
import os
import re
import struct
import subprocess
import sys
from dataclasses import astuple, is_dataclass
from pathlib import Path
from types import ModuleType

import pytest
from pyrmathstats import _analysis, _counts, _functions, _hypothesis
from test_bdd_pyo3_errors import _native

ROOT = Path(__file__).resolve().parents[2]
CTYPES = _functions.FUNCTIONS
SLICES = {"x", "y", "data", "weights", "sorted", "scratch", "out"}
OPTIONS = {"alternative", "bias", "method", "continuity", "kind", "zero"}
SCALARS = {"confidence": 0.95, "p": 0.25, "proportion": 0.1}
SAMPLE = [3.5, 1.25, 2.0, 5.0, 4.75, 0.5, 6.0, 2.5]
OTHER = [1.0, 2.5, 2.0, 4.0, 3.25, 0.75, 5.5, 3.0]
ERRORS = (ArithmeticError, LookupError, TypeError, ValueError, NotImplementedError)
ERRORS += (ctypes.ArgumentError,)
SORTED_NAMES = {"quantile_sorted", "weighted_quantile_sorted"}


# New step: the pyo3 module under test (reuses the loader step of pyo3_errors).
def _pyo3() -> ModuleType:
    """Return pyrmathstats._native_pyo3."""
    return _native()


# New step: keyword inputs of a function from its parameter names (no step to reuse).
def _inputs(name: str, size: int, code: int = 0) -> dict:
    """Return inputs: slices of `size` values, options set to `code`, scalars in range."""
    args: dict = {}
    for p in inspect.signature(CTYPES[name]).parameters:
        if p in SLICES:
            source = sorted(SAMPLE) if p == "sorted" else OTHER if p == "y" else SAMPLE
            scale = 8 if p == "scratch" else 1
            args[p] = [float(v) for v in (source * scale)[: size * scale]]
            if p == "weights":
                args[p] = [1.0 + i for i in range(size)]
        elif p == "order":
            args[p] = list(range(size))
        elif p == "table":
            args[p] = [[3, 1], [1, 3]] if size else [[0, 0], [0, 0]]
        elif p in OPTIONS:
            args[p] = code
        else:
            args[p] = SCALARS[p]
    return args


# New step: the outcome of a call, comparable across both layers (no step to reuse).
def _outcome(function: object, args: dict) -> tuple:
    """Return ('ok', values) or ('error', class name, status)."""
    try:
        result = function(**args)
    except ERRORS as error:
        return ("error", type(error).__name__, getattr(error, "status", None))
    values = astuple(result) if is_dataclass(result) else result
    return ("ok", repr(values))


def test_public_names_and_signatures_match() -> None:
    """Scenario: public names and signatures match."""
    module = _pyo3()
    public = [n for n in vars(module) if not n.startswith("_") and callable(getattr(module, n))]
    functions = [n for n in public if not n.endswith("Error") and n[0].islower()]
    # The ratio-of-means forms live in _ratio.py and are replayed by test_ratio_of_means.py.
    functions = [n for n in functions if not n.startswith("ratio_of_means")]
    assert functions == list(CTYPES)
    for name, function in CTYPES.items():
        ours = inspect.signature(getattr(module, name)).parameters.values()
        theirs = inspect.signature(function).parameters.values()
        assert [(p.name, p.kind, p.default) for p in ours] == [
            (p.name, p.kind, p.default) for p in theirs
        ], name


@pytest.mark.parametrize("size", [0, 1, 8])
def test_error_classes_match_per_function(size: int) -> None:
    """Scenario: error classes match per function (and values match where both succeed)."""
    module = _pyo3()
    for code in (0, 1, 99, -1):
        for name, function in CTYPES.items():
            args = _inputs(name, size, code)
            if name in SORTED_NAMES and size:
                args["sorted"] = sorted(args["sorted"])
            assert _outcome(getattr(module, name), args) == _outcome(function, args), (
                name,
                args,
            )


def test_table_and_type_errors_match() -> None:
    """Scenario: error classes match per function, for bad tables and bad element types."""
    module = _pyo3()
    for table in (
        [[1, 2], [3]],
        [[1, 2], [3, -1]],
        [[1.0, 2], [3, 4]],
        [[1, 2], [3, 2**64]],
    ):
        for name in ("fisher_exact", "fisher_conditional_odds_ratio_f32"):
            args = {"table": table} | ({"alternative": 0} if "exact" in name else {})
            assert _outcome(getattr(module, name), args) == _outcome(CTYPES[name], args)
    for bad in (["a", 1.0], [None], 5, "text"):
        assert _outcome(module.mean, {"data": bad})[1] == _outcome(CTYPES["mean"], {"data": bad})[1]


def test_f64_and_f32_forms_are_present() -> None:
    """Scenario: f64 and f32 forms are present, with results of the matching float width."""
    module = _pyo3()
    twins = [n for n in CTYPES if n.endswith("_f32")]
    assert len(twins) * 2 == len(CTYPES)
    for name in twins:
        assert callable(getattr(module, name.removesuffix("_f32")))
        outcome = _outcome(getattr(module, name), _inputs(name, 8))
        if outcome[0] == "error":
            continue
        result = getattr(module, name)(**_inputs(name, 8))
        values = astuple(result) if is_dataclass(result) else result
        values = values if isinstance(values, list | tuple) else [values]
        for v in values:
            assert struct.unpack("f", struct.pack("f", v))[0] == v or math.isnan(v), name
    tenth = [0.1, 0.2, 0.3]
    assert module.mean_f32(tenth) != module.mean(tenth)


def test_buffer_protocol_inputs_and_edge_cases() -> None:
    """Scenario: buffer protocol inputs and edge cases."""
    module = _pyo3()
    double, single = array.array("d", SAMPLE), array.array("f", SAMPLE)
    inputs = [double, single, memoryview(double), memoryview(single), bytes(range(8))]
    inputs += [bytearray(range(1, 9)), memoryview(bytes(range(8)))]
    for name in (
        "mean",
        "mean_f32",
        "median",
        "median_f32",
        "sort_values",
        "sort_values_f32",
    ):
        for data in inputs:
            args = {"data": data}
            assert _outcome(getattr(module, name), args) == _outcome(CTYPES[name], args)
            assert _outcome(getattr(module, name), args)[0] == "ok"
    for name in ("pearson", "kendall_tau_b_f32"):
        args = {"x": memoryview(double), "y": array.array("d", OTHER)}
        assert _outcome(getattr(module, name), args) == _outcome(CTYPES[name], args)
    wrong = [
        array.array("d"),
        b"",
        memoryview(array.array("f")),
        array.array("u", "ab"),
        memoryview(bytes(16)).cast("d", shape=[1, 2]),
        memoryview(b"ab").cast("c"),
    ]
    for data in wrong:
        for name in ("mean", "mean_f32", "median"):
            ours, theirs = (
                _outcome(getattr(module, name), {"data": data}),
                _outcome(CTYPES[name], {"data": data}),
            )
            assert ours[0] == "error"
            assert ours[:2] == theirs[:2], (name, data)


def test_no_unsafe_and_no_numpy_crate() -> None:
    """Scenario: no unsafe and no numpy crate."""
    package = ROOT / "python" / "pyo3"
    for path in [*sorted((package / "src").rglob("*.rs")), package / "Cargo.toml"]:
        text = path.read_text(encoding="utf-8")
        assert not re.search(r"\bunsafe\b", text), path
        assert "numpy" not in text.lower(), path


# New step: runs `import pyrmathstats` in a fresh interpreter (no step to reuse).
def _import_module_name(*, hide: bool) -> str:
    """Return the module of pyrmathstats.mean, with the pyo3 module hidden or not."""
    env = os.environ | {"PYTHONPATH": str(ROOT / "python"), "HIDE_PYO3": "1" if hide else ""}
    out = subprocess.check_output(
        [
            sys.executable,
            "-c",
            (
                "import os, sys\n"
                "from importlib import util\n"
                "name, path = 'pyrmathstats._native_pyo3', os.environ['RICEMATH_STATS_PYO3_LIB']\n"
                "spec = util.spec_from_file_location(name, path)\n"
                "sys.modules[name] = util.module_from_spec(spec)\n"
                "spec.loader.exec_module(sys.modules[name])\n"
                "if os.environ['HIDE_PYO3']: sys.modules[name] = None\n"
                "import pyrmathstats\n"
                "print(pyrmathstats.mean.__module__, len(pyrmathstats.__all__))"
            ),
        ],
        env=env,
        text=True,
    )
    return out.strip()


def test_init_selects_pyo3_then_falls_back_to_ctypes() -> None:
    """Scenario: init selects pyo3 then falls back to ctypes."""
    _pyo3()
    extra = len(_analysis.ANALYSIS) + len(_hypothesis.HYPOTHESIS) + len(_counts.COUNTS) + 6
    assert _import_module_name(hide=False) == f"pyrmathstats._native_pyo3 {len(CTYPES) + extra}"
    assert _import_module_name(hide=True) == f"pyrmathstats._functions {len(CTYPES) + extra}"


def test_stubs_match_the_pyo3_module() -> None:
    """Scenario: stubs match the pyo3 module."""
    module = _pyo3()
    stub = ROOT / "python" / "pyrmathstats" / "__init__.pyi"
    tree = ast.parse(stub.read_text(encoding="utf-8"))
    stubs = {
        node.name: [a.arg for a in node.args.args]
        for node in tree.body
        if isinstance(node, ast.FunctionDef) and node.name in CTYPES
    }
    ours = {n: list(inspect.signature(getattr(module, n)).parameters) for n in CTYPES}
    assert stubs == ours
