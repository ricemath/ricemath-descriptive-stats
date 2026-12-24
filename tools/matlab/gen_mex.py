"""Write the MATLAB/Octave gateway table and wrappers from the C header.

Usage: python3 -I tools/matlab/gen_mex.py [--check | --list | --list-skipped]
Without a flag it writes matlab/generated/. --check regenerates in memory and fails with a diff.
Slice inputs are vectors; workspace buffers are allocated inside the gateway.
"""

import argparse
import difflib
import re
import sys
import textwrap
from pathlib import Path
from typing import Any

Entry = dict[str, Any]
ROOT = Path(__file__).resolve().parents[2]
HEADER = ROOT / "capi" / "include" / "ricemath_descriptive_stats.h"
OUT = ROOT / "matlab" / "generated"
STATS = OUT / "+ricemath" / "+stats"
FUNC = re.compile(r"^int32_t rm_stats_(\w+)\((.*?)\); /\* (.*?) \*/$")
STRUCT = re.compile(r"^typedef struct (\w+) \{ (.*?) \} \w+;")
PARAM = re.compile(r"^(const )?([\w ]+?)\s*(\*?)(\w+)$")
INTS = ("int32_t", "uint32_t", "int64_t", "uint64_t", "size_t")
FN = ("int32_t (*rmx_fn)(int single, const uint64_t *table, "
      "const double *s, const mxArray *v, double *o,")
TYPEDEFS = f"""typedef {FN}
                          RmStatsErrorDetail *d);
typedef struct rmx_entry {{
    const char *name;
    rmx_fn fn;
    int has_table;
    size_t nscalar;
    const char *kinds;
    size_t nout;
    size_t nvector;
    int vector_out;
}} rmx_entry;
"""


def read_header() -> tuple[dict[str, Entry], dict[str, list[str]]]:
    """Read the functions and the struct fields of the C header."""
    funcs: dict[str, Entry] = {}
    structs: dict[str, list[str]] = {}
    for line in HEADER.read_text().splitlines():
        if m := STRUCT.match(line):
            structs[m[1]] = [f.strip().split()[-1] for f in m[2].split(";") if f.strip()]
        if (m := FUNC.match(line)) and m[1] not in ("error_kind", "error_kind_name", "version"):
            params = [PARAM.match(raw.strip()) for raw in m[2].split(",")]
            ok = all(params)
            funcs[m[1]] = {
                "doc": m[3],
                "params": [
                    {"type": p[2].strip(), "ptr": bool(p[3]), "name": p[4]} for p in params if p
                ]
                if ok
                else None,
            }
    return funcs, structs


BUFFERS = ("counts", "inside", "density", "sums", "work", "coef", "se")


def classify(info: Entry, structs: dict[str, list[str]]) -> tuple[Entry | None, str]:
    """Return (bound entry, "") or (None, reason)."""
    params = info["params"]
    if params is None:
        return None, "callback"
    if not params or params[-1]["name"] != "detail":
        return None, "no out argument"
    if any(
        p["name"] in BUFFERS or (p["name"] == "out_len" and params[-2]["name"] != "out")
        for p in params
    ):
        return None, "caller output buffers"
    entry = {"doc": info["doc"], "table": False, "scalars": [], "vectors": []}
    inputs = params[:-2] if params[-2]["name"] == "out" else params[:-1]
    for p in inputs:
        if p["ptr"] and p["name"] == "table" and p["type"] == "uint64_t":
            entry["table"] = True
        elif p["ptr"]:
            if p["name"] not in ("scratch", "order"):
                entry["vectors"].append(p)
        elif not p["name"].endswith("_len"):
            entry["scalars"].append(p)
    entry["fields"] = structs.get(params[-2]["type"], [])
    entry["vector_out"] = params[-2]["name"] != "out" or any(p["name"] == "out_len" for p in params)
    return entry, ""


def bound_and_skipped() -> tuple[list[Entry], list[tuple[str, str]]]:
    """Return the bound entries and the skipped (name, reason) pairs."""
    funcs, structs = read_header()
    bound: list[Entry] = []
    skipped: list[tuple[str, str]] = []
    for name, info in funcs.items():
        entry, why = (None, "") if name.endswith("_f32") else classify(info, structs)
        if entry is not None:
            bound.append({**entry, "name": name})
        elif why:
            skipped.append((name, why))
    return bound, skipped


def branch(e: Entry, funcs: dict[str, Entry], structs: dict[str, list[str]], sfx: str) -> list[str]:
    """C lines of the f32 or the f64 branch of one thunk."""
    twin = funcs[e["name"] + sfx]["params"]
    sort = e["name"] == "sort_values"
    out = ("float" if sfx else "double") if sort else twin[-2]["type"]
    body, args, buffers = [], [], []
    real = "float" if sfx else "double"
    cast = "(double)" if sfx else ""
    for k, p in enumerate(e["vectors"]):
        n = p["name"]
        body += [
            f"const size_t {n}_len = mxGetNumberOfElements(mxGetCell(v, {k}));",
            f"{real} *{n} = rmx_alloc({n}_len, sizeof *{n});",
            f"for (size_t i = 0; i < {n}_len; i++) {{",
            f"    {n}[i] = {'(float)' if sfx else ''}mxGetPr(mxGetCell(v, {k}))[i];",
            "}",
        ]
        buffers.append(n)
    if any(p["name"] == "scratch" for p in twin):
        n = e["vectors"][0]["name"] + "_len"
        m = e["vectors"][-1]["name"] + "_len"
        need = {
            "spearman": f"rmx_product(3, {n})",
            "spearman_test": f"rmx_product(3, {n})",
            "kendall_tau_b_merge": f"rmx_product(3, {n})",
            "sn": f"rmx_product(2, {n})",
            "qn": f"rmx_product({n}, {n} == 0 ? 0 : {n} - 1) / 2",
            "hodges_lehmann": f"rmx_product({n}, {n} + 1) / 2",
            "hodges_lehmann_shift": f"rmx_product({n}, {m})",
            "mann_whitney": (f"fmax((double){n} + (double){m}, s[1] == 0.0 ? "
                             f"(double)(rmx_product({n}, {m}) / 2 + 1) : 0.0)"),
            "wilcoxon": (f"fmax((double){n}, s[2] == 0.0 ? "
                         f"(double)(rmx_product({n}, {n} + 1) / 4 + 1) : 0.0)"),
        }.get(e["name"], n)
        need = f"(size_t)({need})" if e["name"] in ("mann_whitney", "wilcoxon") else need
        body += [
            f"const size_t scratch_len = {need};",
            f"{real} *scratch = rmx_alloc(scratch_len, sizeof *scratch);",
        ]
        buffers.append("scratch")
    if e["name"] == "rank":
        body += [
            "const size_t order_len = data_len;",
            "const size_t out_len = data_len;",
            "size_t *order = rmx_alloc(order_len, sizeof *order);",
        ]
        buffers.append("order")
    for p in twin[:-1] if sort else twin[:-2]:
        n, t = p["name"], p["type"]
        if p in e["scalars"] or n in [q["name"] for q in e["scalars"]]:
            k = [q["name"] for q in e["scalars"]].index(n)
            args.append(f"s[{k}]" if t == "double" else f"({t})s[{k}]")
        else:
            args.append(n)
    names = structs.get(out, [])
    if not sort:
        if e["vector_out"]:
            body.append(f"{out} *r = rmx_alloc(data_len, sizeof *r);")
            buffers.append("r")
            args.append("r")
        else:
            body.append(f"{out} r = {{0}};")
            args.append("&r")
    body.append(f"code = rm_stats_{e['name']}{sfx}({', '.join([*args, 'd'])});")
    if e["vector_out"]:
        value = "data[i]" if sort else "r[i]"
        body += [
            "if (code == 0) {",
            "    for (size_t i = 0; i < data_len; i++) {",
            f"        o[i] = {cast}{value};",
            "    }",
            "}",
        ]
    else:
        body += [f"o[{i}] = {cast}r.{f};" for i, f in enumerate(names)] or [f"o[0] = {cast}r;"]
    body += [f"mxFree({n});" for n in buffers]
    return ["        " + line for line in body]


def table_header(bound: list[Entry]) -> str:
    """Text of the generated gateway table header."""
    funcs, structs = read_header()
    lines = ["/* Generated by python3 -I tools/matlab/gen_mex.py. Do not edit by hand. */"]
    lines += ["#ifndef RICEMATH_STATS_MEX_TABLE_H", "#define RICEMATH_STATS_MEX_TABLE_H", ""]
    lines += [*TYPEDEFS.splitlines(), ""]
    for e in bound:
        lines += [f"static int32_t rmx_{e['name']}(int single, const uint64_t *table,"]
        lines += ["    const double *s, const mxArray *v, double *o, RmStatsErrorDetail *d)", "{"]
        lines += ["    int32_t code;"]
        lines += [] if e["table"] else ["    (void)table;"]
        lines += [] if e["scalars"] else ["    (void)s;"]
        lines += [] if e["vectors"] else ["    (void)v;"]
        lines += ["    if (single != 0) {", *branch(e, funcs, structs, "_f32"), "    } else {"]
        lines += [*branch(e, funcs, structs, ""), "    }", "    return code;", "}", ""]
    lines.append("static const rmx_entry rmx_table[] = {")
    for e in bound:
        kinds = "".join("i" if p["type"] in INTS else "f" for p in e["scalars"])
        n, count, nout = e["name"], len(e["scalars"]), max(1, len(e["fields"]))
        lines.append(
            f'    {{"{n}", rmx_{n}, {int(e["table"])}, {count}, "{kinds}", '
            f'{nout}, {len(e["vectors"])}, {int(e["vector_out"])}}},'
        )
    lines += ["};", "#define RMX_COUNT (sizeof rmx_table / sizeof rmx_table[0])", "#endif", ""]
    return "\n".join(lines)


def wrapper(e: Entry) -> str:
    """Text of the MATLAB wrapper of one bound function."""
    args = (["table"] if e["table"] else []) + [
        p["name"] for p in e.get("vectors", []) + e["scalars"]
    ]
    doc = textwrap.wrap(e["doc"], 90)
    head = f"function result = {e['name']}({', '.join(args)})"
    text = [head, f"% {e['name'].upper()} {doc[0]}", *[f"%   {d}" for d in doc[1:]], "%"]
    text += [f"%   result = ricemath.stats.{head[18:]}", "%", "% Inputs:"]
    text += ["%   table: 2 by 2 matrix of counts (unitless), non-negative integers."] * e["table"]
    for p in e.get("vectors", []):
        text.append(f"%   {p['name']}: real numeric vector; copied before the call.")
    for p in e["scalars"]:
        kind = "integer code" if p["type"] in INTS else "real value, unitless"
        text.append(f"%   {p['name']}: {kind}; an array broadcasts and keeps its shape.")
    out = "struct with the fields " + ", ".join(e["fields"]) if e["fields"] else "the value"
    if e.get("vector_out"):
        out = "column vector (one column per broadcast option)"
    text += ["%", "% Outputs:", f"%   result: {out}; a single input gives a single result.", "%"]
    text += ["% Errors:", "%   ricemath:stats:<kind name> with the field and reason.", "%"]
    text += ["% Copyright (c) 2026 Kevin J. Rice"]
    if e["name"] == "version":
        call = "    result = ricemath_descriptive_stats_mex('version');"
        return "\n".join([*text, call, "end", ""])
    text[0] = head.replace("result", "varargout", 1)
    text.insert(
        text.index("% Errors:"),
        "%   [result, err]: return C error detail instead of throwing; err is [] on success.",
    )
    text.append("    fields = {" + ", ".join(f"'{f}'" for f in e["fields"]) + "};")
    vectors = "{" + ", ".join(p["name"] for p in e.get("vectors", [])) + "}"
    rest = ", ".join(
        (["table"] if e["table"] else [vectors if e.get("vectors") else "[]"])
        + [p["name"] for p in e["scalars"]]
    )
    text += [
        (
            "    [varargout{1:max(1, nargout)}] = "
            f"ricemath_descriptive_stats_call('{e['name']}', fields, ..."
        ),
        f"{' ' * 33}{rest});",
    ]
    return "\n".join([*text, "end", ""])


def generate() -> dict[Path, str]:
    """Every generated file as a path and its text."""
    bound, _ = bound_and_skipped()
    version = {"name": "version", "doc": "Version text of the C library.", "table": False}
    version |= {"scalars": [], "fields": []}
    files = {OUT / "ricemath_descriptive_stats_mex_table.h": table_header(bound)}
    files[OUT / "miss_hit.cfg"] = "enable: false\n"
    files.update({STATS / f"{e['name']}.m": wrapper(e) for e in [*bound, version]})
    return files


def check(files: dict[Path, str]) -> int:
    """Print a diff for each changed or stale file; return 1 when there is one."""
    bad = False
    for path, text in sorted(files.items()):
        old = path.read_text() if path.exists() else ""
        if old != text:
            bad = True
            old_l, new_l = old.splitlines(keepends=True), text.splitlines(keepends=True)
            sys.stdout.writelines(difflib.unified_diff(old_l, new_l, str(path), "generated"))
    for path in (p for p in OUT.rglob("*") if p.is_file() and p not in files):
        bad = True
        print(f"stale file: {path}")
    return int(bad)


def main() -> int:
    """Run the command line."""
    ap = argparse.ArgumentParser(description=__doc__)
    for flag in ("--check", "--list", "--list-skipped"):
        ap.add_argument(flag, action="store_true")
    opts = ap.parse_args()
    bound, skipped = bound_and_skipped()
    if opts.list:
        print("\n".join([e["name"] for e in bound] + ["version"]))
    elif opts.list_skipped:
        if skipped:
            print("\n".join(f"{n}\t{why}" for n, why in skipped))
    elif opts.check:
        return check(generate())
    else:
        for path, text in generate().items():
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
    return 0


if __name__ == "__main__":
    sys.exit(main())
