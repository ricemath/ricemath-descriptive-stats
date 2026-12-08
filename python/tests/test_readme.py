"""Check the PyPI page, the package metadata and the install text."""

import re
import subprocess
import sys
import tomllib
from pathlib import Path

import pyrmathstats as stats

ROOT = Path(__file__).resolve().parents[2]
README = (ROOT / "python" / "README.md").read_text(encoding="utf-8")


def test_readme_example_prints_the_shown_output() -> None:
    """Given the first Python block, when run, then it prints the block after it."""
    found = re.search(r"```python\n(.*?)```\n.*?```text\n(.*?)```", README, re.DOTALL)
    assert found
    code, expected = found.groups()
    assert expected.strip()
    completed = subprocess.run(
        [sys.executable, "-"], input=code, check=True, capture_output=True, text=True, timeout=10
    )
    assert completed.stdout == expected


def test_readme_text() -> None:
    """Given the README, when read, then sections, names and links are right."""
    assert README.startswith("# pyrmathstats\n")
    assert re.findall(r"^## (.+)$", README, re.MULTILINE) == [
        "Install",
        "Example",
        "What you can calculate",
        "Errors and number types",
        "Accuracy",
        "Rust core",
        "Licence",
    ]
    assert "pip install pyrmathstats\n" in README
    for name in (n for n in stats.__all__ if not n.endswith("_f32")):
        assert f"`{name}`" in README, name
    links = re.findall(r"\]\(([^)]*)\)", README)
    assert links
    assert all(link.startswith("https://") for link in links), links
    for text in ("factory-progress", "dev-0", "owner", "path/to/"):
        assert text not in README


def test_project_metadata() -> None:
    """Given pyproject.toml, when read, then it names the README and the project links."""
    text = (ROOT / "python" / "pyproject.toml").read_text(encoding="utf-8")
    assert '\nreadme = "README.md"\n' in text
    project = tomllib.loads(text)["project"]
    assert len(project["description"]) <= 120
    assert {"Homepage", "Documentation", "Repository", "Issues"} <= set(project["urls"])


def test_install_document() -> None:
    """Given docs/python.md, when it is read, then it tells how to install and build."""
    document = (ROOT / "docs" / "python.md").read_text(encoding="utf-8")
    install = document.split("\n## Install\n")[1].split("\n## ")[0]
    assert "pip install pyrmathstats\n" in install
    assert "maturin build --release" in install
    assert not re.search(r"not (yet )?published", document)
