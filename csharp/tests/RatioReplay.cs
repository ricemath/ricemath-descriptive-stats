#nullable enable
using System;
using System.Globalization;
using System.IO;
using System.Linq;
using RiceMath.DescriptiveStats;

namespace RiceMath.DescriptiveStats.Tests;

/// <summary>Replay of tests/data/ratio.tsv: the kind and the limits of the ratio of two means.</summary>
internal static class RatioReplay
{
    private static double D(string s) => double.Parse(s, CultureInfo.InvariantCulture);

    private static double[] List(string s) => s.Split(',').Select(D).ToArray();

    private static void Close(double? got, double want, double tol, double scale, string what) =>
        Program.Require(got.HasValue && Math.Abs(got.Value - want) <= tol * scale, $"ratio {what}: {got} vs {want}");

    private static int KindCode(string name) => name switch { "bounded" => 0, "outside" => 1, _ => 4 };

    internal static void Run()
    {
        int count = 0;
        foreach (string[] f in File.ReadLines("tests/data/ratio.tsv").Where(l => l.Length > 0 && l[0] != '#').Select(l => l.Split('\t')))
        {
            int variances = f[3] == "welch" ? 1 : 0;
            double confidence = D(f[4]);
            Ratio r;
            if (f[0] == "ratio_of_means_from_summary")
            {
                double[] a = List(f[1]);
                double[] b = List(f[2]);
                r = Stats.RatioOfMeansFromSummary(a[0], a[1], (nuint)a[2], b[0], b[1], (nuint)b[2], variances, confidence);
            }
            else if (f[0] == "ratio_of_means_paired")
            {
                r = Stats.RatioOfMeansPaired(List(f[1]), List(f[2]), confidence);
            }
            else
            {
                r = Stats.RatioOfMeans(List(f[1]), List(f[2]), variances, confidence);
            }

            Program.Require(r.Kind == KindCode(f[5]), $"ratio kind {r.Kind} vs {f[5]}");
            if (f[5] == "unlimited")
            {
                Program.Require(r.LowerLimit is null && r.UpperLimit is null && r.UpToLimit is null && r.FromLimit is null,
                    "ratio unlimited gives no number");
                count++;
                continue;
            }

            double lo = D(f[9]);
            double hi = D(f[10]);
            double scale = Math.Max(Math.Max(Math.Abs(lo), Math.Abs(hi)), Math.Abs(D(f[6])));
            if (f[5] == "bounded")
            {
                Close(r.LowerLimit, lo, 1e-9, scale, "lower");
                Close(r.UpperLimit, hi, 1e-9, scale, "upper");
                Program.Require(r.UpToLimit is null && r.FromLimit is null, "ratio bounded has no half-lines");
            }
            else
            {
                Close(r.UpToLimit, lo, 1e-9, scale, "up_to");
                Close(r.FromLimit, hi, 1e-9, scale, "from");
                Program.Require(r.LowerLimit is null && r.UpperLimit is null, "ratio outside has no interval");
            }

            count++;
        }

        Program.Require(count > 100, "ratio rows replayed");
        Console.WriteLine($"Ratio of means: {count} oracle rows ok");
    }
}
