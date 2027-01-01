#nullable enable
using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Text.RegularExpressions;
using System.Threading.Tasks;
using RiceMath.DescriptiveStats;

namespace RiceMath.DescriptiveStats.Tests;

internal sealed class Context
{
    private readonly Queue<double[]> slices;
    private readonly List<double> options;
    private readonly bool single;

    internal Context(IEnumerable<double[]> slices, List<double> options, bool single, int size)
    {
        this.slices = new Queue<double[]>(slices);
        this.options = options;
        this.single = single;
        Size = size;
    }

    internal int Size { get; }

    internal bool Unused => slices.Count == 0 && options.Count == 0;

    internal double[] D() => (double[])slices.Dequeue().Clone();

    internal float[] F() => slices.Dequeue().Select(v => (float)v).ToArray();

    internal double Opt()
    {
        double v = options[0];
        options.RemoveAt(0);
        return single ? (float)v : v;
    }

    internal int Int(bool oneBased) => (int)Opt() - (oneBased ? 1 : 0);

    internal ulong[] Table() => Enumerable.Range(0, 4).Select(_ => (ulong)Opt()).ToArray();
}

internal static class Program
{
    private const string Header = "capi/include/ricemath_descriptive_stats.h";
    private static readonly Dictionary<string, double[]> Samples = new();
    private static int failures;

    internal static void Require(bool ok, string message)
    {
        if (!ok)
        {
            failures++;
            Console.Error.WriteLine("FAIL: " + message);
        }
    }

    internal static double Number(string text) => text.ToLowerInvariant() switch
    {
        "nan" => double.NaN,
        "inf" or "+inf" => double.PositiveInfinity,
        "-inf" => double.NegativeInfinity,
        _ => double.Parse(text, CultureInfo.InvariantCulture),
    };

    private static IEnumerable<string[]> Rows(string path) =>
        File.ReadLines(path).Where(l => l.Length > 0 && l[0] != '#').Skip(1).Select(l => l.Split('\t'));

    private static void LoadSamples()
    {
        var lists = new Dictionary<string, List<double>>();
        foreach (string[] row in Rows("tests/fixtures/samples.tsv"))
        {
            if (!lists.TryGetValue(row[0], out var list))
            {
                lists[row[0]] = list = [];
            }

            list.Add(Number(row[2]));
        }

        foreach (var (name, list) in lists)
        {
            Samples[name] = [.. list];
        }

        Samples["empty"] = [];
    }

    private static readonly string[] StreamingClasses = ["running_moments", "running_weighted", "running_covariance", "exponential_moments", "running_histogram", "running_sketch"];

    private static bool? StreamingMethod(string name)
    {
        foreach (string prefix in StreamingClasses)
        {
            if (!name.StartsWith(prefix + "_", StringComparison.Ordinal))
            {
                continue;
            }

            bool single = name.EndsWith("_f32", StringComparison.Ordinal);
            string member = name[(prefix.Length + 1)..^(single ? 4 : 0)];
            string cls = string.Concat(prefix.Split('_').Select(w => char.ToUpperInvariant(w[0]) + w[1..])).Replace("RunningSketch", "QuantileSketch", StringComparison.Ordinal) + (single ? "F32" : string.Empty);
            Type? type = typeof(Stats).Assembly.GetType("RiceMath.DescriptiveStats." + cls);
            if (type == null)
            {
                return false;
            }

            string method = string.Concat(member.Split('_').Select(w => char.ToUpperInvariant(w[0]) + w[1..]));
            return member == "init" ? type.GetConstructors().Length > 0 : type.GetMethod(method) != null;
        }

        return null;
    }

    private static bool BoundMethod(string name, HashSet<string> methods, Dictionary<string, string> helpers)
    {
        if (StreamingMethod(name) is { } streaming)
        {
            return streaming;
        }

        string? method = helpers.GetValueOrDefault(name);
        if (method == null)
        {
            int at = Array.IndexOf(Replay.Names, name);
            // Count tests and adjustments are bound in Counts.g.cs, outside the replay table.
            method = at >= 0 ? Replay.Methods[at] : string.Concat(name.Replace("_f32", string.Empty).Split('_').Select(w => char.ToUpperInvariant(w[0]) + w[1..]));
        }

        return methods.Contains(method);
    }

    private static bool DeferredNumberForm(string name, HashSet<string> declared, HashSet<string> bound)
    {
        // The number forms of this language come with their own task.
        foreach (string suffix in new[] { "_f32", "_ratio", "_i64" })
        {
            if (name.EndsWith(suffix, StringComparison.Ordinal))
            {
                string plain = name[..^suffix.Length];
                return declared.Contains(plain) && bound.Contains(plain) && !bound.Contains(name);
            }
        }

        return false;
    }

    private static void NumberFormCoverage()
    {
        var declared = new HashSet<string> { "mean", "mean_f32", "mean_ratio", "mean_i64", "missing_ratio" };
        var bound = new HashSet<string> { "mean", "mean_f32" };
        Require(DeferredNumberForm("mean_ratio", declared, bound), "defer ratio with a bound plain function");
        Require(DeferredNumberForm("mean_i64", declared, bound), "defer integer with a bound plain function");
        Require(!DeferredNumberForm("mean_f32", declared, bound), "existing f32 bindings retain coverage");
        Require(DeferredNumberForm("mean_f32", declared, new HashSet<string> { "mean" }), "defer absent f32 with a bound plain function");
        Require(!DeferredNumberForm("missing_ratio", declared, bound), "a form without its plain declaration stays an error");
        Require(!DeferredNumberForm("mean_ratio", declared, new HashSet<string>()), "a form without its plain binding stays an error");
        Require(!DeferredNumberForm("mean_ratio", new HashSet<string>(), bound), "a bound name alone cannot replace a C declaration");
        Require(!DeferredNumberForm("mean_batch", declared, bound), "other missing forms stay errors");
        Require(!DeferredNumberForm("mean", declared, bound), "plain functions retain coverage");
        Console.WriteLine("Number form coverage guards: ok");
    }

    private static void Coverage()
    {
        string text = File.ReadAllText(Header);
        string readme = File.ReadAllText("csharp/README.md");
        var declared = Regex.Matches(text, @"rm_stats_(\w+)\(").Select(m => m.Groups[1].Value).ToList();
        var helpers = new Dictionary<string, string>
        {
            ["version"] = "Version",
            ["error_kind"] = "ErrorKind",
            ["error_kind_name"] = "ErrorKindName",
            ["fit_work_len"] = "FitWorkLen",
            ["theil_sen_work_len"] = "TheilSenWorkLen",
            ["ks_one_sample_work_len"] = "KsOneSampleWorkLen",
        };
        var methods = typeof(Stats).GetMethods(BindingFlags.Public | BindingFlags.Static).Select(m => m.Name).ToHashSet();
        var bound = declared.Where(name => BoundMethod(name, methods, helpers)).ToHashSet();
        var declarations = declared.ToHashSet();
        foreach (string name in declared)
        {
            if (DeferredNumberForm(name, declarations, bound))
            {
                continue;
            }

            Require(bound.Contains(name), "no method for " + name);
            Require(readme.Contains("`rm_stats_" + name + "`", StringComparison.Ordinal), "README misses " + name);
        }

        Require(declared.Count == 340, "declaration count " + declared.Count);
        Require(Replay.Names.Length == 200, "replay entries " + Replay.Names.Length);
        Console.WriteLine($"Header coverage: {declared.Count} functions");
    }

    private static void ReplayFile(bool f32)
    {
        string file = f32 ? "values_f32.tsv" : "values.tsv";
        int count = 0;
        foreach (string[] row in Rows("tests/fixtures/" + file))
        {
            string[] variant = row[1].Split('/');
            var slices = variant[0] == "-"
                ? []
                : variant[0].Split('+').Select(n => Samples[n]).ToList();
            int size = slices.Sum(s => s.Length);
            var options = row.Skip(2).Take(5).Where(v => v != "-").Select(Number).ToList();
            var context = new Context(slices, options, f32, size);
            string at = file + ": " + string.Join(' ', row);
            string name = row[0] + (f32 ? "_f32" : string.Empty);
            try
            {
                var result = Replay.Run(name, context);
                Require(row[7] == "-", at + " expected an error");
                Require(context.Unused, at + " unused inputs");
                double actual = result(variant[1]);
                double oracle = Number(row[8]);
                double bound = Number(row[11]) * Math.ScaleB(1.0, f32 ? -23 : -52) * Number(row[10]);
                bool same = actual == oracle || (double.IsNaN(actual) && double.IsNaN(oracle));
                Require(same || Math.Abs(actual - oracle) <= bound, $"{at} got {actual} bound {bound}");
                if (row[12] != "-")
                {
                    double reference = Number(row[12]);
                    Require(actual == reference || (double.IsNaN(actual) && double.IsNaN(reference))
                        || Math.Abs(actual - reference) <= bound + Math.Abs(reference - oracle), at + " route X");
                }
            }
            catch (StatsException e)
            {
                string expected = e.Kind == StatsErrorKind.InvalidInput ? "InvalidInput:" + e.Field
                    : e.Kind == StatsErrorKind.NoValue ? "NoValue" : "other";
                Require(row[7] == expected, at + " got " + e.Message);
                Require(e.Reason.Length > 0, at + " reason");
            }

            count++;
        }

        Require(count > 3000, "replay rows " + count);
        Console.WriteLine($"{file}: {count} rows checked");
    }

    private static void Errors()
    {
        var e = Assert<StatsException>(() => Stats.Mean(new double[] { double.NaN }));
        Require(e.Kind == StatsErrorKind.InvalidInput && e.Field == "data" && e.Reason.Length > 0
            && e.Message.Contains(e.Reason, StringComparison.Ordinal) && e.Index is null, "input detail");
        var empty = Assert<StatsException>(() => Stats.Mean(ReadOnlySpan<double>.Empty));
        Require(empty.Field == "data", "empty input detail");
        var buffer = Assert<StatsException>(() => Stats.Rank(new double[] { 2, 1 }, 0, Array.Empty<nuint>(), new double[2]));
        Require(buffer.Field == "order", "buffer detail");
        Assert<ArgumentException>(() => Stats.FisherExact(new ulong[] { 1, 2 }, 0));
        double[] data = [3, 1, 2];
        Stats.SortValues(data);
        Require(data.SequenceEqual(new double[] { 1, 2, 3 }), "sort in place");
        var order = new nuint[3];
        var ranks = new double[3];
        Stats.Rank(new double[] { 3, 1, 2 }, 0, order, ranks);
        Require(ranks.SequenceEqual(new double[] { 3, 1, 2 }), "rank output");
        Require(Stats.Mean(new double[] { 1, 2, 3 }) == 2, "process continues after errors");
        Require(Stats.ErrorKind(1) == StatsErrorKind.InvalidInput && Stats.ErrorKindName(1).Length > 0
            && Stats.Version().Length > 0, "fixed helpers");
        double[] sample = [4, 1, 3, 2];
        var failure = Assert<StatsException>(() => Stats.Mean(Array.Empty<double>()));
        string shown = $"mean: {Stats.Mean(sample)}\nquantile: {Stats.Quantile(sample, 0.75, 6)}\n{failure.Kind}: {failure.Field}: {failure.Reason}";
        Require(File.ReadAllText("csharp/README.md").Replace("\r", string.Empty, StringComparison.Ordinal).Contains(shown, StringComparison.Ordinal), "README example output: " + shown);
        Console.WriteLine("Errors: ok");
    }

    internal static T Assert<T>(Action action)
        where T : Exception
    {
        try
        {
            action();
        }
        catch (T e)
        {
            return e;
        }

        throw new InvalidOperationException("no exception " + typeof(T).Name);
    }

    private static void Threads()
    {
        double[] data = Samples["ten"];
        double expected = Stats.Variance(data, 1);
        var jobs = Enumerable.Range(0, 4).Select(_ => Task.Factory.StartNew(
            () =>
            {
                for (int i = 0; i < 100; i++)
                {
                    Require(BitConverter.DoubleToInt64Bits(Stats.Variance(data, 1)) == BitConverter.DoubleToInt64Bits(expected), "thread result");
                    Assert<StatsException>(() => Stats.Mean(ReadOnlySpan<float>.Empty.ToArray()));
                }
            },
            TaskCreationOptions.LongRunning)).ToArray();
        Task.WaitAll(jobs);
        Console.WriteLine("Four threads: ok");
    }

    private static int Main()
    {
        try
        {
            LoadSamples();
            NumberFormCoverage();
            Coverage();
            ReplayFile(false);
            ReplayFile(true);
            Hypothesis.Run();
            DataReplay.Run();
            CountsReplay.Run();
            SampleReplay.Run();
            RatioReplay.Run();
            QuantileReplay.Run();
            Errors();
            Threads();
        }
        catch (Exception e)
        {
            Console.Error.WriteLine("FAIL: " + e);
            return 1;
        }

        Console.WriteLine(failures == 0 ? "C# binding contract: ok" : $"{failures} failures");
        return failures == 0 ? 0 : 1;
    }
}
