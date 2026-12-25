"""Check the Python example output and the documented public API."""

import re
import subprocess
import sys
from pathlib import Path

import pyrmathstats as stats

ROOT = Path(__file__).resolve().parents[2]


def output_block(document: str, example: str) -> str:
    """Read the nonempty text block immediately after an example output marker."""
    marker = f"<!-- expected output of {example} -->"
    assert document.count(marker) == 1
    match = re.match(r"\s*```text\n([^`]+)```", document.split(marker)[1])
    assert match is not None, f"missing output after {marker}"
    output = match[1]
    assert output.strip(), "empty example output"
    return output


def test_example_matches_python_and_c_documents() -> None:
    """Given the example, when run, then output matches the Python and C document blocks."""
    document = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    expected = output_block(document, "python/examples/example.py")
    completed = subprocess.run(
        [sys.executable, "python/examples/example.py"],
        check=True,
        capture_output=True,
        text=True,
        timeout=10,
        cwd=ROOT,
    )
    assert completed.stdout == expected
    assert not completed.stderr
    c_document = (ROOT / "docs/c-api.md").read_text(encoding="utf-8")
    assert expected == output_block(c_document, "capi/examples/example.c")


def test_document_sections_and_api_table() -> None:
    """Given the Python document, when read, then sections and every public name appear."""
    document = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    for heading in (
        "Status",
        "Why ctypes",
        "Setup",
        "API",
        "Threads",
        "Equal bits",
        "Example",
    ):
        assert f"## {heading}\n" in document
    api = document.split("## API\n")[1].split("\n## ")[0]
    rows = [line for line in api.splitlines() if line.startswith("| ")]
    for name in stats.__all__:
        matches = [line for line in rows if f"`{name}`" in line.split("|")[1]]
        assert len(matches) == 1, f"API table must name {name} once"
        if name in stats._STREAMING:  # a class over several C functions
            continue
        assert f"`rm_stats_{name}`" in matches[0].split("|")[2]
