#!/usr/bin/env python3
"""Fail when text that a user reads has words from the work on the library.

Checked: README.md, CHANGELOG.md, */README.md, docs/*.md, docs/pages/, docs/guide/,
docs/validation/, the citation fields of spec/*.yaml (source, via, read, locator, note)
and the doc comments of src/*.rs. Fenced code blocks are skipped.

Not checked: cobol/, PROVENANCE.md, PLAN.md, docs/planning/, docs/expansion/,
docs/sources/. Their names (for example RM-...-OK in COBOL) are real names there.

Failures: `plan row` or `plan rows`; a task name (STATS- and at least three more
words in capitals joined by "-"); `Row ` or `task ` before such a name.

The key `row:` of a spec file stays: it is not a citation field, so it is not read.

Usage: check_user_text.py [--self-test]
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# Work notes in docs/ that no page links to. Each entry has a reason.
# The list is empty: every top-level docs/*.md file is a page or a linked guide.
WORK_NOTES: dict[str, str] = {}

EXCLUDED_DIRS = ("cobol", "docs/planning", "docs/expansion", "docs/sources")
TEXT_SUFFIXES = {".md", ".html", ".txt", ".rst"}
CITATION_KEYS = re.compile(r"^\s*(source|via|read|locator|note):")
FENCE = re.compile(r"^\s*(```|~~~)")

PLAN_ROW = re.compile(r"\bplan rows?\b", re.IGNORECASE)
TASK_NAME = re.compile(r"\bSTATS-[A-Z0-9]+(?:-[A-Z0-9]+){2,}\b")
ROW_OR_TASK = re.compile(r"(?i:\b(?:row|task)):?\s+`?STATS-[A-Z0-9-]*")

MESSAGES = (
    (PLAN_ROW, "plan row"),
    (TASK_NAME, "task name"),
    (ROW_OR_TASK, "Row or task before a task name"),
)


def problems_in_line(text: str) -> list[str]:
    """Return the kinds of user-text problem found in one line."""
    return [message for pattern, message in MESSAGES if pattern.search(text)]


def is_excluded(path: Path) -> bool:
    rel = path.relative_to(ROOT).as_posix()
    return any(rel == d or rel.startswith(d + "/") for d in EXCLUDED_DIRS)


def markdown_lines(path: Path):
    """Yield (line number, text) outside fenced code blocks."""
    fenced = False
    for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if FENCE.match(line):
            fenced = not fenced
            continue
        if not fenced:
            yield number, line


def citation_lines(path: Path):
    for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if CITATION_KEYS.match(line):
            yield number, line


def doc_comment_lines(path: Path):
    """Yield (line number, text) of `//!` and `///` comments outside fenced blocks."""
    fenced = False
    for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        stripped = line.lstrip()
        if not (stripped.startswith("//!") or stripped.startswith("///")):
            continue
        text = stripped[3:]
        if FENCE.match(text):
            fenced = not fenced
            continue
        if not fenced:
            yield number, text


def user_files() -> list[tuple[Path, str]]:
    """Return (path, kind) for each file that a user reads."""
    found: list[tuple[Path, str]] = []
    for name in ("README.md", "CHANGELOG.md"):
        if (ROOT / name).is_file():
            found.append((ROOT / name, "markdown"))
    for path in sorted(ROOT.glob("*/README.md")):
        found.append((path, "markdown"))
    for path in sorted(ROOT.glob("docs/*.md")):
        found.append((path, "markdown"))
    for folder in ("docs/pages", "docs/guide", "docs/validation"):
        base = ROOT / folder
        if base.is_dir():
            for path in sorted(base.rglob("*")):
                if path.is_file() and path.suffix in TEXT_SUFFIXES:
                    found.append((path, "markdown"))
    for path in sorted((ROOT / "spec").rglob("*.yaml")):
        found.append((path, "citation"))
    for path in sorted((ROOT / "src").rglob("*.rs")):
        found.append((path, "doc"))
    return [(p, kind) for p, kind in found if not is_excluded(p) and p.relative_to(ROOT).as_posix() not in WORK_NOTES]


def scan() -> list[str]:
    failures: list[str] = []
    for path, kind in user_files():
        if kind == "markdown":
            lines = markdown_lines(path)
        elif kind == "citation":
            lines = citation_lines(path)
        else:
            lines = doc_comment_lines(path)
        for number, text in lines:
            for message in problems_in_line(text):
                rel = path.relative_to(ROOT).as_posix()
                failures.append(f"{rel}:{number}: {message}: {text.strip()}")
    return failures


def self_test() -> None:
    assert problems_in_line("see the plan row for this"), "plan row must fail"
    assert problems_in_line("the plan rows of the table"), "plan rows must fail"
    assert problems_in_line("Row `STATS-HISTOGRAM-DENSITY-AUTOCORRELATION-RS`."), "Row task must fail"
    assert problems_in_line("Row: `STATS-LINEAR-REGRESSION-RS`."), "Row: task must fail"
    assert problems_in_line("task STATS-T-TESTS-RS (read there)"), "task before name must fail"
    assert problems_in_line("name STATS-ANOVA-AND-KRUSKAL-WALLIS-RS alone"), "bare task name must fail"
    assert not problems_in_line("the COBOL name RM-ADD-OK is real"), "COBOL name must pass"
    assert not problems_in_line("Row `CORRELATION` is a module name"), "plain row name must pass"
    assert not problems_in_line("The specification is in `spec/autocorr.yaml`."), "clean text must pass"
    print("check_user_text self-test: ok")


def main() -> int:
    if "--self-test" in sys.argv:
        self_test()
        return 0
    failures = scan()
    for failure in failures:
        print(failure)
    if failures:
        print(f"check_user_text: {len(failures)} user-text problem(s)")
        return 1
    print("check_user_text: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
