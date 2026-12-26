"""Generate the streaming classes of Java from the C header (standard library only)."""

import importlib.util
import re
from collections.abc import Callable
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
PACKAGE = ROOT / "java/src/main/java/com/ricemath/descriptivestats"
HEADER = (ROOT / "capi/include/ricemath_descriptive_stats.h").read_text()
CLASSES = [
    (
        "RunningMoments",
        "running_moments",
        (
            "Running mean, variance, skewness, kurtosis, minimum and maximum of values "
            "that arrive one at a time."
        ),
    ),
    (
        "RunningWeighted",
        "running_weighted",
        "Running weighted mean and variance of values that arrive one at a time.",
    ),
    (
        "RunningCovariance",
        "running_covariance",
        "Running covariance, correlation and line of pairs that arrive one at a time.",
    ),
    (
        "ExponentialMoments",
        "exponential_moments",
        "Exponentially weighted mean and variance of values that arrive one at a time.",
    ),
]
DECL = re.compile(r"^int32_t rm_stats_(\w+?)\((.*?)\); /\* (.*?) \*/$", re.MULTILINE)


def _load_camel() -> Callable[[str], str]:
    """Take `camel` from java/generate.py (loaded by path: the script runs isolated)."""
    spec = importlib.util.spec_from_file_location(
        "java_generate", Path(__file__).with_name("generate.py")
    )
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module.camel


camel = _load_camel()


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


def _param(
    t: str, n: str, cls: str, real: str, layout: str
) -> tuple[str | None, str, str, str | None, str | None]:
    """Map one C parameter to (java arg, layout, value, pre-statement, result type)."""
    if n in ("detail", "state"):
        return None, "P", "c.detail" if n == "detail" else "state", None, None
    if n == "other":
        return f"{cls} other", "P", "other.state", None, None
    if n.endswith("_len"):
        return None, "SIZE", f"Native.size({n[:-4]}.length)", None, None
    if "*" in t and n == "out":
        return None, "P", "outBuffer", None, "long" if "uint64" in t else real
    if "*" in t:
        pre = f"            MemorySegment {n}Buffer = c.buffer({n}, false);"
        return f"{real}[] {n}", "P", n + "Buffer", pre, None
    jt = {"int32_t": "int", "double": real, "float": real}[t]
    return f"{jt} {n}", {"int32_t": "I", "double": layout, "float": layout}[t], n, None, None


def _method(export: tuple[str, str, str], params: list, kind: tuple[str, str, str]) -> list[str]:
    """Render one method or constructor; export is name, cdoc, short; kind is cls, real, layout."""
    name, cdoc, short = export
    cls, real, layout = kind
    args, layouts, values, pre, result = [], [], [], [], None
    for t, n in params:
        arg, lay, val, stmt, res = _param(t, n, cls, real, layout)
        args += [arg] if arg else []
        layouts.append(lay)
        values.append(val)
        pre += [stmt] if stmt else []
        result = res or result
    sig = ", ".join(args)
    out = [f"    /** {cdoc}"]
    out += [f"     * @param {a.split()[-1]} argument, as described on the user page" for a in args]
    out += (["     * @return the result"] if result else []) + ["     */"]
    if short == "init":
        out.append(f"    public {cls}({sig}) {{")
    else:
        out.append(f"    public {'void' if result is None else result} {camel(short)}({sig}) {{")
    out += ["        try (Call c = new Call()) {", *pre]
    if result:
        out.append("            MemorySegment outBuffer = c.arena.allocate(16, 8);")
    out += [
        f'            c.finish((int) Native.invoke("rm_stats_{name}", I,',
        "                new MemoryLayout[] {" + ", ".join(layouts) + "},",
        "                " + ", ".join(values) + "));",
    ]
    if result:
        get = "outBuffer.get(L, 0)" if result == "long" else f"outBuffer.get({layout}, 0)"
        out.append(f"            return {get};")
    return [*out, "        }", "    }", ""]


def build(cname: str, prefix: str, doc: str, decls: dict, *, f32: bool) -> str:
    """Render one class."""
    real = "float" if f32 else "double"
    layout = "F" if f32 else "D"
    cls = cname + ("F32" if f32 else "")
    out = [
        "package com.ricemath.descriptivestats;",
        "",
        "import java.lang.foreign.Arena;",
        "import java.lang.foreign.MemoryLayout;",
        "import java.lang.foreign.MemorySegment;",
        "import static com.ricemath.descriptivestats.Native.*;",
        "",
        f"/** {doc} The state is a C struct of 64 bytes that the object owns. */",
        f"public final class {cls} {{",
        "    private final MemorySegment state = Arena.ofAuto().allocate(64, 8);",
        "",
    ]
    for name, (params, cdoc) in sorted(decls.items()):
        if name.startswith(prefix + "_") and name.endswith("_f32") == f32:
            short = name[len(prefix) + 1 :].removesuffix("_f32")
            out += _method((name, cdoc, short), params, (cls, real, layout))
    out[-1] = "}"
    return "\n".join(out) + "\n"


def generate() -> None:
    """Write the eight classes."""
    decls = declarations()
    for cname, prefix, doc in CLASSES:
        for f32 in (False, True):
            cls = cname + ("F32" if f32 else "")
            (PACKAGE / f"{cls}.java").write_text(build(cname, prefix, doc, decls, f32=f32))


if __name__ == "__main__":
    generate()
