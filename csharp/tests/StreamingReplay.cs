#nullable enable
using System;
using System.IO;
using System.Linq;
using RiceMath.DescriptiveStats;

namespace RiceMath.DescriptiveStats.Tests;

/// <summary>Replay of tests/data/streaming.tsv through the streaming classes, with the tolerances of the Rust test.</summary>
internal static class StreamingReplay
{
    private static string[][] Rows(string kind) =>
        File.ReadLines("tests/data/streaming.tsv").Where(l => l.StartsWith(kind + "\t", StringComparison.Ordinal))
            .Select(l => l.Split('\t')).ToArray();

    private static double[] List(string text) => text.Split(',').Select(Program.Number).ToArray();

    private static void Near(double got, double want, double tol, string what, double floor = 0.0) =>
        Program.Require(Math.Abs(got - want) <= tol * Math.Max(Math.Abs(want), floor), $"{what}: {got} vs {want}");

    internal static void Run()
    {
        foreach (string[] row in Rows("moments"))
        {
            double[] xs = List(row[2]);
            double n = Program.Number(row[3]);
            double mean = Program.Number(row[4]);
            double m2 = Program.Number(row[5]);
            var one = new RunningMoments();
            foreach (double x in xs)
            {
                one.Push(x);
            }

            var left = new RunningMoments();
            var right = new RunningMoments();
            left.PushArray(xs.AsSpan(0, xs.Length / 2));
            right.PushArray(xs.AsSpan(xs.Length / 2));
            left.Merge(right);
            foreach (var (m, tol) in new[] { (one, 1e-12), (left, 1e-13) })
            {
                Program.Require(m.Count() == (ulong)n, "moments count");
                Near(m.Mean(), mean, tol, "mean");
                Near(m.VariancePopulation(), m2 / n, tol, "variance_population");
                Program.Require(m.Min() == Program.Number(row[8]) && m.Max() == Program.Number(row[9]), "min max");
                if (n >= 2)
                {
                    Near(m.Variance(), m2 / (n - 1), tol, "variance");
                }
            }
        }

        foreach (string[] row in Rows("weighted"))
        {
            var w = new RunningWeighted();
            w.PushArray(List(row[2]), List(row[3]));
            Near(w.SumOfWeights(), Program.Number(row[4]), 1e-13, "sum_of_weights");
            Near(w.Mean(), Program.Number(row[5]), 1e-13, "weighted mean");
            Near(w.Variance(), Program.Number(row[6]) / Program.Number(row[4]), 1e-12, "weighted variance");
        }

        foreach (string[] row in Rows("cov"))
        {
            var c = new RunningCovariance();
            c.PushArray(List(row[2]), List(row[3]));
            double sxx = Program.Number(row[6]);
            double sxy = Program.Number(row[8]);
            Near(c.Slope(), sxy / sxx, 1e-12, "slope", 1.0);
            Near(c.Covariance(), sxy / (c.Count() - 1), 1e-12, "covariance", 1.0);
        }

        foreach (string[] row in Rows("ewm"))
        {
            var e = new ExponentialMoments(Program.Number(row[2]));
            e.PushArray(List(row[3]));
            Near(e.Mean(), Program.Number(row[4]), 1e-13, "ewm mean", 1.0);
        }

        var empty = new RunningMoments();
        Program.Assert<StatsException>(() => empty.Push(double.NaN));
        Program.Assert<StatsException>(() => empty.Mean());
        Program.Assert<StatsException>(() => _ = new ExponentialMoments(0.0));
        var single = new RunningMomentsF32();
        single.Push(2.0f);
        single.Push(4.0f);
        Program.Require(Math.Abs(single.Mean() - 3.0f) < 1e-6f, "f32 mean");
        Console.WriteLine("tests/data/streaming.tsv: streaming rows checked");
    }
}
