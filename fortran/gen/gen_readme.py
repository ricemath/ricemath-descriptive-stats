"""Write fortran/README.md and cobol/README.md from docs/pages/functions.md and the C header.

Run from the repository root: python3 -I fortran/gen/gen_readme.py
The example output files come from running the example of each language.
"""

import importlib
import re
import sys
import tempfile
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
    for m in re.finditer(
        r"^### +`?(\w+)`?[^\n]*\n(.*?)(?=^#{1,3} |\Z)", text, re.MULTILINE | re.DOTALL
    ):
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
        # The number forms (`rm_ratio`, `int64_t`) of this language come with their own task.
        if name.endswith("_f32") or name.startswith("error_kind") or re.search(r"rm_ratio|int64_t", m[0]):
            continue
        c_funcs[cp.normalize(name)] = (name, [a.strip().split()[-1] for a in m[2].split(",")])
    canonical = {}
    for name in cp.public_names(ROOT):
        n = cp.normalize(name)
        if n in ref:
            canonical[n] = ref[n]
    bindings = stats_bindings() if lang == "Fortran" else {}
    canonical.update(stats_reference(bindings, ref))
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
            call = f"call rm_{cname}({', '.join([*names, 'status'])})"
            signature = bindings.get(cname, (", ".join([*names, "status"]), ""))[0]
            call = f"call rm_{cname}({signature})"
        else:
            call = f'CALL STATIC "rm_stats_{cname}" USING ... RETURNING RC'
        lines = [f"### {title}", "", f"**In plain words:** {plain}", "", f"**Call:** `{call}`"]
        for label in KEEP:
            text = field(body, label)
            if text:
                lines += ["", f"**{label}:** {text}"]
        sections.append("\n".join(lines))
    page = [
        f"# {lang} package ricemath_stats"
        if lang == "Fortran"
        else "# COBOL copybooks for ricemath",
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
        (
            "Functions with a single-precision twin use the suffix `_f32`. "
            "The Statistics bindings section lists double-precision calls."
            if lang == "Fortran"
            else "Every function has a single-precision twin with the suffix `_f32`."
        ),
        "",
        "\n\n".join(sections),
        "",
        "## Not in this language",
        "",
        (
            "Not in this language: "
            + ", ".join(sorted(set(missing)))
            + "\n\nThe reason: the C library does not export these. They are Rust helpers or "
            "need a Rust type, so a program in this language cannot call them."
        )
        if missing
        else "Every function is here.",
        "",
        TEXT[lang]["streaming"],
        *(
            [
                "## Statistics bindings",
                "",
                "The following double-precision calls are available through `use ricemath_stats`:",
                "",
                "| Function | Fortran call before `status` and optional `detail` | Result record |",
                "| --- | --- | --- |",
                *[
                    (
                        f"| `{name}` | `rm_{name}({args.removesuffix(', status, detail')})` "
                        f"| `{result}` |"
                    )
                    for name, (args, result) in bindings.items()
                ],
                "",
                (
                    "Group calls take contiguous `values` and a `sizes` array of "
                    "`integer(c_size_t)`. "
                    "Group counts and array lengths are inferred. Summary calls take equal-length "
                    "arrays of counts and summary values. `variances` is 0 for pooled "
                    "or 1 for Welch; "
                    "`centre` is 0 for mean, 1 for median or 2 for trimmed mean, with "
                    "fraction `trim`."
                ),
                "",
                (
                    "Work arrays hold at least N values for `describe_sample`, `levene` and "
                    "`brown_forsythe`. `kruskal_wallis` needs 2 N real values in `scratch` and N "
                    "indexes in `order`. Inputs remain unchanged. `confidence` is a "
                    "fraction in (0, 1)."
                ),
                "",
                (
                    "The records have the fields of the C header. In `rm_sample_summary`, "
                    "`has_skewness` and `has_kurtosis` are zero when their "
                    "corresponding field is NaN. "
                    "The test `fortran/test/test_stats.f90` replays `tests/data/plain_api.tsv` and "
                    "`tests/data/t_tests.tsv`, checks all result fields, and checks "
                    "invalid inputs. "
                    "The single-precision statistics forms are not part of these bindings."
                ),
                "",
            ]
            if lang == "Fortran"
            else []
        ),
        "## Release notes",
        "",
        TEXT[lang]["notes"],
        "",
        cp.FOOTER,
        "",
    ]
    return "\n".join(page)


def stats_reference(
    bindings: dict[str, tuple[str, str]], ref: dict[str, tuple[str, str]]
) -> dict[str, tuple[str, str]]:
    """Include statistics sections even when the Rust function is in a nested module."""
    return {cp.normalize(name): ref[cp.normalize(name)] for name in bindings}


def stats_bindings() -> dict[str, tuple[str, str]]:
    """Read the available double-precision statistics calls from the wrapper generator."""
    source = (ROOT / "fortran/src/ricemath_stats_generated.f90").read_text(encoding="utf-8")
    rows = {}
    for name, args, body in re.findall(
        r"  subroutine rm_(\w+)\(([^\n]+)\)\n(.*?)  end subroutine", source, re.DOTALL
    ):
        match = re.search(
            r"type\((rm_(?:t_test_result|anova_result|kruskal_wallis_result|"
            r"f_test_result|levene_result|bartlett_result|sample_summary|"
            r"group_comparison|paired_comparison))\), intent\(out\) :: res",
            body,
        )
        if match or name in ("cohen_d", "hedges_g"):
            result = match[1] if match else "real(c_double)"
            rows[name] = (args, result)
    return rows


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
        "streaming": "## Running statistics for values that arrive one at a time\n\nThe "
        "module `ricemath_stats_streaming` holds four derived types, "
        "each with an `_f32` twin: `rm_moments`, `rm_weighted`, "
        "`rm_covariance` and `rm_exponential`. A type is a plain "
        "record of 64 bytes that you own. There is no handle and "
        "no allocation. The code of the module is written by "
        "`fortran/gen/gen_streaming.py`.\n\nStart "
        "a state with `call rm_moments_init(m)`. Add values with "
        "`rm_moments_push(m, x)` or `rm_moments_push_array(m, xs)`. "
        "Join two states with `rm_moments_merge(m, other)` (not "
        "for `rm_exponential`, which also takes `alpha` in its `init`). "
        "Each result has a getter: `rm_moments_mean(m)`, `rm_moments_variance(m)`, "
        "`rm_moments_skewness(m, bias)` and so on, with the names "
        "of the Rust methods. Results are in the unit of the data. "
        "A subroutine or getter takes an optional `stat`. A bad "
        "value (not finite) or an empty state gives a nonzero `stat`, "
        "and a getter then returns NaN. The count is `rm_moments_count(m)`."
        "\n\n```fortran\ntype(rm_moments) "
        ":: m\ncall rm_moments_init(m)\ncall rm_moments_push_array(m, "
        "[1d0, 2d0, 4d0])\nprint *, rm_moments_mean(m)\n```\n\nThe "
        "test `fortran/test/test_streaming.f90` replays `tests/data/streaming.tsv` "
        "and tests invalid input.\n",
        "notes": "The series, histogram, kernel and regression functions and "
        "the running statistics are new in this release.",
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
        "streaming": "## Running statistics for values that arrive one at a time\n\nThe "
        "copybook `RMSTATS-STREAMING` gives the states of the four "
        "types as records of 64 bytes (`RM-MOMENTS`, `RM-WEIGHTED`, "
        "`RM-COVARIANCE`, `RM-EXPONENTIAL`, and the `-F32` records "
        "for the `_f32` functions). The program owns them. There "
        "is no handle and no allocation.\n\nCall `rm_stats_running_moments_init` "
        "with the record BY REFERENCE. Then call `rm_stats_running_moments_push` "
        "with the record BY REFERENCE and the value BY VALUE (COMP-2), "
        "or `rm_stats_running_moments_push_array` with the table "
        "BY REFERENCE and the count BY VALUE. `rm_stats_running_moments_merge` "
        "joins two records (the exponential type has no merge; its "
        "`init` takes `alpha` BY VALUE). Each result has a getter, "
        "for example `rm_stats_running_moments_mean`, that fills "
        "a COMP-2 and returns the status in `RC`. Results are in "
        "the unit of the data. A value that is not finite, an empty "
        "state or an `alpha` out of range gives a nonzero status, "
        'and the program goes on.\n\n```cobol\nCALL STATIC "rm_stats_running_moments_init" '
        "USING\n    BY REFERENCE RM-MOMENTS RM-ERROR-DETAIL RETURNING "
        'RC\nCALL STATIC "rm_stats_running_moments_push" USING\n '
        "   BY REFERENCE RM-MOMENTS BY VALUE X BY REFERENCE RM-ERROR-DETAIL "
        'RETURNING RC\nCALL STATIC "rm_stats_running_moments_mean" '
        "USING\n    BY REFERENCE RM-MOMENTS RES BY REFERENCE RM-ERROR-DETAIL "
        "RETURNING RC\n```\n\nThe test `cobol/tests/streaming.cob` "
        "replays `tests/data/streaming.tsv` and tests invalid input.\n",
        "notes": "The series, histogram, kernel and regression functions and "
        "the running statistics are in this release.",
    },
}


def main() -> None:
    """Write both pages."""
    if sys.argv[1:] == ["--fortran"]:
        page = ROOT / "fortran/README.md"
        old = page.read_text(encoding="utf-8")
        code_match = re.search(r"```fortran\n(.*?)```", old, re.DOTALL)
        output_match = re.search(r"```text\n(.*?)```", old, re.DOTALL)
        if code_match is None or output_match is None:
            message = "Fortran README must contain example code and output blocks"
            raise ValueError(message)
        code = code_match[1]
        output = output_match[1]
        new = build("Fortran", code, output)
        # Keep existing sections supplied by other language tasks unchanged.
        pattern = r"^### (\w+)\n.*?(?=^### |^## |\Z)"
        sections = {m[1]: m[0] for m in re.finditer(pattern, old, re.MULTILINE | re.DOTALL)}
        current = {m[1]: m[0] for m in re.finditer(pattern, new, re.MULTILINE | re.DOTALL)}
        sections.update({name: body for name, body in current.items() if name in stats_bindings()})
        start = new.index("### ")
        end = new.index("## Not in this language")
        new = new[:start] + "".join(sections[name] for name in sorted(sections)) + new[end:]
        # Preserve the separately maintained running-percentile documentation.
        extra = re.search(
            r"## Running percentiles and histograms\n.*?(?=## Release notes)", old, re.DOTALL
        )
        if extra:
            new = new.replace("## Release notes", extra[0] + "## Release notes")
        page.write_text(new, encoding="utf-8")
        return
    tmp = Path(tempfile.gettempdir())
    f_out = (tmp / "ex.out").read_text(encoding="utf-8")
    c_out = (tmp / "cb" / "ex.out").read_text(encoding="utf-8")
    f_code = (ROOT / "fortran/examples/example.f90").read_text(encoding="utf-8")
    c_code = (ROOT / "cobol/examples/example.cob").read_text(encoding="utf-8")
    (ROOT / "fortran/README.md").write_text(build("Fortran", f_code, f_out), encoding="utf-8")
    (ROOT / "cobol/README.md").write_text(build("COBOL", c_code, c_out), encoding="utf-8")


main()
