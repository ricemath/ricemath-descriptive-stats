"""Add missing function sections to the C, R, COBOL and Ada pages from docs/pages/functions.md.

Run: python3 tools/pagegen/add_sections.py
Each new section takes its words from the shared page and its call from the source of the language.
A function that the source of the language lacks goes on the "Not in this language" line.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
from check_pages import STRICT_NAMES, normalize, plain

SECTION = r"^### +`?(\w+)`?[^\n]*\n(.*?)(?=^#{1,3} |\Z)"


def shared() -> dict[str, tuple[str, str]]:
    """Return {name: (snake name, body)} in the order of the shared page."""
    text = (ROOT / "docs/pages/functions.md").read_text(encoding="utf-8")
    out = {}
    for m in re.finditer(SECTION, text, re.MULTILINE | re.DOTALL):
        out[normalize(m[1])] = (m[1], m[2])
    return out


def labelled(body: str, label: str) -> str:
    """Return the text after a bold label up to the next bold label or example."""
    pattern = rf"\*\*{label}:\*\*[ \t]*\n?(.*?)(?=\n\*\*[A-Z][\w ]*:\*\*|\Z)"
    found = re.search(pattern, body, re.DOTALL)
    return found[1].strip() if found else ""


def flat(text: str) -> str:
    """Join lines of a bullet list into one paragraph."""
    return " ".join(line.lstrip("- ").strip() for line in text.splitlines() if line.strip())


def c_decl(snake: str) -> str:
    """Find the C declaration of the double form."""
    for h in sorted((ROOT / "capi/include").glob("*.h")):
        m = re.search(rf"^([^\n(]*\brm_stats_{snake}\([^;]*\));", h.read_text(encoding="utf-8"), re.MULTILINE)
        if m:
            return m[1].strip()
    return ""


def r_sig(snake: str) -> str:
    """Find the R function header."""
    for f in sorted((ROOT / "r/R").glob("*.R")):
        text = f.read_text(encoding="utf-8")
        m = re.search(rf"^rm_{snake} <- function\(", text, re.MULTILINE)
        if m:
            depth, i = 1, m.end()
            while depth:
                depth += {"(": 1, ")": -1}.get(text[i], 0)
                i += 1
            return f"rm_{snake}(" + re.sub(r"\s+", " ", text[m.end() : i - 1]).strip() + ")"
    return ""


def ada_sig(snake: str) -> tuple[str, str]:
    """Find the Ada subprogram declaration and its package."""
    ada = "_".join(w.capitalize() for w in snake.split("_"))
    for f in sorted((ROOT / "ada/src").glob("*.ads")):
        text = f.read_text(encoding="utf-8")
        m = re.search(rf"^\s*((?:procedure|function) {ada}\b.*?;)", text, re.MULTILINE | re.DOTALL)
        if m:
            found = re.search(r"^(?:generic\s+.*?)?package ([\w.]+)", text, re.MULTILINE | re.DOTALL)
            pkg = found[1] if found else ""
            return re.sub(r"\s+", " ", m[1]), pkg
    return "", ""


def build(lang: str, snake: str, body: str) -> str | None:
    """Return the section text, or None when the source of the language lacks the function."""
    words = plain(body)
    inputs, result = flat(labelled(body, "Inputs")), labelled(body, "Result")
    fails = labelled(body, "It fails when")
    if lang == "c":
        decl = c_decl(snake)
        if not decl:
            return None
        names = re.findall(r"(\w+)(?:\[\])?\s*(?:,|\)$)", decl)
        return (
            f"### `{snake}`\n\n- **In plain words:** {words}\n\n"
            f"- **Call:** `{decl};` The single-precision twin is `rm_stats_{snake}_f32`. "
            f"It uses `float` for data, scalars and numeric results.\n\n"
            f"- **Inputs:** Arguments in order: {', '.join(f'`{n}`' for n in names[:-0 or None])}. "
            f"{inputs} A length argument counts elements, not bytes. `detail` may be null.\n\n"
            f"- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means "
            f"success and `out` holds the result. {result}\n\n"
            f"- **Errors:** The code is not zero when the call fails; its low 8 bits are the "
            f"error kind. {fails}\n\n"
        )
    if lang == "r":
        sig = r_sig(snake)
        if not sig:
            return None
        return (
            f"### {snake}\n\n```r\n{sig}\n```\n\n**In plain words:** {words}\n\n"
            f"**Inputs:** {inputs} `single = TRUE` uses the single-precision functions.\n\n"
            f"**Result:** {result}\n\n**It fails when:** {fails} R stops with an error that names the kind.\n\n"
        )
    if lang == "cobol":
        decl = c_decl(snake)
        if not decl:
            return None
        names = re.findall(r"(\w+)(?:\[\])?\s*(?:,|\)$)", decl)
        return (
            f"### {snake}\n\n**In plain words:** {words}\n\n"
            f"**Call:** `CALL STATIC \"rm_stats_{snake}\" USING ... RETURNING RC`; "
            f"arguments: {', '.join(names)}. Pass numbers BY VALUE and records or arrays BY REFERENCE. "
            f"The result records are in the copybooks `RMSTATS-RESULTS` and `RMSTATS-REGRESSION`.\n\n"
            f"**Inputs:** {inputs}\n\n**Result:** {result}\n\n"
            f"**It fails when:** {fails} `RC` is not zero and `RM-DETAIL-FIELD` names the cause.\n\n"
        )
    sig, pkg = ada_sig(snake)
    if not sig:
        return None
    title = "_".join(w.capitalize() for w in snake.split("_"))
    return (
        f"### {title}\n\n**In plain words:** {words}\n\n**Ada call:** in `{pkg}`: `{sig}`\n\n"
        f"**Inputs:** {inputs}\n\n**Result:** {result}\n\n**It fails when:** {fails}\n\n"
    )


def insert(text: str, order: list[str], norm: str, section: str, go: bool = False) -> str:
    """Put a section after the nearest earlier function of the shared order."""
    spans = {}
    for m in re.finditer(SECTION, text, re.MULTILINE | re.DOTALL):
        spans.setdefault(normalize(m[1]), m.end())
    i = order.index(norm)
    for prev in reversed(order[:i]):
        if prev in spans:
            return text[: spans[prev]] + section + text[spans[prev] :]
    return text[: max(spans.values())] + section + text[max(spans.values()) :]


def fix_plain(text: str, canonical: dict[str, str]) -> str:
    """Set the In plain words paragraph of a present section to the shared words."""
    for m in list(re.finditer(SECTION, text, re.MULTILINE | re.DOTALL))[::-1]:
        n = normalize(m[1])
        if n in STRICT_NAMES and n in canonical and plain(m[2]) and plain(m[2]) != canonical[n]:
            body = m[2].replace(plain(m[2]), canonical[n], 1)
            text = text[: m.start(2)] + body + text[m.end(2) :]
    return text


def main() -> None:
    """Edit the four pages."""
    ref = shared()
    order = list(ref)
    canonical = {n: plain(b) for n, (_, b) in ref.items()}
    pages = {"c": "docs/c-api.md", "r": "r/README.md", "cobol": "cobol/README.md", "ada": "docs/ada.md"}
    for lang, rel in pages.items():
        path = ROOT / rel
        text = path.read_text(encoding="utf-8")
        have = {normalize(m[1]) for m in re.finditer(SECTION, text, re.MULTILINE | re.DOTALL)}
        absent = []
        text = fix_plain(text, canonical)
        for norm in order:
            if norm not in STRICT_NAMES or norm in have:
                continue
            snake, body = ref[norm]
            sec = build(lang, snake, body)
            if sec is None:
                absent.append(snake)
            else:
                text = insert(text, order, norm, sec)
        if absent:
            extra = ", ".join(absent)
            if re.search(r"^Not in this language: .+$", text, re.MULTILINE):
                text = re.sub(
                    r"^(Not in this language: .+)$", lambda k, extra=extra: f"{k[1]}, {extra}", text, 1, re.MULTILINE
                )
            else:
                text += f"\nNot in this language: {extra}\n"
        path.write_text(text, encoding="utf-8")
        print(rel, "absent:", absent)


if __name__ == "__main__":
    main()
