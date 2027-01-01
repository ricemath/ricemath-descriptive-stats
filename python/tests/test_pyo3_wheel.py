"""The maturin wheel: pyo3 module in use, both layers inside, abi3 tag, workflow and docs."""

import importlib
import os
import re
import zipfile
from pathlib import Path

import pyrmathstats
import pytest

ROOT = Path(__file__).resolve().parents[2]
WORKFLOW = ROOT / ".github" / "workflows" / "wheels.yml"
# The template builds Linux wheels in images and other wheels on native runners.
PLATFORMS = {
    "linux-x86_64": "ubuntu-24.04",
    "linux-aarch64": "ubuntu-24.04-arm",
    "linux-i686": "ubuntu-24.04",
    "musllinux-x86_64": "ubuntu-24.04",
    "musllinux-aarch64": "ubuntu-24.04-arm",
    "macos-x86_64": "macos-15-intel",
    "macos-arm64": "macos-15",
    "windows-x64": "windows-2025",
    "windows-arm64": "windows-11-arm",
}


def wheel() -> Path:
    """Return the wheel that the gate installed, or skip outside the wheel step."""
    path = os.environ.get("RICEMATH_STATS_WHEEL")
    if path is None:
        pytest.skip("RICEMATH_STATS_WHEEL is not set (the gate wheel step sets it)")
    return Path(path)


def test_installed_wheel_uses_the_pyo3_module() -> None:
    """Given the installed wheel, when pyrmathstats is imported, then _native_pyo3 is in use."""
    wheel()
    native = importlib.import_module("pyrmathstats._native_pyo3")
    assert native.__name__ == "pyrmathstats._native_pyo3"
    assert "wheel-venv" in pyrmathstats.__file__
    assert Path(str(native.__file__)).parent == Path(str(pyrmathstats.__file__)).parent
    # A name that looks at its types is a package function that calls the compiled one.
    assert getattr(pyrmathstats.mean, "__wrapped__", pyrmathstats.mean) is native.mean
    assert str(native.__file__).startswith(str(Path(str(pyrmathstats.__file__)).parent))
    sample = [1.5, 2.25, 4.0]
    assert pyrmathstats.mean(sample).hex() == native.mean(sample).hex()
    assert pyrmathstats.StatsError is native.StatsError


def test_wheel_holds_both_layers() -> None:
    """Given the wheel, when its file list is read, then it holds both layers and is abi3."""
    path = wheel()
    assert re.fullmatch(r"pyrmathstats-0\.1\.2-cp311-abi3-[^-]+\.whl", path.name), path.name
    with zipfile.ZipFile(path) as archive:
        names = set(archive.namelist())
        tags = archive.read("pyrmathstats-0.1.2.dist-info/WHEEL").decode()
    assert "pyrmathstats/_native_pyo3.abi3.so" in names, sorted(names)
    for layer in (
        "_functions.py",
        "_native.py",
        "_errors.py",
        "_lib/libricemath_descriptive_stats_capi.so",
    ):
        assert "pyrmathstats/" + layer in names, layer
    assert "Tag: cp311-abi3-" in tags


def test_wheel_workflow_builds_and_publishes_on_py_tag() -> None:
    """Given wheels.yml, when it is read, then it builds every platform and publishes on py-v*."""
    text = WORKFLOW.read_text()
    # The build job twice (Linux image and runner) and the free-threaded job once.
    assert text.count("-m maturin build --release --locked") == 3
    assert "cibuildwheel" not in text
    assert dict(re.findall(r"- \{ name: ([^,]+), os: ([^,]+),", text)) == PLATFORMS
    assert 'tags: ["py-v*"]' in text
    assert "  publish:\n" in text
    assert "url: https://pypi.org/p/pyrmathstats" in text
    assert not re.search(r"twine|secrets\.", text, re.IGNORECASE)
    for action in re.findall(r"uses: (\S+)", text):
        assert re.fullmatch(r"[\w.-]+/[\w.-]+@[0-9a-f]{40}", action), action


def test_docs_describe_the_compiled_module() -> None:
    """Given docs/python.md, when it is read, then it names the compiled module and overhead."""
    text = (ROOT / "docs" / "python.md").read_text()
    assert "pyrmathstats._native_pyo3" in text
    assert "the wheel uses the compiled module" in text.lower()
    assert re.search(r"call overhead", text, re.IGNORECASE)
    assert "ctypes" in text
