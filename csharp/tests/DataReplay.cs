#nullable enable
using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using RiceMath.DescriptiveStats;

namespace RiceMath.DescriptiveStats.Tests;

/// <summary>Replay of the reference files tests/data/*.tsv with the tolerances of the Rust tests.</summary>
internal static class DataReplay
{
    private static double[] List(string text) =>
        text.Split(',').Where(v => v.Length > 0 && v != "-").Select(Program.Number).ToArray();

    private static IEnumerable<string[]> Lines(string file, string name) =>
        File.ReadLines("tests/data/" + file).Where(l => l.Length > 0 && l[0] != '#')
            .Select(l => l.Split('\t')).Where(f => f[0] == name);

    private static string Pascal(string name) =>
        string.Concat(name.Split('_').Select(s => char.ToUpperInvariant(s[0]) + s[1..]));

    private static void Close(double[] got, double[] want, double rel, string what)
    {
        Program.Require(got.Length == want.Length, what + ": length");
        for (int i = 0; i < Math.Min(got.Length, want.Length); i++)
        {
            Program.Require(Math.Abs(got[i] - want[i]) <= rel * Math.Max(Math.Abs(want[i]), 1.0), $"{what}: {got[i]} vs {want[i]}");
        }
    }

    private static int Regression()
    {
        int count = 0;
        foreach (string[] f in File.ReadLines("tests/data/regression.tsv").Where(l => l.Length > 0 && l[0] != '#').Select(l => l.Split('\t')))
        {
            double[] x = List(f[1]);
            double[] y = List(f[2]);
            object? result;
            try
            {
                result = f[0] switch
                {
                    "linear_fit" => Stats.LinearFit(x, y),
                    "linear_fit_origin" => Stats.LinearFitOrigin(x, y),
                    "linear_fit_weighted" => Stats.LinearFitWeighted(x, y, List(f[3])),
                    "linear_band" => Stats.LinearBand(x, y, List(f[3])[0], List(f[3])[1]),
                    _ => null,
                };
            }
            catch (StatsException e)
            {
                string expected = e.Kind == StatsErrorKind.InvalidInput ? "InvalidInput:" + e.Field : "NoValue";
                Program.Require(f[4] == expected, "regression error " + f[0] + " " + e.Message);
                count++;
                continue;
            }

            if (result == null)
            {
                continue;
            }

            Program.Require(f[4] == "-", "regression expected error " + f[0]);
            foreach (string item in f[5].Split(';'))
            {
                string[] q = item.Split(':');
                double actual = Convert.ToDouble(result.GetType().GetProperty(Pascal(q[0]))!.GetValue(result), System.Globalization.CultureInfo.InvariantCulture);
                double bound = Program.Number(q[3]) * Math.ScaleB(1.0, -52) * Program.Number(q[2]);
                Program.Require(Math.Abs(actual - Program.Number(q[1])) <= bound, f[0] + " " + q[0] + " got " + actual);
            }

            count++;
        }

        return count;
    }

    private static Dictionary<string, string> Aux(string text) =>
        text.Split(';').Where(kv => kv.Contains('=')).Select(kv => kv.Split('=', 2)).ToDictionary(p => p[0], p => p[1]);

    private static int Histograms()
    {
        int count = 0;
        const double Rel = 1e-12;
        foreach (string[] f in File.ReadLines("tests/data/histogram.tsv").Where(l => l.Length > 0 && l[0] != '#').Select(l => l.Split('\t')))
        {
            double[] data = List(f[1]);
            var aux = Aux(f[2]);
            double[] want = List(f[3]);
            double[] edges = aux.TryGetValue("edges", out var e) ? List(e) : [];
            int bins = aux.TryGetValue("bins", out var b) ? int.Parse(b, System.Globalization.CultureInfo.InvariantCulture) : edges.Length - 1;
            double One(string key) => List(aux[key])[0];
            var counts = new nuint[Math.Max(bins, 0)];
            var density = new double[counts.Length];
            switch (f[0])
            {
                case "histogram_counts":
                    nuint inside = Stats.HistogramCounts(data, edges, counts);
                    Program.Require(counts.Select(c => (double)c).Append(inside).SequenceEqual(want), "histogram_counts");
                    break;
                case "histogram_density":
                    Stats.HistogramDensity(data, edges, counts, density);
                    Close(density, want, Rel, f[0]);
                    break;
                case "histogram_equal_counts":
                    nuint inEq = Stats.HistogramEqualCounts(data, One("lo"), One("hi"), (nuint)bins, counts);
                    Program.Require(counts.Select(c => (double)c).Append(inEq).SequenceEqual(want), "histogram_equal_counts");
                    break;
                case "histogram_equal_density":
                    Stats.HistogramEqualDensity(data, One("lo"), One("hi"), (nuint)bins, counts, density);
                    Close(density, want, Rel, f[0]);
                    break;
                case "histogram_weighted":
                    var sums = new double[counts.Length];
                    double total = Stats.HistogramWeighted(data, List(aux["weights"]), edges, sums);
                    Close(sums.Append(total).ToArray(), want, Rel, f[0]);
                    break;
                case "histogram_weighted_density":
                    Stats.HistogramWeightedDensity(data, List(aux["weights"]), edges, density);
                    Close(density, want, Rel, f[0]);
                    break;
                case "bin_width_sturges":
                    Close([Stats.BinWidthSturges(data)], want, Rel, f[0]);
                    break;
                case "bin_width_scott":
                    Close([Stats.BinWidthScott(data)], want, Rel, f[0]);
                    break;
                case "bin_width_freedman_diaconis":
                    Close([Stats.BinWidthFreedmanDiaconis(data)], want, Rel, f[0]);
                    break;
                case "bandwidth_scott":
                    Close([Stats.BandwidthScott(data)], want, Rel, f[0]);
                    break;
                case "bandwidth_silverman":
                    Close([Stats.BandwidthSilverman(data)], want, Rel, f[0]);
                    break;
                case "kde_gaussian":
                    Close([Stats.KdeGaussian(data, One("bandwidth"), One("at"))], want, Rel, f[0]);
                    break;
                case "kde_gaussian_cdf":
                    Close([Stats.KdeGaussianCdf(data, One("bandwidth"), One("at"))], want, Rel, f[0]);
                    break;
                default:
                    continue;
            }

            count++;
        }

        return count;
    }

    private static int Autocorrelation()
    {
        int count = 0;
        foreach (string[] f in File.ReadLines("tests/data/autocorr.tsv").Where(l => l.Length > 0 && l[0] != '#').Select(l => l.Split('\t')))
        {
            double[] data = List(f[1]);
            int lag = int.Parse(f[2]["max_lag=".Length..], System.Globalization.CultureInfo.InvariantCulture);
            double[] want = List(f[3]);
            var got = new double[lag + 1];
            var single = new float[lag + 1];
            float[] fdata = data.Select(v => (float)v).ToArray();
            switch (f[0])
            {
                case "autocovariance_biased":
                    Stats.AutocovarianceBiased(data, (nuint)lag, got);
                    Stats.AutocovarianceBiased(fdata, (nuint)lag, single);
                    break;
                case "autocovariance_unbiased":
                    Stats.AutocovarianceUnbiased(data, (nuint)lag, got);
                    Stats.AutocovarianceUnbiased(fdata, (nuint)lag, single);
                    break;
                case "autocorrelation_biased":
                    Stats.AutocorrelationBiased(data, (nuint)lag, got);
                    Stats.AutocorrelationBiased(fdata, (nuint)lag, single);
                    break;
                case "autocorrelation_unbiased":
                    Stats.AutocorrelationUnbiased(data, (nuint)lag, got);
                    Stats.AutocorrelationUnbiased(fdata, (nuint)lag, single);
                    break;
                case "ljung_box":
                    got = [Stats.LjungBox(data, (nuint)lag)];
                    single = [Stats.LjungBox(fdata, (nuint)lag)];
                    break;
                default:
                    continue;
            }

            Close(got, want, 1e-12, f[0]);
            Close(single.Select(v => (double)v).ToArray(), want, 2e-6, f[0] + " f32");
            count++;
        }

        return count;
    }

    private static void Invalid()
    {
        var e = Program.Assert<StatsException>(() => Stats.LinearFit(new double[] { 1 }, new double[] { 1, 2 }));
        Program.Require(e.Kind == StatsErrorKind.InvalidInput && e.Reason.Length > 0, "linear_fit length mismatch");
        var h = Program.Assert<StatsException>(() => Stats.HistogramCounts(Array.Empty<double>(), new double[] { 0, 1 }, new nuint[1]));
        Program.Require(h.Field == "data", "histogram_counts empty data");
        var a = Program.Assert<StatsException>(() => Stats.AutocorrelationBiased(new double[] { double.NaN, 1 }, 1, new double[2]));
        Program.Require(a.Field == "data", "autocorrelation NaN data");
        var b = Program.Assert<StatsException>(() => Stats.BinWidthSturges(Array.Empty<double>()));
        Program.Require(b.Field == "data", "bin_width_sturges empty data");
    }

    internal static void Run()
    {
        int regression = Regression();
        int histogram = Histograms();
        int autocorr = Autocorrelation();
        Invalid();
#if !PACKAGE_TESTS
        StreamingReplay.Run();
#endif
        Program.Require(regression > 20 && histogram > 100 && autocorr == 40, $"data rows {regression} {histogram} {autocorr}");
        Console.WriteLine($"tests/data: {regression} regression, {histogram} histogram, {autocorr} autocorrelation rows checked");
    }
}
