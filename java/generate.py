"""Generate Java downcalls from this repository's C header (standard library only)."""
import re
from collections.abc import Iterator
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
PACKAGE = ROOT / "java/src/main/java/com/ricemath/descriptivestats"
HEADER = (ROOT / "capi/include/ricemath_descriptive_stats.h").read_text()
# Functions of two precisions whose Java parameters are the same in both: the float form
# has a suffix.
F32_SUFFIX = ("fisher_exact", "fisher_conditional_odds_ratio", "chi_square_gof_uniform",
              "chi_square_independence", "g_test_independence", "cramers_v", "phi_coefficient",
              "mcnemar")


def camel(name: str) -> str:
    """Use the Java spelling of a C base name."""
    first, *rest = name.split("_")
    return first + "".join(s.title() for s in rest)


def prototypes() -> Iterator[tuple[str, list[tuple[str, str]], str]]:
    """Read declarations, including argument types and parameter names."""
    for match in re.finditer(r"int32_t rm_stats_(\w+)\(([^;]+)\); /\* (.*?) \*/", HEADER):
        name, args, doc = match.groups()
        if name == "error_kind" or name.startswith(("running_", "exponential_moments")):
            continue
        params = []
        for arg in args.split(", "):
            m = re.fullmatch(r"(.+?)(\w+)", arg)
            if m is None:
                message = f"Unsupported C argument: {arg}"
                raise ValueError(message)
            params.append((m[1].strip(), m[2]))
        # A lone "c" is the contour option; beside "b" it is a count cell (2 x 2 table), renamed cc.
        has_b = any(n == "b" for _, n in params)
        params = [(t, ("cc" if has_b else "contour") if n == "c" else n) for t, n in params]
        yield name, params, doc


def java_type(t: str) -> str:
    """Map a C input type to a Java scalar or caller array."""
    if "*" in t:
        if "uint8_t" in t:
            return "byte[]"
        return ("long" if "size_t" in t or "uint64_t" in t else
                "float" if "float" in t else "double") + "[]"
    return {"int32_t": "int", "float": "float", "double": "double", "size_t": "long",
            "uint64_t": "long"}[t]


SCALARS = {"double": (8, "D", "double"), "float": (4, "F", "float"),
           "size_t": (8, "L", "long"), "uint64_t": (8, "L", "long"),
           "int32_t": (4, "I", "int")}


def struct_layout(name: str) -> tuple[list[tuple[str, str, str, int]], int]:
    """Read the field types and offsets of a result struct (size_t is eight bytes)."""
    match = re.search(rf"typedef struct RmStats{name} \{{ (.*?) \}} RmStats{name};", HEADER)
    if match is None:
        message = f"no result struct RmStats{name} in the header"
        raise ValueError(message)
    offset, fields = 0, []
    for part in match[1].split(";"):
        if not part.strip():
            continue
        *kind, field = part.split()
        size, layout, jtype = SCALARS[" ".join(kind)]
        offset = (offset + size - 1) // size * size
        fields.append((camel(field), jtype, layout, offset))
        offset += size
    return fields, (offset + 7) // 8 * 8


def struct_fields() -> dict[str, list[str]]:
    """Read the extra result structs of the header: record name to field names."""
    found = {}
    for match in re.finditer(r"typedef struct RmStats(\w+) \{ (.*?) \} RmStats\w+;", HEADER):
        name, body = match.groups()
        if name in ("TestResult", "TestResultF32", "Interval", "IntervalF32"):
            continue
        fields = [part.split()[-1] for part in body.split(";") if part.strip()]
        if fields and all(re.fullmatch(r"[a-z_0-9]+", f) for f in fields) and "Error" not in name:
            found[name] = fields
    return found


def result_records() -> list[str]:
    """Render immutable records for the C result structs."""
    lines = []
    for name in struct_fields():
        layout_fields, _ = struct_layout(name)
        parts = [f[0] for f in layout_fields]
        lines += ["    /** Immutable native result."]
        lines += [f"     * @param {c} {c} component" for c in parts]
        components = ", ".join(f[1] + " " + f[0] for f in layout_fields)
        if name.startswith("Ratio"):
            lines += ["     */", f"    public record {name}({components}) {{"]
            for accessor, field, what in (("lowerLimit", "lower", "The lower limit"),
                                          ("upperLimit", "upper", "The upper limit"),
                                          ("upToLimit", "upTo",
                                           "The end of the lower half-line"),
                                          ("fromLimit", "from",
                                           "The start of the upper half-line")):
                lines += [f"        /** {what}.",
                          "         * @return the limit, or an empty value when it does not exist",
                          "         */",
                          f"        public OptionalDouble {accessor}() {{",
                          (f"            return Double.isNaN({field}) ? OptionalDouble.empty()"
                           f" : OptionalDouble.of({field});"),
                          "        }"]
            lines += ["    }"]
        else:
            lines += ["     */", f"    public record {name}({components}) {{ }}"]
    for name, fields, typ in (("TestResult", ["statistic", "pValue"], "double"),
                             ("TestResultF32", ["statistic", "pValue"], "float"),
                             ("Interval", ["lower", "upper"], "double"),
                             ("IntervalF32", ["lower", "upper"], "float")):
        lines += ["    /** Immutable native result."]
        lines += [f"     * @param {f} {f} component" for f in fields]
        components = ", ".join(typ + " " + f for f in fields)
        lines += ["     */", f"    public record {name}({components}) {{ }}"]
    return lines


def method_docs(doc: str, result: str, method: str, inputs: list[tuple[str, str]]) -> list[str]:
    """Render parameter documentation, signature and confined call scope."""
    lines = []
    doc = doc.replace("<", "&lt;").replace(">", "&gt;")
    lines += [f"    /** {doc}"]
    for t, n in inputs:
        text = (
            "caller array; mutable native buffers are copied back on success"
            if "*" in t
            else "option code or value, as described in the user page"
        )
        lines += [f"     * @param {n} {text}"]
    if result != "void":
        lines += [f"     * @return {doc}"]
    params = ", ".join(java_type(t) + " " + n for t, n in inputs)
    lines += ["     */",
              f"    public static {result} {method}({params}) {{",
              "        try (Call c = new Call()) {"]
    return lines


def buffer_lines(inputs: list[tuple[str, str]], result: str) -> list[str]:
    """Render native input buffers and result storage."""
    lines = []
    for t, n in inputs:
        if "*" in t:
            if n == "table" and not any(m == "rows" for _, m in inputs):
                lines += [
                    ("            if (table.length != 4) { throw new IllegalArgumentException("
                     '"table must have four counts"); }')
                ]
            writable = str(not t.startswith("const")).lower()
            expression = (
                f"c.indices({n}, {writable})" if "size_t" in t else f"c.buffer({n}, {writable})"
            )
            lines += [f"            MemorySegment {n}Buffer = {expression};"]
    if result != "void":
        size = max(16, struct_layout(result)[1] if result in struct_fields() else 0)
        lines += [f"            MemorySegment outBuffer = c.arena.allocate({size}, 8);"]
    return lines


def length_of(n: str, params: list[tuple[str, str]]) -> str:
    """Name the array whose length a C length argument carries."""
    names = [p for _, p in params]
    if n == "steps_len":
        return "steps_values"
    if n == "out_len" and "out_values" in names:
        return "out_values"
    return n[:-4]


def call_lines(name: str, params: list[tuple[str, str]]) -> list[str]:
    """Render native layouts, arguments and checked invocation."""
    lines = []
    layouts, values = [], []
    for t, n in params:
        layouts.append("P" if "*" in t else "SIZE" if t == "size_t" else
                       {"int32_t": "I", "float": "F", "double": "D", "uint64_t": "L"}[t])
        values.append("c.detail" if n == "detail" else
                      "outBuffer" if n == "count" else
                      f"Native.size({n})" if t == "size_t" and not n.endswith("_len") else
                      f"Native.size({length_of(n, params)}.length)" if n.endswith("_len") else
                      n + "Buffer" if "*" in t else n)
    lines += [f'            c.finish((int) Native.invoke("rm_stats_{name}", I,',
              "                new MemoryLayout[] {" + ", ".join(layouts) + "},",
              "                " + ", ".join(values) + "));"]
    return lines


def return_lines(result: str, *, f32: bool) -> list[str]:
    """Read a scalar or result record before the call arena closes."""
    lines = []
    if result != "void":
        layout = "F" if f32 else "D"
        if result == "size_t":
            expression = "outBuffer.get(L, 0)"
        elif result in ("double", "float"):
            expression = f"outBuffer.get({layout}, 0)"
        elif result in struct_fields():
            fields, _ = struct_layout(result)
            expression = f"new {result}(" + ", ".join(
                f"outBuffer.get({lay}, {off})" for _, _, lay, off in fields) + ")"
        else:
            offset = 4 if f32 else 8
            expression = (
                f"new {result}(outBuffer.get({layout}, 0), outBuffer.get({layout}, {offset}))"
            )
        lines += ["            return " + expression + ";"]
    return lines


def method_lines(name: str, params: list[tuple[str, str]], doc: str) -> list[str]:
    """Render one typed method from a C declaration."""
    f32 = name.endswith("_f32")
    base = name.removesuffix("_f32")
    method = camel(base)
    if f32 and base in F32_SUFFIX:
        method += "F32"
    outtype = next((t for t, n in params if n in ("out", "count")), None)
    vector = (any(n == "out_len" for _, n in params) and outtype is not None
              and "RmStats" not in outtype)
    result = "void" if vector or outtype is None else outtype.replace("*", "").strip()
    result = result.replace("RmStats", "")
    inputs = [(t, n) for t, n in params if not n.endswith("_len")
              and n != "detail" and (n not in ("out", "count") or vector)]
    lines = method_docs(doc, "long" if result == "size_t" else result, method, inputs)
    lines += buffer_lines(inputs, result)
    lines += call_lines(name, params)
    lines += return_lines(result, f32=f32)
    lines += ["        }", "    }"]
    return lines


def metadata_methods() -> list[str]:
    """Render fixed error classification and version methods."""
    lines = []
    lines += ["    /** Length in values of the work buffer of a polynomial or multiple fit.",
              "     * @param n number of points", "     * @param p number of columns",
              "     * @return work buffer length", "     */",
              "    public static long fitWorkLen(long n, long p) {",
              ('        return ((Number) Native.invoke("rm_stats_fit_work_len", SIZE, '
               'new MemoryLayout[] {SIZE, SIZE}, Native.size(n), Native.size(p))).longValue();'),
              "    }",
              "    /** Length in values of the work buffer of a Theil-Sen fit.",
              "     * @param n number of points", "     * @return work buffer length", "     */",
              "    public static long theilSenWorkLen(long n) {",
              ('        return ((Number) Native.invoke("rm_stats_theil_sen_work_len", SIZE, '
               'new MemoryLayout[] {SIZE}, Native.size(n))).longValue();'),
              "    }",
              "    /** Length in values of the scratch buffer of the exact one-sample KS test.",
              "     * @param n number of values", "     * @return scratch buffer length", "     */",
              "    public static long ksOneSampleWorkLen(long n) {",
              ('        return ((Number) Native.invoke("rm_stats_ks_one_sample_work_len", SIZE, '
               'new MemoryLayout[] {SIZE}, Native.size(n))).longValue();'),
              "    }",
              "    /** Classify an encoded C error.", "     * @param code encoded C error",
              "     * @return its category", "     */",
              "    public static StatsException.Kind errorKind(int code) {",
              ('        return StatsException.classify((int) Native.invoke('
               '"rm_stats_error_kind", I, new MemoryLayout[] {I}, code));'), "    }",
              "    /** Name an encoded C error.", "     * @param code encoded C error",
              "     * @return native category name", "     */",
              "    public static String errorKindName(int code) {",
              ('        return Native.text("rm_stats_error_kind_name", '
               'new MemoryLayout[] {I}, code);'), "    }",
              "    /** Native library version.", "     * @return version string", "     */",
              "    public static String version() {",
              '        return Native.text("rm_stats_version", new MemoryLayout[0]);', "    }", "}"]
    return lines


def generate() -> None:
    """Write typed methods; native buffers and output structs never escape."""
    lines = ["package com.ricemath.descriptivestats;", "",
             "import java.lang.foreign.MemoryLayout;",
             "import java.lang.foreign.MemorySegment;", "import java.util.OptionalDouble;",
             "import static com.ricemath.descriptivestats.Native.*;", "",
             "/** Statistics with native precision and caller-owned Java arrays. */",
             "public final class Stats {", "    private Stats() { }"]
    lines += result_records()
    for name, params, doc in prototypes():
        lines += method_lines(name, params, doc)
    lines += metadata_methods()
    (PACKAGE / "Stats.java").write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    generate()
