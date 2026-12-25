"""Given python/README.md, when checked, then its example, links and text are right for PyPI."""

import contextlib
import io
import re
import runpy
import textwrap
import tomllib
from pathlib import Path

import pyrmathstats

PYTHON_DIR = Path(__file__).resolve().parents[1]
MAX_DESCRIPTION = 120
README = (PYTHON_DIR / "README.md").read_text(encoding="utf-8")
FENCE = re.compile(r"^[ ]*```(\w+)\n(.*?)^[ ]*```", re.DOTALL | re.MULTILINE)
HEADINGS = [
    "Install",
    "Quick start",
    "Functions",
    "Errors",
    "Number types",
    "Accuracy",
    "Release notes",
    "Help",
]
FIELDS = ("In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method")


def blocks() -> list[tuple[str, str]]:
    """Return each fenced block of the page as (language, dedented text)."""
    return [(kind, textwrap.dedent(body)) for kind, body in FENCE.findall(README)]


def run_block(code: str, tmp_path: Path) -> str:
    """Run a python block and return what it prints."""
    script = tmp_path / "readme_example.py"
    script.write_text(code, encoding="utf-8")
    out = io.StringIO()
    with contextlib.redirect_stdout(out):
        runpy.run_path(str(script))
    return out.getvalue()


def test_every_example_runs_and_prints_the_text_block_after_it(tmp_path: Path) -> None:
    """Given each python block with a text block after it, when run, then it prints that text."""
    found = blocks()
    compared = 0
    for index, (kind, code) in enumerate(found):
        if kind != "python":
            continue
        printed = run_block(code, tmp_path)
        if index + 1 < len(found) and found[index + 1][0] == "text":
            assert printed == found[index + 1][1], code
            compared += 1
    assert compared >= 2 + 36 + 1


def test_every_function_has_a_complete_section() -> None:
    """Given the public functions, when the page is read, then each has a full section."""
    public = [n for n in pyrmathstats.__all__ if callable(getattr(pyrmathstats, n))]
    functions = sorted(n for n in public if not n.endswith("_f32") and n[0].islower())
<<<<<<< HEAD
    assert len(functions) == 79
=======
    assert len(functions) == 72
>>>>>>> c0011f6d0a49c923bbbeebad88b95620b328d687
    for name in functions:
        match = re.search(rf"^### `{name}`\n(.*?)(?=^#{{1,3}} )", README, re.DOTALL | re.MULTILINE)
        assert match, name
        for field in FIELDS:
            assert f"**{field}:**" in match[1], (name, field)
        assert f"`stats.{name}_f32`" in match[1], name
        assert f"[`{name}`](#{name})" in README, name


def test_pyproject_uses_the_readme_file_and_has_the_urls() -> None:
    """Given pyproject.toml, when read, then it names the readme file, a short text, the URLs."""
    text = (PYTHON_DIR / "pyproject.toml").read_text(encoding="utf-8")
    assert 'readme = "README.md"' in text
    project = tomllib.loads(text)["project"]
    assert project["readme"] == "README.md"
    assert len(project["description"]) <= MAX_DESCRIPTION
    for key in ("Homepage", "Documentation", "Repository", "Issues"):
        assert project["urls"][key].startswith("https://")


def test_every_link_is_absolute() -> None:
    """Given the readme, when its links are read, then each target is absolute or in-page."""
    targets = re.findall(r"\]\(([^)]*)\)", README)
    assert targets
    anchors = set(re.findall(r"^### `(\w+)`", README, re.MULTILINE))
    assert all(t[1:] in anchors for t in targets if t.startswith("#"))
    assert all(target.startswith(("https://", "#")) for target in targets)


def test_first_line_sections_and_install_command() -> None:
    """Given the readme, when read, then the title, the sections and the install text match."""
    assert README.splitlines()[0] == "# pyrmathstats"
    headings = re.findall(r"^## (.*)$", README, re.MULTILINE)
    assert headings == HEADINGS
    assert "pip install pyrmathstats" in README


def test_no_repository_work_text() -> None:
    """Given the readme, when searched, then no text about work on the repository is present."""
    for banned in ("factory-progress", "dev-0", "owner", "path/to/"):
        assert banned not in README
