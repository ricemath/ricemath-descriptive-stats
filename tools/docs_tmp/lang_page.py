"""Edit a language page: drop the count-test names from its "Not in this language" line and add a section.

Usage: lang_page.py PAGE SECTION_FILE [MORE_PAGES_FOR_REMOVAL_ONLY...]
The section goes before the first line that starts with "## Release notes" or at the end of the file.
"""
import re
import sys
from pathlib import Path

NAMES = {"chi_square_gof", "chi_square_gof_uniform", "chi_square_independence", "g_test_gof",
         "g_test_independence", "expected_counts", "cramers_v", "phi_coefficient", "mcnemar",
         "p_adjust", "reject"}


def drop(text: str) -> str:
    """Remove the names from the lines that start with "Not in this language:"."""
    out = []
    for line in text.split("\n"):
        if line.startswith("Not in this language:"):
            names = [n.strip() for n in line.split(":", 1)[1].split(",")]
            names = [n for n in names if n not in NAMES]
            line = "Not in this language: " + ", ".join(names)
        out.append(line)
    return "\n".join(out)


def main() -> None:
    """Apply to each page."""
    page = Path(sys.argv[1])
    text = drop(page.read_text())
    section = Path(sys.argv[2]).read_text().rstrip() + "\n\n"
    if "## Count tests and p-value adjustments" not in text:
        i = text.find("## Release notes")
        text = text[:i] + section + text[i:] if i >= 0 else text.rstrip() + "\n\n" + section
    page.write_text(text)
    for extra in sys.argv[3:]:
        p = Path(extra)
        p.write_text(drop(p.read_text()))


main()
