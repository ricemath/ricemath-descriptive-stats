"""Check shared user-page text and exercise rejected page variants."""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
BASE = "https://github.com/ricemath/ricemath-descriptive-stats/blob/main/"
LANGUAGES = "**Languages:** " + " | ".join(
    f"[{label}]({BASE}{path})"
    for label, path in (
        ("Rust", "README.md"), ("Go", "go/README.md"), ("Python", "python/README.md"),
        ("JavaScript and TypeScript", "wasm/js/README.md"),
        ("C", "docs/c-api.md"),
        ("R", "r/README.md"),
        ("Perl", "docs/perl.md"),
        ("Java", "java/README.md"),
        ("Ada", "docs/ada.md"),
        ("Kotlin", "kotlin/README.md"),
        ("Fortran", "fortran/README.md"),
        ("COBOL", "cobol/README.md"),
        ("MATLAB and Octave", "docs/matlab.md"),
        ("C# and .NET", "csharp/README.md"),
        ("Excel", "docs/excel.md"),
        ("PHP", "php/README.md"),
        ("Swift", "swift/README.md"),
        ("Visual Basic", "vb/README.md"),
    )
)
FOOTER = (
    "---\n**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\nCopyright (c) 2026 Kevin J. Rice. Licensed under the "
    f"[MIT licence]({BASE}LICENSE-MIT) or the [Apache Licence 2.0]({BASE}LICENSE-APACHE), "
    "at your option.\n\n<!-- user-page -->"
)
BANNED = (
    "factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture",
    "route O", "route X", "not yet published", "names no overlap",
)
# These pages must cover every function section of docs/pages/functions.md, not only the
# functions that the Rust root re-exports: each has a section or is on a "Not in this language"
# line.
STRICT_PAGES = frozenset(("docs/c-api.md", "r/README.md", "cobol/README.md", "docs/ada.md"))
# Functions of the series, histogram, kernel, regression and ECDF-test groups, spelled without "_".
STRICT_NAMES = frozenset(
    n.replace("_", "")
    for n in (
        "anderson_darling_k_sample",
        "anderson_darling_one_sample",
        "anderson_darling_sf",
        "anderson_darling_sf_at",
        "autocorrelation_biased",
        "autocorrelation_unbiased",
        "autocovariance_biased",
        "autocovariance_unbiased",
        "bandwidth_scott",
        "bandwidth_silverman",
        "bin_width_freedman_diaconis",
        "bin_width_scott",
        "bin_width_sturges",
        "histogram_counts",
        "histogram_density",
        "histogram_equal_counts",
        "histogram_equal_density",
        "histogram_weighted",
        "histogram_weighted_density",
        "kde_gaussian",
        "kde_gaussian_cdf",
        "kolmogorov_exact_sf",
        "kolmogorov_sf",
        "ks_one_sample",
        "ks_two_sample",
        "kuiper_one_sample",
        "kuiper_sf",
        "kuiper_two_sample",
        "linear_band",
        "linear_fit",
        "linear_fit_origin",
        "linear_fit_weighted",
        "ljung_box",
        "multi_fit",
        "poly_fit",
        "theil_sen",
    )
)
PREPARING = "<!-- package: in preparation -->"
FIELDS = ("In plain words", "Inputs", "Result", "It fails when", "Method")


def normalize(name: str, *, go: bool = False) -> str:
    """Match spelling across languages; only Go permits a New prefix."""
    name = name.replace("_", "").lower()
    return name.removeprefix("new") if go else name


def public_names(root: Path) -> set[str]:
    """Read callable items from root re-exports, including public trait methods."""
    names = set()
    lib = (root / "src/lib.rs").read_text(encoding="utf-8")
    for module, items in re.findall(r"pub use (\w+)::([^;]+);", lib):
        path = root / f"src/{module}.rs"
        if not path.exists():
            continue
        text = path.read_text(encoding="utf-8").split("#[cfg(test)]")[0]
        exported = set(re.findall(r"\b\w+\b", items))
        names.update(n for n in re.findall(r"pub (?:const )?fn (\w+)", text) if n in exported)
        if exported & set(re.findall(r"pub (?:trait|enum|struct) (\w+)", text)):
            names.update(re.findall(r"pub (?:const )?fn (\w+)", text))
            for name in set(re.findall(r"pub trait (\w+)", text)) & exported:
                trait = text.split(f"pub trait {name}", 1)[1].split("\n}", 1)[0]
                names.update(re.findall(r"^    fn (\w+)", trait, re.MULTILINE))
    # The exact-number conversion is internal to the `_ratio` forms; its page is `to_f64`'s.
    names.discard("to_fraction")
    return names


def sections(text: str, *, go: bool = False) -> dict[str, list[str]]:
    """Keep duplicate headers visible and stop a section at the next heading."""
    found = {}
    for match in re.finditer(
        r"^### +`?([\w]+)`?[^\n]*\n(.*?)(?=^#{1,3} |\Z)", text, re.MULTILINE | re.DOTALL
    ):
        found.setdefault(normalize(match[1], go=go), []).append(match[2])
    return found


def plain(body: str) -> str:
    """Return the exact paragraph after its label, preserving line breaks."""
    match = re.search(
        r"\*\*In plain words:\*\*[ \t]*(?:\n)?((?!\*\*)\S.*?)(?=\n\s*\n|\n\*\*|\Z)", body, re.DOTALL
    )
    return match[1].strip() if match else ""


def check_page(
    path: str, text: str, canonical: dict[str, str], *, reference: bool = False
) -> list[str]:
    """Validate one marked page and report its path with each fault."""
    if "<!-- user-page -->" not in text.splitlines() and not reference:
        return []
    faults = []
    if LANGUAGES not in text.splitlines():
        faults.append("missing Languages line")
    if not text.rstrip().endswith(FOOTER):
        faults.append("missing footer")
    placeholder = path == "docs/pages/under-construction.md"
    preparing = PREPARING in text.splitlines()
    if not reference and not placeholder and "## Release notes" not in text.splitlines():
        faults.append("missing Release notes")
    parts = re.split(r"^## Technical notes\s*$", text, flags=re.MULTILINE)
    if len(parts) > 2 or (len(parts) == 2 and re.search(r"^## ", parts[1], re.MULTILINE)):
        faults.append("Technical notes must be the last section")
    faults.extend(f"banned text: {b}" for b in BANNED if b.lower() in parts[0].lower())
    if not placeholder and not preparing:
        faults.extend(check_functions(path, parts[0], canonical, reference=reference))
    return [f"{path}: {fault}" for fault in faults]


def check_functions(
    path: str, text: str, canonical: dict[str, str], *, reference: bool
) -> list[str]:
    """Check function coverage and exact shared paragraphs."""
    faults = []
    go = path in ("go/README.md", "docs/go.md")
    documented = sections(text, go=go)
    omitted = {
        normalize(n, go=go)
        for line in re.findall(r"^Not in this language: (.+)$", text, re.MULTILINE)
        for n in re.findall(r"\w+", line)
    }
    for name, paragraph in canonical.items():
        bodies = documented.get(name, [])
        if not bodies and name in omitted and not reference:
            continue
        if len(bodies) != 1:
            faults.append(f"{name}: expected one function section")
        elif not plain(bodies[0]) or plain(bodies[0]) != paragraph:
            faults.append(f"{name}: missing or changed In plain words paragraph")
        if reference and bodies:
            faults.extend(
                f"{name}: missing {f}"
                for f in FIELDS
                if not re.search(rf"\*\*{f}:\*\*\s*\S", bodies[0])
            )
    return faults


def self_test() -> None:
    """Given a valid page, each independent fault must produce a named diagnostic."""
    body = "### mean\n\n**In plain words:** Find the average.\n\n"
    text = LANGUAGES + "\n\n" + body + "## Release notes\n\n" + FOOTER
    expected = {"mean": "Find the average."}
    assert not check_page("README.md", text, expected)
    mutations = [
        (text.replace(body, ""), "function section"),
        (text.replace("Find the average.", "Changed."), "changed In plain words"),
        (text.replace("**In plain words:** Find the average.", ""), "In plain words"),
        (text.replace(FOOTER, "<!-- user-page -->"), "footer"),
        (text.replace(LANGUAGES, ""), "Languages"),
        (text.replace("## Release notes", "## News"), "Release notes"),
        (text.replace(body, body * 2), "function section"),
    ]
    mutations.extend((text.replace(body, body + word + "\n\n"), "banned text") for word in BANNED)
    for changed, fault in mutations:
        assert any(
            "README.md:" in f and fault in f for f in check_page("README.md", changed, expected)
        ), fault
    assert not check_page(
        "README.md", text.replace(body, "Not in this language: mean\n\n"), expected
    )
    assert not check_page("go/README.md", text.replace("### mean", "### NewMean"), expected)
    assert not check_page("README.md", text.replace("### mean", "### MeAn"), expected)
    assert not check_page(
        "README.md", text.replace(FOOTER, "## Technical notes\n\nfixture\n\n" + FOOTER), expected
    )
    wider = expected | {"ljungbox": "Test lags."}
    assert any("ljungbox" in f for f in check_page("README.md", text, wider))
    omitted = text.replace(body, body + "Not in this language: ljung_box\n\n")
    assert not check_page("README.md", omitted, wider)
    page = LANGUAGES + "\n\n" + PREPARING + "\n\n## Release notes\n\n" + FOOTER
    for lang in ("kotlin", "php", "swift", "vb"):
        assert not check_page(f"{lang}/README.md", page, expected)
        assert check_page(f"{lang}/README.md", page.replace(PREPARING + "\n", ""), expected)
    assert normalize("weighted_mean") == normalize("WeightedMean")
    assert {"from_number", "number", "sqrt", "to_f64"} <= public_names(ROOT)
    print("pages self-test: ok")


def main() -> None:
    """Check the canonical document and every opted-in language page."""
    if "--self-test" in sys.argv:
        self_test()
    reference = ROOT / "docs/pages/functions.md"
    text = reference.read_text(encoding="utf-8")
    bodies = sections(text)
    canonical = {normalize(n): plain(bodies.get(normalize(n), [""])[0]) for n in public_names(ROOT)}
    faults = check_page("docs/pages/functions.md", text, canonical, reference=True)
    every = {n: plain(b[0]) for n, b in bodies.items() if n in STRICT_NAMES and plain(b[0])}
    every.update(canonical)
    paths = {
        ROOT / p
        for p in (
            "README.md",
            "python/README.md",
            "java/README.md",
            "csharp/README.md",
            "wasm/js/README.md",
            "go/README.md",
            "r/README.md",
            "fortran/README.md",
            "cobol/README.md",
            "kotlin/README.md",
            "php/README.md",
            "swift/README.md",
            "vb/README.md",
        )
    }
    paths.update((ROOT / "docs").glob("*.md"))
    paths.update((ROOT / "docs/pages").glob("*.md"))
    for path in sorted(paths - {reference}):
        if path.exists():
            rel = path.relative_to(ROOT).as_posix()
            faults.extend(
                check_page(
                    rel,
                    path.read_text(encoding="utf-8"),
                    every if rel in STRICT_PAGES else canonical,
                )
            )
    if faults:
        raise SystemExit("\n".join(faults))
    print("pages: ok")


if __name__ == "__main__":
    main()
