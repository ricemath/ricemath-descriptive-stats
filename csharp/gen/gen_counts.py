"""Generate csharp/src/Counts.g.cs: count tests and p-value adjustments (double and float).

Standard library only. The C names come from capi/include/ricemath_descriptive_stats.h.
"""

from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
HEADER = (ROOT / "capi/include/ricemath_descriptive_stats.h").read_text()


def block(t: str, sfx: str, cname: str) -> tuple[str, str]:
    """Return the C# text of one precision; t is double or float, sfx is "" or "F32"."""
    c = "_f32" if sfx else ""

    def ent(n: str) -> str:
        return (
            f'    [LibraryImport(Lib, EntryPoint = "rm_stats_{n}{c}")]\n'
            "    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]\n"
        )

    names = [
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
    ]
    for n in names:
        assert f"rm_stats_{n}{c}(" in HEADER, n
    native = (
        ent("chi_square_gof")
        + f"    internal static partial int ChiSquareGof{sfx}(ReadOnlySpan<ulong> "
        f"observed, nuint observed_len, ReadOnlySpan<{t}> expected, nuint expected_len, "
        f"nuint estimated_parameters, out {cname} result, ref ErrorDetail detail);\n\n"
        + ent("chi_square_gof_uniform")
        + f"    internal static partial int ChiSquareGofUniform{sfx}(ReadOnlySpan<ulong> "
        f"observed, nuint observed_len, out {cname} result, ref ErrorDetail "
        "detail);\n\n"
        + ent("chi_square_independence")
        + f"    internal static partial int ChiSquareIndependence{sfx}(ReadOnlySpan<ulong> "
        f"table, nuint rows, nuint cols, int yates, out {cname} result, ref "
        "ErrorDetail detail);\n\n"
        + ent("g_test_gof")
        + f"    internal static partial int GTestGof{sfx}(ReadOnlySpan<ulong> "
        f"observed, nuint observed_len, ReadOnlySpan<{t}> expected, nuint expected_len, "
        f"nuint estimated_parameters, out {cname} result, ref ErrorDetail detail);\n\n"
        + ent("g_test_independence")
        + f"    internal static partial int GTestIndependence{sfx}(ReadOnlySpan<ulong> "
        f"table, nuint rows, nuint cols, out {cname} result, ref ErrorDetail "
        "detail);\n\n"
        + ent("expected_counts")
        + f"    internal static partial int ExpectedCounts{sfx}(ReadOnlySpan<ulong> "
        f"table, nuint rows, nuint cols, Span<{t}> output, nuint out_len, ref "
        "ErrorDetail detail);\n\n"
        + ent("cramers_v")
        + f"    internal static partial int CramersV{sfx}(ReadOnlySpan<ulong> "
        f"table, nuint rows, nuint cols, out {t} result, ref ErrorDetail detail);\n\n"
        + ent("phi_coefficient")
        + f"    internal static partial int PhiCoefficient{sfx}(ulong a, ulong "
        f"b, ulong c, ulong d, out {t} result, ref ErrorDetail detail);\n\n"
        + ent("mcnemar")
        + f"    internal static partial int Mcnemar{sfx}(ulong b, ulong c, int "
        f"exact, out TestResult{sfx} result, ref ErrorDetail detail);\n\n"
        + ent("p_adjust")
        + f"    internal static partial int PAdjust{sfx}(ReadOnlySpan<{t}> p, "
        f"nuint p_len, int method, Span<{t}> output, nuint out_len, Span<nuint> "
        "work, nuint work_len, ref ErrorDetail detail);\n\n"
        + ent("reject")
        + f"    internal static partial int Reject{sfx}(ReadOnlySpan<{t}> p, "
        f"nuint p_len, {t} alpha, int method, Span<byte> flags, nuint flags_len, "
        "Span<nuint> work, nuint work_len, out nuint count, ref ErrorDetail "
        "detail);\n\n"
    )
    pub = f"""
    /// <summary>Chi-square goodness of fit of counts to expected counts ({t}).</summary>
    /// <param name="observed">The observed counts.</param>
    /// <param name="expected">The expected counts, as many as the observed counts.</param>
    /// <param name="estimatedParameters">The number of parameters estimated from the data.</param>
    /// <returns>Statistic, degrees of freedom, p-value and smallest expected count.</returns>
    /// <exception cref="StatsException">The library rejects the call.</exception>
    public static CategoricalTest{sfx} ChiSquareGof(ReadOnlySpan<ulong> observed, \
ReadOnlySpan<{t}> expected, nuint estimatedParameters = 0)
    {{
        var detail = default(ErrorDetail);
        Check(Native.ChiSquareGof{sfx}(Nn(observed), (nuint)observed.Length, Nn(expected), \
(nuint)expected.Length, estimatedParameters, out var result, ref detail), ref detail);
        return result;
    }}

    /// <summary>Chi-square goodness of fit of counts to equal expected counts ({t}).</summary>
    /// <param name="observed">The observed counts.</param>
    /// <returns>Statistic, degrees of freedom, p-value and smallest expected count.</returns>
    /// <exception cref="StatsException">The library rejects the call.</exception>
    public static CategoricalTest{sfx} ChiSquareGofUniform{sfx}(ReadOnlySpan<ulong> observed)
    {{
        var detail = default(ErrorDetail);
        Check(Native.ChiSquareGofUniform{sfx}(Nn(observed), (nuint)observed.Length, out var \
result, ref detail), ref detail);
        return result;
    }}

    /// <summary>Chi-square test of independence of a row-major table ({t}).</summary>
    /// <param name="table">The counts, row by row.</param>
    /// <param name="rows">The number of rows.</param>
    /// <param name="cols">The number of columns.</param>
    /// <param name="yates">True for the Yates correction.</param>
    /// <returns>Statistic, degrees of freedom, p-value and smallest expected count.</returns>
    /// <exception cref="StatsException">The library rejects the call.</exception>
    public static CategoricalTest{sfx} ChiSquareIndependence{sfx}(ReadOnlySpan<ulong> table, nuint \
rows, nuint cols, bool yates = false)
    {{
        var detail = default(ErrorDetail);
        Check(Native.ChiSquareIndependence{sfx}(Nn(table), rows, cols, yates ? 1 : 0, out var \
result, ref detail), ref detail);
        return result;
    }}

    /// <summary>G test of goodness of fit of counts to expected counts ({t}).</summary>
    /// <param name="observed">The observed counts.</param>
    /// <param name="expected">The expected counts, as many as the observed counts.</param>
    /// <param name="estimatedParameters">The number of parameters estimated from the data.</param>
    /// <returns>Statistic, degrees of freedom, p-value and smallest expected count.</returns>
    /// <exception cref="StatsException">The library rejects the call.</exception>
    public static CategoricalTest{sfx} GTestGof(ReadOnlySpan<ulong> observed, ReadOnlySpan<{t}> \
expected, nuint estimatedParameters = 0)
    {{
        var detail = default(ErrorDetail);
        Check(Native.GTestGof{sfx}(Nn(observed), (nuint)observed.Length, Nn(expected), \
(nuint)expected.Length, estimatedParameters, out var result, ref detail), ref detail);
        return result;
    }}

    /// <summary>G test of independence of a row-major table ({t}).</summary>
    /// <param name="table">The counts, row by row.</param>
    /// <param name="rows">The number of rows.</param>
    /// <param name="cols">The number of columns.</param>
    /// <returns>Statistic, degrees of freedom, p-value and smallest expected count.</returns>
    /// <exception cref="StatsException">The library rejects the call.</exception>
    public static CategoricalTest{sfx} GTestIndependence{sfx}(ReadOnlySpan<ulong> table, nuint \
rows, nuint cols)
    {{
        var detail = default(ErrorDetail);
        Check(Native.GTestIndependence{sfx}(Nn(table), rows, cols, out var result, ref detail), \
ref detail);
        return result;
    }}

    /// <summary>Expected counts of a row-major table ({t}).</summary>
    /// <param name="table">The counts, row by row.</param>
    /// <param name="rows">The number of rows.</param>
    /// <param name="cols">The number of columns.</param>
    /// <param name="output">Receives rows times cols values, row by row.</param>
    /// <exception cref="StatsException">The library rejects the call.</exception>
    public static void ExpectedCounts{sfx}(ReadOnlySpan<ulong> table, nuint rows, nuint cols, \
Span<{t}> output)
    {{
        var detail = default(ErrorDetail);
        Check(Native.ExpectedCounts{sfx}(Nn(table), rows, cols, NnW(output), (nuint)output.Length, \
ref detail), ref detail);
    }}

    /// <summary>Cramer's V of a row-major table, unitless ({t}).</summary>
    /// <param name="table">The counts, row by row.</param>
    /// <param name="rows">The number of rows.</param>
    /// <param name="cols">The number of columns.</param>
    /// <returns>The coefficient.</returns>
    /// <exception cref="StatsException">The library rejects the call.</exception>
    public static {t} CramersV{sfx}(ReadOnlySpan<ulong> table, nuint rows, nuint cols)
    {{
        var detail = default(ErrorDetail);
        Check(Native.CramersV{sfx}(Nn(table), rows, cols, out var result, ref detail), ref detail);
        return result;
    }}

    /// <summary>Phi coefficient of a 2 by 2 table of counts a, b, c, d, unitless ({t}).</summary>
    /// <param name="a">The count of the first row and first column.</param>
    /// <param name="b">The count of the first row and second column.</param>
    /// <param name="c">The count of the second row and first column.</param>
    /// <param name="d">The count of the second row and second column.</param>
    /// <returns>The coefficient.</returns>
    /// <exception cref="StatsException">The library rejects the call.</exception>
    public static {t} PhiCoefficient{sfx}(ulong a, ulong b, ulong c, ulong d)
    {{
        var detail = default(ErrorDetail);
        Check(Native.PhiCoefficient{sfx}(a, b, c, d, out var result, ref detail), ref detail);
        return result;
    }}

    /// <summary>McNemar test of the discordant counts b and c ({t}).</summary>
    /// <param name="b">The first discordant count.</param>
    /// <param name="c">The second discordant count.</param>
    /// <param name="exact">True for the exact binomial form.</param>
    /// <returns>The statistic and the p-value.</returns>
    /// <exception cref="StatsException">The library rejects the call.</exception>
    public static TestResult{sfx} Mcnemar{sfx}(ulong b, ulong c, bool exact = false)
    {{
        var detail = default(ErrorDetail);
        Check(Native.Mcnemar{sfx}(b, c, exact ? 1 : 0, out var result, ref detail), ref detail);
        return result;
    }}

    /// <summary>Adjusted p-values for many tests ({t}).</summary>
    /// <param name="p">The raw p-values.</param>
    /// <param name="method">The adjustment method.</param>
    /// <param name="output">Receives the adjusted values, as many as p.</param>
    /// <exception cref="StatsException">The library rejects the call.</exception>
    public static void PAdjust{sfx}(ReadOnlySpan<{t}> p, AdjustMethod method, Span<{t}> output)
    {{
        var detail = default(ErrorDetail);
        var work = new nuint[p.Length];
        Check(Native.PAdjust{sfx}(Nn(p), (nuint)p.Length, (int)method, NnW(output), \
(nuint)output.Length, work, (nuint)work.Length, ref detail), ref detail);
    }}

    /// <summary>Rejection flags of many tests at level alpha ({t}).</summary>
    /// <param name="p">The raw p-values.</param>
    /// <param name="alpha">The level, in the open range 0 to 1.</param>
    /// <param name="method">The adjustment method.</param>
    /// <param name="flags">Receives 1 for a rejected test and 0 otherwise, as many as p.</param>
    /// <returns>The number of rejected tests.</returns>
    /// <exception cref="StatsException">The library rejects the call.</exception>
    public static nuint Reject{sfx}(ReadOnlySpan<{t}> p, {t} alpha, AdjustMethod method, \
Span<byte> flags)
    {{
        var detail = default(ErrorDetail);
        var work = new nuint[p.Length];
        Check(Native.Reject{sfx}(Nn(p), (nuint)p.Length, alpha, (int)method, NnW(flags), \
(nuint)flags.Length, work, (nuint)work.Length, out var count, ref detail), ref detail);
        return count;
    }}
"""
    return native, pub


def main() -> None:
    """Write csharp/src/Counts.g.cs."""
    nat, pub = "", ""
    for t, sfx, cname in (
        ("double", "", "CategoricalTest"),
        ("float", "F32", "CategoricalTestF32"),
    ):
        n, p = block(t, sfx, cname)
        nat += n
        pub += p
    out = f"""// <auto-generated>csharp/gen/gen_counts.py</auto-generated>
#nullable enable
using System;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace RiceMath.DescriptiveStats;

/// <summary>Statistic, degrees of freedom, p-value and smallest expected count of a count test. \
Double precision.</summary>
/// <param name="Statistic">The test statistic.</param>
/// <param name="Df">The degrees of freedom.</param>
/// <param name="PValue">The p-value.</param>
/// <param name="MinExpected">The smallest expected count.</param>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct CategoricalTest(double Statistic, double Df, double PValue, double \
MinExpected);

/// <summary>Statistic, degrees of freedom, p-value and smallest expected count of a count test. \
Single precision.</summary>
/// <param name="Statistic">The test statistic.</param>
/// <param name="Df">The degrees of freedom.</param>
/// <param name="PValue">The p-value.</param>
/// <param name="MinExpected">The smallest expected count.</param>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct CategoricalTestF32(float Statistic, float Df, float PValue, float \
MinExpected);

/// <summary>Method of the adjustment of p-values; the value is the code of the C library.</summary>
public enum AdjustMethod
{{
    /// <summary>Bonferroni.</summary>
    Bonferroni = 0,

    /// <summary>Sidak.</summary>
    Sidak = 1,

    /// <summary>Holm.</summary>
    Holm = 2,

    /// <summary>Holm with the Sidak form.</summary>
    HolmSidak = 3,

    /// <summary>Hochberg.</summary>
    Hochberg = 4,

    /// <summary>Benjamini-Hochberg.</summary>
    BenjaminiHochberg = 5,

    /// <summary>Benjamini-Yekutieli.</summary>
    BenjaminiYekutieli = 6,
}}

internal static partial class Native
{{
{nat.rstrip()}
}}

public static partial class Stats
{{{pub.rstrip()}
}}
"""
    (ROOT / "csharp/src/Counts.g.cs").write_text(out)


if __name__ == "__main__":
    main()
