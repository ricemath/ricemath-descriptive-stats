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
}
