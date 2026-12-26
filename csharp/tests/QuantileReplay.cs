#nullable enable
using System;
using System.Linq;
using RiceMath.DescriptiveStats;

namespace RiceMath.DescriptiveStats.Tests;

/// <summary>Running histogram and quantile sketch: the oracle is the exact quantile and the direct bin count of the same values.</summary>
internal static class QuantileReplay
{
    private const double Alpha = 0.01;
    private static readonly double[] Probs = [0.01, 0.5, 0.95, 0.99];

    private static double[] Data(int n)
    {
        ulong s = 12345;
        var xs = new double[n];
        for (int i = 0; i < n; i++)
        {
            s = ((s * 69069UL) + 1UL) % 4294967296UL;
            xs[i] = -400.0 + (999.0 * ((s + 0.5) / 4294967296.0)) + 1.0;
        }

        return xs;
    }

    private static double Exact(double[] xs, double q)
    {
        double[] sorted = xs.OrderBy(x => x).ToArray();
        int rank = (int)Math.Min(Math.Max(Math.Ceiling(q * xs.Length), 1), xs.Length);
        return sorted[rank - 1];
    }

    private static double[] Edges() => Enumerable.Range(0, 101).Select(i => -400.0 + (10.0 * i)).ToArray();

    private static ulong[] Direct(double[] xs, double[] edges) =>
        Enumerable.Range(0, edges.Length - 1).Select(i => (ulong)xs.Count(x => x >= edges[i] && x < edges[i + 1])).ToArray();

    private static bool Raises(Action action)
    {
        try
        {
            action();
        }
        catch (StatsException)
        {
            return true;
        }

        return false;
    }

    internal static void Run()
    {
        double[] xs = Data(5000);
        var sk = new QuantileSketch(Alpha, 1e-3, 2000);
        sk.PushArray(xs);
        foreach (double q in Probs)
        {
            SketchQuantile got = sk.Quantile(q);
            double want = Exact(xs, q);
            Program.Require(got.BoundHolds == 1, "bound " + q);
            Program.Require(Math.Abs(got.Value - want) <= Alpha * Math.Abs(want) * (1 + 1e-9), "sketch " + q);
        }

        var h = new RunningHistogram(Edges());
        h.PushArray(xs);
        Program.Require(h.Counts().SequenceEqual(Direct(xs, Edges())), "histogram counts");
        Interval bin = h.QuantileBins(0.5);
        Program.Require(bin.Lower <= Exact(xs, 0.5) && Exact(xs, 0.5) <= bin.Upper, "histogram quantile bin");

        var a = new QuantileSketch(Alpha, 1e-3, 2000);
        a.PushArray(xs.AsSpan(0, 1111));
        var b = new QuantileSketch(Alpha, 1e-3, 2000);
        b.PushArray(xs.AsSpan(1111));
        a.Merge(b);
        for (int i = 0; i <= 20; i++)
        {
            Program.Require(a.Quantile(i / 20.0) == sk.Quantile(i / 20.0), "sketch merge " + i);
        }

        var ha = new RunningHistogram(Edges());
        ha.PushArray(xs.AsSpan(0, 1111));
        var hb = new RunningHistogram(Edges());
        hb.PushArray(xs.AsSpan(1111));
        ha.Merge(hb);
        Program.Require(ha.Counts().SequenceEqual(h.Counts()), "histogram merge");

        double[] dirty = xs.Take(500).Concat([double.NaN, double.PositiveInfinity, double.NegativeInfinity, double.NaN]).Concat(xs.Skip(500)).ToArray();
        var ds = new QuantileSketch(Alpha, 1e-3, 2000);
        Program.Require(ds.PushArraySkipping(dirty) == 4, "sketch skipped");
        foreach (double q in Probs)
        {
            Program.Require(ds.Quantile(q) == sk.Quantile(q), "sketch skip " + q);
        }

        var dh = new RunningHistogram(Edges());
        Program.Require(dh.PushArraySkipping(dirty) == 4, "histogram skipped");
        Program.Require(dh.Counts().SequenceEqual(h.Counts()), "histogram skip");

        var empty = new RunningHistogram(Edges());
        empty.PushArray(ReadOnlySpan<double>.Empty);
        Program.Require(empty.PushArraySkipping(ReadOnlySpan<double>.Empty) == 0, "empty skipped");
        Program.Require(Raises(() => empty.PushArray([1.0, double.NaN])), "NaN must raise");
        Program.Require(Raises(() => empty.QuantileBins(0.5)), "empty quantile must raise");
        Program.Require(Raises(() => empty.QuantileBins(2.0)), "bad probability must raise");
        Program.Require(Raises(() => { _ = new RunningHistogram([3.0, 2.0, 1.0]); }), "edges must increase");
        Program.Require(Raises(() => { _ = new QuantileSketch(2.0, 1e-3, 100); }), "bad error must raise");
        Program.Require(Raises(() => { _ = new QuantileSketch(Alpha, 1e-3, 0); }), "zero length must raise");
        Program.Require(Raises(() => empty.Merge(new RunningHistogram([0.0, 1.0, 2.0]))), "unequal edges must raise");
        var f = new QuantileSketchF32(0.01f, 1e-3f, 2000);
        f.PushArray([1f, 2f, 3f]);
        Program.Require(Math.Abs(f.Quantile(0.5f).Value - 2.0) <= 0.05, "f32 sketch");
        var fh = new RunningHistogramF32([0f, 2f, 4f]);
        fh.PushArray([1f, 3f, 3.5f]);
        Program.Require(fh.Counts().SequenceEqual(new ulong[] { 1, 2 }), "f32 histogram");
        Console.WriteLine("Quantiles: ok");
    }
}
