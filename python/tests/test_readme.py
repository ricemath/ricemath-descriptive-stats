"""Given python/README.md, when checked, then its examples, links and text are right for PyPI."""

import contextlib
import io
import re
import runpy
import tomllib
from pathlib import Path

import pyrmathstats as stats

PYTHON_DIR = Path(__file__).resolve().parents[1]
MAX_DESCRIPTION = 120
README = (PYTHON_DIR / "README.md").read_text(encoding="utf-8")
FENCE = re.compile(r"```(\w+)\n(.*?)```", re.DOTALL)
SECTIONS = [
    "Install",
    "Quick start",
    "Functions",
    "Errors",
    "Number types",
    "Accuracy",
    "Release notes",
    "Help",
]


def example_pairs() -> list[tuple[str, str]]:
    """Return each python block that a text block follows, with that text block."""
    blocks = FENCE.findall(README)
    return [
        (blocks[i][1], blocks[i + 1][1])
        for i in range(len(blocks) - 1)
        if blocks[i][0] == "python" and blocks[i + 1][0] == "text"
    ]


def test_every_example_prints_the_documented_output(tmp_path: Path) -> None:
    """Given each python block with a text block after it, when run, then it prints that text."""
    pairs = example_pairs()
    assert len(pairs) >= 2 + len(stats.__all__)
    for index, (code, expected) in enumerate(pairs):
        script = tmp_path / f"readme_example_{index}.py"
        script.write_text(code, encoding="utf-8")
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            runpy.run_path(str(script))
        assert out.getvalue() == expected, code


def test_each_public_function_has_one_section_with_all_fields() -> None:
    """Given the public functions, when the readme is read, then each has a full section."""
    parts = re.split(r"^### `(\w+)`\n", README, flags=re.MULTILINE)
    found = dict(zip(parts[1::2], parts[2::2], strict=True))
    assert sorted(found) == sorted(stats.__all__)
    for name, body in found.items():
        body = re.split(r"^## ", body, flags=re.MULTILINE)[0]
        for label in ("In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method"):
            assert f"**{label}:**" in body, f"{name}: {label}"
        assert f"`{name}_f32`" in body
        assert "```python" in body
        assert f"(#{name})" in README


def test_pyproject_uses_the_readme_file_and_has_the_urls() -> None:
    """Given pyproject.toml, when read, then it names the readme, a short text and the URLs."""
    text = (PYTHON_DIR / "pyproject.toml").read_text(encoding="utf-8")
    project = tomllib.loads(text)["project"]
    assert project["readme"] == "README.md"
    assert len(project["description"]) <= MAX_DESCRIPTION
    assert project["keywords"]
    assert not any(c.startswith("License ::") for c in project["classifiers"])
    for key in ("Homepage", "Documentation", "Repository", "Issues", "Changelog"):
        assert project["urls"][key].startswith("https://github.com/ricemath/")


def test_every_link_is_absolute_or_inside_the_page() -> None:
    """Given the readme, when its links are read, then each starts with https or is a # link."""
    targets = re.findall(r"\]\(([^)]*)\)", README)
    assert targets
    assert all(t.startswith(("https://", "#")) for t in targets)
    anchors = set(re.findall(r"^#+ `?(\w+)`?$", README, re.M))
    for target in targets:
        if target.startswith("#"):
            assert target[1:] in anchors, target


def test_title_sections_and_install_command() -> None:
    """Given the readme, when read, then the title, the sections and the install text match."""
    lines = README.splitlines()
    assert lines[0] == "# pyrmathstats"
    assert lines[2].startswith("**Languages:**")
    assert re.findall(r"^## (.*)$", README, re.MULTILINE) == SECTIONS
    assert "pip install pyrmathstats" in README
    assert "<!-- user-page -->" in lines
    assert "justanyone.com" in README


def test_no_repository_work_text() -> None:
    """Given the readme, when searched, then no text about work on the repository is present."""
    for banned in ("factory-progress", "dev-0", "owner", "path/to/", "ctypes", "pyo3"):
        assert banned not in README
