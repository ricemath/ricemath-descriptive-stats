"""Source register check and writer (standard library only).

python3 -I tools/bibliography.py --check   fails with a name and what to write
python3 -I tools/bibliography.py --write   writes works.bib, docs/pages/bibliography.md,
                                           the "# References" part of rustdoc, one README line
Optional second argument: a root folder (used by the tests on a small sample).
"""

import re
import sys
import tomllib
from pathlib import Path
from typing import Any

Dict = dict[str, Any]
Entry = tuple[str, Dict]

READ_STATES = ("direct", "via", "none")
KINDS = (
    "published",
    "textbook",
    "derived",
    "definition",
    "algorithm",
    "constants",
    "same-as",
)
RANK = {"none": 0, "via": 1, "direct": 2}
FN_RE = re.compile(r"^pub fn (\w+)", re.MULTILINE)
README_MARK = "<!-- bibliography-line -->"


def load(root: Path) -> tuple[Dict, Dict, dict[str, str], set[str]]:
    """Read the register files under root."""
    reg = root / "docs/bibliography"
    works = tomllib.loads((reg / "works.toml").read_text())
    funcs = tomllib.loads((reg / "functions.toml").read_text())
    gaps = {}
    miss = root / "docs/missing-citations.txt"
    for line in miss.read_text().splitlines():
        if line.strip():
            name, _, reason = line.partition("\t")
            gaps[name] = reason
    first = {
        x.strip()
        for x in (reg / "first-gaps.txt").read_text().splitlines()
        if x.strip()
    }
    return works, funcs, gaps, first


def src_text(root: Path) -> dict[Path, str]:
    """Return the text of each Rust source file."""
    out = {}
    for p in sorted((root / "src").rglob("*.rs")):
        out[p] = p.read_text()
    return out


def public_functions(root: Path) -> set[str]:
    """Return the names of all public functions in src/."""
    names = set()
    for text in src_text(root).values():
        names.update(FN_RE.findall(text))
    return names


def fn_exists(root: Path, name: str) -> bool:
    """Tell if a function or type of this name is in src/."""
    short = name.rsplit("::", 1)[-1]
    if short == "*":
        return any(
            re.search(r"\b(struct|enum) " + re.escape(name.split("::", 1)[0]) + r"\b", t)
            for t in src_text(root).values()
        )
    return any(
        re.search(r"\bfn " + re.escape(short) + r"\b", t)
        for t in src_text(root).values()
    )


def slug(heading: str) -> str:
    """Return the anchor of a heading."""
    s = heading.strip().lower()
    return re.sub(r"[^\w\- ]", "", s).replace(" ", "-")


def method_section(root: Path, ref: str) -> str | None:
    """Return the text of the section named by 'docs/methods/x.md#heading', or None."""
    path, _, anchor = ref.partition("#")
    f = root / path
    if not anchor or not f.is_file():
        return None
    lines = f.read_text().splitlines()
    for i, line in enumerate(lines):
        m = re.match(r"^(#+)\s+(.*)$", line)
        if m and slug(m.group(2)) == anchor:
            level = len(m.group(1))
            body = []
            for nxt in lines[i + 1 :]:
                m2 = re.match(r"^(#+)\s", nxt)
                if m2 and len(m2.group(1)) <= level:
                    break
                body.append(nxt)
            return "\n".join(body)
    return None


def is_complete(
    root: Path, name: str, entry: Dict, funcs: Dict, seen: tuple[str, ...] = ()
) -> bool:
    """Tell if an entry shows a complete source and method."""
    kind = entry.get("kind")
    if kind == "same-as":
        other = entry.get("of")
        if other in seen or other not in funcs:
            return False
        return is_complete(root, other, funcs[other], funcs, (*seen, name))
    refs = entry.get("refs", [])
    section = method_section(root, entry.get("method", ""))
    if kind in ("definition", "derived"):
        if section is None or not section.strip():
            return False
        return kind == "definition" or "derivation" in section.lower()
    good = [
        r
        for r in refs
        if r.get("read") in ("direct", "via")
        and r.get("locator", "missing") not in ("", "missing")
    ]
    return section is not None and len(good) >= 1


def spec_citation_faults(root: Path, works: Dict) -> list[str]:
    """List the faults in the citations of the spec files."""
    faults = []
    for f in sorted((root / "spec").glob("*.yaml")):
        blocks = re.split(r"\n  - source:", f.read_text())[1:]
        for b in blocks:
            w = re.search(r"^    work:\s*(\S+)", b, re.MULTILINE)
            if not w:
                continue
            key = w.group(1).strip("\"'")
            r = re.search(r"^    read:\s*(\w+)", b, re.MULTILINE)
            state = r.group(1) if r else "none"
            if key not in works:
                faults.append(
                    f"{f.name}: citation names work {key}, which is not in works.toml"
                )
                continue
            reg = works[key].get("read_state", "none")
            if RANK.get(state, 0) > RANK.get(reg, 0):
                faults.append(
                    f"{f.name}: citation of {key} says read {state}; the register says {reg}"
                )
    return faults


def _ref_faults(name: str, r: Dict, works: Dict) -> list[str]:
    w = r.get("work")
    rd = r.get("read")
    out = []
    if w not in works:
        out.append(f"{name}: ref names work '{w}', which is not in works.toml")
    if rd not in READ_STATES:
        out.append(f"{name}: ref to {w} needs read = direct, via or none")
    if rd == "via" and r.get("via") not in works:
        out.append(
            f"{name}: ref to {w} has read via; write 'via' = the key of the work that was read"
        )
    if rd in ("direct", "via"):
        if r.get("locator", "missing") in ("", "missing"):
            out.append(
                f"{name}: ref to {w} is {rd} and needs a locator (page, section or equation)"
            )
        if w in works and works[w].get("read_state", "none") == "none":
            out.append(f"{name}: ref to {w} says read {rd}; the register says none")
    return out


def _kind_faults(root: Path, name: str, entry: Dict, funcs: Dict) -> list[str]:
    kind = entry.get("kind")
    out = []
    if kind not in KINDS:
        out.append(f"{name}: kind must be one of {', '.join(KINDS)}")
    if kind == "same-as":
        if entry.get("of") not in funcs:
            out.append(
                f"{name}: same-as needs 'of' = the plain function that has an entry"
            )
    else:
        m = entry.get("method", "")
        if method_section(root, m) is None:
            out.append(
                f"{name}: method section '{m}' is missing; write the heading in docs/methods/"
            )
    return out


def _entry_faults(root: Path, name: str, entry: Dict, ctx: tuple[Dict, Dict, Dict]) -> list[str]:
    funcs, works, gaps = ctx
    out = []
    if not fn_exists(root, name):
        out.append(f"{name}: name does not exist in src/; remove the entry or fix the name")
    out += _kind_faults(root, name, entry, funcs)
    for r in entry.get("refs", []):
        out += _ref_faults(name, r, works)
    done = is_complete(root, name, entry, funcs)
    if done and name in gaps:
        out.append(
            f"{name}: complete function is in docs/missing-citations.txt; remove the line"
        )
    if not done and name not in gaps:
        out.append(
            f"{name}: not complete and not in docs/missing-citations.txt; "
            f"add 'name<TAB>reason' or write the missing locator or derivation"
        )
    return out


def _gap_faults(root: Path, gaps: Dict, first: set[str]) -> list[str]:
    out = []
    for name in gaps:
        if name not in first:
            out.append(
                f"{name}: gap name is not in docs/bibliography/first-gaps.txt "
                "(the list only gets shorter)"
            )
        if not fn_exists(root, name):
            out.append(f"{name}: gap name does not exist in src/")
    return out


def check(root: Path) -> list[str]:
    """Return the faults of the register."""
    works, funcs, gaps, first = load(root)
    faults = [
        f"{name}: public function has no entry; add it to docs/bibliography/functions.toml "
        f"or to docs/missing-citations.txt"
        for name in sorted(public_functions(root))
        if name not in funcs and name not in gaps
    ]
    for name, entry in funcs.items():
        faults += _entry_faults(root, name, entry, (funcs, works, gaps))
    faults += _gap_faults(root, gaps, first)
    faults += spec_citation_faults(root, works)
    for rel, text in generated(root, works, funcs).items():
        p = root / rel
        if not p.is_file() or p.read_text() != text:
            faults.append(
                f"{rel}: differs from the output of --write; run tools/bibliography.py --write"
            )
    return faults


def work_line(w: Dict) -> str:
    """Return the one line that names a work."""
    authors = "; ".join(w.get("authors", []))
    parts = [
        str(authors),
        f"({w['year']})" if "year" in w else "",
        f"{w.get('title', '')}.",
    ]
    if w.get("container"):
        c = w["container"]
        if w.get("volume"):
            c += f" {w['volume']}"
        if w.get("issue"):
            c += f"({w['issue']})"
        if w.get("pages"):
            c += f", {w['pages']}"
        parts.append(c + ".")
    if w.get("doi"):
        parts.append(f"doi:{w['doi']}")
    if w.get("url"):
        parts.append(w["url"])
    return " ".join(p for p in parts if p)


def users(funcs: Dict) -> dict[Any, list[Entry]]:
    """Map each work to the functions that use it."""
    use = {}
    for name, e in funcs.items():
        for r in e.get("refs", []):
            use.setdefault(r.get("work"), []).append((name, r))
    return use


READ_WORDS = {
    "direct": "read by the author of the function",
    "via": "taken from another text; the work itself was not read",
    "none": "not read",
}


def refs_block(e: Dict, works: Dict) -> list[str]:
    """Return the rustdoc References lines of one entry."""
    lines = ["/// # References", "///"]
    lines.append(
        f"/// Method: `{e['method']}`."
        if e.get("method")
        else f"/// Same as `{e.get('of')}`."
    )
    for r in e.get("refs", []):
        w = works.get(r.get("work"), {})
        loc = r.get("locator", "missing")
        lines.append(
            f"/// - {w.get('authors', ['?'])[0]} ({w.get('year', 'n.d.')}), {w.get('title', '')}; "
            f"locator: {loc}; {READ_WORDS.get(r.get('read'), '?')}."
        )
    return lines


def apply_refs(text: str, funcs_here: list[Entry], works: Dict) -> str:
    """Put the References block in the rustdoc of each function."""
    lines = text.split("\n")
    for name, e in funcs_here:
        short = name.rsplit("::", 1)[-1]
        idx = next(
            (
                i
                for i, ln in enumerate(lines)
                if re.match(r"^\s*pub fn " + re.escape(short) + r"\b", ln)
            ),
            None,
        )
        if idx is None:
            continue
        indent = lines[idx][: len(lines[idx]) - len(lines[idx].lstrip())]
        top = idx
        while top > 0 and (
            lines[top - 1].strip().startswith("#[")
            or lines[top - 1].strip().startswith("///")
        ):
            top -= 1
        # drop an old block
        doc_end = idx
        while doc_end > top and lines[doc_end - 1].strip().startswith("#["):
            doc_end -= 1
        start = next(
            (j for j in range(top, doc_end) if lines[j].strip() == "/// # References"),
            None,
        )
        if start is not None:
            end = start + 1
            while (
                end < doc_end
                and lines[end].strip().startswith("///")
                and not lines[end].strip().startswith("/// # ")
            ):
                end += 1
            del lines[start:end]
            doc_end -= end - start
        block = [indent + b for b in refs_block(e, works)]
        if doc_end > top and lines[doc_end - 1].strip() != "///":
            block = [indent + "///", *block]
        lines[doc_end:doc_end] = block
    return "\n".join(lines)


def generated(root: Path, works: Dict, funcs: Dict) -> dict[str, str]:
    """Return each generated file: path and text."""
    out = {}
    bib = []
    for key in sorted(works):
        w = works[key]
        bib.append(
            f"@misc{{{key},\n  author = {{{' and '.join(w.get('authors', []))}}},\n"
            f"  title = {{{w.get('title', '')}}},\n  year = {{{w.get('year', 'n.d.')}}},\n"
            + (f"  doi = {{{w['doi']}}},\n" if w.get("doi") else "")
            + "}\n"
        )
    out["docs/bibliography/works.bib"] = "\n".join(bib)
    use = users(funcs)
    page = [
        "# Bibliography",
        "",
        "Each work, the functions that use it and whether its text was read.",
        "",
    ]
    for key in sorted(works):
        w = works[key]
        page += [
            f"## {key}",
            "",
            work_line(w),
            "",
            f"Read state: {READ_WORDS[w.get('read_state', 'none')]}. "
            f"Checked: {w.get('checked', 'no')}.",
            "",
        ]
        names = sorted({n for n, _ in use.get(key, [])})
        page.append(
            "Used by: "
            + (", ".join(f"`{n}`" for n in names) if names else "no function")
            + "."
        )
        page.append("")
    out["docs/pages/bibliography.md"] = "\n".join(page)
    for p, text in src_text(root).items():
        mine = [
            (n, e)
            for n, e in funcs.items()
            if e.get("kind") != "same-as"
            and re.search(
                r"^\s*pub fn " + re.escape(n.rsplit("::", 1)[-1]) + r"\b",
                text,
                re.MULTILINE,
            )
        ]
        if mine:
            new = apply_refs(text, mine, works)
            if new != text:
                out[str(p.relative_to(root))] = new
    return out


def counts(root: Path) -> tuple[int, int, int, int]:
    """Return the counts of public functions, complete, gaps and works."""
    works, _funcs, gaps, _ = load(root)
    pub = public_functions(root)
    return len(pub), len(pub) - len(gaps), len(gaps), len(works)


def readme_line(root: Path) -> str:
    """Return the README line."""
    total, done, gap, nworks = counts(root)
    return (
        f"Sources: {done} of {total} public functions show a complete source and method; {gap} are in "
        f"[docs/missing-citations.txt](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/missing-citations.txt); {nworks} works are listed in "
        f"[docs/pages/bibliography.md](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/pages/bibliography.md)."
    )


def write(root: Path) -> None:
    """Write the generated files."""
    works, funcs, _gaps, _ = load(root)
    for rel, text in generated(root, works, funcs).items():
        (root / rel).write_text(text)
    readme = root / "README.md"
    if readme.is_file():
        t = readme.read_text()
        line = f"{README_MARK}\n{readme_line(root)}\n"
        if README_MARK in t:
            t = re.sub(re.escape(README_MARK) + r"\n[^\n]*\n", lambda _m: line, t)
        else:
            cut = t.rfind("---\n**[justanyone.com]")
            cut = len(t) if cut < 0 else cut
            t = t[:cut] + line + "\n" + t[cut:]
        readme.write_text(t)


def main(argv: list[str]) -> int:
    """Run the command."""
    root = Path(argv[2]) if len(argv) > 2 else Path(__file__).resolve().parent.parent
    if len(argv) > 1 and argv[1] == "--check":
        faults = check(root)
        for f in faults:
            print("bibliography: " + f)
        if not faults:
            print("bibliography: ok")
        return 1 if faults else 0
    if len(argv) > 1 and argv[1] == "--write":
        write(root)
        return 0
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv))
