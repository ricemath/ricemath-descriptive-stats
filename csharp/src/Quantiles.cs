// Running histogram and quantile sketch over the C library; the buffers are pinned and owned by the object.
#nullable enable
using System;
using System.Runtime.InteropServices;

namespace RiceMath.DescriptiveStats;

/// <summary>A sketch quantile, double precision; the fields follow the C structure.</summary>
/// <param name="Value">The quantile value.</param>
/// <param name="BoundHolds">1 when the stated relative error holds for the value, else 0.</param>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct SketchQuantile(double Value, int BoundHolds);

/// <summary>A sketch quantile, single precision; the fields follow the C structure.</summary>
/// <param name="Value">The quantile value.</param>
/// <param name="BoundHolds">1 when the stated relative error holds for the value, else 0.</param>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct SketchQuantileF32(float Value, int BoundHolds);

internal static partial class Native
{
    [LibraryImport(Lib, EntryPoint = "rm_stats_running_histogram_init")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int HistogramInit(Span<ulong> state, ReadOnlySpan<double> edges, nuint edgesLen, Span<ulong> counts, nuint countsLen, ref ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_stats_running_histogram_push_array")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int HistogramPush(Span<ulong> state, ReadOnlySpan<double> data, nuint dataLen, ref ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_stats_running_histogram_push_array_skipping")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int HistogramSkip(Span<ulong> state, ReadOnlySpan<double> data, nuint dataLen, out nuint skipped, ref ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_stats_running_histogram_merge")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int HistogramMerge(Span<ulong> state, ReadOnlySpan<ulong> other, ref ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_stats_running_histogram_quantile_bins")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int HistogramQuantileBins(ReadOnlySpan<ulong> state, double q, out Interval result, ref ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_stats_running_sketch_init")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int SketchInit(Span<ulong> state, double relativeError, double minAbs, Span<ulong> pos, nuint posLen, Span<ulong> neg, nuint negLen, ref ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_stats_running_sketch_push_array")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int SketchPush(Span<ulong> state, ReadOnlySpan<double> data, nuint dataLen, ref ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_stats_running_sketch_push_array_skipping")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int SketchSkip(Span<ulong> state, ReadOnlySpan<double> data, nuint dataLen, out nuint skipped, ref ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_stats_running_sketch_merge")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int SketchMerge(Span<ulong> state, ReadOnlySpan<ulong> other, ref ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_stats_running_sketch_quantile")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int SketchQuantile(ReadOnlySpan<ulong> state, double q, out SketchQuantile result, ref ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_stats_running_histogram_init_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int HistogramInitF32(Span<ulong> state, ReadOnlySpan<float> edges, nuint edgesLen, Span<ulong> counts, nuint countsLen, ref ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_stats_running_histogram_push_array_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int HistogramPushF32(Span<ulong> state, ReadOnlySpan<float> data, nuint dataLen, ref ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_stats_running_histogram_push_array_skipping_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int HistogramSkipF32(Span<ulong> state, ReadOnlySpan<float> data, nuint dataLen, out nuint skipped, ref ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_stats_running_histogram_merge_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int HistogramMergeF32(Span<ulong> state, ReadOnlySpan<ulong> other, ref ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_stats_running_histogram_quantile_bins_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int HistogramQuantileBinsF32(ReadOnlySpan<ulong> state, float q, out IntervalF32 result, ref ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_stats_running_sketch_init_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int SketchInitF32(Span<ulong> state, float relativeError, float minAbs, Span<ulong> pos, nuint posLen, Span<ulong> neg, nuint negLen, ref ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_stats_running_sketch_push_array_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int SketchPushF32(Span<ulong> state, ReadOnlySpan<float> data, nuint dataLen, ref ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_stats_running_sketch_push_array_skipping_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int SketchSkipF32(Span<ulong> state, ReadOnlySpan<float> data, nuint dataLen, out nuint skipped, ref ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_stats_running_sketch_merge_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int SketchMergeF32(Span<ulong> state, ReadOnlySpan<ulong> other, ref ErrorDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_stats_running_sketch_quantile_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    internal static partial int SketchQuantileF32(ReadOnlySpan<ulong> state, float q, out SketchQuantileF32 result, ref ErrorDetail detail);


}

/// <summary>Running histogram of double values with fixed bin edges. One call adds a whole array. The object owns the state and the buffers that it points to.</summary>
public sealed class RunningHistogram
{
    private readonly ulong[] state = GC.AllocateArray<ulong>(8, pinned: true);
    private readonly double[] edgeBuffer;
    private readonly ulong[] counts;
    private readonly int bins;

    /// <summary>Start a running histogram; the edges are strictly increasing and there is one bin less than edges.</summary>
    /// <param name="edges">The bin edges.</param>
    /// <exception cref="StatsException">The library rejects the call.</exception>
    public RunningHistogram(ReadOnlySpan<double> edges)
    {
        bins = Math.Max(0, edges.Length - 1);
        edgeBuffer = GC.AllocateArray<double>(Math.Max(1, edges.Length), pinned: true);
        edges.CopyTo(edgeBuffer);
        counts = GC.AllocateArray<ulong>(Math.Max(1, bins), pinned: true);
        var detail = default(ErrorDetail);
        Stats.CheckCode(Native.HistogramInit(state, edgeBuffer.AsSpan(0, edges.Length), (nuint)edges.Length, counts.AsSpan(0, bins), (nuint)bins, ref detail), ref detail);
    }

    /// <summary>Add finite values; a failing value stops the call before any change.</summary>
    /// <param name="data">The values.</param>
    /// <exception cref="StatsException">The library rejects the call.</exception>
    public void PushArray(ReadOnlySpan<double> data)
    {
        var detail = default(ErrorDetail);
        Stats.CheckCode(Native.HistogramPush(state, Stats.NonNull(data), (nuint)data.Length, ref detail), ref detail);
    }

    /// <summary>Add the finite values and ignore the others.</summary>
    /// <param name="data">The values.</param>
    /// <returns>The number of values that were not finite.</returns>
    /// <exception cref="StatsException">The library rejects the call.</exception>
    public nuint PushArraySkipping(ReadOnlySpan<double> data)
    {
        var detail = default(ErrorDetail);
        Stats.CheckCode(Native.HistogramSkip(state, Stats.NonNull(data), (nuint)data.Length, out nuint skipped, ref detail), ref detail);
        return skipped;
    }

    /// <summary>Add the counts of another object with equal setup.</summary>
    /// <param name="other">The other object.</param>
    /// <exception cref="StatsException">The library rejects the call.</exception>
    public void Merge(RunningHistogram other)
    {
        var detail = default(ErrorDetail);
        Stats.CheckCode(Native.HistogramMerge(state, other.state, ref detail), ref detail);
    }

    /// <summary>Lower and upper edge of the bin that holds the quantile.</summary>
    /// <param name="q">The probability in [0, 1].</param>
    /// <returns>The two edges.</returns>
    /// <exception cref="StatsException">The library rejects the call.</exception>
    public Interval QuantileBins(double q)
    {
        var detail = default(ErrorDetail);
        Stats.CheckCode(Native.HistogramQuantileBins(state, q, out Interval result, ref detail), ref detail);
        return result;
    }

    /// <summary>Count of each bin.</summary>
    /// <returns>The counts.</returns>
    public ulong[] Counts() => counts.AsSpan(0, bins).ToArray();
}

/// <summary>Running quantile sketch of double values with a stated relative error. One call adds a whole array. The object owns the state and the buffers that it points to.</summary>
public sealed class QuantileSketch
{
    private readonly ulong[] state = GC.AllocateArray<ulong>(16, pinned: true);
    private readonly ulong[] positive;
    private readonly ulong[] negative;

    /// <summary>Start a sketch.</summary>
    /// <param name="relativeError">The relative error, in (0, 1).</param>
    /// <param name="minAbs">The smallest absolute value above 0.</param>
    /// <param name="length">The number of count cells for each sign.</param>
    /// <exception cref="StatsException">The library rejects the call.</exception>
    public QuantileSketch(double relativeError, double minAbs, int length)
    {
        int cells = Math.Max(0, length);
        positive = GC.AllocateArray<ulong>(Math.Max(1, cells), pinned: true);
        negative = GC.AllocateArray<ulong>(Math.Max(1, cells), pinned: true);
        var detail = default(ErrorDetail);
        Stats.CheckCode(Native.SketchInit(state, relativeError, minAbs, positive.AsSpan(0, cells), (nuint)cells, negative.AsSpan(0, cells), (nuint)cells, ref detail), ref detail);
    }

    /// <summary>Add finite values; a failing value stops the call before any change.</summary>
    /// <param name="data">The values.</param>
    /// <exception cref="StatsException">The library rejects the call.</exception>
    public void PushArray(ReadOnlySpan<double> data)
    {
        var detail = default(ErrorDetail);
        Stats.CheckCode(Native.SketchPush(state, Stats.NonNull(data), (nuint)data.Length, ref detail), ref detail);
    }

    /// <summary>Add the finite values and ignore the others.</summary>
    /// <param name="data">The values.</param>
    /// <returns>The number of values that were not finite.</returns>
    /// <exception cref="StatsException">The library rejects the call.</exception>
    public nuint PushArraySkipping(ReadOnlySpan<double> data)
    {
        var detail = default(ErrorDetail);
        Stats.CheckCode(Native.SketchSkip(state, Stats.NonNull(data), (nuint)data.Length, out nuint skipped, ref detail), ref detail);
        return skipped;
    }

    /// <summary>Add the counts of another object with equal setup.</summary>
    /// <param name="other">The other object.</param>
    /// <exception cref="StatsException">The library rejects the call.</exception>
    public void Merge(QuantileSketch other)
    {
        var detail = default(ErrorDetail);
        Stats.CheckCode(Native.SketchMerge(state, other.state, ref detail), ref detail);
    }

    /// <summary>Quantile of the values.</summary>
    /// <param name="q">The probability in [0, 1].</param>
    /// <returns>The value, and 1 in BoundHolds when the stated relative error holds for it.</returns>
    /// <exception cref="StatsException">The library rejects the call.</exception>
    public SketchQuantile Quantile(double q)
    {
        var detail = default(ErrorDetail);
        Stats.CheckCode(Native.SketchQuantile(state, q, out SketchQuantile result, ref detail), ref detail);
        return result;
    }
}

/// <summary>Running histogram of float values with fixed bin edges. One call adds a whole array. The object owns the state and the buffers that it points to.</summary>
public sealed class RunningHistogramF32
{
    private readonly ulong[] state = GC.AllocateArray<ulong>(8, pinned: true);
    private readonly float[] edgeBuffer;
    private readonly ulong[] counts;
    private readonly int bins;

    /// <summary>Start a running histogram; the edges are strictly increasing and there is one bin less than edges.</summary>
    /// <param name="edges">The bin edges.</param>
    /// <exception cref="StatsException">The library rejects the call.</exception>
    public RunningHistogramF32(ReadOnlySpan<float> edges)
    {
        bins = Math.Max(0, edges.Length - 1);
        edgeBuffer = GC.AllocateArray<float>(Math.Max(1, edges.Length), pinned: true);
        edges.CopyTo(edgeBuffer);
        counts = GC.AllocateArray<ulong>(Math.Max(1, bins), pinned: true);
        var detail = default(ErrorDetail);
        Stats.CheckCode(Native.HistogramInitF32(state, edgeBuffer.AsSpan(0, edges.Length), (nuint)edges.Length, counts.AsSpan(0, bins), (nuint)bins, ref detail), ref detail);
    }

    /// <summary>Add finite values; a failing value stops the call before any change.</summary>
    /// <param name="data">The values.</param>
    /// <exception cref="StatsException">The library rejects the call.</exception>
    public void PushArray(ReadOnlySpan<float> data)
    {
        var detail = default(ErrorDetail);
        Stats.CheckCode(Native.HistogramPushF32(state, Stats.NonNull(data), (nuint)data.Length, ref detail), ref detail);
    }

    /// <summary>Add the finite values and ignore the others.</summary>
    /// <param name="data">The values.</param>
    /// <returns>The number of values that were not finite.</returns>
    /// <exception cref="StatsException">The library rejects the call.</exception>
    public nuint PushArraySkipping(ReadOnlySpan<float> data)
    {
        var detail = default(ErrorDetail);
        Stats.CheckCode(Native.HistogramSkipF32(state, Stats.NonNull(data), (nuint)data.Length, out nuint skipped, ref detail), ref detail);
        return skipped;
    }

    /// <summary>Add the counts of another object with equal setup.</summary>
    /// <param name="other">The other object.</param>
    /// <exception cref="StatsException">The library rejects the call.</exception>
    public void Merge(RunningHistogramF32 other)
    {
        var detail = default(ErrorDetail);
        Stats.CheckCode(Native.HistogramMergeF32(state, other.state, ref detail), ref detail);
    }

    /// <summary>Lower and upper edge of the bin that holds the quantile.</summary>
    /// <param name="q">The probability in [0, 1].</param>
    /// <returns>The two edges.</returns>
    /// <exception cref="StatsException">The library rejects the call.</exception>
    public IntervalF32 QuantileBins(float q)
    {
        var detail = default(ErrorDetail);
        Stats.CheckCode(Native.HistogramQuantileBinsF32(state, q, out IntervalF32 result, ref detail), ref detail);
        return result;
    }

    /// <summary>Count of each bin.</summary>
    /// <returns>The counts.</returns>
    public ulong[] Counts() => counts.AsSpan(0, bins).ToArray();
}

/// <summary>Running quantile sketch of float values with a stated relative error. One call adds a whole array. The object owns the state and the buffers that it points to.</summary>
public sealed class QuantileSketchF32
{
    private readonly ulong[] state = GC.AllocateArray<ulong>(16, pinned: true);
    private readonly ulong[] positive;
    private readonly ulong[] negative;

    /// <summary>Start a sketch.</summary>
    /// <param name="relativeError">The relative error, in (0, 1).</param>
    /// <param name="minAbs">The smallest absolute value above 0.</param>
    /// <param name="length">The number of count cells for each sign.</param>
    /// <exception cref="StatsException">The library rejects the call.</exception>
    public QuantileSketchF32(float relativeError, float minAbs, int length)
    {
        int cells = Math.Max(0, length);
        positive = GC.AllocateArray<ulong>(Math.Max(1, cells), pinned: true);
        negative = GC.AllocateArray<ulong>(Math.Max(1, cells), pinned: true);
        var detail = default(ErrorDetail);
        Stats.CheckCode(Native.SketchInitF32(state, relativeError, minAbs, positive.AsSpan(0, cells), (nuint)cells, negative.AsSpan(0, cells), (nuint)cells, ref detail), ref detail);
    }

    /// <summary>Add finite values; a failing value stops the call before any change.</summary>
    /// <param name="data">The values.</param>
    /// <exception cref="StatsException">The library rejects the call.</exception>
    public void PushArray(ReadOnlySpan<float> data)
    {
        var detail = default(ErrorDetail);
        Stats.CheckCode(Native.SketchPushF32(state, Stats.NonNull(data), (nuint)data.Length, ref detail), ref detail);
    }

    /// <summary>Add the finite values and ignore the others.</summary>
    /// <param name="data">The values.</param>
    /// <returns>The number of values that were not finite.</returns>
    /// <exception cref="StatsException">The library rejects the call.</exception>
    public nuint PushArraySkipping(ReadOnlySpan<float> data)
    {
        var detail = default(ErrorDetail);
        Stats.CheckCode(Native.SketchSkipF32(state, Stats.NonNull(data), (nuint)data.Length, out nuint skipped, ref detail), ref detail);
        return skipped;
    }

    /// <summary>Add the counts of another object with equal setup.</summary>
    /// <param name="other">The other object.</param>
    /// <exception cref="StatsException">The library rejects the call.</exception>
    public void Merge(QuantileSketchF32 other)
    {
        var detail = default(ErrorDetail);
        Stats.CheckCode(Native.SketchMergeF32(state, other.state, ref detail), ref detail);
    }

    /// <summary>Quantile of the values.</summary>
    /// <param name="q">The probability in [0, 1].</param>
    /// <returns>The value, and 1 in BoundHolds when the stated relative error holds for it.</returns>
    /// <exception cref="StatsException">The library rejects the call.</exception>
    public SketchQuantileF32 Quantile(float q)
    {
        var detail = default(ErrorDetail);
        Stats.CheckCode(Native.SketchQuantileF32(state, q, out SketchQuantileF32 result, ref detail), ref detail);
        return result;
    }
}
