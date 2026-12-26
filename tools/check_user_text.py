"""Check that the text that users read has no words from the work on the library.

Run: python3 -I tools/check_user_text.py [--self-test]
It fails, with file and line, on: "plan row" / "plan rows"; a task name (STATS- and at
least three more capitals words joined by "-"); "Row " or "task " before a STATS- word.
It reads the pages and the citation fields of spec/ and the doc comments of src/. It does
not read cobol/, code blocks, PROVENANCE.md, PLAN.md, docs/planning/, docs/expansion/ or
docs/sources/, because names such as RM-...-OK are real COBOL names there.
"""

import re
import sys
from collections.abc import Callable
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# Work notes under docs/ that no page links to. Each entry: relative path -> reason.
WORK_NOTES: dict[str, str] = {}

PLAN_ROW = re.compile(r"\bplan rows?\b", re.IGNORECASE)
TASK_NAME = re.compile(r"\bSTATS(?:-[A-Z0-9]+){3,}\b")
ROW_OR_TASK = re.compile(r"(?:\bRow|\btask) `?STATS-")
SPEC_FIELD = re.compile(r"^\s*-?\s*(source|via|read|locator|note)\s*:", re.IGNORECASE)
DOC_COMMENT = re.compile(r"^\s*(//!|///)")
FENCE = re.compile(r"^\s*(```|~~~)")

EXCLUDED_PREFIXES = ("cobol/", "docs/planning/", "docs/expansion/", "docs/sources/")


def check_line(text: str) -> list[str]:
    """Return the problems found in one line of text."""
    problems = []
    if PLAN_ROW.search(text):
        problems.append("plan row")
    if TASK_NAME.search(text):
        problems.append("task name")
    if ROW_OR_TASK.search(text):
        problems.append("Row or task before a STATS- name")
    return problems


def check_lines(
    lines: list[str], selector: Callable[[str], object] | None = None
) -> list[tuple[int, str]]:
    """Return (line number, problem) pairs for the lines a selector accepts."""
    found: list[tuple[int, str]] = []
    in_fence = False
    for number, line in enumerate(lines, start=1):
        if FENCE.match(line):
            in_fence = not in_fence
            continue
        if in_fence:
            continue
        if selector is not None and not selector(line):
            continue
        found.extend((number, problem) for problem in check_line(line))
    return found


def is_excluded(path: Path) -> bool:
    """Return True for the files that the check does not read."""
    rel = path.relative_to(ROOT).as_posix()
    if rel.startswith(EXCLUDED_PREFIXES):
        return True
    return rel in ("PROVENANCE.md", "PLAN.md") or rel in WORK_NOTES


def page_files() -> list[Path]:
    """Return the pages that users read."""
    files = [ROOT / "README.md", ROOT / "CHANGELOG.md"]
    files += sorted(ROOT.glob("*/README.md"))
    files += sorted((ROOT / "docs").glob("*.md"))
    for folder in ("docs/pages", "docs/guide", "docs/validation"):
        files += sorted(p for p in (ROOT / folder).rglob("*") if p.is_file())
    return [f for f in files if f.is_file() and not is_excluded(f)]


def collect_violations() -> list[tuple[Path, int, str]]:
    """Return a list of (path, line, problem) for the repository."""
    violations: list[tuple[Path, int, str]] = []
    for path in page_files():
        lines = path.read_text(encoding="utf-8", errors="replace").splitlines()
        violations.extend((path, n, p) for n, p in check_lines(lines))
    for path in sorted(ROOT.glob("spec/**/*")):
        if not path.is_file() or path.suffix not in (".yaml", ".md"):
            continue
        lines = path.read_text(encoding="utf-8", errors="replace").splitlines()
        violations.extend((path, n, p) for n, p in check_lines(lines, SPEC_FIELD.match))
    for path in sorted(ROOT.glob("src/**/*.rs")):
        lines = path.read_text(encoding="utf-8", errors="replace").splitlines()
        violations.extend((path, n, p) for n, p in check_lines(lines, DOC_COMMENT.match))
    return violations


def self_test() -> int:
    """Show that the check fails on the bad words and passes on a COBOL name."""
    cases = [
        ("see the plan row X for the rule", ["plan row"]),
        ("the plan rows of the milestone", ["plan row"]),
        ("read from STATS-STREAMING-MOMENTS-RS here", ["task name"]),
        ("task STATS-ANOVA for the table", ["Row or task before a STATS- name"]),
        ("Row `STATS-ANOVA`", ["Row or task before a STATS- name"]),
        ("COPY RM-DETAIL-OK-FILE.", []),
        ("CALL RM-MOMENTS-OK-CHECK USING WS-AREA.", []),
    ]
    for text, expected in cases:
        got = check_line(text)
        if got != expected:
            print("self-test FAILED on: " + text + " -> " + repr(got))
            return 1
    print("self-test OK: " + str(len(cases)) + " cases")
    return 0


def main(argv: list[str]) -> int:
    """Run the self-test or the check of the repository."""
    if "--self-test" in argv:
        return self_test()
    violations = collect_violations()
    for path, number, problem in violations:
        rel = path.relative_to(ROOT).as_posix()
        print(f"{rel}:{number}: user text has {problem}")
    if violations:
        return 1
    print("check_user_text: OK")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
