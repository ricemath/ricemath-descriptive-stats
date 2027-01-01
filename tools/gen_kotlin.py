"""Write the Kotlin wrapper files, the list of missing calls and the function table of the page.

The input is the Java sources and the C header. With --check nothing is written: a difference
between the files on disk and the generated text is an error.
"""

from __future__ import annotations

import importlib.util
import re
import sys
from dataclasses import dataclass, field
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from types import ModuleType

ROOT = Path(__file__).resolve().parents[1]
JAVA = ROOT / "java/src/main/java/com/ricemath/descriptivestats"
OUT = ROOT / "kotlin/src/main/kotlin/com/ricemath/descriptivestats/kotlin"
HEADER = ROOT / "capi/include/ricemath_descriptive_stats.h"
TSV = ROOT / "kotlin/not-in-this-package.tsv"
PAGE = ROOT / "kotlin/README.md"
FUNCTIONS_MD = ROOT / "docs/pages/functions.md"
BEGIN = "<!-- functions:begin -->"
END = "<!-- functions:end -->"
BANNER = "// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.\n"
PACKAGE = "package com.ricemath.descriptivestats.kotlin\n"
PRIMITIVES = {
    "double": "Double", "float": "Float", "int": "Int", "long": "Long", "boolean": "Boolean",
    "double[]": "DoubleArray", "float[]": "FloatArray", "long[]": "LongArray",
    "int[]": "IntArray", "byte[]": "ByteArray", "String": "String", "void": "Unit",
}
KEYWORDS = frozenset((
    "as", "break", "class", "continue", "do", "else", "false", "for", "fun", "if", "in",
    "interface", "is", "null", "object", "package", "return", "super", "this", "throw", "true",
    "try", "typealias", "typeof", "val", "var", "when", "while",
))
BASE_CALLS = {
    "pushValues": "push_array", "pushValuesSkipping": "push_array_skipping", "mergeFrom": "merge",
    "initHistogram": "init", "initSketch": "init",
}
MEMBER = re.compile(
    r"(?P<doc>/\*\*(?:(?!\*/).)*\*/)?\s*public\s+(?P<static>static\s+)?(?:final\s+)?"
    r"(?:(?P<ret>[\w.\[\]]+)\s+)?(?P<name>\w+)\((?P<params>[^)]*)\)\s*\{",
    re.DOTALL,
)
RECORD = re.compile(r"public record (\w+)\(")
C_NAME = re.compile(r'"(rm_stats_\w+)"')


@dataclass
class Method:
    """One public Java method or constructor."""

    name: str
    ret: str
    params: list[tuple[str, str]]
    doc: str
    calls: list[str] = field(default_factory=list)


@dataclass
class JavaClass:
    """The public face of one Java class."""

    name: str
    methods: list[Method]
    ctor: Method | None
    single: bool = False


def camel(name: str) -> str:
    """Return a Kotlin parameter name for a Java parameter name."""
    parts = name.split("_")
    text = parts[0] + "".join(p[:1].upper() + p[1:] for p in parts[1:])
    return f"`{text}`" if text in KEYWORDS else text


def body_of(text: str, start: int) -> str:
    """Return the text of the block whose opening brace ends just before start."""
    depth = 1
    pos = start
    while depth and pos < len(text):
        depth += {"{": 1, "}": -1}.get(text[pos], 0)
        pos += 1
    return text[start:pos]


def parse_params(raw: str) -> list[tuple[str, str]]:
    """Split a Java parameter list into (type, name) pairs."""
    pairs = []
    for item in raw.split(","):
        words = item.split()
        if words:
            pairs.append((words[-2], words[-1]))
    return pairs


def base_calls(body: str, prefix: str, *, single: bool) -> list[str]:
    """Return the C names that a call of QuantileBase makes."""
    suffix = "_f32" if single else ""
    found = [f"rm_stats_{prefix}_{op}{suffix}" for fn, op in BASE_CALLS.items() if fn in body]
    found.extend(
        f"rm_stats_{prefix}_{op}{suffix}" for op in re.findall(r'quantileOut\("(\w+)"', body)
    )
    return found


def parse_class(path: Path) -> JavaClass:
    """Read the public methods and the constructor of one Java source file."""
    text = path.read_text(encoding="utf-8")
    name = path.stem
    prefix = re.search(r'super\("(\w+)",\s*(true|false)', text)
    methods: list[Method] = []
    ctor = None
    for m in MEMBER.finditer(text):
        body = body_of(text, m.end())
        calls = C_NAME.findall(body)
        if prefix:
            calls += base_calls(body, prefix[1], single=prefix[2] == "true")
        method = Method(
            m["name"], m["ret"] or "", parse_params(m["params"]), m["doc"] or "",
            sorted(set(calls)),
        )
        if m["ret"] is None and m["name"] == name:
            ctor = method
        elif m["ret"] is not None and not m["static"]:
            methods.append(method)
    return JavaClass(name, methods, ctor)


def stats_methods() -> list[Method]:
    """Read the public static methods of Stats."""
    text = (JAVA / "Stats.java").read_text(encoding="utf-8")
    found = []
    for m in MEMBER.finditer(text):
        if not m["static"] or m["ret"] is None:
            continue
        body = body_of(text, m.end())
        found.append(Method(
            m["name"], m["ret"], parse_params(m["params"]), m["doc"] or "",
            calls=sorted(set(C_NAME.findall(body))),
        ))
    return found


def record_names() -> list[str]:
    """Return the names of the result records of Stats."""
    text = (JAVA / "Stats.java").read_text(encoding="utf-8")
    return sorted(set(RECORD.findall(text)))


def kotlin_type(java: str, wrappers: set[str], records: set[str]) -> str:
    """Map a Java type to its Kotlin spelling."""
    if java in PRIMITIVES:
        return PRIMITIVES[java]
    if java == "StatsException.Kind":
        return "ErrorKind"
    if java in wrappers or java in records:
        return java
    message = f"unknown Java type {java}"
    raise ValueError(message)


def kdoc(doc: str, params: list[tuple[str, str]], indent: str, calls: list[str]) -> str:
    """Turn a Javadoc comment into a KDoc comment that names the C calls."""
    body = re.sub(r"^/\*\*|\*/$", "", doc.strip(), flags=re.DOTALL)
    lines = [re.sub(r"^\s*\*? ?", "", ln).rstrip() for ln in body.splitlines()]
    lines = [ln for ln in lines if ln]
    renamed = {n: camel(n).strip("`") for _, n in params}
    out = []
    for ln in lines:
        match = re.match(r"@param (\w+)(.*)", ln)
        out.append(f"@param {renamed.get(match[1], match[1])}{match[2]}" if match else ln)
    if not out:
        out = ["Call the Java method of the same name."]
    out.extend(f"C function: {c}" for c in calls)
    return "".join(f"{indent}{'/**' if i == 0 else ' *'} {ln}\n" for i, ln in enumerate(out)) + (
        f"{indent} */\n"
    )


def signature(method: Method, wrappers: set[str], records: set[str]) -> str:
    """Return the Kotlin parameter list of a method."""
    return ", ".join(
        f"{camel(n)}: {kotlin_type(t, wrappers, records)}" for t, n in method.params
    )


def argument(java_type: str, name: str, wrappers: set[str]) -> str:
    """Return the Kotlin argument that goes to the Java call."""
    return f"{camel(name)}.java" if java_type in wrappers else camel(name)


def render_stats(methods: list[Method], records: set[str]) -> str:
    """Return the text of Stats.kt."""
    lines = [BANNER, PACKAGE, "import com.ricemath.descriptivestats.Stats as JStats\n"]
    for method in methods:
        ret = kotlin_type(method.ret, set(), records)
        args = ", ".join(camel(n) for _, n in method.params)
        lines.append(kdoc(method.doc, method.params, "", method.calls))
        sig = signature(method, set(), records)
        lines.append(f"fun {method.name}({sig}): {ret} =\n    JStats.{method.name}({args})\n")
    return "\n".join(lines)


def render_types(records: list[str]) -> str:
    """Return the text of Types.kt."""
    lines = [BANNER, PACKAGE, "import com.ricemath.descriptivestats.SketchQuantile as JSketch"]
    lines.extend((
        "import com.ricemath.descriptivestats.Stats as JStats",
        "import com.ricemath.descriptivestats.StatsException as JException\n",
        "/** The error of a failed calculation. */",
        "typealias StatsException = JException\n",
        "/** The kind of an error. */\ntypealias ErrorKind = JException.Kind\n",
        "/** A quantile of a sketch with the flag `boundHolds`. */",
        "typealias SketchQuantileValue = JSketch\n",
    ))
    lines.extend(
        f"/** The result record `{r}`; read its fields by name. */\n"
        f"typealias {r} = JStats.{r}\n"
        for r in records
    )
    return "\n".join(lines)


def render_class(cls: JavaClass, wrappers: set[str], records: set[str]) -> str:
    """Return the text of one wrapper class file."""
    params = cls.ctor.params if cls.ctor else []
    ctor = Method(cls.name, "", params, cls.ctor.doc if cls.ctor else "")
    sig = signature(ctor, wrappers, records)
    args = ", ".join(camel(n) for _, n in params)
    ccalls = cls.ctor.calls if cls.ctor else []
    lines = [BANNER, PACKAGE, f"import com.ricemath.descriptivestats.{cls.name} as J{cls.name}\n"]
    lines.extend((
        kdoc(cls.ctor.doc if cls.ctor else "", params, "", ccalls).rstrip("\n"),
        f"class {cls.name}({sig}) {{",
    ))
    lines.append(f"    internal val java: J{cls.name} = J{cls.name}({args})\n")
    for method in cls.methods:
        ret = kotlin_type(method.ret, wrappers, records)
        ret = "SketchQuantileValue" if method.ret == "SketchQuantile" else ret
        pass_args = ", ".join(argument(t, n, wrappers) for t, n in method.params)
        lines.append(kdoc(method.doc, method.params, "    ", method.calls).rstrip("\n"))
        msig = signature(method, wrappers, records)
        call = f"java.{method.name}({pass_args})"
        lines.append(f"    fun {method.name}({msig}): {ret} =\n        {call}\n")
    lines.append("}")
    return "\n".join(lines) + "\n"


def is_number_form(name: str, names: set[str]) -> bool:
    """True for `NAME_ratio` or `NAME_i64` when `NAME` is a function: its forms come with their own task."""
    return re.sub(r"_(ratio|i64)$", "", name) in names - {name}


def header_names() -> list[str]:
    """Read the function names of the C header."""
    text = HEADER.read_text(encoding="utf-8")
    return sorted(set(re.findall(r"\b(rm_stats_\w+)\s*\(", text)))


def render_tsv(covered: set[str]) -> str:
    """Return the text of the list of C functions that the Kotlin package lacks."""
    reason = "the Java package has no call for this function"
    forms = "the forms of this language come with its own task"
    return "".join(
        f"{n}\t{forms if is_number_form(n, set(header_names())) else reason}\n"
        for n in header_names()
        if n not in covered
    )


def load_pages() -> ModuleType:
    """Load tools/check_pages.py as a module."""
    spec = importlib.util.spec_from_file_location("check_pages", ROOT / "tools/check_pages.py")
    if spec is None or spec.loader is None:
        message = "tools/check_pages.py cannot be loaded"
        raise ImportError(message)
    module = importlib.util.module_from_spec(spec)
    sys.modules["check_pages"] = module
    spec.loader.exec_module(module)
    return module


def describe(methods: list[Method]) -> str:
    """Return the first sentence of the doc of the first method."""
    for method in methods:
        text = re.sub(r"\s+", " ", re.sub(r"@\w+[^@]*", "", re.sub(r"[/*]", " ", method.doc)))
        if text.strip():
            return text.strip()
    return "See the page of the function."


def table_rows(groups: dict[str, list[Method]]) -> list[str]:
    """Return one table line for each Kotlin function name."""
    rows = []
    for name, group in sorted(groups.items()):
        first = group[0]
        inputs = ", ".join(f"`{camel(n)}`" for _, n in first.params) or "none"
        forms = "Double and Float" if len(group) > 1 else "Double"
        extra = sorted({f"`{m.name}`" for m in group if m.name != name})
        forms += f"; Float form {', '.join(extra)}" if extra else ""
        c_names = sorted({c for m in group for c in m.calls})
        calls = ", ".join(f"`{c}`" for c in c_names) or "none"
        rows.append(f"| `{name}` | {inputs} | {describe(group)} ({forms}) | {calls} |")
    return rows


def group_by_name(methods: list[Method]) -> dict[str, list[Method]]:
    """Group overloads and float forms under one name."""
    groups: dict[str, list[Method]] = {}
    for method in methods:
        key = re.sub(r"F32$", "", method.name)
        groups.setdefault(key, []).append(method)
    return groups


def sections(groups: dict[str, list[Method]], pages: ModuleType) -> tuple[list[str], list[str]]:
    """Return the function sections and the canonical names that have none."""
    text = FUNCTIONS_MD.read_text(encoding="utf-8")
    bodies = pages.sections(text)
    canonical = sorted(pages.public_names(ROOT))
    by_norm = {pages.normalize(n): n for n in groups}
    out = []
    missing = []
    for name in canonical:
        norm = pages.normalize(name)
        plain = pages.plain(bodies.get(norm, [""])[0])
        if norm not in by_norm or not plain:
            missing.append(name)
            continue
        group = groups[by_norm[norm]]
        out.append(function_section(by_norm[norm], group, plain))
    return out, missing


def function_section(name: str, group: list[Method], plain: str) -> str:
    """Return the page section of one function."""
    first = group[0]
    inputs = ", ".join(f"{camel(n)}: {t}" for t, n in first.params)
    return (
        f"### {name}\n\n`{name}({inputs})`\n\n**In plain words:** {plain}\n\n"
        f"**Result:** {describe(group)}\n"
    )


def render_region(
    groups: dict[str, list[Method]], classes: list[JavaClass], pages: ModuleType, absent: list[str]
) -> str:
    """Return the generated part of the page, with the markers."""
    secs, missing = sections(groups, pages)
    head = [
        BEGIN, "", "## Functions", "",
        "Each function has a `Float` form with the same name and `FloatArray` or `Float` inputs.",
        "`U` means the unit of your data. The C function names show which library call runs.", "",
        "| Function | Inputs | Result | C functions |", "| --- | --- | --- | --- |",
    ]
    head.extend(table_rows(groups))
    for cls in classes:
        rows = table_rows(group_by_name(cls.methods))
        head.extend(r.replace("| `", f"| `{cls.name}.", 1) for r in rows)
    head.extend(
        f"| `{n}` | none | Not in this package: the Java package has no call for it. | `{n}` |"
        for n in absent
    )
    head.extend(("", "Not in this language: " + ", ".join(missing), ""))
    return "\n".join([*head, *secs, END])


def generated_files() -> dict[Path, str]:
    """Build the text of every generated file."""
    paths = sorted(
        p for p in JAVA.glob("*.java")
        if p.stem not in ("Stats", "Native", "package-info", "StatsException", "SketchQuantile")
    )
    parsed = [parse_class(p) for p in paths]
    classes = [c for c in parsed if c.ctor is not None]
    wrappers = {c.name for c in classes}
    records = set(record_names())
    methods = stats_methods()
    files = {OUT / "Stats.kt": render_stats(methods, records)}
    files[OUT / "Types.kt"] = render_types(sorted(records))
    for cls in classes:
        files[OUT / f"{cls.name}.kt"] = render_class(cls, wrappers, records)
    covered = {c for m in methods for c in m.calls}
    for cls in classes:
        covered |= {c for m in cls.methods for c in m.calls}
        covered |= set(cls.ctor.calls if cls.ctor else [])
    files[TSV] = render_tsv(covered)
    absent = [n for n in header_names() if n not in covered]
    region = render_region(group_by_name(methods), classes, load_pages(), absent)
    page = PAGE.read_text(encoding="utf-8")
    head, rest = page.split(BEGIN, 1)
    files[PAGE] = head + region + rest.split(END, 1)[1]
    return files


def main() -> int:
    """Write the files, or with --check compare them."""
    check = "--check" in sys.argv
    bad = []
    for path, text in generated_files().items():
        if check:
            if not path.exists() or path.read_text(encoding="utf-8") != text:
                bad.append(path.relative_to(ROOT).as_posix())
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    if bad:
        print("gen_kotlin: files differ from the generator output: " + ", ".join(bad))
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
