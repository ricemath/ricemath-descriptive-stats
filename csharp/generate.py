"""Generate the C# binding, its replay table and the function part of csharp/README.md.

Standard library only. Reads capi/include/ricemath_descriptive_stats.h and java/README.md.
"""

import importlib
import re
import sys
from itertools import starmap
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))
page_text = importlib.import_module("page_text")
# The count tests and p-value adjustments are not bound in this language yet.
_NOT_YET = re.compile(
    r"^.*(?:\brm_stats_(?:chi_square_|g_test_|cramers_v|phi_coefficient|mcnemar|p_adjust|reject|expected_counts)|RmStatsCategorical).*\n",
    re.MULTILINE,
)

HEADER = _NOT_YET.sub("", (ROOT / "capi/include/ricemath_descriptive_stats.h").read_text())
COUNT_FUNCTIONS = (
    "chi_square_gof",
    "chi_square_gof_uniform",
    "chi_square_independence",
    "g_test_gof",
    "g_test_independence",
    "expected_counts",
    "cramers_v",
    "phi_coefficient",
    "mcnemar",
    "p_adjust",
    "reject",
)
SRC = ROOT / "csharp/src"
TESTS = ROOT / "csharp/tests"
SCALARS = {
    "int32_t": "int",
    "uint8_t": "byte",
    "float": "float",
    "double": "double",
    "size_t": "nuint",
}
NEW_STRUCTS = (
    "AdK",
    "KaplanMeier",
    "KaplanMeierMean",
    "Logrank",
    "CensoredKendall",
    "Ratio",
    "SampleSummary",
    "GroupComparison",
    "PairedComparison",
)
STRUCTS = {
    **{f"RmStats{n}{s}": n + s for n in NEW_STRUCTS for s in ("", "F32")},
    "RmStatsTestResult": "TestResult",
    "RmStatsTestResultF32": "TestResultF32",
    "RmStatsInterval": "Interval",
    "RmStatsIntervalF32": "IntervalF32",
    **{
        f"RmStats{n}{s}": n + s
        for n in ("LineFit", "OriginFit", "Band", "FitSummary", "TheilSen")
        for s in ("", "F32")
    },
    **{
        f"RmStats{n}{s}": n + s
        for n in (
            "TTestResult",
            "AnovaResult",
            "KruskalWallisResult",
            "FTestResult",
            "LeveneResult",
            "BartlettResult",
        )
        for s in ("", "F32")
    },
}
# Functions that the replay of tests/data/*.tsv checks (csharp/tests/DataReplay.cs), not values.tsv.
DATA_REPLAY = (
    "t_test_",
    "cohen_d",
    "hedges_g",
    "anova_",
    "kruskal_",
    "f_test_",
    "levene",
    "brown_forsythe",
    "bartlett",
    "linear_",
    "poly_fit",
    "multi_fit",
    "theil_sen",
    "histogram_",
    "bin_width_",
    "bandwidth_",
    "kde_",
    "autocovariance_",
    "autocorrelation_",
    "ljung_box",
)
# Sample tests and limits: replayed by csharp/tests/SampleReplay.cs from tests/fixtures/*.tsv.
SAMPLE_REPLAY = (
    "kolmogorov_",
    "kuiper_",
    "anderson_darling_",
    "ks_",
    "kaplan_meier",
    "logrank_",
    "generalized_kendall",
    "ratio_of_means",
    "describe_sample",
    "compare_two_groups",
    "compare_paired",
)
EXC_DOC = '    /// <exception cref="StatsException">The library rejects the call.</exception>'
READ_OUT = "                return f => output[int.Parse(f, CultureInfo.InvariantCulture)];"
READ_DATA = "                return f => data[int.Parse(f, CultureInfo.InvariantCulture)];"
F32_SUFFIX = ("fisher_exact", "fisher_conditional_odds_ratio")


def pascal(name: str) -> str:
    """Use the C# spelling of a C base name."""
    return "".join(s.title() for s in name.split("_"))


def camel(name: str) -> str:
    """Use the C# spelling of a parameter name."""
    p = pascal(name)
    return p[0].lower() + p[1:]


def prototypes() -> list[tuple[str, list[tuple[str, str]], str]]:
    """Read the declarations of the header: name, parameters, doc."""
    found = []
    names = set(re.findall(r"\brm_stats_(\w+)\(", HEADER))
    for m in re.finditer(r"int32_t rm_stats_(\w+)\(([^;]+)\); /\* (.*?) \*/", HEADER):
        name, args, doc = m.groups()
        if re.sub(r"_(ratio|i64)$", "", name) in names - {name}:
            continue  # the number forms of this language come with their own task
        if name == "error_kind" or name.startswith(("running_", "exponential_moments_")):
            continue  # the streaming functions are written by csharp/generate_streaming.py
        params = []
        for arg in args.split(", "):
            pm = re.fullmatch(r"(.+?)(\w+)", arg)
            params.append((pm[1].strip(), pm[2]))
        found.append((name, params, doc))
    return found


class Fn:
    """One header function seen as a C# method."""

    def __init__(self, name: str, params: list[tuple[str, str]], doc: str) -> None:
        """Read the C name, the parameters and the doc of one declaration."""
        self.c_name, self.doc = name, doc.replace("<", "&lt;")
        self.f32 = name.endswith("_f32")
        base = name.removesuffix("_f32")
        self.method = pascal(base) + ("F32" if self.f32 and base in F32_SUFFIX else "")
        out_type = next((t for t, n in params if n == "out"), "")
        self.vector = any(n == "out_len" for _, n in params) and "RmStats" not in out_type
        self.params = params
        self.outname = "inside" if any(n == "inside" for _, n in params) else "out"
        out = next((t for t, n in params if n == self.outname), None)
        self.result = "void" if self.vector or out is None else out.replace("*", "").strip()
        self.result = {"size_t": "nuint"}.get(self.result, self.result)
        self.result = STRUCTS.get(self.result, self.result)
        self.args = [
            (t, n)
            for t, n in params
            if not n.endswith("_len") and n != "detail" and (n != self.outname or self.vector)
        ]
        self.has_out = out is not None and not self.vector

    def cs_type(self, t: str) -> str:
        """C# type of one public parameter."""
        if "*" not in t:
            return SCALARS[t]
        elem = (
            "byte"
            if "uint8_t" in t
            else "ulong"
            if "uint64_t" in t
            else "nuint"
            if "size_t" in t
            else "float"
            if "float" in t
            else "double"
        )
        return ("ReadOnlySpan<" if t.startswith("const") else "Span<") + elem + ">"

    def pname(self, n: str) -> str:
        """C# name of one public parameter."""
        return "output" if n == "out" else camel(n)

    def signature(self) -> str:
        """Public signature."""
        ps = ", ".join(f"{self.cs_type(t)} {self.pname(n)}" for t, n in self.args)
        return f"{self.result} {self.method}({ps})"

    def native(self) -> str:
        """Native import line."""
        ps = []
        for t, n in self.params:
            if n == "detail":
                ps.append("ref ErrorDetail detail")
            elif n == self.outname and self.has_out:
                ps.append(f"out {self.result} result")
            elif n.endswith("_len"):
                ps.append(f"nuint {n}")
            elif n == "out":
                ps.append(f"{self.cs_type(t)} output")
            else:
                ps.append(f"{self.cs_type(t)} {self.pname(n)}")
        return (
            f'    [LibraryImport(Lib, EntryPoint = "rm_stats_{self.c_name}")]\n'
            f"    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]\n"
            f"    internal static partial int {self.method}({', '.join(ps)});\n"
        )

    def wrapper(self) -> list[str]:
        """Public method."""
        call = []
        spans = {n: t for t, n in self.args if "*" in t}
        for t, n in self.params:
            if n == "detail":
                call.append("ref detail")
            elif n == self.outname and self.has_out:
                call.append("out " + self.result + " result")
            elif n == "out_len":
                call.append("(nuint)" + ("output" if self.vector else "outValues") + ".Length")
            elif n.endswith("_len"):
                names = [m for _, m in self.params]
                base = n[:-4] if n[:-4] in names else next(m for m in names if m.startswith(n[:-3]))
                call.append(f"(nuint){self.pname(base)}.Length")
            elif "*" in t:
                helper = "Nn" if t.startswith("const") else "NnW"
                call.append(f"{helper}({self.pname(n)})")
            else:
                call.append(self.pname(n))
        lines = [
            f"    /// <summary>{self.doc}</summary>",
            EXC_DOC,
            f"    public static {self.signature()}",
            "    {",
        ]
        if "table" in spans:
            lines += ["        RequireTable(table);"]
        lines += [
            "        var detail = default(ErrorDetail);",
            f"        Check(Native.{self.method}({', '.join(call)}), ref detail);",
        ]
        if self.result != "void":
            lines += ["        return result;"]
        lines += ["    }", ""]
        if spans and not self.c_name.startswith(page_text.NEW):
            arr = re.sub(r"(?:ReadOnlySpan|Span)<(\w+)>", r"\1[]", self.signature())
            names = ", ".join(
                f"({self.cs_type(t)}){self.pname(n)}" if "*" in t else self.pname(n)
                for t, n in self.args
            )
            lines[-1:] = [
                f"    /// <summary>{self.doc} This form takes arrays.</summary>",
                EXC_DOC,
                f"    public static {arr} => {self.method}({names});",
                "",
            ]
        return lines

    def replay_declaration(self, t: str, n: str) -> str:
        """Replay line that declares one argument."""
        e = "F" if self.f32 else "D"
        ty = "float" if self.f32 else "double"
        v = self.pname(n)
        named = {
            "table": "c.Table()",
            "order": "new nuint[c.Size]",
            "scratch": f"new {ty}[c.Size * c.Size + 3 * c.Size + 8]",
            "out": f"new {ty}[c.Size]",
        }
        if n in named:
            init = named[n]
        elif "*" in t:
            init = f"c.{e}()"
        elif t == "int32_t":
            init = f"c.Int({'true' if n == 'kind' else 'false'})"
        elif t == "float":
            init = "(float)c.Opt()"
        else:
            init = "c.Opt()"
        return f"                var {v} = {init};"

    def replay_return(self, call: str) -> list[str]:
        """Replay lines that make the call and return the reader."""
        if self.vector:
            return [f"                {call};", READ_OUT]
        if self.result == "void":
            return [f"                {call};", READ_DATA]
        if self.result in ("double", "float"):
            return [f"                var r = {call};", "                return _ => r;"]
        a, _b, upper_a, upper_b = (
            ("statistic", "p_value", "Statistic", "PValue")
            if "Test" in self.result
            else ("lower", "upper", "Lower", "Upper")
        )
        return [
            f"                var r = {call};",
            f'                return f => f == "{a}" ? r.{upper_a} : r.{upper_b};',
        ]

    def replay(self) -> list[str]:
        """Replay table entry."""
        lines = [f'            case "{self.c_name}":', "            {"]
        lines += list(starmap(self.replay_declaration, self.args))
        names = [self.pname(n) for _, n in self.args]
        call = f"Stats.{self.method}({', '.join(names)})"
        lines += self.replay_return(call)
        lines += ["            }"]
        return lines


def write_stats(fns: list[Fn]) -> None:
    """Write Native.g.cs and Stats.g.cs."""
    nat = [
        "// <auto-generated>csharp/generate.py</auto-generated>",
        "#nullable enable",
        "using System;",
        "using System.Runtime.CompilerServices;",
        "using System.Runtime.InteropServices;",
        "",
        "namespace RiceMath.DescriptiveStats;",
        "",
        "internal static partial class Native",
        "{",
        '    internal const string Lib = "ricemath_descriptive_stats_capi";',
        "",
    ]
    nat += [f.native() for f in fns]
    nat += [
        '    [LibraryImport(Lib, EntryPoint = "rm_stats_error_kind")]',
        "    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]",
        "    internal static partial int ErrorKind(int code);",
        "",
        '    [LibraryImport(Lib, EntryPoint = "rm_stats_error_kind_name")]',
        "    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]",
        "    internal static partial nint ErrorKindName(int code);",
        "",
        '    [LibraryImport(Lib, EntryPoint = "rm_stats_version")]',
        "    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]",
        "    internal static partial nint Version();",
        "",
        '    [LibraryImport(Lib, EntryPoint = "rm_stats_fit_work_len")]',
        "    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]",
        "    internal static partial nuint FitWorkLen(nuint n, nuint p);",
        "",
        '    [LibraryImport(Lib, EntryPoint = "rm_stats_theil_sen_work_len")]',
        "    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]",
        "    internal static partial nuint TheilSenWorkLen(nuint n);",
        "",
        '    [LibraryImport(Lib, EntryPoint = "rm_stats_ks_one_sample_work_len")]',
        "    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]",
        "    internal static partial nuint KsOneSampleWorkLen(nuint n);",
        "}",
    ]
    (SRC / "Native.g.cs").write_text("\n".join(nat) + "\n")
    st = [
        "// <auto-generated>csharp/generate.py</auto-generated>",
        "#nullable enable",
        "using System;",
        "",
        "namespace RiceMath.DescriptiveStats;",
        "",
        "/// <summary>Descriptive statistics over spans of double or float values.</summary>",
        "public static partial class Stats",
        "{",
    ]
    for f in fns:
        st += f.wrapper()
    st += ["}"]
    (SRC / "Stats.g.cs").write_text("\n".join(st) + "\n")


def write_replay(fns: list[Fn]) -> None:
    """Write the replay table of the tests."""
    lines = [
        "// <auto-generated>csharp/generate.py</auto-generated>",
        "#nullable enable",
        "using System;",
        "using System.Globalization;",
        "using RiceMath.DescriptiveStats;",
        "",
        "namespace RiceMath.DescriptiveStats.Tests;",
        "",
        "internal static partial class Replay",
        "{",
        "    internal static Func<string, double> Run(string function, Context c)",
        "    {",
        "        switch (function)",
        "        {",
    ]
    for f in fns:
        if not f.c_name.startswith(DATA_REPLAY + SAMPLE_REPLAY):
            lines += f.replay()
    lines += [
        "            default:",
        ('                throw new InvalidOperationException("No replay entry for " + function);'),
        "        }",
        "    }",
        "",
        "    internal static readonly string[] Names =",
        "    [",
    ]
    lines += [f'        "{f.c_name}",' for f in fns]
    lines += ["    ];", "", "    internal static readonly string[] Methods =", "    ["]
    lines += [f'        "{f.method}",' for f in fns]
    lines += ["    ];", "}"]
    (TESTS / "Replay.g.cs").write_text("\n".join(lines) + "\n")


def plain_words(c_name: str) -> str:
    """Return the shared In-plain-words paragraph of docs/pages/functions.md, or an empty text."""
    page = (ROOT / "docs/pages/functions.md").read_text()
    found = re.search(rf"(?ms)^### `?{re.escape(c_name)}`?[^\n]*\n(.*?)(?=^#{{1,3}} |\Z)", page)
    para = found and re.search(
        r"\*\*In plain words:\*\*[ \t]*\n?((?!\*\*)\S.*?)(?=\n\s*\n|\n\*\*|\Z)", found[1], re.DOTALL
    )
    return para[1].strip() if para else ""


def coverage_table(fns: list[Fn], extra_rows: list[str]) -> list[str]:
    """Return the rows of the C function coverage table."""
    table = ["| C function | C# |", "| --- | --- |"]
    table.extend(f"| `rm_stats_{f.c_name}` | `{f.method}` |" for f in fns)
    table.extend(extra_rows)
    table += [
        "| `rm_stats_error_kind` | `Stats.ErrorKind(int code)` |",
        "| `rm_stats_error_kind_name` | `Stats.ErrorKindName(int code)` |",
        "| `rm_stats_version` | `Stats.Version()` |",
        "| `rm_stats_fit_work_len` | `Stats.FitWorkLen(nuint n, nuint p)` |",
        "| `rm_stats_theil_sen_work_len` | `Stats.TheilSenWorkLen(nuint n)` |",
        "| `rm_stats_ks_one_sample_work_len` | `Stats.KsOneSampleWorkLen(nuint n)` |",
    ]
    return table


def write_readme(fns: list[Fn]) -> None:
    """Write the function sections and the mapping table to two fragments."""
    java = (ROOT / "java/README.md").read_text()
    start = java.index("### pearsonTest")
    end = java.index("\n## ", start)
    body = java[start:end]
    by_name = {pascal(f.c_name.removesuffix("_f32")).lower(): f for f in fns if not f.f32}
    out = []
    for part in re.split(r"(?m)^(?=### )", body):
        if not part.strip():
            continue
        head, rest = part.split("\n", 1)
        key = head[4:].strip().lower()
        f = by_name.get(key)
        if f is None:
            continue
        signature = f.signature()
        sig = re.sub(r"(?m)^`.*`$", lambda _m, text=signature: f"`{text}`", rest, count=1)
        out.append(f"### {f.method}\n{sig.rstrip()}\n")
    done = {o.split("\n", 1)[0][4:].lower() for o in out}
    for f in fns:
        if f.f32 or f.method.lower() in done:
            continue
        if f.c_name.startswith(page_text.NEW):
            sn = page_text.struct_name(f.c_name)
            fields = [pascal(x) for x in page_text.struct_fields(f.c_name)]
            res = (
                f"A `{sn}` record with `" + "`, `".join(fields) + "`."
                if fields
                else "A `double` effect size, unitless."
            )
            out.append(
                page_text.block(
                    f.method,
                    f.signature(),
                    f.c_name,
                    res + " The `float` overload gives single precision.",
                    "The method throws `StatsException`.",
                ).rstrip()
                + "\n"
            )
            continue
        plain = plain_words(f.c_name)
        extra = f"\n**In plain words:** {plain}\n" if plain else ""
        out.append(
            f"### {f.method}\n\n`{f.signature()}` {f.doc} Throws `StatsException` when "
            "the library rejects the call; the `float` overload gives single precision.\n" + extra
        )
    assert len(out) == len(by_name), (len(out), len(by_name))
    counts = (ROOT / "csharp/src/Counts.g.cs").read_text()
    extra_rows = []
    for c_name in COUNT_FUNCTIONS:
        method = pascal(c_name)
        found = re.search(rf"public static \S+ {method}\(([^)]*)\)", counts)
        key = pascal(c_name).lower()
        section = next(
            p
            for p in re.split(r"(?m)^(?=### )", body)
            if p.startswith("### ") and p.split("\n", 1)[0][4:].strip().lower() == key
        )
        rest = section.split("\n", 1)[1]
        assert found is not None, method
        text = f"`{method}({found.group(1)})`"
        sig = re.sub(r"(?m)^`.*`$", text.replace("\\", "\\\\"), rest, count=1)
        out.append(f"### {method}\n{sig.rstrip()}\n")
        extra_rows += [
            f"| `rm_stats_{c_name}` | `{method}` |",
            f"| `rm_stats_{c_name}_f32` | `{method}` (`float` overload) |",
        ]
    table = coverage_table(fns, extra_rows)
    tpl = ROOT / "csharp/templates"
    languages = (tpl / "languages.txt").read_text().strip()
    head = (tpl / "head.md").read_text().replace("@@LANGUAGES@@", languages)
    footer = (ROOT / "java/README.md").read_text()
    footer = footer[footer.rindex("\n---\n") + 1 :]
    page = (
        head + "\n".join(out) + "\n## C function coverage\n\n"
        "Each function of the C header and its C# method. Every function has a method.\n\n"
        + "\n".join(table)
        + "\n"
        + (tpl / "tail.md").read_text()
        + footer
    )
    (ROOT / "csharp/README.md").write_text(page)


def main() -> None:
    """Generate everything."""
    fns = [Fn(*p) for p in prototypes()]
    write_stats(fns)
    write_replay(fns)
    write_readme(fns)
    print(len(fns), "functions")


if __name__ == "__main__":
    main()
