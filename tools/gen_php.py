"""Generate the PHP binding from the C header; with --check, compare and write nothing.

Standard library only. Reads capi/include/ricemath_descriptive_stats.h, docs/pages/functions.md
and tools/check_pages.py. Writes php/src/declarations.h, php/src/Stats.php, php/src/Results.php
and the function part of php/README.md (between two marker comments).
"""

import importlib.util
import re
import sys
from dataclasses import dataclass
from pathlib import Path
from types import ModuleType

ROOT = Path(__file__).resolve().parents[1]
HEADER = ROOT / "capi/include/ricemath_descriptive_stats.h"
PHP = ROOT / "php"
BEGIN = "<!-- functions:begin -->"
END = "<!-- functions:end -->"
BANNER = "// DO NOT EDIT: written by tools/gen_php.py.\n"
SCALARS = {"double": "float", "float": "float"}
PROTOTYPE = re.compile(
    r"^((?:const char \*|int32_t |size_t ))(rm_stats_\w+)\(([^)]*)\);(?: /\* (.*) \*/)?$"
)
STRUCT = re.compile(r"^typedef struct (\w+) \{ (.*) \} \w+;")


@dataclass
class Param:
    """One C parameter."""

    ctype: str
    name: str
    pointer: bool
    const: bool


@dataclass
class Fn:
    """One C function of the header."""

    c_name: str
    ret: str
    params: list[Param]
    doc: str

    @property
    def method(self) -> str:
        """Return the PHP method name."""
        parts = self.c_name.removeprefix("rm_stats_").split("_")
        return parts[0] + "".join(p[:1].upper() + p[1:] for p in parts[1:])

    @property
    def has_detail(self) -> bool:
        """Return True when the last argument is the error detail."""
        return bool(self.params) and self.params[-1].name == "detail"


def parse_param(text: str) -> Param:
    """Parse one C parameter."""
    match = re.match(r"^(.*?)(\w+)$", text.strip())
    if match is None:
        message = f"cannot read parameter: {text}"
        raise ValueError(message)
    ctype = match[1].strip()
    return Param(
        ctype.replace("const", "").replace("*", "").strip(),
        match[2],
        "*" in ctype,
        ctype.startswith("const"),
    )


def is_number_form(name: str, names: set[str]) -> bool:
    """Tell if a name is `NAME_ratio` or `NAME_i64` of a present `NAME`."""
    return re.sub(r"_(ratio|i64)$", "", name) in names - {name}


def read_header() -> tuple[list[str], list[Fn], dict[str, list[tuple[str, str]]]]:
    """Return the declaration lines, the functions and the result structs."""
    lines: list[str] = []
    fns: list[Fn] = []
    structs: dict[str, list[tuple[str, str]]] = {}
    names = set(re.findall(r"\b(rm_stats_\w+)\(", HEADER.read_text(encoding="utf-8")))
    for line in HEADER.read_text(encoding="utf-8").splitlines():
        found = STRUCT.match(line)
        if found and found[1] == "rm_ratio":
            continue  # the number forms of this language come with their own task
        if found:
            lines.append(re.sub(r" /\*.*\*/$", "", line))
            fields = [f.strip().rsplit(" ", 1) for f in found[2].split(";") if f.strip()]
            structs[found[1]] = [(f[0], f[1]) for f in fields]
            continue
        proto = PROTOTYPE.match(line)
        if proto and is_number_form(proto[2], names):
            continue  # the number forms of this language come with their own task
        if proto:
            args = [] if proto[3] == "void" else [parse_param(p) for p in proto[3].split(",")]
            fns.append(Fn(proto[2], proto[1].strip(), args, proto[4] or ""))
            lines.append(line[: line.index(";") + 1])
    return lines, fns, structs


def camel(name: str) -> str:
    """Return a snake_case name in camelCase."""
    head, *tail = name.split("_")
    return head + "".join(p[:1].upper() + p[1:] for p in tail)


def class_name(ctype: str) -> str:
    """Return the PHP class of a C struct."""
    return ctype.removeprefix("RmStats")


def length_token(p: Param, names: list[str], pending: list[int]) -> tuple[str, list[int]]:
    """Return the token of a length parameter and the new pending list."""
    own = names.index(p.name[:-4]) if p.name[:-4] in names else -1
    refs = [own] if own >= 0 else pending
    kind = "L:" if p.name.endswith("_len") else "G:"
    return kind + "+".join(map(str, refs)), (pending if own >= 0 else [])


def is_length(p: Param) -> bool:
    """Return True when p is a length or group count parameter."""
    return p.name.endswith("_len") or p.name == "group_count"


def pointer_token(fn: Fn, p: Param, pos: int) -> str:
    """Return the token of a pointer parameter."""
    if p.ctype.startswith("RmStats"):
        return struct_token(fn, p, pos)
    if p.name == "out" and not has_length(fn, p):
        return f"O:{p.ctype}"
    return f"{'in' if p.const else 'io'}:{p.ctype}:{p.name}"


def spec_tokens(fn: Fn) -> list[str]:
    """Return one marshalling token for each C parameter."""
    names = [p.name for p in fn.params]
    tokens: list[str] = []
    pending: list[int] = []
    for pos, p in enumerate(fn.params):
        if p.name == "detail":
            tokens.append("D")
        elif is_length(p):
            token, pending = length_token(p, names, pending)
            tokens.append(token)
        elif p.pointer:
            token = pointer_token(fn, p, pos)
            tokens.append(token)
            if token[:3] in ("in:", "io:") and f"{p.name}_len" not in names:
                pending.append(pos)
        else:
            tokens.append("s")
    return tokens


def has_length(fn: Fn, p: Param) -> bool:
    """Return True when the function has a length parameter for the buffer p."""
    return any(q.name == f"{p.name}_len" for q in fn.params)


def struct_token(fn: Fn, p: Param, pos: int) -> str:
    """Return the token of a struct pointer: result, new state or state."""
    if p.name == "out":
        return f"S:{class_name(p.ctype)}"
    if pos == 0 and "_init" in fn.c_name:
        return f"N:{p.ctype}"
    return "st"


def php_params(fn: Fn) -> list[str]:
    """Return the PHP parameters of the wrapper."""
    out = []
    for p, tok in zip(fn.params, spec_tokens(fn), strict=True):
        if tok.startswith("in:"):
            out.append(f"array ${camel(p.name)}")
        elif tok.startswith("io:"):
            out.append(f"array &${camel(p.name)}")
        elif tok == "s":
            out.append(f"{SCALARS.get(p.ctype, 'int')} ${camel(p.name)}")
        elif tok == "st":
            out.append(f"State ${camel(p.name)}")
    return out


def php_return(fn: Fn) -> str:
    """Return the PHP return type of the wrapper."""
    if not fn.has_detail:
        return "string" if fn.ret.startswith("const char") else "int"
    for p, tok in zip(fn.params, spec_tokens(fn), strict=True):
        if tok.startswith("O:"):
            return SCALARS.get(p.ctype, "int")
        if tok.startswith("S:"):
            return tok[2:]
        if tok.startswith("N:"):
            return "State"
    return "void"


def method_text(fn: Fn) -> str:
    """Return the PHP source of one wrapper method."""
    spec = " ".join(spec_tokens(fn))
    args = ", ".join(
        ("&" if t.startswith("io:") else "") + "$" + camel(p.name)
        for p, t in zip(fn.params, spec_tokens(fn), strict=True)
        if t.startswith(("in:", "io:")) or t in ("s", "st")
    )
    ret = php_return(fn)
    doc = (fn.doc or "See the C header.").replace("*/", "* /")
    body = f"        $args = [{args}];\n"
    call = f"Native::call('{fn.c_name}', '{spec}', $args)"
    body += f"        return {call};\n" if ret != "void" else f"        {call};\n"
    sig = ", ".join(php_params(fn))
    return (
        f"    /** {doc} */\n    public static function {fn.method}({sig}): {ret}\n"
        f"    {{\n{body}    }}\n"
    )


def stats_php(fns: list[Fn]) -> str:
    """Return the source of the Stats class."""
    head = (
        f"<?php\n{BANNER}\ndeclare(strict_types=1);\n\nnamespace RiceMath\\DescriptiveStats;\n\n"
        "/** One static method for each function of the C library. */\nfinal class Stats\n{\n"
    )
    return head + "\n".join(method_text(f) for f in fns) + "}\n"


def results_php(structs: dict[str, list[tuple[str, str]]]) -> str:
    """Return the source of the result classes."""
    out = [f"<?php\n{BANNER}\ndeclare(strict_types=1);\n\nnamespace RiceMath\\DescriptiveStats;\n"]
    for name, fields in structs.items():
        if name == "RmStatsErrorDetail" or any("[" in f[1] for f in fields):
            continue
        props = ", ".join(
            f"public {SCALARS.get(t, 'int')} ${camel(n)}" for t, n in fields
        )
        make = ", ".join(f"$c->{n}" for _t, n in fields)
        out.append(
            f"/** Result of the C struct {name}. */\nfinal readonly class {class_name(name)}\n{{\n"
            f"    public function __construct({props})\n    {{\n    }}\n\n"
            f"    public static function fromNative(\\FFI\\CData $c): self\n    {{\n"
            f"        return new self({make});\n    }}\n}}\n"
        )
    return "\n".join(out)


def load_pages() -> ModuleType:
    """Load tools/check_pages.py as a module."""
    spec = importlib.util.spec_from_file_location("check_pages", ROOT / "tools/check_pages.py")
    if spec is None or spec.loader is None:
        message = "cannot load tools/check_pages.py"
        raise ImportError(message)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def signature(fn: Fn) -> str:
    """Return the PHP call signature for the page."""
    return f"Stats::{fn.method}({', '.join(php_params(fn))}): {php_return(fn)}"


def table_rows(fns: list[Fn], deferred: list[str]) -> list[str]:
    """Return one table row for each function; the float form shares the row."""
    rows = ["| PHP call | C function | Inputs and result, with units |", "| --- | --- | --- |"]
    for fn in fns:
        if fn.c_name.endswith("_f32"):
            continue
        twin = next((f for f in fns if f.c_name == fn.c_name + "_f32"), None)
        calls = f"`{signature(fn)}`" + (f"<br>`{twin.method}` for `float`" if twin else "")
        names = f"`{fn.c_name}`" + (f"<br>`{twin.c_name}`" if twin else "")
        doc = (fn.doc or "See the C header.").replace("|", "\\|")
        rows.append(f"| {calls} | {names} | {doc} |")
    rows.extend(
        f"| Not bound | `{name}` | the forms of this language come with its own task |"
        for name in deferred
    )
    return rows


def sections(fns: list[Fn]) -> list[str]:
    """Return the function sections and the line of omitted names."""
    pages = load_pages()
    text = (ROOT / "docs/pages/functions.md").read_text(encoding="utf-8")
    bodies = pages.sections(text)
    canonical = {pages.normalize(n): n for n in pages.public_names(ROOT)}
    out: list[str] = []
    done: set[str] = set()
    for fn in fns:
        key = pages.normalize(fn.c_name.removeprefix("rm_stats_"))
        if key not in canonical or key in done or fn.c_name.endswith("_f32"):
            continue
        done.add(key)
        plain = pages.plain(bodies[key][0])
        out.append(
            f"### {fn.method}\n\n`{signature(fn)}`\n\n**In plain words:** {plain}\n\n"
            f"{fn.doc or 'See the C header.'}\n"
        )
    omitted = sorted(n for k, n in canonical.items() if k not in done)
    return [f"Not in this language: {', '.join(omitted)}\n", *out]


def page_block(fns: list[Fn], deferred: list[str]) -> str:
    """Return the generated part of the page."""
    intro = (
        "Each function has a `float` form with the suffix `F32`; it takes `float` data and "
        "gives `float` results. `U` is the unit of your data.\n"
    )
    return "\n".join([intro, *table_rows(fns, deferred), "", *sections(fns)])


def outputs() -> dict[Path, str]:
    """Return every generated file with its text."""
    lines, fns, structs = read_header()
    names = set(re.findall(r"\b(rm_stats_\w+)\(", HEADER.read_text(encoding="utf-8")))
    deferred = sorted(name for name in names if is_number_form(name, names))
    reasons = "# @generated by tools/gen_php.py: function<TAB>reason\n" + "".join(
        f"{name}\tthe forms of this language come with its own task\n" for name in deferred
    )
    banner = "/* DO NOT EDIT: written by tools/gen_php.py from the C header. */\n"
    readme = (PHP / "README.md").read_text(encoding="utf-8")
    head, rest = readme.split(BEGIN, 1)
    tail = rest.split(END, 1)[1]
    page = f"{head}{BEGIN}\n\n{page_block(fns, deferred)}\n{END}{tail}"
    return {
        PHP / "not-in-this-package.tsv": reasons,
        PHP / "src/declarations.h": banner + "\n".join(lines) + "\n",
        PHP / "src/Stats.php": stats_php(fns),
        PHP / "src/Results.php": results_php(structs),
        PHP / "README.md": page,
    }


def main() -> int:
    """Write the files, or with --check compare them."""
    files = outputs()
    if "--check" in sys.argv:
        stale = [p for p, t in files.items() if not p.exists() or p.read_text() != t]
        for path in stale:
            sys.stderr.write(f"stale generated file: {path.relative_to(ROOT)}\n")
        return 1 if stale else 0
    for path, text in files.items():
        path.write_text(text, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
