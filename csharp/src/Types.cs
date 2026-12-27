#nullable enable
using System;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace RiceMath.DescriptiveStats;

/// <summary>Statistic and unitless p-value, double precision.</summary>
/// <param name="Statistic">The test statistic.</param>
/// <param name="PValue">The p-value.</param>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct TestResult(double Statistic, double PValue);

/// <summary>Statistic and unitless p-value, single precision.</summary>
/// <param name="Statistic">The test statistic.</param>
/// <param name="PValue">The p-value.</param>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct TestResultF32(float Statistic, float PValue);

/// <summary>Result of AdK, double precision; the fields follow the C structure.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct AdK(double Statistic, double Mean, double Variance, double PValue);

/// <summary>Result of AdK, single precision; the fields follow the C structure.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct AdKF32(float Statistic, float Mean, float Variance, float PValue);

/// <summary>Result of KaplanMeier, double precision; the fields follow the C structure.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct KaplanMeier(nuint Steps, double BelowFirst, double BelowFirstVariance);

/// <summary>Result of KaplanMeier, single precision; the fields follow the C structure.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct KaplanMeierF32(nuint Steps, float BelowFirst, float BelowFirstVariance);

/// <summary>Result of KaplanMeierMean, double precision; the fields follow the C structure.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct KaplanMeierMean(double Mean, double Variance, int Restricted);

/// <summary>Result of KaplanMeierMean, single precision; the fields follow the C structure.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct KaplanMeierMeanF32(float Mean, float Variance, int Restricted);

/// <summary>Result of Logrank, double precision; the fields follow the C structure.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct Logrank(double Score, double Variance, double Statistic, double PValue);

/// <summary>Result of Logrank, single precision; the fields follow the C structure.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct LogrankF32(float Score, float Variance, float Statistic, float PValue);

/// <summary>Result of Ratio, double precision; a limit that does not exist is NaN and Kind says which; the fields follow the C structure.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct Ratio(double Value, double Df, double TQuantile, double Lower, double Upper, double UpTo, double From, int Kind)
{
    /// <summary>The lower limit, or null when it does not exist.</summary>
    public double? LowerLimit => double.IsNaN(Lower) ? null : Lower;

    /// <summary>The upper limit, or null when it does not exist.</summary>
    public double? UpperLimit => double.IsNaN(Upper) ? null : Upper;

    /// <summary>The end of the lower half-line, or null when it does not exist.</summary>
    public double? UpToLimit => double.IsNaN(UpTo) ? null : UpTo;

    /// <summary>The start of the upper half-line, or null when it does not exist.</summary>
    public double? FromLimit => double.IsNaN(From) ? null : From;
}

/// <summary>Result of RatioF32, single precision; a limit that does not exist is NaN and Kind says which; the fields follow the C structure.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct RatioF32(float Value, float Df, float TQuantile, float Lower, float Upper, float UpTo, float From, int Kind)
{
    /// <summary>The lower limit, or null when it does not exist.</summary>
    public float? LowerLimit => float.IsNaN(Lower) ? null : Lower;

    /// <summary>The upper limit, or null when it does not exist.</summary>
    public float? UpperLimit => float.IsNaN(Upper) ? null : Upper;

    /// <summary>The end of the lower half-line, or null when it does not exist.</summary>
    public float? UpToLimit => float.IsNaN(UpTo) ? null : UpTo;

    /// <summary>The start of the upper half-line, or null when it does not exist.</summary>
    public float? FromLimit => float.IsNaN(From) ? null : From;
}

/// <summary>Result of CensoredKendall, double precision; the fields follow the C structure.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct CensoredKendall(double Tau, double Score, double Variance, double Statistic, double PValue);

/// <summary>Result of CensoredKendall, single precision; the fields follow the C structure.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct CensoredKendallF32(float Tau, float Score, float Variance, float Statistic, float PValue);

/// <summary>Lower and upper bound of an interval, double precision.</summary>
/// <param name="Lower">The lower bound.</param>
/// <param name="Upper">The upper bound.</param>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct Interval(double Lower, double Upper);

/// <summary>Lower and upper bound of an interval, single precision.</summary>
/// <param name="Lower">The lower bound.</param>
/// <param name="Upper">The upper bound.</param>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct IntervalF32(float Lower, float Upper);

/// <summary>Straight-line fit: slope, intercept, their standard errors, covariance, fit quality and slope test. Double precision.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct LineFit(double Slope, double Intercept, double SlopeSe, double InterceptSe, double Covariance, double RSquared, double ResidualSd, double TSlope, double PSlope, double Df);

/// <summary>Straight-line fit: slope, intercept, their standard errors, covariance, fit quality and slope test. Single precision.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct LineFitF32(float Slope, float Intercept, float SlopeSe, float InterceptSe, float Covariance, float RSquared, float ResidualSd, float TSlope, float PSlope, float Df);

/// <summary>Fit of a line through the origin: slope, its error, fit quality and slope test. Double precision.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct OriginFit(double Slope, double SlopeSe, double RSquared, double ResidualSd, double TSlope, double PSlope, double Df);

/// <summary>Fit of a line through the origin: slope, its error, fit quality and slope test. Single precision.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct OriginFitF32(float Slope, float SlopeSe, float RSquared, float ResidualSd, float TSlope, float PSlope, float Df);

/// <summary>Fitted value with confidence and prediction limits, in the unit of y. Double precision.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct Band(double Estimate, double ConfLower, double ConfUpper, double PredLower, double PredUpper);

/// <summary>Fitted value with confidence and prediction limits, in the unit of y. Single precision.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct BandF32(float Estimate, float ConfLower, float ConfUpper, float PredLower, float PredUpper);

/// <summary>Quality of a polynomial or multiple fit. Double precision.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct FitSummary(double RSquared, double ResidualSd, double Df);

/// <summary>Quality of a polynomial or multiple fit. Single precision.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct FitSummaryF32(float RSquared, float ResidualSd, float Df);

/// <summary>Theil-Sen line: slope, intercept and a slope range. Double precision.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct TheilSen(double Slope, double Intercept, double SlopeLower, double SlopeUpper);

/// <summary>Theil-Sen line: slope, intercept and a slope range. Single precision.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct TheilSenF32(float Slope, float Intercept, float SlopeLower, float SlopeUpper);

/// <summary>The kind of an error of the C library.</summary>
public enum StatsErrorKind
{
    /// <summary>The input is invalid.</summary>
    InvalidInput = 1,

    /// <summary>The inputs are valid but have no value.</summary>
    NoValue = 2,

    /// <summary>A required pointer is null.</summary>
    NullPointer = 3,

    /// <summary>The library caught an internal panic.</summary>
    Panic = 4,

    /// <summary>The library reported an error that this version does not know.</summary>
    UnknownError = 5,
}

[InlineArray(32)]
internal struct FieldText
{
    private byte first;
}

[InlineArray(128)]
internal struct ReasonText
{
    private byte first;
}

[StructLayout(LayoutKind.Sequential)]
internal struct ErrorDetail
{
    public int Code;
    public uint Set;
    public ulong Expected;
    public ulong Found;
    public ulong Index;
    public double ExpectedValue;
    public double FoundValue;
    public FieldText Field;
    public ReasonText Reason;
}

/// <summary>The error of a call that the C library rejects.</summary>
public sealed class StatsException : Exception
{
    internal StatsException(StatsErrorKind kind, in ErrorDetail detail)
        : base(Describe(kind, detail))
    {
        Kind = kind;
        Field = Text(ref Unsafe.As<FieldText, byte>(ref Unsafe.AsRef(in detail.Field)), 32);
        Reason = Text(ref Unsafe.As<ReasonText, byte>(ref Unsafe.AsRef(in detail.Reason)), 128);
        Expected = (detail.Set & 1) != 0 ? detail.Expected : null;
        Found = (detail.Set & 2) != 0 ? detail.Found : null;
        Index = (detail.Set & 4) != 0 ? detail.Index : null;
        ExpectedValue = (detail.Set & 8) != 0 ? detail.ExpectedValue : null;
        FoundValue = (detail.Set & 16) != 0 ? detail.FoundValue : null;
    }

    /// <summary>The kind of the error.</summary>
    public StatsErrorKind Kind { get; }

    /// <summary>The name of the argument at fault; empty when none.</summary>
    public string Field { get; }

    /// <summary>The reason of the library.</summary>
    public string Reason { get; }

    /// <summary>The expected count, when the library gives one.</summary>
    public ulong? Expected { get; }

    /// <summary>The count found, when the library gives one.</summary>
    public ulong? Found { get; }

    /// <summary>The index of the value at fault, when the library gives one.</summary>
    public ulong? Index { get; }

    /// <summary>The expected value, when the library gives one.</summary>
    public double? ExpectedValue { get; }

    /// <summary>The value found, when the library gives one.</summary>
    public double? FoundValue { get; }

    private static string Text(ref byte start, int max)
    {
        var bytes = MemoryMarshal.CreateReadOnlySpan(ref start, max);
        int end = bytes.IndexOf((byte)0);
        return System.Text.Encoding.UTF8.GetString(end < 0 ? bytes : bytes[..end]);
    }

    private static string Describe(StatsErrorKind kind, in ErrorDetail detail)
    {
        string field = Text(ref Unsafe.As<FieldText, byte>(ref Unsafe.AsRef(in detail.Field)), 32);
        string reason = Text(ref Unsafe.As<ReasonText, byte>(ref Unsafe.AsRef(in detail.Reason)), 128);
        return $"{kind}: {field}: {reason}";
    }
}

public static partial class Stats
{
    private static class Dummy<T>
    {
        internal static readonly T[] Cell = new T[1];
    }

    private static ReadOnlySpan<T> Nn<T>(ReadOnlySpan<T> span) =>
        span.IsEmpty ? Dummy<T>.Cell.AsSpan(0, 0) : span;

    private static Span<T> NnW<T>(Span<T> span) =>
        span.IsEmpty ? Dummy<T>.Cell.AsSpan(0, 0) : span;

    private static void RequireTable(ReadOnlySpan<ulong> table)
    {
        if (table.Length != 4)
        {
            throw new ArgumentException("A table has four counts in row order.", nameof(table));
        }
    }

    private static void Check(int code, ref ErrorDetail detail)
    {
        if (code == 0)
        {
            return;
        }

        int kind = Native.ErrorKind(code);
        throw new StatsException(kind is >= 1 and <= 5 ? (StatsErrorKind)kind : StatsErrorKind.UnknownError, detail);
    }

    internal static void CheckCode(int code, ref ErrorDetail detail) => Check(code, ref detail);

    internal static ReadOnlySpan<T> NonNull<T>(ReadOnlySpan<T> span) => Nn(span);

    /// <summary>Classify an encoded error code of the C library.</summary>
    /// <param name="code">The encoded code.</param>
    /// <returns>The kind of the error.</returns>
    public static StatsErrorKind ErrorKind(int code) =>
        Native.ErrorKind(code) is >= 1 and <= 5 and var k ? (StatsErrorKind)k : StatsErrorKind.UnknownError;

    /// <summary>The name of the kind of an encoded error code.</summary>
    /// <param name="code">The encoded code.</param>
    /// <returns>The name that the C library gives.</returns>
    public static string ErrorKindName(int code) =>
        Marshal.PtrToStringUTF8(Native.ErrorKindName(code)) ?? string.Empty;

    /// <summary>The version of the C library.</summary>
    /// <returns>The version text.</returns>
    public static string Version() => Marshal.PtrToStringUTF8(Native.Version()) ?? string.Empty;

    /// <summary>The length of the work buffer of a polynomial or multiple fit.</summary>
    /// <param name="n">The number of points.</param>
    /// <param name="p">The number of columns.</param>
    /// <returns>The length in values.</returns>
    public static nuint FitWorkLen(nuint n, nuint p) => Native.FitWorkLen(n, p);

    /// <summary>Scratch length that KsOneSample needs for n values with the exact method.</summary>
    public static nuint KsOneSampleWorkLen(nuint n) => Native.KsOneSampleWorkLen(n);

    /// <summary>The length of the work buffer of a Theil-Sen fit.</summary>
    /// <param name="n">The number of points.</param>
    /// <returns>The length in values.</returns>
    public static nuint TheilSenWorkLen(nuint n) => Native.TheilSenWorkLen(n);
}

/// <summary>Result of TTestResult, double precision. Fields are in the order of the C struct.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct TTestResult(double Statistic, double Df, double PTwoSided, double PLess, double PGreater, double Estimate, double StandardError, double CiLow, double CiHigh);

/// <summary>Result of TTestResult, single precision. Fields are in the order of the C struct.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct TTestResultF32(float Statistic, float Df, float PTwoSided, float PLess, float PGreater, float Estimate, float StandardError, float CiLow, float CiHigh);

/// <summary>Result of AnovaResult, double precision. Fields are in the order of the C struct.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct AnovaResult(double SsBetween, double SsWithin, double SsTotal, double DfBetween, double DfWithin, double MsBetween, double MsWithin, double F, double PValue, double EtaSquared, double OmegaSquared);

/// <summary>Result of AnovaResult, single precision. Fields are in the order of the C struct.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct AnovaResultF32(float SsBetween, float SsWithin, float SsTotal, float DfBetween, float DfWithin, float MsBetween, float MsWithin, float F, float PValue, float EtaSquared, float OmegaSquared);

/// <summary>Result of KruskalWallisResult, double precision. Fields are in the order of the C struct.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct KruskalWallisResult(double H, double Df, double PValue, double TieCorrection);

/// <summary>Result of KruskalWallisResult, single precision. Fields are in the order of the C struct.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct KruskalWallisResultF32(float H, float Df, float PValue, float TieCorrection);

/// <summary>Result of FTestResult, double precision. Fields are in the order of the C struct.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct FTestResult(double Statistic, double Df1, double Df2, double PLess, double PGreater, double PTwoSided);

/// <summary>Result of FTestResult, single precision. Fields are in the order of the C struct.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct FTestResultF32(float Statistic, float Df1, float Df2, float PLess, float PGreater, float PTwoSided);

/// <summary>Result of LeveneResult, double precision. Fields are in the order of the C struct.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct LeveneResult(double Statistic, double Df1, double Df2, double P);

/// <summary>Result of LeveneResult, single precision. Fields are in the order of the C struct.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct LeveneResultF32(float Statistic, float Df1, float Df2, float P);

/// <summary>Result of BartlettResult, double precision. Fields are in the order of the C struct.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct BartlettResult(double Statistic, double Df, double P);

/// <summary>Result of BartlettResult, single precision. Fields are in the order of the C struct.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct BartlettResultF32(float Statistic, float Df, float P);

/// <summary>Result of SampleSummary, double precision; the fields follow the C structure.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct SampleSummary(ulong Count, double Mean, double Variance, double StdDev, double StdError, double MeanLow, double MeanHigh, double Smallest, double Q1, double Median, double Q3, double Largest, double Iqr, double Skewness, int HasSkewness, double Kurtosis, int HasKurtosis);

/// <summary>Result of SampleSummary, single precision; the fields follow the C structure.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct SampleSummaryF32(ulong Count, float Mean, float Variance, float StdDev, float StdError, float MeanLow, float MeanHigh, float Smallest, float Q1, float Median, float Q3, float Largest, float Iqr, float Skewness, int HasSkewness, float Kurtosis, int HasKurtosis);

/// <summary>Result of GroupComparison, double precision; the fields follow the C structure.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct GroupComparison(ulong CountX, ulong CountY, double MeanX, double MeanY, double Difference, double T, double Df, double PTwoSided, double DifferenceLow, double DifferenceHigh, double CohenD, double HedgesG, double GLow, double GHigh);

/// <summary>Result of GroupComparison, single precision; the fields follow the C structure.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct GroupComparisonF32(ulong CountX, ulong CountY, float MeanX, float MeanY, float Difference, float T, float Df, float PTwoSided, float DifferenceLow, float DifferenceHigh, float CohenD, float HedgesG, float GLow, float GHigh);

/// <summary>Result of PairedComparison, double precision; the fields follow the C structure.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct PairedComparison(ulong Count, double MeanDifference, double SdDifference, double T, double Df, double PTwoSided, double DifferenceLow, double DifferenceHigh, double EffectDz, double DzLow, double DzHigh);

/// <summary>Result of PairedComparison, single precision; the fields follow the C structure.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct PairedComparisonF32(ulong Count, float MeanDifference, float SdDifference, float T, float Df, float PTwoSided, float DifferenceLow, float DifferenceHigh, float EffectDz, float DzLow, float DzHigh);
