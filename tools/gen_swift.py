"""Write the Swift wrapper files, the replay table and the function table of the page.

The input is the C header. With --check nothing is written: a difference between the files on
disk and the generated text is an error.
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
HEADER = ROOT / "capi/include/ricemath_descriptive_stats.h"
SRC = ROOT / "swift/Sources/RiceMathDescriptiveStats"
TESTS = ROOT / "swift/tests/RiceMathDescriptiveStatsTests"
TSV = ROOT / "swift/not-in-this-package.tsv"
PAGE = ROOT / "swift/README.md"
FUNCTIONS_MD = ROOT / "docs/pages/functions.md"
BEGIN = "<!-- functions:begin -->"
END = "<!-- functions:end -->"
BANNER = "// DO NOT EDIT: written by tools/gen_swift.py from the C header.\n"
SCALARS = {
    "int32_t": "Int32", "uint64_t": "UInt64", "size_t": "Int", "uint8_t": "UInt8",
}
BOOLS = frozenset(("bias", "yates", "exact", "continuity"))
WORK = frozenset(("scratch", "work", "order"))
OUTARR = frozenset((
    "out", "out_values", "out_cdf", "out_variance", "counts", "density", "sums", "coef", "se",
    "flags",
))
GROUPS = frozenset(("sizes", "n", "mean", "sd", "variance"))
KEYWORDS = frozenset(("in", "is", "as", "default", "repeat", "init", "self", "case", "func"))
OUT_LEN = {
    ("expected_counts", "out"): "rows * cols",
    ("poly_fit", "coef"): "degree + 1", ("poly_fit", "se"): "degree + 1",
    ("multi_fit", "coef"): "columns", ("multi_fit", "se"): "columns",
    ("histogram_counts", "counts"): "edges.count - 1",
    ("histogram_density", "counts"): "edges.count - 1",
    ("histogram_density", "density"): "edges.count - 1",
    ("histogram_equal_counts", "counts"): "bins",
    ("histogram_equal_density", "counts"): "bins",
    ("histogram_equal_density", "density"): "bins",
    ("histogram_weighted", "sums"): "edges.count - 1",
    ("histogram_weighted_density", "density"): "edges.count - 1",
}
LAG_FUNCTIONS = ("autocovariance_biased", "autocovariance_unbiased",
                 "autocorrelation_biased", "autocorrelation_unbiased")
STATES = {
    "running_moments": "RunningMoments", "running_weighted": "RunningWeighted",
    "running_covariance": "RunningCovariance", "exponential_moments": "ExponentialMoments",
}
NOT_HERE = {
    "rm_stats_error_kind": "the package reads the kind from the code of each error",
    "rm_stats_error_kind_name": "the package names the kind with its own enum",
    "rm_stats_fit_work_len": "the package sizes the work buffers by itself",
    "rm_stats_theil_sen_work_len": "the package sizes the work buffers by itself",
    "rm_stats_ks_one_sample_work_len": "the package sizes the work buffers by itself",
}
BUFFERED = ("running_histogram_", "running_sketch_")
HISTORY_REASON = "the state keeps pointers to buffers of the caller; the package has no safe call"
CALL = re.compile(r"^int32_t (rm_stats_\w+)\(([^)]*)\);(?: /\* (.*?) \*/)?$", re.MULTILINE)
STRUCT = re.compile(r"typedef struct (\w+) \{ (.*?) \} (\w+);")


@dataclass
class Param:
    """One parameter of a C function."""

    ctype: str
    name: str
    const: bool
    ptr: bool


@dataclass
class Fn:
    """One C function of the header."""

    name: str
    params: list[Param]
    doc: str

    @property
    def base(self) -> str:
        """Return the name without the prefix and without the f32 suffix."""
        return re.sub(r"_f32$", "", self.name.removeprefix("rm_stats_"))

    @property
    def f32(self) -> bool:
        """Return True for the float form."""
        return self.name.endswith("_f32")


@dataclass
class Shape:
    """The role of each parameter of a function."""

    fn: Fn
    roles: dict[str, str] = field(default_factory=dict)
    bound: dict[str, list[str]] = field(default_factory=dict)


def camel(name: str) -> str:
    """Return the Swift spelling of a C name."""
    parts = name.split("_")
    text = parts[0] + "".join(p[:1].upper() + p[1:] for p in parts[1:])
    return f"`{text}`" if text in KEYWORDS else text


def upper_camel(name: str) -> str:
    """Return the Swift type spelling of a C name."""
    return "".join(p[:1].upper() + p[1:] for p in name.split("_"))


def parse_param(text: str) -> Param:
    """Read one C parameter."""
    match = re.match(r"^(const )?([\w ]+?)\s*(\*)?\s*(\w+)$", text.strip())
    if not match:
        message = f"cannot read the parameter {text}"
        raise ValueError(message)
    return Param(match[2].strip(), match[4], bool(match[1]), bool(match[3]))


def read_header() -> tuple[list[Fn], dict[str, list[tuple[str, str]]]]:
    """Read the functions and the result structs of the header."""
    text = HEADER.read_text(encoding="utf-8")
    funcs = [
        Fn(m[1], [parse_param(p) for p in m[2].split(",") if p.strip()], m[3] or "")
        for m in CALL.finditer(text)
    ]
    structs: dict[str, list[tuple[str, str]]] = {}
    for m in STRUCT.finditer(text):
        if m[3] == "RmStatsErrorDetail" or "words[" in m[2]:
            continue
        fields = [
            tuple(f.strip().rsplit(" ", 1)) for f in m[2].split(";") if f.strip()
        ]
        structs[m[3]] = [(t, n) for t, n in fields]
    return funcs, structs


def header_names() -> list[str]:
    """Read every function name of the C header."""
    text = HEADER.read_text(encoding="utf-8")
    return sorted(set(re.findall(r"\b(rm_stats_\w+)\s*\(", text)))


def state_class(fn: Fn) -> str | None:
    """Return the Swift class name of a function of a running state, or None."""
    for prefix, cls in STATES.items():
        if fn.base.startswith(prefix + "_"):
            return cls + ("F32" if fn.f32 else "")
    return None


def shape_of(fn: Fn) -> Shape:
    """Decide the role of each parameter."""
    shape = Shape(fn)
    names = {p.name for p in fn.params}
    for p in fn.params:
        if p.name.endswith("_len") and not p.ptr:
            stem = p.name[:-4]
            arrays = [q for q in fn.params if q.ptr and not q.ctype.startswith("RmStats")]
            shape.bound[p.name] = [q.name for q in arrays if q.name == stem] or [
                q.name for q in arrays if q.name.startswith(stem + "_")
            ]
    shape.bound["group_count"] = [q.name for q in fn.params if q.ptr and q.name in GROUPS]
    counted = {a for arrays in shape.bound.values() for a in arrays}
    for p in fn.params:
        shape.roles[p.name] = role_of(p, counted, names)
    return shape


def role_of(p: Param, counted: set[str], names: set[str]) -> str:
    """Return the role of one parameter."""
    if p.ctype == "RmStatsErrorDetail":
        return "detail"
    if not p.ptr:
        return "len" if p.name.endswith("_len") or p.name == "group_count" else "scalar"
    if p.ctype.startswith("RmStats"):
        if p.name == "state":
            return "state"
        return "other" if p.const else "outstruct"
    lenless = p.name == "table" or p.name.endswith("detected")
    if p.name in counted or lenless:
        if p.name in WORK:
            return "work"
        if p.name in OUTARR and not p.const and "out_len" in names | {"out_len"}:
            return "outarr"
        return "in" if p.const or lenless else "mutin"
    return "outscalar"


def elem(ctype: str, f32: bool) -> str:
    """Return the Swift element type of a C type."""
    if ctype in SCALARS:
        return SCALARS[ctype]
    return "Float" if f32 or ctype == "float" else "Double"


def swift_struct(ctype: str) -> str:
    """Return the Swift name of a C result struct."""
    return ctype.removeprefix("RmStats")


def public_params(shape: Shape) -> list[tuple[Param, str]]:
    """Return the public parameters with their Swift types."""
    out = []
    for p in shape.fn.params:
        role = shape.roles[p.name]
        base = elem(p.ctype, shape.fn.f32)
        if role in ("in", "mutin"):
            out.append((p, "[Bool]" if p.name.endswith("detected") else f"[{base}]"))
        elif role == "scalar":
            out.append((p, "Bool" if p.name in BOOLS else base))
        elif role == "other":
            out.append((p, state_class(shape.fn) or "Never"))
    return out


def length_of(shape: Shape, p: Param) -> str:
    """Return the Swift expression for the length of an output array."""
    key = (shape.fn.base, p.name)
    if shape.fn.base in LAG_FUNCTIONS:
        return "maxLag + 1"
    if key in OUT_LEN:
        return OUT_LEN[key]
    for name, role in shape.roles.items():
        if role in ("in", "mutin") and not name.endswith("detected"):
            return f"{camel(name)}.count"
    return "0"


def arg_for(shape: Shape, p: Param) -> str:
    """Return the Swift argument of one C parameter in the call."""
    role = shape.roles[p.name]
    if role == "detail":
        return "&detail"
    if role == "len":
        arrays = shape.bound[p.name]
        return f"cnt_{arrays[0]}" if arrays else "0"
    if role in ("outstruct", "outscalar", "state"):
        return "&state" if role == "state" else f"&{camel(p.name)}"
    if role == "other":
        return f"&{camel(p.name)}State"
    if role in ("in", "mutin", "work", "outarr"):
        return f"ptr_{p.name}"
    if p.name in BOOLS:
        return f"({camel(p.name)} ? 1 : 0)"
    return camel(p.name)


def wrapper_lines(shape: Shape) -> list[tuple[str, str]]:
    """Return the closures that give pointers: (opening, closing) pairs."""
    f32 = shape.fn.f32
    pairs = []
    for p in shape.fn.params:
        role = shape.roles[p.name]
        et = elem(p.ctype, f32)
        var = camel(p.name) + ("Raw" if p.name.endswith("detected") else "")
        if role == "in":
            const = "UnsafePointer"
            head = f"withIn({var}) {{ (ptr_{p.name}: {const}<{et}>, cnt_{p.name}: Int) -> Int32 in"
        elif role in ("mutin", "work", "outarr"):
            head = (
                f"withMut(&{var}) {{ (ptr_{p.name}: UnsafeMutablePointer<{et}>, "
                f"cnt_{p.name}: Int) -> Int32 in"
            )
        else:
            continue
        if p.name.endswith("detected"):
            head = head.replace("UnsafePointer<UInt8>, cnt_", "UnsafePointer<UInt8>, cnt_")
        pairs.append((head, "}"))
    return pairs


def call_text(shape: Shape) -> str:
    """Return the nested call of the C function."""
    args = ", ".join(arg_for(shape, p) for p in shape.fn.params)
    call = f"{shape.fn.name}({args})"
    lines = wrapper_lines(shape)
    text = call
    for head, tail in reversed(lines):
        text = f"{head}\n{text}\n{tail}"
    return text


def prologue(shape: Shape) -> list[str]:
    """Return the lines that make the buffers and check the lengths."""
    lines = []
    for p in shape.fn.params:
        role = shape.roles[p.name]
        et = elem(p.ctype, shape.fn.f32)
        var = camel(p.name)
        if role == "mutin":
            lines.append(f"var {var} = {var}")
        elif p.name.endswith("detected") and role == "in":
            lines.append(f"let {var}Raw: [UInt8] = {var}.map {{ $0 ? 1 : 0 }}")
        elif role == "outarr":
            size = length_of(shape, p)
            lines.append(f"var {var} = [{et}](repeating: 0, count: Swift.max({size}, 0))")
        elif role == "outstruct":
            lines.append(f"var {var} = {p.ctype}()")
        elif role == "outscalar":
            lines.append(f"var {var}: {et} = 0")
        elif role == "other":
            lines.append(f"var {var}State = {var}.state")
    lines.extend(length_checks(shape))
    return lines


def length_checks(shape: Shape) -> list[str]:
    """Return the lines that check that arrays of one group have one length."""
    lines = []
    fn = shape.fn
    for name, arrays in shape.bound.items():
        ins = [a for a in arrays if shape.roles[a] in ("in", "mutin")]
        for other in ins[1:]:
            lines.append(
                f'try requireLength({camel(other)}.count, {camel(ins[0])}.count, "{other}")'
            )
        _ = name
    names = shape.roles
    for p in fn.params:
        if p.name == "detected":
            lines.append(f'try requireLength(detected.count, {camel("values")}.count, "detected")')
        elif p.name.endswith("_detected"):
            base = p.name[: -len("_detected")]
            lines.append(f'try requireLength({camel(p.name)}.count, {camel(base)}.count, "{p.name}")')
        elif p.name == "table":
            size = "rows * cols" if "rows" in names else "4"
            lines.append(f'try requireLength(table.count, {size}, "table")')
    return lines


def work_names(shape: Shape) -> list[str]:
    """Return the names of the work arrays."""
    return [p.name for p in shape.fn.params if shape.roles[p.name] == "work"]


def result_items(shape: Shape) -> list[tuple[str, str, str]]:
    """Return the outputs as (label, type, expression)."""
    items = []
    for p in shape.fn.params:
        role = shape.roles[p.name]
        var = camel(p.name)
        et = elem(p.ctype, shape.fn.f32)
        label = "result" if p.name == "out" else camel(p.name)
        if role == "outstruct":
            kind = swift_struct(p.ctype)
            items.append((label, kind, f"{kind}({var})"))
        elif role == "outscalar":
            items.append((label, et, var))
        elif role == "outarr":
            if p.name == "flags":
                items.append((label, "[Bool]", f"{var}.map {{ $0 != 0 }}"))
            elif shape.fn.base == "kaplan_meier" and p.name.startswith("out_"):
                items.append((label, f"[{et}]", f"Array({var}.prefix(out.steps))"))
            else:
                items.append((label, f"[{et}]", var))
    if not items:
        items.extend(
            (camel(p.name), f"[{elem(p.ctype, shape.fn.f32)}]", camel(p.name))
            for p in shape.fn.params if shape.roles[p.name] == "mutin"
        )
    return items


def return_parts(items: list[tuple[str, str, str]]) -> tuple[str, str]:
    """Return the Swift return type and the return statement."""
    if not items:
        return "", ""
    if len(items) == 1:
        return f" -> {items[0][1]}", f"return {items[0][2]}"
    types = ", ".join(f"{label}: {t}" for label, t, _ in items)
    values = ", ".join(f"{label}: {e}" for label, _, e in items)
    return f" -> ({types})", f"return ({values})"


def body_lines(shape: Shape, indent: str) -> list[str]:
    """Return the body statements of a wrapper, without the return."""
    works = work_names(shape)
    sizes = " + ".join(
        f"{camel(p.name)}.count" for p in shape.fn.params
        if shape.roles[p.name] in ("in", "mutin") and not p.name.endswith("detected")
    ) or "0"
    lines = prologue(shape)
    lines.append(f"var workLens = [Int](repeating: Swift.max(16, {sizes}), count: {len(works)})")
    lines.append("var detail = RmStatsErrorDetail()")
    lines.append("var code: Int32 = 0")
    lines.append("repeat {")
    lines.append("detail = RmStatsErrorDetail()")
    for i, w in enumerate(works):
        p = next(q for q in shape.fn.params if q.name == w)
        lines.append(f"var {camel(w)} = [{elem(p.ctype, shape.fn.f32)}](repeating: 0, "
                     f"count: workLens[{i}])")
    lines.append(f"code = {call_text(shape)}")
    names = ", ".join(f'"{w}"' for w in works)
    lines.append(f"}} while code != 0 && growWork(code, detail, [{names}], &workLens)")
    lines.append("try check(code, detail)")
    return [indent + ln for ln in lines]


def signature(shape: Shape) -> str:
    """Return the Swift parameter list."""
    return ", ".join(f"{camel(p.name)}: {t}" for p, t in public_params(shape))


def doc_lines(shape: Shape, indent: str) -> str:
    """Return the doc comment of a wrapper."""
    text = shape.fn.doc or "Call the C function of the same name."
    return f"{indent}/// {text}\n{indent}/// C function: `{shape.fn.name}`\n"


def render_function(shape: Shape, name: str) -> str:
    """Return the Swift text of one free function."""
    items = result_items(shape)
    ret, stmt = return_parts(items)
    body = body_lines(shape, "    ")
    if stmt:
        body.append("    " + stmt)
    return (
        doc_lines(shape, "")
        + f"public func {name}({signature(shape)}) throws{ret} {{\n" + "\n".join(body) + "\n}\n"
    )


def render_method(shape: Shape, name: str) -> str:
    """Return the Swift text of one method of a state class."""
    items = result_items(shape)
    ret, stmt = return_parts(items)
    body = body_lines(shape, "        ")
    if stmt:
        body.append("        " + stmt)
    return (
        doc_lines(shape, "    ")
        + f"    public func {name}({signature(shape)}) throws{ret} {{\n" + "\n".join(body)
        + "\n    }\n"
    )


def render_init(shape: Shape, cls: str) -> str:
    """Return the Swift text of the initializer of a state class."""
    body = body_lines(shape, "        ")
    return (
        doc_lines(shape, "    ")
        + f"    public init({signature(shape)}) throws {{\n" + "\n".join(body) + "\n    }\n"
    ).replace("&state", "&self.state") if cls else ""


def render_class(cls: str, shapes: list[Shape], c_type: str) -> str:
    """Return the Swift text of one state class."""
    lines = [
        BANNER, "import CRiceMathDescriptiveStats\n",
        f"/// A running calculation. Use one value in one thread at a time.\n"
        f"public final class {cls} {{",
        f"    var state = {c_type}()\n",
    ]
    for shape in shapes:
        op = shape.fn.base
        for prefix in STATES:
            op = op.removeprefix(prefix + "_")
        if op == "init":
            lines.append(render_init(shape, cls))
        else:
            lines.append(render_method(shape, camel(op)))
    lines.append("}")
    return "\n".join(lines) + "\n"


def swift_type_of(c: str, f32: bool) -> str:
    """Return the Swift type of a struct field."""
    return SCALARS.get(c) or elem(c, f32)


def render_types(structs: dict[str, list[tuple[str, str]]]) -> str:
    """Return the text of Types.swift."""
    lines = [BANNER, "import CRiceMathDescriptiveStats\n"]
    for c_name, fields in structs.items():
        name = swift_struct(c_name)
        f32 = name.endswith("F32")
        lines.append(f"/// The result `{name}` of the C struct `{c_name}`.")
        lines.append(f"public struct {name}: Sendable, Equatable {{")
        lines.extend(f"    public let {camel(n)}: {swift_type_of(t, f32)}" for t, n in fields)
        lines.append(f"    init(_ c: {c_name}) {{")
        lines.extend(f"        {camel(n)} = c.{n}" for _, n in fields)
        lines.append("    }\n}\n")
    return "\n".join(lines)


def render_runtime() -> str:
    """Return the text of Runtime.swift."""
    return BANNER + RUNTIME


RUNTIME = '''
import CRiceMathDescriptiveStats

/// The kind of an error of the C library.
public enum StatsErrorKind: Int32, Sendable {
    /// The input is not valid.
    case invalidInput = 1
    /// The inputs are valid but have no value.
    case noValue = 2
    /// A required pointer was null.
    case nullPointer = 3
    /// The library caught an internal panic.
    case panic = 4
    /// The library found an error that this package does not know.
    case unknownError = 5
}

/// An error of a calculation, with the position and name of the failing input.
public struct StatsError: Error, Sendable, CustomStringConvertible {
    /// The kind of the error.
    public let kind: StatsErrorKind
    /// The 1-based position of the failing parameter, or 0.
    public let position: Int
    /// The name of the failing input, or an empty text.
    public let field: String
    /// The reason in plain words, or an empty text.
    public let reason: String
    /// The expected count, when the library gives one.
    public let expected: UInt64?
    /// The found count, when the library gives one.
    public let found: UInt64?
    /// The index of the failing value, when the library gives one.
    public let index: UInt64?
    /// The expected value, when the library gives one.
    public let expectedValue: Double?
    /// The found value, when the library gives one.
    public let foundValue: Double?

    init(kind: StatsErrorKind, field: String, reason: String) {
        self.kind = kind
        position = 0
        self.field = field
        self.reason = reason
        expected = nil
        found = nil
        index = nil
        expectedValue = nil
        foundValue = nil
    }

    init(code: Int32, detail: RmStatsErrorDetail) {
        kind = StatsErrorKind(rawValue: code & 0xff) ?? .unknownError
        position = Int(code >> 8)
        field = text(detail.field)
        reason = text(detail.reason)
        let set = detail.set
        expected = set & RM_STATS_DETAIL_EXPECTED != 0 ? detail.expected : nil
        found = set & RM_STATS_DETAIL_FOUND != 0 ? detail.found : nil
        index = set & RM_STATS_DETAIL_INDEX != 0 ? detail.index : nil
        expectedValue = set & RM_STATS_DETAIL_EXPECTED_VALUE != 0 ? detail.expected_value : nil
        foundValue = set & RM_STATS_DETAIL_FOUND_VALUE != 0 ? detail.found_value : nil
    }

    /// A short text with the kind, the name of the input and the reason.
    public var description: String {
        "\\(kind): \\(field) \\(reason)"
    }
}

/// The version of the C library.
public func libraryVersion() -> String {
    String(cString: rm_stats_version())
}

func text<T>(_ tuple: T) -> String {
    withUnsafeBytes(of: tuple) { raw in
        String(decoding: raw.prefix { $0 != 0 }, as: UTF8.self)
    }
}

func check(_ code: Int32, _ detail: RmStatsErrorDetail) throws {
    if code != 0 {
        throw StatsError(code: code, detail: detail)
    }
}

func requireLength(_ have: Int, _ want: Int, _ field: String) throws {
    if have != want {
        throw StatsError(kind: .invalidInput, field: field, reason: "has the wrong length")
    }
}

func growWork(_ code: Int32, _ detail: RmStatsErrorDetail, _ names: [String], _ lens: inout [Int])
    -> Bool {
    guard code & 0xff == 1, text(detail.reason).contains("short") else { return false }
    let name = text(detail.field)
    guard let at = names.firstIndex(of: name), lens[at] < (1 << 28) else { return false }
    lens[at] *= 2
    return true
}

func withIn<E, R>(_ array: [E], _ body: (UnsafePointer<E>, Int) -> R) -> R {
    if array.isEmpty {
        let dummy = UnsafeMutablePointer<E>.allocate(capacity: 1)
        defer { dummy.deallocate() }
        return body(UnsafePointer(dummy), 0)
    }
    return array.withUnsafeBufferPointer { body($0.baseAddress!, $0.count) }
}

func withMut<E, R>(_ array: inout [E], _ body: (UnsafeMutablePointer<E>, Int) -> R) -> R {
    if array.isEmpty {
        let dummy = UnsafeMutablePointer<E>.allocate(capacity: 1)
        defer { dummy.deallocate() }
        return body(dummy, 0)
    }
    return array.withUnsafeMutableBufferPointer { body($0.baseAddress!, $0.count) }
}
'''


def signature_key(shape: Shape) -> str:
    """Return the public signature without the result."""
    return signature(shape).replace("Float", "Double")


def function_groups(funcs: list[Fn]) -> dict[str, dict[bool, Shape]]:
    """Group the free functions by base name."""
    groups: dict[str, dict[bool, Shape]] = {}
    for fn in funcs:
        if state_class(fn) or fn.name in NOT_HERE or fn.base.startswith(BUFFERED):
            continue
        groups.setdefault(fn.base, {})[fn.f32] = shape_of(fn)
    return groups


def swift_names(groups: dict[str, dict[bool, Shape]]) -> dict[str, str]:
    """Return the Swift name of each C function."""
    names = {}
    for base, forms in groups.items():
        for f32, shape in forms.items():
            plain = camel(base)
            clash = (not f32) or False
            if f32 and False in forms and signature(shape) == signature(forms[False]).replace(
                "Double", "Float"
            ) and "Float" not in signature(shape):
                plain += "F32"
            names[shape.fn.name] = plain
            _ = clash
    return names


def render_functions(groups: dict[str, dict[bool, Shape]], names: dict[str, str]) -> str:
    """Return the text of Functions.swift."""
    parts = [BANNER, "import CRiceMathDescriptiveStats\n"]
    for base in sorted(groups):
        for f32 in (False, True):
            shape = groups[base].get(f32)
            if shape:
                parts.append(render_function(shape, names[shape.fn.name]))
    return "\n".join(parts)


def state_groups(funcs: list[Fn]) -> dict[str, list[Shape]]:
    """Group the functions of the running states by class."""
    out: dict[str, list[Shape]] = {}
    for fn in funcs:
        cls = state_class(fn)
        if cls:
            out.setdefault(cls, []).append(shape_of(fn))
    return out


def state_c_type(shapes: list[Shape]) -> str:
    """Return the C type of the state of a class."""
    first = shapes[0].fn
    return next(p.ctype for p in first.params if p.name == "state")


def usable_class(shapes: list[Shape]) -> bool:
    """Return True when the class can be written (no pointer to a buffer of the caller)."""
    return not any(p.ptr and p.name in ("counts", "pos", "neg", "edges") for s in shapes
                   for p in s.fn.params if s.fn.base.endswith("_init"))


def covered_names(funcs: list[Fn], groups: dict[str, dict[bool, Shape]]) -> set[str]:
    """Return the C functions that the package calls."""
    names = {s.fn.name for forms in groups.values() for s in forms.values()}
    for cls, shapes in state_groups(funcs).items():
        if usable_class(shapes):
            names |= {s.fn.name for s in shapes}
        _ = cls
    names.add("rm_stats_version")
    return names


def render_tsv(covered: set[str]) -> str:
    """Return the list of C functions that the package lacks."""
    rows = []
    for name in header_names():
        if name in covered:
            continue
        reason = NOT_HERE.get(name, HISTORY_REASON)
        rows.append(f"{name}\t{reason}\n")
    return "".join(rows)


def replay_call(shape: Shape, name: str) -> str | None:
    """Return the Swift closure that replays one function, or None."""
    f32 = shape.fn.f32
    bits = "32" if f32 else "64"
    args = []
    for p, t in public_params(shape):
        label = camel(p.name)
        if t.startswith("[") and t != f"[{elem('double', f32)}]" and p.name != "table":
            return None
        if p.name == "table":
            call = "r.table()"
        elif t.startswith("["):
            call = f"r.slice{bits}()"
        elif t == "Bool":
            call = "r.bool()"
        elif t in ("Double", "Float"):
            call = f"r.real{bits}()"
        elif t == "Int32":
            call = f"r.int32({'true' if p.name == 'kind' else 'false'})"
        elif t == "UInt64":
            call = "r.uint64()"
        elif t == "Int":
            call = "r.int()"
        else:
            return None
        args.append(f"{label}: {call}")
    items = result_items(shape)
    if len(items) != 1:
        return None
    kind = items[0][1]
    call = f"{name}({', '.join(args)})"
    if kind in ("Double", "Float"):
        wrap = f".scalar(Double(try {call}))"
    elif kind.startswith("["):
        wrap = f".vector(try {call}.map {{ Double($0) }})"
    else:
        return (
            f'    "{shape.fn.base}": {{ r in let v = try {call}; '
            "return .fields { v.replayValue($0) } },"
        )
    return f'    "{shape.fn.base}": {{ r in {wrap} }},'


def render_replay(
    groups: dict[str, dict[bool, Shape]], names: dict[str, str],
    structs: dict[str, list[tuple[str, str]]],
) -> str:
    """Return the text of the replay table of the tests."""
    lines = [BANNER, "@testable import RiceMathDescriptiveStats\n"]
    for c_name, fields in structs.items():
        lines.append(f"extension {swift_struct(c_name)} {{")
        lines.append("    func replayValue(_ name: String) -> Double? {")
        lines.append("        switch name {")
        lines.extend(
            f'        case "{n}": return Double({camel(n)})' for _, n in fields
        )
        lines.append("        default: return nil")
        lines.append("        }\n    }\n}\n")
    for f32 in (False, True):
        lines.append(
            f"let replayTable{'32' if f32 else '64'}: [String: @Sendable (ReplayRow) throws -> "
            "ReplayValue] = ["
        )
        for base in sorted(groups):
            shape = groups[base].get(f32)
            row = replay_call(shape, names[shape.fn.name]) if shape else None
            if row:
                lines.append(row)
        lines.append("]\n")
    return "\n".join(lines)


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


def short_doc(fn: Fn) -> str:
    """Return the doc of a function without the trailing full stop."""
    return fn.doc.rstrip(".") or "See the section of the function."


def table_row(label: str, shape: Shape, form: str, call: str) -> str:
    """Return one table line."""
    inputs = ", ".join(f"`{camel(p.name)}`: {t}" for p, t in public_params(shape)) or "none"
    items = result_items(shape)
    result = ", ".join(t for _, t, _ in items) or "nothing"
    return f"| `{label}` | {inputs} | {result}. {short_doc(shape.fn)}. ({form}) | `{call}` |"


def table_rows(
    groups: dict[str, dict[bool, Shape]], names: dict[str, str], funcs: list[Fn]
) -> list[str]:
    """Return one table line for each function."""
    rows = []
    for base in sorted(groups):
        forms = groups[base]
        first = forms.get(False) or forms[True]
        calls = ", ".join(sorted({s.fn.name for s in forms.values()}))
        form = "Double and Float forms" if len(forms) > 1 else "one form"
        rows.append(table_row(names[first.fn.name], first, form, calls))
    for cls, shapes in sorted(state_groups(funcs).items()):
        if not usable_class(shapes):
            continue
        for shape in shapes:
            op = shape.fn.base
            for prefix in STATES:
                op = op.removeprefix(prefix + "_")
            label = f"{cls}.{camel(op)}" if op != "init" else f"{cls}.init"
            rows.append(table_row(label, shape, "state class", shape.fn.name))
    return rows


def section_texts(
    groups: dict[str, dict[bool, Shape]], names: dict[str, str], pages: ModuleType
) -> tuple[list[str], list[str]]:
    """Return the function sections and the canonical names that have none."""
    bodies = pages.sections(FUNCTIONS_MD.read_text(encoding="utf-8"))
    by_norm = {pages.normalize(n): n for n in names.values()}
    out = []
    missing = []
    for name in sorted(pages.public_names(ROOT)):
        norm = pages.normalize(name)
        plain = pages.plain(bodies.get(norm, [""])[0])
        if norm not in by_norm or not plain:
            missing.append(name)
            continue
        swift = by_norm[norm]
        shape = next(
            groups[b][f] for b in groups for f in groups[b] if names[groups[b][f].fn.name] == swift
        )
        inputs = signature(shape)
        out.append(
            f"### {swift}\n\n`{swift}({inputs})`\n\n**In plain words:** {plain}\n\n"
            f"**Result:** {short_doc(shape.fn)}.\n"
        )
    return out, missing


def render_region(
    groups: dict[str, dict[bool, Shape]], names: dict[str, str], funcs: list[Fn]
) -> str:
    """Return the generated part of the page, with the markers."""
    secs, missing = section_texts(groups, names, load_pages())
    head = [
        BEGIN, "", "## Functions", "",
        "Each function has a `Float` form with the same name and `[Float]` or `Float` inputs.",
        "When the two forms have the same inputs, the `Float` form has the suffix `F32`.",
        "`U` means the unit of your data. The C function names show which library call runs.", "",
        "| Function | Inputs | Result | C functions |", "| --- | --- | --- | --- |",
    ]
    head.extend(table_rows(groups, names, funcs))
    head.extend(("", "Not in this language: " + ", ".join(missing), ""))
    return "\n".join([*head, *secs, END])


def generated_files() -> dict[Path, str]:
    """Build the text of every generated file."""
    funcs, structs = read_header()
    groups = function_groups(funcs)
    names = swift_names(groups)
    files = {
        SRC / "Runtime.swift": render_runtime(),
        SRC / "Types.swift": render_types(structs),
        SRC / "Functions.swift": render_functions(groups, names),
        TESTS / "ReplayTable.swift": render_replay(groups, names, structs),
    }
    for cls, shapes in sorted(state_groups(funcs).items()):
        if usable_class(shapes):
            files[SRC / f"{cls}.swift"] = render_class(cls, shapes, state_c_type(shapes))
    files[TSV] = render_tsv(covered_names(funcs, groups))
    page = PAGE.read_text(encoding="utf-8")
    head, rest = page.split(BEGIN, 1)
    files[PAGE] = head + render_region(groups, names, funcs) + rest.split(END, 1)[1]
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
        print("gen_swift: files differ from the generator output: " + ", ".join(bad))
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
