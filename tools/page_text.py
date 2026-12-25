"""Shared text for the language pages of the t test, ANOVA and variance test functions.

Standard library only. Reads docs/pages/functions.md and the C header; writes nothing.
"""
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
FUNCTIONS = (ROOT / "docs/pages/functions.md").read_text(encoding="utf-8")
HEADER = (ROOT / "capi/include/ricemath_descriptive_stats.h").read_text(encoding="utf-8")
NEW = ("t_test_", "cohen_d", "hedges_g", "anova_one_way", "kruskal_wallis", "f_test_variances",
       "levene", "brown_forsythe", "bartlett")
GROUP_NOTE = ("The groups are one flat array `values` of all groups end to end and an array `sizes` "
              "with the length of each group; `group_count` is the number of groups.")


def new_names() -> list[str]:
    """C base names of the new functions, double form only, in header order."""
    names = re.findall(r"int32_t rm_stats_(\w+)\(", HEADER)
    return [n for n in names if n.startswith(NEW) and not n.endswith("_f32")]


def struct_fields(c_name: str) -> list[str]:
    """Field names of the result struct of one function, or an empty list for a scalar."""
    m = re.search(rf"int32_t rm_stats_{c_name}\([^;]*?RmStats(\w+Result)\s*\*out", HEADER)
    if m is None:
        return []
    body = re.search(rf"typedef struct RmStats{m[1]} \{{ (.*?) \}}", HEADER)[1]
    return re.findall(r"\w+ (\w+);", body)


def struct_name(c_name: str) -> str:
    """Type name of the result struct, or an empty string for a scalar result."""
    m = re.search(rf"int32_t rm_stats_{c_name}\([^;]*?RmStats(\w+Result)\s*\*out", HEADER)
    return m[1] if m else ""


def section(rust: str) -> str:
    """The text of one function in docs/pages/functions.md."""
    m = re.search(rf"^### {rust}\n(.*?)(?=^#{{1,3}} )", FUNCTIONS, re.M | re.S)
    return m[1]


def plain(rust: str) -> str:
    """The In plain words paragraph, exactly."""
    return re.search(r"\*\*In plain words:\*\*[ \t]*(\S.*?)(?=\n\s*\n)", section(rust), re.S)[1].strip()


def fails(rust: str) -> str:
    """The It fails when paragraph of the Rust page."""
    return re.search(r"\*\*It fails when:\*\*[ \t]*(\S.*?)(?=\n\s*\n)", section(rust), re.S)[1].strip()


def block(heading: str, signature: str, c_name: str, inputs: str, result: str, error: str) -> str:
    """One function section of a language page."""
    return (f"### {heading}\n\n`{signature}`\n\n**In plain words:** {plain(c_name)}\n\n"
            f"**Inputs:** {inputs}\n\n**Result:** {result}\n\n**It fails when:** {fails(c_name)} "
            f"{error}\n\n**Method:** The same method as the Rust function `{c_name}`; "
            "see the function reference.\n\n")


def inputs_text(c_name: str) -> str:
    """Plain description of the inputs, from the C parameters."""
    m = re.search(rf"int32_t rm_stats_{c_name}\(([^;]*?)\);", HEADER)
    params = [p for p in m[1].split(", ") if not re.search(r"(_len|detail|out)\b", p)]
    text = "; ".join(f"`{p.split()[-1].lstrip('*')}`" for p in params)
    note = f" {GROUP_NOTE}" if "sizes" in text else ""
    extra = ""
    if "variances" in text:
        extra += " `variances`: 0 pooled, 1 Welch."
    if "centre" in text:
        extra += " `centre`: 0 mean, 1 median, 2 trimmed by the fraction `trim`."
    if "scratch" in text or "work" in text:
        extra += " `scratch`, `order` and `work` are buffers that you own; see the Rust page for their sizes."
    return f"{text}. Units are those of your data; `confidence` is a fraction.{extra}{note}"
    return f"{text}. Units are those of your data; `confidence` is a fraction.{note}"
