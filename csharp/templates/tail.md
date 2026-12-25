## Count tests and p-value adjustments

These methods take counts and p-values. The plain call comes first. `double` and `float` overloads exist for each; the `float` forms of the tests that return no value end in `F32`.

- `Stats.ChiSquareGof(observed, expected, estimatedParameters)`, `Stats.ChiSquareGofUniform(observed)`, `Stats.ChiSquareIndependence(table, rows, cols, yates)`: chi-square tests of counts. Result: `CategoricalTest` with `Statistic`, `Df`, `PValue` and `MinExpected`, all unitless.
- `Stats.GTestGof(observed, expected, estimatedParameters)`, `Stats.GTestIndependence(table, rows, cols)`: G tests, same result.
- `Stats.ExpectedCounts(table, rows, cols, output)`: expected counts, written to `output` (rows times cols values).
- `Stats.CramersV(table, rows, cols)`, `Stats.PhiCoefficient(a, b, c, d)`: association measures, unitless.
- `Stats.Mcnemar(b, c, exact)`: McNemar test of the discordant counts. Result: `TestResult`.
- `Stats.PAdjust(p, method, output)`: adjusted p-values. `method` is an `AdjustMethod`: `Bonferroni`, `Sidak`, `Holm`, `HolmSidak`, `Hochberg`, `BenjaminiHochberg`, `BenjaminiYekutieli`.
- `Stats.Reject(p, alpha, method, flags)`: writes 1 or 0 to `flags` and returns the number of rejected tests.

A table is a flat row-major `ulong` span with its row and column counts. Each method throws `StatsException` when the library rejects the call (for example a p-value above 1, or a table with one row).

```csharp
var t = Stats.ChiSquareGofUniform([10, 20, 30]);
Console.WriteLine($"{t.Statistic:0.####} {t.Df:0.####}");
var adjusted = new double[4];
Stats.PAdjust([0.01, 0.04, 0.03, 0.005], AdjustMethod.Holm, adjusted);
Console.WriteLine(string.Join(" ", adjusted.Select(a => a.ToString("0.####", CultureInfo.InvariantCulture))));
```

Output:

```text
10 2
0.03 0.06 0.06 0.02
```


## Release notes

Version 0.1.2 provides all 36 statistical operations in double and float precision,
with record structs for test and interval results and one exception type with the C error detail.

More about C# and .NET: https://github.com/ricemath/ricemath-descriptive-stats/tree/main/csharp

