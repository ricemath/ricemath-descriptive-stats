"""Generate the streaming classes of Java from the C header (standard library only)."""
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
PACKAGE = ROOT / "java/src/main/java/com/ricemath/descriptivestats"
HEADER = (ROOT / "capi/include/ricemath_descriptive_stats.h").read_text()
CLASSES = [
    ("RunningMoments", "running_moments", "Running mean, variance, skewness, kurtosis, minimum and maximum of values that arrive one at a time."),
    ("RunningWeighted", "running_weighted", "Running weighted mean and variance of values that arrive one at a time."),
    ("RunningCovariance", "running_covariance", "Running covariance, correlation and line of pairs that arrive one at a time."),
    ("ExponentialMoments", "exponential_moments", "Exponentially weighted mean and variance of values that arrive one at a time."),
]
DECL = re.compile(r"^int32_t rm_stats_(\w+?)\((.*?)\); /\* (.*?) \*/$", re.M)


def camel(name: str) -> str:
    """Use the Java spelling of a C name."""
    first, *rest = name.split("_")
    return first + "".join(s.title() for s in rest)


def declarations() -> dict[str, tuple[list[tuple[str, str]], str]]:
    """Read each declaration of the header: name to parameters and doc."""
    found = {}
    for m in DECL.finditer(HEADER):
        params = []
        for p in m.group(2).split(", "):
            t, _, n = p.rpartition(" ")
            if n.startswith("*"):
                n, t = n[1:], t + " *"
            params.append((t, n))
        found[m.group(1)] = (params, m.group(3))
    return found


def build(cname: str, prefix: str, doc: str, f32: bool, decls: dict) -> str:
    """Render one class."""
    sfx = "_f32" if f32 else ""
    real = "float" if f32 else "double"
    layout = "F" if f32 else "D"
    cls = cname + ("F32" if f32 else "")
    out = ["package com.ricemath.descriptivestats;", "",
           "import java.lang.foreign.Arena;", "import java.lang.foreign.MemoryLayout;",
           "import java.lang.foreign.MemorySegment;",
           "import static com.ricemath.descriptivestats.Native.*;", "",
           f"/** {doc} The state is a C struct of 64 bytes that the object owns. */",
           f"public final class {cls} {{",
           "    private final MemorySegment state = Arena.ofAuto().allocate(64, 8);", ""]
    for name, (params, cdoc) in sorted(decls.items()):
        if not name.startswith(prefix + "_") or name.endswith("_f32") != f32:
            continue
        short = name[len(prefix) + 1:]
        short = short.removesuffix("_f32")
        method = camel(short)
        args, layouts, values, pre = [], [], [], []
        result = None
        for t, n in params:
            if n == "detail":
                layouts.append("P"); values.append("c.detail")
            elif n == "state":
                layouts.append("P"); values.append("state")
            elif n == "other":
                args.append(f"{cls} other"); layouts.append("P"); values.append("other.state")
            elif n.endswith("_len"):
                layouts.append("SIZE"); values.append(f"Native.size({n[:-4]}.length)")
            elif "*" in t and n == "out":
                result = "long" if "uint64" in t else real
                layouts.append("P"); values.append("outBuffer")
            elif "*" in t:
                args.append(f"{real}[] {n}"); layouts.append("P")
                pre.append(f"            MemorySegment {n}Buffer = c.buffer({n}, false);")
                values.append(n + "Buffer")
            else:
                jt = {"int32_t": "int", "double": real, "float": real}[t]
                args.append(f"{jt} {n}"); layouts.append({"int32_t": "I", "double": layout, "float": layout}[t])
                values.append(n)
        is_init = short == "init"
        sig = ", ".join(args)
        docs = [f"    /** {cdoc}"]
        for a in args:
            docs.append(f"     * @param {a.split()[-1]} argument, as described on the user page")
        if result:
            docs.append(f"     * @return the result")
        docs.append("     */")
        out += docs
        head = f"    public {cls}({sig}) {{" if is_init else f"    public {'void' if result is None else result} {method}({sig}) {{"
        out.append(head)
        out.append("        try (Call c = new Call()) {")
        out += pre
        if result:
            out.append("            MemorySegment outBuffer = c.arena.allocate(16, 8);")
        out.append(f'            c.finish((int) Native.invoke("rm_stats_{name}", I,')
        out.append("                new MemoryLayout[] {" + ", ".join(layouts) + "},")
        out.append("                " + ", ".join(values) + "));")
        if result:
            get = "outBuffer.get(L, 0)" if result == "long" else f"outBuffer.get({layout}, 0)"
            out.append(f"            return {get};")
        out += ["        }", "    }", ""]
    out[-1] = "}"
    return "\n".join(out) + "\n"


def generate() -> None:
    """Write the eight classes."""
    decls = declarations()
    for cname, prefix, doc in CLASSES:
        for f32 in (False, True):
            cls = cname + ("F32" if f32 else "")
            (PACKAGE / f"{cls}.java").write_text(build(cname, prefix, doc, f32, decls))


if __name__ == "__main__":
    generate()
