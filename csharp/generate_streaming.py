"""Generate csharp/src/Streaming.g.cs from the streaming exports of the C header (stdlib only)."""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi/include/ricemath_descriptive_stats.h"
OUT = ROOT / "csharp/src/Streaming.g.cs"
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
DECL = re.compile(r"^int32_t (rm_stats_(\w+?))\((.*?)\); /\* (.*?) \*/$")


def pascal(name: str) -> str:
    """Return the PascalCase name of a snake_case name."""
    return "".join(p.capitalize() for p in name.split("_"))


def parse() -> dict[str, tuple[str, list[tuple[str, str]], str]]:
    """Return the exports of the C header with their parameters and docs."""
    found = {}
    for line in HEADER.read_text().splitlines():
        m = DECL.match(line)
        if m:
            params = []
            for p in m.group(3).split(", "):
                t, _, n = p.rpartition(" ")
                if n.startswith("*"):
                    n = n[1:]
                    t += " *"
                params.append((t, n))
            found[m.group(1)] = (m.group(2), params, m.group(4))
    return found


def cs(t: str, *, f32: bool) -> str:
    """Return the C# type of a C type name."""
    real = "float" if f32 else "double"
    return {
        "double": real,
        "float": real,
        "int32_t": "int",
        "size_t": "nuint",
        "uint64_t": "ulong",
    }[t]


def _native_param(t: str, n: str, real: str, *, f32: bool) -> str:
    """Render one parameter of the native import."""
    if t.endswith("ErrorDetail *"):
        return "ref ErrorDetail detail"
    if t.startswith("Rm"):
        return ("ReadOnlySpan<ulong> " if t.startswith("const") else "Span<ulong> ") + n
    if t.startswith("const Rm"):
        return "ReadOnlySpan<ulong> " + n
    if t.startswith("const"):
        return f"ReadOnlySpan<{real}> {n}"
    if t.endswith("*"):
        return f"out {cs(t.split(maxsplit=1)[0], f32=f32)} result"
    return f"{cs(t, f32=f32)} {n}"


def _wrapper_args(
    params: list, cname: str, real: str, *, f32: bool
) -> tuple[list[str], list[str], str | None]:
    """Return the wrapper arguments, the native call arguments and the result type."""
    args, call, res = [], [], None
    for t, n in params[1:-1]:
        if n.endswith("_len"):
            continue
        if t.startswith("const Rm"):
            args.append(f"{cname} {n}")
            call.append(f"{n}.state")
        elif t.startswith("const"):
            args.append(f"ReadOnlySpan<{real}> {n}")
            call += [f"Stats.NonNull({n})", f"(nuint){n}.Length"]
        elif t.endswith("*"):
            res = cs(t.split()[0], f32=f32)
        else:
            args.append(f"{cs(t, f32=f32)} {n}")
            call.append(n)
    return args, call, res


def _member(names: tuple[str, str, str, str], args: list, call: list, res: str | None) -> list[str]:
    """Render the constructor or the method of one export; names is cname, short, nname, cdoc."""
    cname, short, nname, cdoc = names
    mid = ", ".join(["state", *call])
    exc = '    /// <exception cref="StatsException">The library rejects the call.</exception>'
    if short == "init":
        head = f"    public {cname}({', '.join(args)})"
        check = f"        Stats.CheckCode(Native.{nname}({mid}, ref detail), ref detail);"
        return [
            f"    /// <summary>{cdoc}</summary>",
            exc,
            head,
            "    {",
            "        var detail = default(ErrorDetail);",
            check,
            "    }",
            "",
        ]
    allcall = ", ".join(
        ["state", *call, *(["out " + res + " result"] if res else []), "ref detail"]
    )
    body = [
        f"    /// <summary>{cdoc}</summary>",
        exc,
        f"    public {res or 'void'} {pascal(short)}({', '.join(args)})",
        "    {",
        "        var detail = default(ErrorDetail);",
        f"        Stats.CheckCode(Native.{nname}({allcall}), ref detail);",
    ]
    return body + (["        return result;"] if res else []) + ["    }", ""]


def _class(
    name: str, prefix: str, doc: str, decls: dict, *, f32: bool
) -> tuple[list[str], list[str]]:
    """Render the native imports and the class of one stream kind."""
    real = "float" if f32 else "double"
    cname = name + ("F32" if f32 else "")
    body = [
        f"/// <summary>{doc} The state is a C struct of 64 bytes that the object owns.</summary>",
        f"public sealed class {cname}",
        "{",
        "    private readonly ulong[] state = new ulong[8];",
        "",
    ]
    nat = []
    for cfull, (_, params, cdoc) in sorted(decls.items()):
        if not (cfull.startswith(f"rm_stats_{prefix}_") and cfull.endswith("_f32") == f32):
            continue
        short = cfull[len(f"rm_stats_{prefix}_") :].removesuffix("_f32")
        nparams = [_native_param(t, n, real, f32=f32) for t, n in params]
        nname = (
            "Streaming"
            + pascal(cfull[len("rm_stats_") :].replace("_f32", ""))
            + ("F32" if f32 else "")
        )
        nat += [
            f'    [LibraryImport(Lib, EntryPoint = "{cfull}")]',
            (
                "    [UnmanagedCallConv(CallConvs = "
                "[typeof(System.Runtime.CompilerServices.CallConvCdecl)])]"
            ),
            f"    internal static partial int {nname}({', '.join(nparams)});",
            "",
        ]
        args, call, res = _wrapper_args(params, cname, real, f32=f32)
        body += _member((cname, short, nname, cdoc), args, call, res)
    return nat, [*body, "}", ""]


def build() -> str:
    """Return the text of the generated file."""
    decls = parse()
    out = [
        "// <auto-generated>csharp/generate_streaming.py</auto-generated>",
        "#nullable enable",
        "using System;",
        "using System.Runtime.InteropServices;",
        "",
        "namespace RiceMath.DescriptiveStats;",
        "",
    ]
    nat, cls = ["internal static partial class Native", "{"], []
    for f32 in (False, True):
        for name, prefix, doc in CLASSES:
            n, c = _class(name, prefix, doc, decls, f32=f32)
            nat += n
            cls += c
    return "\n".join([*out, *nat, "}", "", *cls]) + "\n"


if __name__ == "__main__":
    text = build()
    if "--check" in sys.argv:
        sys.exit(0 if OUT.read_text() == text else 1)
    OUT.write_text(text)
