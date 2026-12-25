#nullable enable
using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Linq;
using RiceMath.DescriptiveStats;

namespace RiceMath.DescriptiveStats.Tests;

/// <summary>Replay of tests/fixtures/ecdf_tests.tsv and censored.tsv with the tolerances of the Rust tests.</summary>
internal static class SampleReplay
{
    private static List<string[]> Lines(string file, string kind) =>
        File.ReadLines("tests/fixtures/" + file).Where(l => l.Length > 0 && l[0] != '#')
            .Select(l => l.Split('\t')).Where(f => f[0] == kind).ToList();

    private static double D(string s) => double.Parse(s, CultureInfo.InvariantCulture);

    private static double Frac(string s)
    {
        string[] p = s.Split('/');
        return p.Length == 2 ? D(p[0]) / D(p[1]) : D(s);
    }

    private static void Close(double got, double want, double tol, string what) =>
        Program.Require(Math.Abs(got - want) <= tol * (1.0 + Math.Abs(want)), $"{what}: {got} vs {want}");

    private static (double[] Values, byte[] Flags) Data(string text)
    {
        var parts = text.Split(',').Select(t => t.Split(':')).ToArray();
        return (parts.Select(p => D(p[0])).ToArray(), parts.Select(p => (byte)(p[1] == "1" ? 1 : 0)).ToArray());
    }

    private static int Side(string name) => name.StartsWith("left", StringComparison.Ordinal) ? 1 : 0;

    private static readonly double[] Pooled = [1.0, 2.0, 3.5, 4.0, 5.0, 0.2, 6.0];
    private static readonly nuint[] Sizes = [3, 4];

    internal static void Run()
    {
        int count = 0;
        foreach (string[] r in Lines("ecdf_tests.tsv", "ks_volume"))
        {
            int n = int.Parse(r[1], CultureInfo.InvariantCulture);
            var scratch = new double[(int)Stats.KsOneSampleWorkLen((nuint)n)];
            Close(1.0 - Stats.KolmogorovExactSf((nuint)n, Frac(r[2]), scratch), D(r[3]), 1e-12, "ks_volume");
            count++;
        }

        foreach (string[] r in Lines("ecdf_tests.tsv", "ad_sf"))
        {
            nuint copies = nuint.Parse(r[1], CultureInfo.InvariantCulture);
            Close(Stats.AndersonDarlingSf(D(r[2]), copies), D(r[3]), 1e-8, "ad_sf");
            Close(Stats.AndersonDarlingSfAt(D(r[2]), copies, 0.5), D(r[3]), 1e-8, "ad_sf_at");
            count++;
        }

        foreach (string[] r in Lines("censored.tsv", "iv"))
        {
            string[] co = r[2].Split('|');
            var i = Stats.KaplanMeierInterval(D(r[3]), D(r[4]), Side(co[0]), D(co[1]));
            Close(r[5] == "low" ? i.Lower : i.Upper, D(r[6]), 1e-12, "iv");
            count++;
        }

        var km = Lines("censored.tsv", "km");
        foreach (var g in km.GroupBy(r => r[1]))
        {
            string[] first = g.First();
            var (v, f) = Data(first[3]);
            double Want(string name) => D(g.First(r => r[5] == name)[6]);
            var order = new nuint[v.Length];
            var ov = new double[v.Length];
            var oc = new double[v.Length];
            var ovar = new double[v.Length];
            var s = Stats.KaplanMeier(v, f, Side(first[2]), order, ov, oc, ovar);
            for (int k = 0; k < (int)s.Steps; k++)
            {
                Close(ov[k], Want($"value[{k}]"), 1e-13, "km value");
                Close(oc[k], Want($"cdf[{k}]"), 1e-13, "km cdf");
                Close(ovar[k], Want($"var[{k}]"), 1e-13, "km var");
            }

            Close(s.BelowFirst, Want("below"), 1e-13, "km below");
            var m = Stats.KaplanMeierMean(v, f, Side(first[2]), order);
            Close(m.Mean, Want("mean"), 1e-13, "km mean");
            Close(m.Variance, Want("mean_var"), 1e-13, "km mean_var");
            count++;
        }

        foreach (string[] r in Lines("censored.tsv", "lr").Where(r => r[5] == "score"))
        {
            var (x, xd) = Data(r[3]);
            var (y, yd) = Data(r[4]);
            double Want(string name) => D(Lines("censored.tsv", "lr").First(q => q[1] == r[1] && q[2] == r[2] && q[5] == name)[6]);
            var o = new nuint[x.Length + y.Length];
            var t = Stats.LogrankTest(x, xd, y, yd, Side(r[2]), r[2].EndsWith("gehan", StringComparison.Ordinal) ? 1 : 0, 0, o);
            Close(t.Score, Want("score"), 1e-13, "lr score");
            Close(t.Variance, Want("variance"), 1e-13, "lr variance");
            Close(t.Statistic, Want("statistic"), 1e-13, "lr statistic");
            Close(t.PValue, Want("p_two"), 1e-12, "lr p");
            var bad = (byte[])xd.Clone();
            bad[0] = 2;
            var e = Program.Assert<StatsException>(() => Stats.LogrankTest(x, bad, y, yd, 0, 0, 0, o));
            Program.Require(e.Field == "x_detected", "lr invalid flag names its argument");
            count++;
        }

        foreach (string[] r in Lines("censored.tsv", "gk").Where(r => r[5] == "score"))
        {
            var (x, xd) = Data(r[3]);
            var (y, yd) = Data(r[4]);
            string[] c = r[2].Split('|');
            double Want(string name) => D(Lines("censored.tsv", "gk").First(q => q[1] == r[1] && q[5] == name)[6]);
            var t = Stats.GeneralizedKendall(x, xd, Side(c[0]), y, yd, Side(c[1]), 0);
            Close(t.Score, Want("score"), 1e-13, "gk score");
            Close(t.Variance, Want("variance"), 1e-13, "gk variance");
            Close(t.Tau, Want("tau"), 1e-13, "gk tau");
            Close(t.PValue, Want("p_two"), 1e-12, "gk p");
            count++;
        }

        double[] a = [1.0, 2.0, 2.5];
        double[] b = [3.0, 4.0, 0.5, 2.2];
        var sc = new double[16];
        var ks = Stats.KsTwoSample(a, b, 1, sc);
        Program.Require(ks.PValue > 0 && ks.PValue <= 1, "ks_two_sample p-value");
        Program.Require(Stats.KuiperTwoSample(a, b, sc).Statistic > 0, "kuiper_two_sample");
        double[] cdf = [0.1, 0.4, 0.8, 0.95];
        Program.Require(Stats.AndersonDarlingOneSample(cdf).PValue > 0, "ad one sample");
        double[] cdf2 = [0.1, 0.4, 0.8, 0.95];
        Program.Require(Stats.KuiperOneSample(cdf2).Statistic > 0, "kuiper one sample");
        double[] cdf3 = [0.1, 0.4, 0.8, 0.95];
        Program.Require(Stats.KsOneSample(cdf3, 1, sc).Statistic > 0, "ks one sample");
        var ad = Stats.AndersonDarlingKSample(Pooled, Sizes, new double[14]);
        Program.Require(ad.Variance > 0, "ad k sample");
        Program.Require(Stats.KolmogorovSf(1.0) > 0 && Stats.KuiperSf(1.0) > 0, "limit laws");
        double[] stepV = [1.0, 2.0];
        double[] stepC = [0.2, 0.5];
        Program.Require(Stats.KaplanMeierAt(1.5, stepV, stepC, 0.0) == 0.2, "km at");
        Program.Require(Stats.KaplanMeierQuantile(0.3, stepV, stepC, 0.0) > 0, "km quantile");

        // One invalid input per kind: the method code and a null-free bad value.
        Program.Assert<StatsException>(() => Stats.KolmogorovSf(-1.0));
        Program.Assert<StatsException>(() => Stats.KsTwoSample(a, b, 9, sc));
        Program.Assert<StatsException>(() => Stats.KaplanMeierInterval(0.4, 0.02, 7, 0.5));
        Console.WriteLine($"Sample tests and limits: {count} reference groups ok");
    }
}
