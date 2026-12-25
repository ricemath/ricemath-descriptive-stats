#nullable enable
using System;
using System.Globalization;
using System.IO;
using System.Linq;
using RiceMath.DescriptiveStats;

namespace RiceMath.DescriptiveStats.Tests;

/// <summary>Replay of tests/fixtures/categorical.tsv and p_adjust_cases.tsv with the tolerances of the Rust tests.</summary>
internal static class CountsReplay
{
    private static double Num(string s) => double.Parse(s, CultureInfo.InvariantCulture);

    private static ulong[] Counts(string s) => s.Split(',').Select(v => ulong.Parse(v, CultureInfo.InvariantCulture)).ToArray();

    private static string[][] Rows(string file, string kind) =>
        File.ReadLines("tests/fixtures/" + file).Where(l => l.Length > 0 && l[0] != '#')
            .Select(l => l.Split('\t')).Where(f => f[0] == kind).ToArray();

    private static void Stat(double got, double want, string at) =>
        Program.Require(Math.Abs(got - want) <= (1e-12 * Math.Abs(want)) + 1e-300, at + " statistic " + got + " vs " + want);

    private static void PVal(double got, double want, string at) =>
        Program.Require(Math.Abs(got - want) <= (1e-10 * Math.Abs(want)) + 1e-300, at + " p " + got + " vs " + want);

    private static AdjustMethod Method(string name) => name switch
    {
        "bonferroni" => AdjustMethod.Bonferroni,
        "sidak" => AdjustMethod.Sidak,
        "holm" => AdjustMethod.Holm,
        "holm_sidak" or "holm-sidak" => AdjustMethod.HolmSidak,
        "hochberg" => AdjustMethod.Hochberg,
        "bh" => AdjustMethod.BenjaminiHochberg,
        "by" => AdjustMethod.BenjaminiYekutieli,
        _ => throw new InvalidOperationException("method " + name),
    };

    internal static void Run()
    {
        foreach (var r in Rows("categorical.tsv", "indep"))
        {
            var v = Counts(r[1]);
            var got = Stats.ChiSquareIndependence(v.AsSpan(2, v.Length - 3), (nuint)v[0], (nuint)v[1], v[^1] == 1);
            Stat(got.Statistic, Num(r[2]), r[1]);
            PVal(got.PValue, Num(r[4]), r[1]);
        }

        foreach (var r in Rows("categorical.tsv", "gindep"))
        {
            var v = Counts(r[1]);
            var got = Stats.GTestIndependence(v.AsSpan(2), (nuint)v[0], (nuint)v[1]);
            Stat(got.Statistic, Num(r[2]), r[1]);
            PVal(got.PValue, Num(r[4]), r[1]);
        }

        foreach (var r in Rows("categorical.tsv", "cramer"))
        {
            var v = Counts(r[1]);
            Stat(Stats.CramersV(v.AsSpan(2), (nuint)v[0], (nuint)v[1]), Num(r[2]), r[1]);
        }

        foreach (var r in Rows("categorical.tsv", "phi"))
        {
            var v = Counts(r[1]);
            Stat(Stats.PhiCoefficient(v[0], v[1], v[2], v[3]), Num(r[2]), r[1]);
        }

        foreach (var kind in new[] { "gof", "ggof" })
        {
            foreach (var r in Rows("categorical.tsv", kind))
            {
                var parts = r[1].Split(';');
                var expected = parts[2].Split(',').Select(Num).ToArray();
                var par = (nuint)ulong.Parse(parts[0], CultureInfo.InvariantCulture);
                var got = kind == "gof" ? Stats.ChiSquareGof(Counts(parts[1]), expected, par) : Stats.GTestGof(Counts(parts[1]), expected, par);
                Stat(got.Statistic, Num(r[2]), r[1]);
                PVal(got.PValue, Num(r[4]), r[1]);
            }
        }

        foreach (var r in Rows("categorical.tsv", "mcnemar"))
        {
            var v = Counts(r[1]);
            var got = Stats.Mcnemar(v[0], v[1], v[2] == 1);
            Stat(got.Statistic, Num(r[2]), r[1]);
            PVal(got.PValue, Num(r[4]), r[1]);
        }

        var lists = new System.Collections.Generic.List<double[]>();
        double[] hand = [0.01, 0.04, 0.03, 0.005];
        int checkedRows = 0;
        foreach (var line in File.ReadLines("tests/fixtures/p_adjust_cases.tsv"))
        {
            var f = line.Split('\t');
            if (f[0] == "P")
            {
                lists.Add(f[2].Split(' ', StringSplitOptions.RemoveEmptyEntries).Select(Num).ToArray());
            }
            else if (f[0] == "R" && int.Parse(f[1], CultureInfo.InvariantCulture) < 40)
            {
                var p = lists[int.Parse(f[1], CultureInfo.InvariantCulture)];
                double alpha = Num(f[3]);
                var want = f[4].Select(c => (byte)(c == '1' ? 1 : 0)).ToArray();
                var flags = new byte[p.Length];
                nuint count = Stats.Reject(p, alpha, Method(f[2]), flags);
                Program.Require(flags.SequenceEqual(want), "reject set " + f[2] + " " + f[3]);
                Program.Require(count == (nuint)want.Count(b => b == 1), "reject count");
                var adj = new double[p.Length];
                Stats.PAdjust(p, Method(f[2]), adj);
                Program.Require(adj.Select(a => (byte)(a <= alpha ? 1 : 0)).SequenceEqual(want), "adjusted set " + f[2]);
                checkedRows++;
            }
            else if (f[0] == "H")
            {
                var adj = new double[4];
                Stats.PAdjust(hand, Method(f[1]), adj);
                var want = f[2].Split(' ').Select(Num).ToArray();
                for (int i = 0; i < 4; i++)
                {
                    Program.Require(Math.Abs(adj[i] - want[i]) <= 1e-12, "hand " + f[1]);
                }
            }
        }

        Program.Require(checkedRows > 100, "rows " + checkedRows);

        // Single precision and one invalid input per kind; an error never crosses the call as a crash.
        Program.Require(Math.Abs(Stats.ChiSquareGofUniformF32([10, 20, 30]).Statistic - 10f) < 1e-4f, "f32 uniform");
        var single = new float[2];
        Stats.PAdjustF32(new float[] { 0.01f, 0.04f }, AdjustMethod.Bonferroni, single);
        Program.Require(Math.Abs(single[1] - 0.08f) < 1e-6f, "f32 p_adjust");
        Program.Assert<StatsException>(() => Stats.ChiSquareIndependence(new ulong[] { 5 }, 1, 1));
        Program.Assert<StatsException>(() => Stats.PAdjust(new double[] { 0.5, 1.5 }, AdjustMethod.Holm, new double[2]));
        Program.Assert<StatsException>(() => Stats.Reject(new double[] { 0.5 }, 2.0, AdjustMethod.Holm, new byte[1]));
        string shown = "10 2\n0.03 0.06 0.06 0.02";
        var page = File.ReadAllText("csharp/README.md").Replace("\r", string.Empty, StringComparison.Ordinal);
        var t = Stats.ChiSquareGofUniform([10, 20, 30]);
        var adjusted = new double[4];
        Stats.PAdjust([0.01, 0.04, 0.03, 0.005], AdjustMethod.Holm, adjusted);
        string text = FormattableString.Invariant($"{t.Statistic:0.####} {t.Df:0.####}") + "\n"
            + string.Join(" ", adjusted.Select(a => a.ToString("0.####", CultureInfo.InvariantCulture)));
        Program.Require(text == shown && page.Contains(shown, StringComparison.Ordinal), "README count example: " + text);
        Console.WriteLine($"counts: {checkedRows} adjustment rows checked");
    }
}
