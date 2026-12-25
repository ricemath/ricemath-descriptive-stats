"""Scenarios of features/pyo3_errors.feature: the pyo3 package and its exception classes."""

import importlib.util
import os
import subprocess
import sys
import time
import tomllib
from pathlib import Path
from types import ModuleType

import pytest
from pyrmathstats import _errors
from pyrmathstats._native import ErrorDetail

ROOT = Path(__file__).resolve().parents[2]
PACKAGE = ROOT / "python" / "pyo3"
NAMES = ["StatsError", "InvalidInputError", "NoValueError", "NullPointerError"]
NAMES += ["PanicError", "UnknownError"]


# New step: loads the built cdylib under its module name (no step to reuse in this repository).
def _native() -> ModuleType:
    """Import pyrmathstats._native_pyo3 from the library that the gate built."""
    if "pyrmathstats._native_pyo3" in sys.modules:
        return sys.modules["pyrmathstats._native_pyo3"]
    path = os.environ.get("RICEMATH_STATS_PYO3_LIB")
    if path is None:
        pytest.skip("RICEMATH_STATS_PYO3_LIB is not set (tools/gate.sh sets it)")
    spec = importlib.util.spec_from_file_location("pyrmathstats._native_pyo3", path)
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    sys.modules["pyrmathstats._native_pyo3"] = module
    spec.loader.exec_module(module)
    return module


# New step: the ctypes error of a status, through _errors.check (no step to reuse).
def _ctypes_error(status: int) -> _errors.StatsError:
    """Return the exception that the ctypes layer raises for a status."""
    detail = ErrorDetail()
    detail.field, detail.reason = b"data", b"has too few values"
    with pytest.raises(_errors.StatsError) as raised:
        _errors.check(status, detail)
    return raised.value


# New step: the field names and values of an exception instance (no step to reuse).
def _fields(error: BaseException) -> dict:
    """Return the instance fields of an exception."""
    return dict(vars(error))


def test_root_workspace_excludes_the_pyo3_package() -> None:
    """Scenario: root workspace excludes the pyo3 package."""
    root = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    assert root["workspace"]["exclude"] == ["python/pyo3"]
    assert "python/pyo3" not in root["workspace"]["members"]
    # The root lock file holds no pyo3: `cargo build --locked --workspace` in the gate builds
    # the root workspace without the pyo3 package.
    lock = tomllib.loads((ROOT / "Cargo.lock").read_text(encoding="utf-8"))
    names = {package["name"] for package in lock["package"]}
    assert "pyrmathstats-pyo3" not in names
    assert "pyo3" not in names


def test_pyo3_package_manifest_is_pinned_and_linted() -> None:
    """Scenario: pyo3 package manifest is pinned and linted."""
    manifest = tomllib.loads((PACKAGE / "Cargo.toml").read_text(encoding="utf-8"))
    root = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    assert manifest["lib"]["crate-type"] == ["cdylib"]
    assert manifest["lib"]["name"] == "_native_pyo3"
    pyo3 = manifest["dependencies"]["pyo3"]
    assert pyo3["version"].startswith("=")
    assert pyo3["version"].count(".") == 2
    assert pyo3["features"] == ["extension-module"]
    assert manifest["features"] == {
        "default": ["abi3"],
        "abi3": ["pyo3/abi3-py311"],
        "free-threaded": [],
    }
    assert manifest["dependencies"]["ricemath-descriptive-stats"] == {"path": "../.."}
    assert manifest["lints"] == {"workspace": True}
    assert manifest["workspace"]["lints"] == root["workspace"]["lints"]
    assert (PACKAGE / "Cargo.lock").is_file()


def test_native_pyo3_module_imports() -> None:
    """Scenario: native pyo3 module imports."""
    native = _native()
    assert native.__name__ == "pyrmathstats._native_pyo3"
    assert importlib.import_module("pyrmathstats._native_pyo3") is native
    public = sorted(n for n in vars(native) if n.endswith("Error") and not n.startswith("_"))
    assert public == sorted(NAMES)


def test_pyo3_exception_classes_match_the_ctypes_error_classes() -> None:
    """Scenario: pyo3 exception classes match the ctypes error classes."""
    native = _native()
    for name in NAMES:
        ours, theirs = getattr(native, name), getattr(_errors, name)
        assert ours.__name__ == theirs.__name__ == name
        assert [b.__name__ for b in ours.__bases__] == [b.__name__ for b in theirs.__bases__]
        assert [b.__name__ for b in ours.__mro__] == [b.__name__ for b in theirs.__mro__]
    for status in range(1, 6):
        ours, theirs = _raise(native, status), _ctypes_error(status)
        assert sorted(_fields(ours)) == sorted(_fields(theirs))
        assert ours.status == theirs.status == status


# New step: the pyo3 error of a status, through the private test hook (no step to reuse).
def _raise(native: ModuleType, status: int) -> BaseException:
    """Return the exception that the pyo3 module raises for a status."""
    with pytest.raises(native.StatsError) as raised:
        vars(native)["_raise_status"](status, "data", "has too few values")
    return raised.value


def test_each_status_maps_to_the_same_class() -> None:
    """Scenario: each status maps to the same class."""
    native = _native()
    for status in [1, 2, 3, 4, 5, 6, 9, 255, 1 + 256, 3 + 256 * 6, 1 + 256 * 5]:
        ours, theirs = _raise(native, status), _ctypes_error(status)
        assert type(ours).__name__ == type(theirs).__name__
        assert _fields(ours) == _fields(theirs)
        assert str(ours) == str(theirs)
    assert vars(native)["_raise_status"](0, "", "") is None
    for kind, status in [("invalid_input", 1), ("no_value", 2)]:
        with pytest.raises(native.StatsError) as raised:
            vars(native)["_raise_core_error"](kind)
        assert type(raised.value).__name__ == type(_ctypes_error(status)).__name__
        assert raised.value.status == status
        assert raised.value.kind_name == kind
    assert isinstance(_raise(native, 1), ValueError)
    assert isinstance(_raise(native, 2), ArithmeticError)


def test_row_stays_inside_its_file_set() -> None:
    """Scenario: row stays inside its file set."""
    start = time.monotonic()
    native = _native()
    for status in range(1, 6):
        _raise(native, status)
    assert time.monotonic() - start < 60
    if not Path("/usr/bin/git").is_file() or not (ROOT / ".git").exists():
        pytest.skip("no /usr/bin/git or no git checkout")
    # Literal arguments with an absolute program path: ruff S603 and S607 accept this call.
    result = subprocess.run(
        [
            "/usr/bin/git",
            "diff",
            "--name-only",
            "HEAD",
            "--",
            "src",
            "capi",
            "wasm",
            "tests/fixtures",
        ],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
        timeout=50,
    )
    assert result.stdout == ""
