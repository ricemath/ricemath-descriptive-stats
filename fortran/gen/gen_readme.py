"""Write fortran/README.md and cobol/README.md from docs/pages/functions.md and the C header.

Run from the repository root: python3 -I fortran/gen/gen_readme.py
The example output files come from running the example of each language.
"""

import importlib
import re
import sys
from pathlib import Path

ROOT = Path.cwd()
sys.path.insert(0, str(ROOT / "tools"))
cp = importlib.import_module("check_pages")

HEADER = ROOT / "capi/include/ricemath_descriptive_stats.h"
PROTO = re.compile(r"^int32_t rm_stats_(\w+)\((.*?)\); /\*", re.MULTILINE)
KEEP = ("Inputs", "Result", "It fails when")


def reference() -> dict[str, tuple[str, str]]:
    """Map a normalised name to its title and the text of its function section."""
    text = (ROOT / "docs/pages/functions.md").read_text(encoding="utf-8")
    found = {}
    for m in re.finditer(r"^### +`?(\w+)`?[^\n]*\n(.*?)(?=^#{1,3} |\Z)", text, re.MULTILINE | re.DOTALL):
        found[cp.normalize(m[1])] = (m[1], m[2])
    return found


def field(body: str, label: str) -> str:
    """Return one labelled paragraph of a function section, or an empty text."""
    m = re.search(rf"\*\*{label}:\*\*[ \t]*(.*?)(?=\n\s*\n|\n\*\*|\Z)", body, re.DOTALL)
    return m[1].strip() if m else ""


def build(lang: str, example_code: str, example_out: str) -> str:
    """Return the text of one user page."""
    ref = reference()
    c_funcs = {}
    for m in PROTO.finditer(HEADER.read_text(encoding="utf-8")):
        name = m[1]
        if name.endswith("_f32") or name.startswith("error_kind"):
            continue
        c_funcs[cp.normalize(name)] = (name, [a.strip().split()[-1] for a in m[2].split(",")])
    canonical = {}
    for name in cp.public_names(ROOT):
        n = cp.normalize(name)
        if n in ref:
            canonical[n] = ref[n]
    sections, missing = [], []
    for n in sorted(canonical):
        title, body = canonical[n]
        if n not in c_funcs:
            missing.append(title)
            continue
        cname, args = c_funcs[n]
        plain = cp.plain(body)
        if lang == "Fortran":
            names = [a.strip("*") for a in args if not a.endswith("_len") and a != "detail"]
            names = ["res" if a == "out" else a for a in names]
            call = f"call rm_{cname}({', '.join(names + ['status'])})"
        else:
            call = f"CALL STATIC \"rm_stats_{cname}\" USING ... RETURNING RC"
        lines = [f"### {title}", "", f"**In plain words:** {plain}", "", f"**Call:** `{call}`"]
        for label in KEEP:
            text = field(body, label)
            if text:
                lines += ["", f"**{label}:** {text}"]
        sections.append("\n".join(lines))
    page = [
        f"# {lang} package ricemath_stats" if lang == "Fortran" else "# COBOL copybooks for ricemath",
        "",
        cp.LANGUAGES,
        "",
        TEXT[lang]["what"],
        "",
        "## Example",
        "",
        TEXT[lang]["install"],
        "",
        "```" + ("fortran" if lang == "Fortran" else "cobol"),
        example_code.rstrip(),
        "```",
        "",
        "Output:",
        "",
        *(["<!-- expected output of cobol/examples/example.cob -->"] if lang == "COBOL" else []),
        "```text",
        example_out.rstrip(),
        "```",
        "",
        TEXT[lang]["errors"],
        "",
        "## Functions",
        "",
        "Every function has a single-precision twin with the suffix `_f32`.",
        "",
        "\n\n".join(sections),
        "",
        "## Not in this language",
        "",
        (
            "Not in this language: " + ", ".join(sorted(set(missing)))
            + "\n\nThe reason: the C library does not export these. They are Rust helpers or "
            "need a Rust type, so a program in this language cannot call them."
        )
        if missing
        else "Every function is here.",
        "",
        "## Release notes",
        "",
        TEXT[lang]["notes"],
        "",
        cp.FOOTER,
        "",
    ]
    return "\n".join(page)


TEXT = {
    "Fortran": {
        "what": (
            "## What it does\n\nThis package describes measurements, compares groups and measures "
            "how values vary together. Each Fortran subroutine calls the Ricemath C library. "
            "A call does not stop the program: it sets `status`, and zero means success."
        ),
        "install": (
            "Build the C library with `cargo build --release -p ricemath-descriptive-stats-capi`. "
            "Then add the folder `fortran/` as a dependency in `fpm.toml` and link with "
            "`-L target/release`. A result with several values is a record, for example "
            "`rm_line_fit`. An array argument is an assumed-shape array. A function that sorts "
            "its data changes the array that you pass."
        ),
        "errors": (
            "## Errors\n\nEvery subroutine ends with `status` and an optional `detail`. "
            "`rm_error_kind(status)` gives `RM_INVALID_INPUT`, `RM_NO_VALUE` and so on. "
            "`rm_error_kind_name(status)` gives its name. `rm_detail_field(detail)` names the "
            "input at fault and `rm_detail_reason(detail)` says why."
        ),
        "notes": "The series, histogram, kernel and regression functions are new in this release.",
    },
    "COBOL": {
        "what": (
            "## What it does\n\nThis folder lets a GnuCOBOL 3 program call the Ricemath C library. "
            "A call returns a status in `RC`. It does not stop the program. Zero means success."
        ),
        "install": (
            "Build the C library with `cargo build --release -p ricemath-descriptive-stats-capi`. "
            "Compile with `cobc -x -free -I cobol/copy` and link the library of `target/release`. "
            "The copybooks in `cobol/copy` give the codes, the error detail and the result "
            "records. Pass an array BY REFERENCE and a length BY VALUE."
        ),
        "errors": (
            "## Errors\n\nThe kind of an error is `FUNCTION MOD (RC, 256)`. Call "
            "`rm_stats_error_kind_name` for its name. `RM-DETAIL-FIELD` names the input at "
            "fault and `RM-DETAIL-REASON` says why."
        ),
        "notes": "The series, histogram, kernel and regression functions are in this release.",
    },
}


def main() -> None:
    """Write both pages."""
    f_out = Path("/tmp/ex.out").read_text(encoding="utf-8")
    c_out = Path("/tmp/cb/ex.out").read_text(encoding="utf-8")
    f_code = (ROOT / "fortran/examples/example.f90").read_text(encoding="utf-8")
    c_code = (ROOT / "cobol/examples/example.cob").read_text(encoding="utf-8")
    (ROOT / "fortran/README.md").write_text(build("Fortran", f_code, f_out), encoding="utf-8")
    (ROOT / "cobol/README.md").write_text(build("COBOL", c_code, c_out), encoding="utf-8")


main()
