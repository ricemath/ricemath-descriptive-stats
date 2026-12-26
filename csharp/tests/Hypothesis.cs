#nullable enable
using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Linq;
using RiceMath.DescriptiveStats;

namespace RiceMath.DescriptiveStats.Tests;

internal static class Hypothesis
{
    private static IEnumerable<string[]> Lines(string path) =>
        File.ReadLines(path).Where(l => l.Length > 0 && l[0] != '#').Select(l => l.Split('\t'));

    private static double[] List(string text) =>
        text.Split(',').Select(v => double.Parse(v, CultureInfo.InvariantCulture)).ToArray();

    private static double Num(string text) =>
        text == "-" ? 0.0 : double.Parse(text, CultureInfo.InvariantCulture);

    private static void Near(string what, double got, double want, double tol, double? scale = null)
    {
        double limit = tol * (scale ?? Math.Abs(want));
        Program.Require(Math.Abs(got - want) <= limit, $"{what}: got {got:R}, want {want:R}");
    }

    private static (double[] Flat, nuint[] Sizes) Flatten(string groups)
    {
        double[][] g = groups.Split(';').Select(List).ToArray();
        return (g.SelectMany(a => a).ToArray(), g.Select(a => (nuint)a.Length).ToArray());
    }

    private static (double Mean, double Sd, nuint N) Summary(string text)
    {
        string[] p = text.Split(',');
        return (double.Parse(p[0], CultureInfo.InvariantCulture), double.Parse(p[1], CultureInfo.InvariantCulture), nuint.Parse(p[2], CultureInfo.InvariantCulture));
    }

    private static readonly double[] OneValue = [1.0];
    private static readonly double[] TwoValues = [1.0, 2.0];
    private static readonly nuint[] OneGroup = [2];

    internal static void Run()
    {
        TTests();
        Anova();
        Variances();
        Invalid();
    }

    private static void TTests()
    {
        int rows = 0;
        foreach (string[] r in Lines("tests/data/t_tests.tsv"))
        {
            rows++;
            string kind = r[0];
            double mu0 = Num(r[3]);
            double conf = Num(r[5]);
            if (kind is "cohen_d" or "hedges_g")
            {
                double d = kind == "cohen_d" ? Stats.CohenD(List(r[1]), List(r[2])) : Stats.HedgesG(List(r[1]), List(r[2]));
                Near(kind, d, Num(r[6]), 1e-12);
                continue;
            }

            int variances = r[4] == "welch" || r[4] == "1" ? 1 : 0;
            TTestResult got;
            switch (kind)
            {
                case "t_test_one_sample":
                    got = Stats.TTestOneSample(List(r[1]), mu0, conf);
                    break;
                case "t_test_paired":
                    got = Stats.TTestPaired(List(r[1]), List(r[2]), conf);
                    break;
                case "t_test_two_sample":
                    got = Stats.TTestTwoSample(List(r[1]), List(r[2]), variances, conf);
                    break;
                case "t_test_one_sample_from_summary":
                    var s = Summary(r[1]);
                    got = Stats.TTestOneSampleFromSummary(s.Mean, s.Sd, s.N, mu0, conf);
                    break;
                default:
                    var a = Summary(r[1]);
                    var b = Summary(r[2]);
                    got = Stats.TTestTwoSampleFromSummary(a.Mean, a.Sd, a.N, b.Mean, b.Sd, b.N, variances, conf);
                    break;
            }

            double[] w = r.Skip(6).Select(Num).ToArray();
            double scale = Math.Abs(w[5]) + ((w[8] - w[7]) / 2);
            Near(kind + " statistic", got.Statistic, w[0], 1e-12, Math.Max(Math.Abs(w[0]), 1e-3));
            Near(kind + " df", got.Df, w[1], 1e-12);
            Near(kind + " p", got.PTwoSided, w[2], 1e-10);
            Near(kind + " p_less", got.PLess, w[3], 1e-10);
            Near(kind + " p_greater", got.PGreater, w[4], 1e-10);
            Near(kind + " estimate", got.Estimate, w[5], 1e-10, scale);
            Near(kind + " se", got.StandardError, w[6], 1e-10);
            Near(kind + " ci_low", got.CiLow, w[7], 1e-10, scale);
            Near(kind + " ci_high", got.CiHigh, w[8], 1e-10, scale);
        }

        Program.Require(rows >= 200, "t test rows " + rows);
    }

    private static void Anova()
    {
        foreach (string[] r in Lines("tests/fixtures/anova.tsv").Skip(1))
        {
            double[] w = r.Skip(2).Select(Num).ToArray();
            if (r[0] == "anova_one_way_from_summary")
            {
                string[] p = r[1].Split(';');
                nuint[] n = List(p[0]).Select(v => (nuint)v).ToArray();
                var got = Stats.AnovaOneWayFromSummary(n, List(p[1]), List(p[2]), (nuint)n.Length);
                Near("anova summary ss", got.SsBetween, w[0], 1e-11);
                Near("anova summary f", got.F, w[2], 1e-11);
                Near("anova summary p", got.PValue, w[3], 1e-9);
                continue;
            }

            var (flat, sizes) = Flatten(r[1]);
            if (r[0] == "kruskal_wallis")
            {
                var k = Stats.KruskalWallis(flat, sizes, (nuint)sizes.Length, new double[2 * flat.Length], new nuint[flat.Length]);
                Program.Require(k.H == 0.0 || Math.Abs(k.H - w[0]) <= 1e-11 * Math.Abs(w[0]), "kruskal h");
                Near("kruskal tie", k.TieCorrection, w[1], 1e-11);
                Program.Require(Math.Abs(k.PValue - w[2]) <= (1e-9 * Math.Abs(w[2])) + 1e-14, "kruskal p");
            }
            else
            {
                var a = Stats.AnovaOneWay(flat, sizes, (nuint)sizes.Length);
                Near("anova ss", a.SsBetween, w[0], 1e-11);
                Near("anova f", a.F, w[2], 1e-11);
                Near("anova p", a.PValue, w[3], 1e-9);
            }
        }
    }

    private static void Variances()
    {
        var centres = new Dictionary<string, (int, double)>
        {
            ["mean"] = (0, 0.0),
            ["median"] = (1, 0.0),
            ["trim:1/4"] = (2, 0.25),
            ["trim:1/10"] = (2, 0.1),
        };
        foreach (string[] r in Lines("tests/fixtures/variance_tests.tsv").Skip(1))
        {
            double[] w = r.Skip(3).Select(Num).ToArray();
            string[] g = r[2].Split(';');
            var (flat, sizes) = Flatten(r[2]);
            nuint count = (nuint)sizes.Length;
            if (r[0] == "ftest")
            {
                var f = Stats.FTestVariances(List(g[0]), List(g[1]));
                Near("ftest statistic", f.Statistic, w[0], 1e-11);
                Near("ftest p_less", f.PLess, w[3], 1e-9);
                Near("ftest p_greater", f.PGreater, w[4], 1e-9);
            }
            else if (r[0] == "bartlett")
            {
                var b = Stats.Bartlett(flat, sizes, count);
                Near("bartlett statistic", b.Statistic, w[0], 1e-11);
                Near("bartlett p", b.P, w[3], 1e-9);
            }
            else
            {
                var (centre, trim) = centres[r[1]];
                var l = Stats.Levene(flat, sizes, count, centre, trim, new double[flat.Length]);
                Near("levene statistic", l.Statistic, w[0], 1e-11);
                Near("levene p", l.P, w[3], 1e-9);
                if (centre == 1)
                {
                    Program.Require(Stats.BrownForsythe(flat, sizes, count, new double[flat.Length]) == l, "brown-forsythe equals median levene");
                }
            }
        }
    }

    private static void Invalid()
    {
        Program.Require(Throws(() => Stats.TTestOneSample(OneValue, 0.0, 0.95)), "t test of one value");
        Program.Require(Throws(() => Stats.AnovaOneWay(TwoValues, OneGroup, 1)), "anova of one group");
        Program.Require(Throws(() => Stats.Bartlett(TwoValues, OneGroup, 1)), "bartlett of one group");
    }

    private static bool Throws(Action call)
    {
        try
        {
            call();
        }
        catch (StatsException)
        {
            return true;
        }

        return false;
    }
}
