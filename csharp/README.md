# C# and .NET descriptive statistics

**Languages:** [Rust](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/pages/under-construction.md#vb)

This library helps programs describe a set of numbers and compare two sets.
It finds typical values, spread, ranks, correlations and test probabilities.
The assembly is `RiceMath.DescriptiveStats`. The namespace is `RiceMath.DescriptiveStats`.
All calculations are in the static class `Stats`.

## Install

Use .NET 10 or later. Add the package. It has no other package dependency and no library to install:

```sh
dotnet add package RiceMath.DescriptiveStats
```

The package holds the C library for these platforms, in `runtimes/<rid>/native/`:
linux-x64, linux-arm64, osx-x64, osx-arm64 and win-x64.
The platform win-arm64 is not built, so the package has no library for it.
On win-arm64, build the native library yourself and name it with the environment variable below.

The assembly calls the native library `ricemath_descriptive_stats_capi`.
The loader looks for it in this order:

1. The file named by the environment variable `RICEMATH_DESCRIPTIVE_STATS_LIB`.
2. The library of the package, in `runtimes/<rid>/native/` or next to the assembly.
3. The system library search.

When none works, the error names the variable and the file name to expect:
`libricemath_descriptive_stats_capi.so` on Linux, `libricemath_descriptive_stats_capi.dylib` on macOS
and `ricemath_descriptive_stats_capi.dll` on Windows.

To build from the sources, build the native library and then the assembly:

```sh
cargo build --release -p ricemath-descriptive-stats-capi
dotnet build csharp/src/RiceMath.DescriptiveStats.csproj
export RICEMATH_DESCRIPTIVE_STATS_LIB="$PWD/target/release/libricemath_descriptive_stats_capi.so"
```

## Complete example

```csharp
using System;
using RiceMath.DescriptiveStats;

double[] data = { 4, 1, 3, 2 };
Console.WriteLine("mean: " + Stats.Mean(data));
Console.WriteLine("quantile: " + Stats.Quantile(data, 0.75, 6));
try
{
    Stats.Mean(Array.Empty<double>());
}
catch (StatsException error)
{
    Console.WriteLine(error.Kind + ": " + error.Field + ": " + error.Reason);
}
```

Output:

```text
mean: 2.5
quantile: 3.25
InvalidInput: data: has too few values
```

## Example in F#

```fsharp
open RiceMath.DescriptiveStats

let data = [| 4.0; 1.0; 3.0; 2.0 |]
printfn "mean: %g" (Stats.Mean(data))
```

Output: `mean: 2.5`

## Example in Visual Basic

```vb
Imports RiceMath.DescriptiveStats

Module Example
    Sub Main()
        Dim data As Double() = {4, 1, 3, 2}
        Console.WriteLine("mean: " & Stats.Mean(data))
    End Sub
End Module
```

Output: `mean: 2.5`

## Errors and memory

A failed calculation throws a `StatsException`. No method returns a status code.
Its `Kind` is the enum `StatsErrorKind`: `InvalidInput`, `NoValue`, `NullPointer`, `Panic` or `UnknownError`.
`Field` names the argument and `Reason` explains the failure.
`Expected`, `Found`, `Index`, `ExpectedValue` and `FoundValue` hold a value only when the library gives one; otherwise they are `null`.
The process keeps running after the exception, and a later call works as usual.
A table that does not hold four counts throws an `ArgumentException`.

Inputs are spans. A writable span (data that a call sorts, scratch, order and output buffers) is changed in place.
A `ReadOnlySpan` stays unchanged. Separate arrays can be used from different threads.
Synchronize access to arrays that a sorting or writing call shares.
Struct results are `readonly record struct` values: `TestResult(Statistic, PValue)` and `Interval(Lower, Upper)`;
the float forms are `TestResultF32` and `IntervalF32`.
The C library has no callback in its header, so no method takes a delegate.
Every function of the header has a method; no function is left out.

## Functions

The sections below give the inputs, units and results. `U` means the unit of your data.
Each method has a `float` overload with `float` spans and `float` scalar inputs.
The two Fisher methods that return a result for the float form are named `FisherExactF32` and `FisherConditionalOddsRatioF32`.
`SortValues` and `Rank` return `void` and update their spans.
Scratch lengths count elements, not bytes; initial contents do not matter.

Option inputs are zero-based integer codes:

- `kind`: 0 through 8 select quantile types 1 through 9.
- `bias`: 0 biased, 1 corrected.
- `alternative`: 0 two-sided, 1 less, 2 greater.
- Rank `method`: 0 average, 1 min, 2 max, 3 dense, 4 ordinal.
- Test `method`: 0 exact, 1 asymptotic.
- `zero`: 0 Wilcox, 1 Pratt, 2 split.
- `continuity`: 0 off, 1 on.

These codes replace the Rust enum names used in the input descriptions below.
NaN and infinity in data are rejected. Data counts must be below `2^24` for float
and `2^53` for double. See each method for its minimum length and scratch size.

Not in this language: from_number, number, from_f64, to_f64, abs, min, max, floor, mul_add, sqrt, exp, ln, ln_gamma, erfc, total_cmp, is_nan, is_finite, kaplan_meier, kaplan_meier_at, kaplan_meier_quantile, kaplan_meier_mean, kaplan_meier_interval, logrank_test, generalized_kendall

### PearsonTest

`TestResult PearsonTest(ReadOnlySpan<double> x, ReadOnlySpan<double> y, int alternative)`

**In plain words:** Check for evidence of a straight-line association between two measurements. Use this when you need a p-value as well as the strength of the relation.

**Inputs:**

- `x`, `y`: paired finite values, each in its own unit; equal lengths, at least three values each, under the common count limit.
- `alternative`: a unit-free choice, `TwoSided`, `Less` or `Greater`.

**Result:** A TestResult with a unit-free coefficient in [-1, 1] and p-value in [0, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.

**It fails when:** A common data rule is broken. Lengths differ, an input is constant, or the result is nonfinite.

**Method:** Compute Pearson correlation and a Student-t tail probability with n - 2 degrees of freedom.

### SpearmanTest

`TestResult SpearmanTest(ReadOnlySpan<double> x, ReadOnlySpan<double> y, int alternative, Span<double> scratch)`

**In plain words:** Check for evidence that two measurements tend to move in the same direction. Use this when you need a p-value for a rank-based relation.

**Inputs:**

- `x`, `y`: paired finite values, each in its own unit; equal lengths, at least three values each, under the common count limit.
- `alternative`: a unit-free choice, `TwoSided`, `Less` or `Greater`.
- `scratch`: writable work space, at least 3 * n elements; it holds copies in the input units and unit-free ranks or counts.

**Result:** A TestResult with a unit-free coefficient in [-1, 1] and p-value in [0, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.

**It fails when:** A common data rule is broken. Lengths differ, an input is constant, or the result is nonfinite. Scratch is too short or its size overflows.

**Method:** Compute Spearman correlation and an approximate Student-t tail probability with n - 2 degrees of freedom.

### Pearson

`double Pearson(ReadOnlySpan<double> x, ReadOnlySpan<double> y)`

**In plain words:** Measure how closely two measurements follow a straight-line relation. Use this for paired values such as temperature and length.

**Inputs:**

- `x`, `y`: paired finite values, each in its own unit; equal lengths, at least two values each, under the common count limit.

**Result:** A unit-free coefficient in [-1, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.

**It fails when:** A common data rule is broken. Lengths differ, an input is constant, or the result is nonfinite.

**Method:** Use corrected sums of distances from the two means.

### Spearman

`double Spearman(ReadOnlySpan<double> x, ReadOnlySpan<double> y, Span<double> scratch)`

**In plain words:** Measure whether larger values of one measurement tend to go with larger values of another. Use this when the relation can bend but keeps the same direction.

**Inputs:**

- `x`, `y`: paired finite values, each in its own unit; equal lengths, at least two values each, under the common count limit.
- `scratch`: writable work space, at least 3 * n elements; it holds copies in the input units and unit-free ranks or counts.

**Result:** A unit-free coefficient in [-1, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.

**It fails when:** A common data rule is broken. Lengths differ, an input is constant, or the result is nonfinite. Scratch is too short or its size overflows.

**Method:** Compute Pearson correlation of tie-averaged ranks.

### KendallTauB

`double KendallTauB(ReadOnlySpan<double> x, ReadOnlySpan<double> y)`

**In plain words:** Measure whether pairs agree about the ordering of two measurements. Use this when ties must be included in a rank comparison.

**Inputs:**

- `x`, `y`: paired finite values, each in its own unit; equal lengths, at least two values each, under the common count limit.

**Result:** A unit-free coefficient in [-1, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.

**It fails when:** A common data rule is broken. Lengths differ, an input is constant, or the result is nonfinite. The pair count n * (n - 1) / 2 is not below the common count limit.

**Method:** Compare every pair and adjust agreement counts for ties.

### KendallTauBMerge

`double KendallTauBMerge(ReadOnlySpan<double> x, ReadOnlySpan<double> y, Span<double> scratch)`

**In plain words:** Measure agreement in the ordering of two measurements for a larger sample. Use this when comparing every pair would take too long.

**Inputs:**

- `x`, `y`: paired finite values, each in its own unit; equal lengths, at least two values each, under the common count limit.
- `scratch`: writable work space, at least 3 * n elements; it holds copies in the input units and unit-free ranks or counts.

**Result:** A unit-free coefficient in [-1, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.

**It fails when:** A common data rule is broken. Lengths differ, an input is constant, or the result is nonfinite. The pair count n * (n - 1) / 2 is not below the common count limit. Scratch is too short or its size overflows.

**Method:** Sort paired values and count reversed pairs with merge sorting.

### FisherExact

`TestResult FisherExact(ReadOnlySpan<ulong> table, int alternative)`

**In plain words:** Check whether two categories are associated in a table of counts. Use this to compare event rates in two groups, including small groups.

**Inputs:**

- `table`: [[a, b], [c, d]], four nonnegative u64 counts; total strictly below 2^24 for f32 or 2^53 for f64, with no u64 overflow.
- `alternative`: a unit-free choice, `TwoSided`, `Less` or `Greater`.

**Result:** A TestResult with unit-free sample odds ratio and p-value in [0, 1]. A zero margin gives p = 1; the ratio is infinity when only its denominator is zero and NaN when both products are zero.

**It fails when:** The table total overflows or exceeds its permitted range.

**Method:** Sum fixed-margin table probabilities in the requested tail; the two-sided test includes probabilities at most the observed probability times (1 + 1e-7).

### FisherConditionalOddsRatio

`double FisherConditionalOddsRatio(ReadOnlySpan<ulong> table)`

**In plain words:** Estimate how much the odds differ between two groups while keeping the table totals fixed. Use this when you need the estimate that matches a conditional table analysis.

**Inputs:**

- `table`: [[a, b], [c, d]], four nonnegative u64 counts; total strictly below 2^24 for f32 or 2^53 for f64, with no u64 overflow.

**Result:** A unit-free odds ratio; endpoint tables give zero or infinity, and a zero margin gives NaN.

**It fails when:** The table total overflows or exceeds its permitted range.

**Method:** Search log odds until the conditional expected count equals the observed count.

### FisherOddsRatioInterval

`Interval FisherOddsRatioInterval(ReadOnlySpan<ulong> table, double confidence, int alternative)`

**In plain words:** Find bounds for the odds ratio between two groups. Use these bounds to show uncertainty in a table-based comparison.

**Inputs:**

- `table`: [[a, b], [c, d]], four nonnegative u64 counts; total strictly below 2^24 for f32 or 2^53 for f64, with no u64 overflow.
- `confidence`: unit-free confidence level; finite and strictly between 0 and 1.
- `alternative`: a unit-free choice, `TwoSided`, `Less` or `Greater`.

**Result:** Lower and upper unit-free bounds; Less starts at zero, Greater ends at infinity, and a zero margin gives (0, infinity).

**It fails when:** The table total overflows or exceeds its permitted range. Confidence is invalid.

**Method:** Invert inclusive fixed-margin probability tails by searching log odds.

### MannWhitney

`TestResult MannWhitney(ReadOnlySpan<double> x, ReadOnlySpan<double> y, int alternative, int method, int continuity, Span<double> scratch)`

**In plain words:** Check whether values in one independent group tend to be larger than values in another. Use this to compare two groups without assuming a bell-shaped distribution.

**Inputs:**

- `x`, `y`: nonempty finite independent samples in the same unit U, under the common count limit.
- `alternative`: a unit-free choice, `TwoSided`, `Less` or `Greater`.
- `method`: the unit-free choice `Exact` or `Asymptotic`.
- `continuity`: a unit-free boolean, `true` or `false`, for the half-step correction.
- `scratch`: writable work space for pooled values in U and unit-free counts; at least m + n elements, where m and n are the two sample lengths; Exact also needs floor(m * n / 2) + 1 elements.

**Result:** A `TestResult`: unit-free U statistic of the first sample and a p-value in [0, 1]. Inputs stay unchanged.

**It fails when:** A common data rule is broken. The pooled count is not exact, storage sizes overflow, or scratch is too short. Exact rejects pooled ties and a combination count C(m + n, m) above 2^(precision bits - 2), with 24 bits for f32 and 53 for f64. The approximation fails if rank variance is zero.

**Method:** Sum pooled ranks of x, then use exact outcome counts or a tie-adjusted normal approximation.

### Mean

`double Mean(ReadOnlySpan<double> data)`

**In plain words:** Find the average measurement. Use this to describe the overall level when all observations should count equally.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit.

**Result:** The arithmetic mean in U; data stay unchanged.

**It fails when:** A common data rule is broken. The calculated result is not finite.

**Method:** Sum with rounding compensation and correct the mean in a second pass.

### Variance

`double Variance(ReadOnlySpan<double> data, int bias)`

**In plain words:** Measure how widely your measurements vary around their average. Use the corrected choice to estimate spread in a larger population.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit. With `Corrected`, at least 2 values are required.
- `bias`: the unit-free choice `Biased` or `Corrected`.

**Result:** The variance in U squared; constant data give zero. Data stay unchanged.

**It fails when:** A common data rule is broken. The calculated result is not finite.

**Method:** Use corrected two-pass squared distances from the mean.

### Skewness

`double Skewness(ReadOnlySpan<double> data, int bias)`

**In plain words:** Check whether one side of your measurements stretches farther than the other. Use this to describe an uneven distribution.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit. With `Corrected`, at least 3 values are required.
- `bias`: the unit-free choice `Biased` or `Corrected`.

**Result:** Unit-free skewness; positive values indicate a longer upper side. Data stay unchanged.

**It fails when:** A common data rule is broken. The calculated result is not finite. Zero spread prevents this result.

**Method:** Use scaled third and second moments, with the selected bias adjustment.

### Kurtosis

`double Kurtosis(ReadOnlySpan<double> data, int bias)`

**In plain words:** Measure how strongly the tails of your measurements differ from a bell-shaped distribution. Use this to describe the influence of unusually distant values.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit. With `Corrected`, at least 4 values are required.
- `bias`: the unit-free choice `Biased` or `Corrected`.

**Result:** Unit-free excess kurtosis; a normal distribution has reference value zero. Data stay unchanged.

**It fails when:** A common data rule is broken. The calculated result is not finite. Zero spread prevents this result.

**Method:** Use scaled fourth and second moments, with the selected bias adjustment.

### WeightedMean

`double WeightedMean(ReadOnlySpan<double> data, ReadOnlySpan<double> weights)`

**In plain words:** Find an average when observations have different weights. Use this when some measurements must contribute more than others.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit.
- `weights`: unit-free contributions, one per data value; finite and nonnegative, with a positive finite sum.

**Result:** The weighted mean in U. Data stay unchanged.

**It fails when:** A common data rule is broken. The calculated result is not finite. A weight rule is broken.

**Method:** Use compensated weighted sums and a second correction pass.

### WeightedVariance

`double WeightedVariance(ReadOnlySpan<double> data, ReadOnlySpan<double> weights)`

**In plain words:** Measure spread when observations have different weights. Use this to describe the supplied weighted data without a sample correction.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit.
- `weights`: unit-free contributions, one per data value; finite and nonnegative, with a positive finite sum.

**Result:** The weighted variance in U squared. Data stay unchanged.

**It fails when:** A common data rule is broken. The calculated result is not finite. A weight rule is broken.

**Method:** Divide the weighted squared distances from the weighted mean by the total weight.

### WeightedVarianceFrequency

`double WeightedVarianceFrequency(ReadOnlySpan<double> data, ReadOnlySpan<double> weights)`

**In plain words:** Estimate spread when weights describe how often observations occur. Use this for data collected as values and counts.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit.
- `weights`: unit-free contributions, one per data value; finite and nonnegative, with a positive finite sum. Real, noninteger weights are also accepted.

**Result:** The weighted variance in U squared. Data stay unchanged.

**It fails when:** A common data rule is broken. The calculated result is not finite. A weight rule is broken. The total weight is at most one.

**Method:** Divide weighted squared distances by the total weight minus one.

### WeightedVarianceReliability

`double WeightedVarianceReliability(ReadOnlySpan<double> data, ReadOnlySpan<double> weights)`

**In plain words:** Estimate spread when weights describe the relative reliability of measurements. Use this when more reliable measurements have more influence.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit.
- `weights`: unit-free contributions, one per data value; finite and nonnegative, with a positive finite sum.

**Result:** The weighted variance in U squared. Data stay unchanged.

**It fails when:** A common data rule is broken. The calculated result is not finite. A weight rule is broken. The corrected denominator is nonpositive or nonfinite, including when only one weight is nonzero.

**Method:** Adjust the weighted variance denominator using the sum of squared weights.

### SortValues

`void SortValues(Span<double> data)`

**In plain words:** Put measurements in order from smallest to largest. Use this before you inspect a list or call a function that needs sorted values.

**Inputs:**

- `data`: values in U; zero or more finite values, subject to the common count limit.

**Result:** No value; it sorts `data` in place, with negative zero before positive zero.

**It fails when:** A common data rule is broken.

**Method:** Check the input, then sort by the total order of floating-point values.

### Median

`double Median(Span<double> data)`

**In plain words:** Find a typical middle value. Use this when a few very large or small measurements could distort an average.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit.

**Result:** The median in U; it sorts `data` in place.

**It fails when:** A common data rule is broken.

**Method:** Sort the data and select the middle value or the midpoint of the two middle values.

### Rank

`void Rank(ReadOnlySpan<double> data, int method, Span<nuint> order, Span<double> output)`

**In plain words:** Find where each measurement stands in a sorted list. Choose how equal values share their positions.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit.
- `method`: unit-free `TieMethod::Average`, `Min`, `Max`, `Dense` or `Ordinal`.
- `order`: writable index storage, at least n elements; no unit.
- `out`: writable rank storage, at least n elements; no unit.

**Result:** No return value; `out[..n]` holds unit-free ranks starting at 1, and `order[..n]` holds sorted input positions. Data stay unchanged. Average shares the mean rank; Min and Max share the end ranks; Dense uses consecutive group ranks; Ordinal breaks ties by input position.

**It fails when:** A common data rule is broken. Either output buffer is too short.

**Method:** Sort input positions and assign ranks to each group of equal values.

### TrimmedMean

`double TrimmedMean(Span<double> data, double proportion)`

**In plain words:** Find an average after removing the smallest and largest observations. Use this to reduce the effect of extreme values.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit.
- `proportion`: unit-free fraction to cut from each end; finite, at least 0 and below 0.5.

**Result:** A mean in U; it sorts `data` in place.

**It fails when:** A common data rule is broken. The calculated result is not finite. The cut proportion is invalid.

**Method:** Sort and remove the chosen count at each end before averaging.

### WinsorizedMean

`double WinsorizedMean(Span<double> data, double proportion)`

**In plain words:** Find an average after limiting the effect of the smallest and largest observations. Use this when you want to keep the observation count.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit.
- `proportion`: unit-free fraction to cut from each end; finite, at least 0 and below 0.5.

**Result:** A mean in U; it sorts `data` in place.

**It fails when:** A common data rule is broken. The calculated result is not finite. The cut proportion is invalid.

**Method:** Sort and replace each tail value by the nearest retained value before averaging.

### HodgesLehmann

`double HodgesLehmann(ReadOnlySpan<double> data, Span<double> scratch)`

**In plain words:** Find a typical value from the centres of pairs of observations. Use this as an alternative to the mean when extremes are a concern.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit.
- `scratch`: writable storage in U; at least n * (n + 1) / 2 elements.

**Result:** The median of all pair midpoints in U, including each value paired with itself; data stay unchanged.

**It fails when:** A common data rule is broken. The pair count overflows or reaches the common count limit, or scratch is too short.

**Method:** Build all pair midpoints in scratch and take their median.

### HodgesLehmannShift

`double HodgesLehmannShift(ReadOnlySpan<double> x, ReadOnlySpan<double> y, Span<double> scratch)`

**In plain words:** Estimate how far one group lies above another. Use this to describe a difference in typical values with less influence from extremes.

**Inputs:**

- `x`, `y`: nonempty finite samples in the same unit U, under the common count limit.
- `scratch`: writable storage in U; at least x.len() * y.len() elements.

**Result:** The median difference x minus y in U; a positive value places x above y. Inputs stay unchanged.

**It fails when:** A common data rule is broken. The calculated result is not finite. The difference count overflows or reaches the common count limit, a difference is nonfinite, or scratch is too short.

**Method:** Form all cross-sample differences and take their median.

### Quantile

`double Quantile(Span<double> data, double p, int kind)`

**In plain words:** Find a value at a chosen point in a sorted sample. Use this for a delivery-time percentile or a lower or upper quartile.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit.
- `p`: a unit-free fraction; finite and in [0, 1].
- `kind`: a unit-free quantile rule, `Type1` through `Type9`.

**Result:** A quantile in U. It sorts `data` in place.

**It fails when:** A common data rule is broken. The probability is invalid.

**Method:** Select or interpolate sorted values using the chosen Hyndman-Fan rule.

### QuantileSorted

`double QuantileSorted(ReadOnlySpan<double> sorted, double p, int kind)`

**In plain words:** Find a percentile when your measurements are already in order. This avoids sorting them again.

**Inputs:**

- `sorted`: values in U; at least one finite value, subject to the common count limit. Values must be in increasing order.
- `p`: a unit-free fraction; finite and in [0, 1].
- `kind`: a unit-free quantile rule, `Type1` through `Type9`.

**Result:** A quantile in U. The input stays unchanged.

**It fails when:** A common data rule is broken. The probability is invalid. The input is not in increasing order.

**Method:** Select or interpolate sorted values using the chosen Hyndman-Fan rule.

### Iqr

`double Iqr(Span<double> data, int kind)`

**In plain words:** Measure the width of the middle half of your measurements. Use this to describe spread when extreme values are a concern.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit.
- `kind`: a unit-free quantile rule, `Type1` through `Type9`.

**Result:** The interquartile range in U; it sorts `data` in place.

**It fails when:** A common data rule is broken. The calculated result is not finite.

**Method:** Subtract the lower quartile from the upper quartile using the chosen rule.

### WeightedQuantile

`double WeightedQuantile(Span<double> data, Span<double> weights, double p)`

**In plain words:** Find a percentile when observations have different weights. Use this when some observations must count more than others.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit.
- `weights`: unit-free contributions, one per data value; finite and nonnegative, with a positive finite sum.
- `p`: a unit-free fraction; finite and in [0, 1].

**Result:** A selected data value in U; zero-weight values are never selected. It sorts data and matching weights in place.

**It fails when:** A common data rule is broken. A weight rule is broken. The probability is invalid.

**Method:** Select the first positive-weight value whose accumulated weight reaches the requested fraction.

### WeightedQuantileSorted

`double WeightedQuantileSorted(ReadOnlySpan<double> sorted, ReadOnlySpan<double> weights, double p)`

**In plain words:** Find a percentile when observations have different weights. Use this when some observations must count more than others.

**Inputs:**

- `sorted`: values in U; at least one finite value, subject to the common count limit. Values must be in increasing order.
- `weights`: unit-free contributions, one per data value; finite and nonnegative, with a positive finite sum.
- `p`: a unit-free fraction; finite and in [0, 1].

**Result:** A selected data value in U; zero-weight values are never selected. Both inputs stay unchanged.

**It fails when:** A common data rule is broken. A weight rule is broken. The probability is invalid. Values are not sorted.

**Method:** Select the first positive-weight value whose accumulated weight reaches the requested fraction.

### WeightedMedian

`double WeightedMedian(Span<double> data, Span<double> weights)`

**In plain words:** Find a middle value when observations have different weights. Use this when some observations must count more than others.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit.
- `weights`: unit-free contributions, one per data value; finite and nonnegative, with a positive finite sum.

**Result:** A selected data value in U; zero-weight values are never selected. It sorts data and matching weights in place.

**It fails when:** A common data rule is broken. A weight rule is broken.

**Method:** Select the first positive-weight value whose accumulated weight reaches the requested fraction of one half.

### Mad

`double Mad(Span<double> data, Span<double> scratch)`

**In plain words:** Measure a typical distance from the middle of your observations. Use this for spread when a few extreme values could dominate variance.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit.
- `scratch`: writable storage in U; at least n elements.

**Result:** A nonnegative spread in U. It sorts `data` in place.

**It fails when:** A common data rule is broken. The calculated result is not finite. The scratch size overflows or scratch is too short.

**Method:** Take the median of absolute distances from the sample median.

### MadNormal

`double MadNormal(Span<double> data, Span<double> scratch)`

**In plain words:** Measure spread with less influence from extremes, on the standard-deviation scale of bell-shaped data. Use this when you want to compare that spread with a standard deviation.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit.
- `scratch`: writable storage in U; at least n elements.

**Result:** A nonnegative spread in U. It sorts `data` in place.

**It fails when:** A common data rule is broken. The calculated result is not finite. The scratch size overflows or scratch is too short.

**Method:** Multiply the median absolute deviation by MAD_NORMAL.

### Sn

`double Sn(ReadOnlySpan<double> data, Span<double> scratch)`

**In plain words:** Measure spread from typical distances between observations. Use this when extreme values and an uneven distribution make distance from one centre less useful.

**Inputs:**

- `data`: values in U; at least two finite value, subject to the common count limit.
- `scratch`: writable storage in U; at least 2 * n elements.

**Result:** A nonnegative spread in U. Data stay unchanged; no small-sample correction is applied.

**It fails when:** A common data rule is broken. The calculated result is not finite. The scratch size overflows or scratch is too short.

**Method:** Take the lower median of the upper medians of pair distances and multiply by SN_NORMAL.

### Qn

`double Qn(ReadOnlySpan<double> data, Span<double> scratch)`

**In plain words:** Measure spread from the smaller distances between pairs of observations. Use this as another spread measure that resists extreme values.

**Inputs:**

- `data`: values in U; at least two finite value, subject to the common count limit.
- `scratch`: writable storage in U; at least n * (n - 1) / 2 elements.

**Result:** A nonnegative spread in U. Data stay unchanged; no small-sample correction is applied.

**It fails when:** A common data rule is broken. The calculated result is not finite. The scratch size overflows or scratch is too short.

**Method:** Select pair distance number h * (h - 1) / 2, with h = floor(n / 2) + 1, and multiply by QN_NORMAL.

### Wilcoxon

`TestResult Wilcoxon(ReadOnlySpan<double> data, int zero, int alternative, int method, int continuity, Span<double> scratch)`

**In plain words:** Check whether paired measurements tend to increase or decrease. Use this for before-and-after differences from the same subjects.

**Inputs:**

- `data`: finite paired differences in U, at least one, under the common count limit.
- `zero`: unit-free `Wilcox` drops zero differences, `Pratt` ranks then omits zeros, and `Zsplit` shares zero ranks equally between signs.
- `alternative`: a unit-free choice, `TwoSided`, `Less` or `Greater`.
- `method`: the unit-free choice `Exact` or `Asymptotic`.
- `continuity`: a unit-free boolean, `true` or `false`, for the half-step correction.
- `scratch`: writable work space for magnitudes in U and unit-free counts; at least n elements; Exact also needs floor(r * (r + 1) / 4) + 1, where r excludes zeros for Wilcox only.

**Result:** A `TestResult`: the unit-free sum T+ of positive ranks for every alternative, and a p-value in [0, 1]. Data stay unchanged.

**It fails when:** A common data rule is broken. Scratch is too short or its size overflows. Exact rejects ranked zeros, equal absolute differences, or r at least 24 for f32 or 53 for f64. Wilcox fails if all differences are zero; the approximation fails if its variance is zero.

**Method:** Rank absolute differences, add positive ranks, and use exact sign counts or a tie-adjusted normal approximation.

### TTestOneSample

`TTestResult TTestOneSample(ReadOnlySpan<double> x, double mu0, double confidence)`

**In plain words:** Check whether the average of one group of measurements differs from a value that you expected. Use this to compare a batch against a target, and read the interval for the size of the gap.

**Inputs:** `x`; `mu0`; `confidence`. Units are those of your data; `confidence` is a fraction.

**Result:** A `TTestResult` record with `statistic`, `df`, `pTwoSided`, `pLess`, `pGreater`, `estimate`, `standardError`, `ciLow`, `ciHigh`. The `float` overload gives a `TTestResultF32` result.

**It fails when:** `x` has fewer than 2 values or a value that is not finite (name `x`). `mu0` is not finite (name `mu0`). `confidence` is outside (0, 1) or not finite (`InvalidInput`, name `confidence`). All values of `x` are equal, so the statistic is not defined (`NoValue`). The method throws `StatsException`.

**Method:** The same method as the Rust function `t_test_one_sample`; see the function reference.

### TTestTwoSample

`TTestResult TTestTwoSample(ReadOnlySpan<double> x, ReadOnlySpan<double> y, int variances, double confidence)`

**In plain words:** Check whether the averages of two independent groups differ. Use this to compare two batches, and read the interval for the size of the difference.

**Inputs:** `x`; `y`; `variances`; `confidence`. Units are those of your data; `confidence` is a fraction. `variances`: 0 pooled, 1 Welch.

**Result:** A `TTestResult` record with `statistic`, `df`, `pTwoSided`, `pLess`, `pGreater`, `estimate`, `standardError`, `ciLow`, `ciHigh`. The `float` overload gives a `TTestResultF32` result.

**It fails when:** `x` or `y` has fewer than 2 values or a value that is not finite (names `x`, `y`). `confidence` is outside (0, 1) or not finite (`InvalidInput`, name `confidence`). Both groups have zero variance, so the statistic is not defined (`NoValue`). The method throws `StatsException`.

**Method:** The same method as the Rust function `t_test_two_sample`; see the function reference.

### TTestPaired

`TTestResult TTestPaired(ReadOnlySpan<double> x, ReadOnlySpan<double> y, double confidence)`

**In plain words:** Check whether paired measurements changed on average, for example before and after a treatment on the same samples. Use this when each value of one list belongs to the same item as the value of the other list.

**Inputs:** `x`; `y`; `confidence`. Units are those of your data; `confidence` is a fraction.

**Result:** A `TTestResult` record with `statistic`, `df`, `pTwoSided`, `pLess`, `pGreater`, `estimate`, `standardError`, `ciLow`, `ciHigh`. The `float` overload gives a `TTestResultF32` result.

**It fails when:** `x` or `y` has fewer than 2 values or a value that is not finite (names `x`, `y`). `y` has another length than `x` (name `y`). `confidence` is outside (0, 1) or not finite (`InvalidInput`, name `confidence`). All differences are equal (`NoValue`). The method throws `StatsException`.

**Method:** The same method as the Rust function `t_test_paired`; see the function reference.

### TTestOneSampleFromSummary

`TTestResult TTestOneSampleFromSummary(double mean, double sd, nuint n, double mu0, double confidence)`

**In plain words:** Run the one-sample t test when you only have the mean, the standard deviation and the count, as a paper often gives them.

**Inputs:** `mean`; `sd`; `n`; `mu0`; `confidence`. Units are those of your data; `confidence` is a fraction.

**Result:** A `TTestResult` record with `statistic`, `df`, `pTwoSided`, `pLess`, `pGreater`, `estimate`, `standardError`, `ciLow`, `ciHigh`. The `float` overload gives a `TTestResultF32` result.

**It fails when:** `mean`, `sd` or `mu0` is not finite, or `sd` is negative (names `mean`, `sd`, `mu0`). `n` is below 2 (name `n`). `confidence` is outside (0, 1) or not finite (`InvalidInput`, name `confidence`). `sd` is 0 (`NoValue`). The method throws `StatsException`.

**Method:** The same method as the Rust function `t_test_one_sample_from_summary`; see the function reference.

### TTestTwoSampleFromSummary

`TTestResult TTestTwoSampleFromSummary(double mean1, double sd1, nuint n1, double mean2, double sd2, nuint n2, int variances, double confidence)`

**In plain words:** Run the two-sample t test when you only have the mean, the standard deviation and the count of each group, as a paper often gives them.

**Inputs:** `mean1`; `sd1`; `n1`; `mean2`; `sd2`; `n2`; `variances`; `confidence`. Units are those of your data; `confidence` is a fraction. `variances`: 0 pooled, 1 Welch.

**Result:** A `TTestResult` record with `statistic`, `df`, `pTwoSided`, `pLess`, `pGreater`, `estimate`, `standardError`, `ciLow`, `ciHigh`. The `float` overload gives a `TTestResultF32` result.

**It fails when:** A mean or a standard deviation is not finite, or a standard deviation is negative (names `mean1`, `sd1`, `mean2`, `sd2`). A count is below 2 (names `n1`, `n2`). `confidence` is outside (0, 1) or not finite (`InvalidInput`, name `confidence`). Both standard deviations are 0 (`NoValue`). The method throws `StatsException`.

**Method:** The same method as the Rust function `t_test_two_sample_from_summary`; see the function reference.

### CohenD

`double CohenD(ReadOnlySpan<double> x, ReadOnlySpan<double> y)`

**In plain words:** Measure how big the difference between two groups is, in units of their spread. Use this next to a p-value, which does not say how large an effect is.

**Inputs:** `x`; `y`. Units are those of your data; `confidence` is a fraction.

**Result:** A `double` effect size, unitless. The `float` overload gives a `float` result.

**It fails when:** `x` or `y` has fewer than 2 values or a value that is not finite (names `x`, `y`). Both groups have zero variance (`NoValue`). The method throws `StatsException`.

**Method:** The same method as the Rust function `cohen_d`; see the function reference.

### HedgesG

`double HedgesG(ReadOnlySpan<double> x, ReadOnlySpan<double> y)`

**In plain words:** Measure the size of the difference between two groups in units of their spread, with a small-sample correction. Use this instead of Cohen's d when the groups are small.

**Inputs:** `x`; `y`. Units are those of your data; `confidence` is a fraction.

**Result:** A `double` effect size, unitless. The `float` overload gives a `float` result.

**It fails when:** `x` or `y` has fewer than 2 values or a value that is not finite (names `x`, `y`). Both groups have zero variance (`NoValue`). The method throws `StatsException`.

**Method:** The same method as the Rust function `hedges_g`; see the function reference.

### AnovaOneWay

`AnovaResult AnovaOneWay(ReadOnlySpan<double> values, ReadOnlySpan<nuint> sizes, nuint groupCount)`

**In plain words:** Check whether three or more groups share the same average. Use this after a two-group comparison when you have more groups.

**Inputs:** `values`; `sizes`; `group_count`. Units are those of your data; `confidence` is a fraction. The groups are one flat array `values` of all groups end to end and an array `sizes` with the length of each group; `group_count` is the number of groups.

**Result:** A `AnovaResult` record with `ssBetween`, `ssWithin`, `ssTotal`, `dfBetween`, `dfWithin`, `msBetween`, `msWithin`, `f`, `pValue`, `etaSquared`, `omegaSquared`. The `float` overload gives a `AnovaResultF32` result.

**It fails when:** A group count below 2, an empty group, a value that is not finite, or N not above k gives an input error named `groups`. All values equal gives a no-value error. The method throws `StatsException`.

**Method:** The same method as the Rust function `anova_one_way`; see the function reference.

### AnovaOneWayFromSummary

`AnovaResult AnovaOneWayFromSummary(ReadOnlySpan<nuint> n, ReadOnlySpan<double> mean, ReadOnlySpan<double> sd, nuint groupCount)`

**In plain words:** Check whether three or more groups share the same average when you only have each group's count, average and spread. Use this when the raw measurements are not at hand.

**Inputs:** `n`; `mean`; `sd`; `group_count`. Units are those of your data; `confidence` is a fraction.

**Result:** A `AnovaResult` record with `ssBetween`, `ssWithin`, `ssTotal`, `dfBetween`, `dfWithin`, `msBetween`, `msWithin`, `f`, `pValue`, `etaSquared`, `omegaSquared`. The `float` overload gives a `AnovaResultF32` result.

**It fails when:** `n` has fewer than 2 groups, a zero count, or a total not above k; `mean` or `sd` differ in length from `n`, are not finite, or `sd` is negative. All values equal gives a no-value error. The method throws `StatsException`.

**Method:** The same method as the Rust function `anova_one_way_from_summary`; see the function reference.

### KruskalWallis

`KruskalWallisResult KruskalWallis(ReadOnlySpan<double> values, ReadOnlySpan<nuint> sizes, nuint groupCount, Span<double> scratch, Span<nuint> order)`

**In plain words:** Check whether three or more groups tend to have larger or smaller values than each other, using ranks. Use this when the groups are not bell-shaped or the data are ordered.

**Inputs:** `values`; `sizes`; `group_count`; `scratch`; `order`. Units are those of your data; `confidence` is a fraction. `scratch`, `order` and `work` are buffers that you own; see the Rust page for their sizes. The groups are one flat array `values` of all groups end to end and an array `sizes` with the length of each group; `group_count` is the number of groups.

**Result:** A `KruskalWallisResult` record with `h`, `df`, `pValue`, `tieCorrection`. The `float` overload gives a `KruskalWallisResultF32` result.

**It fails when:** A group count below 2, an empty group, or a value that is not finite gives an input error named `groups`; a short `scratch` or `order` gives an input error with that name. All values equal gives a no-value error. The method throws `StatsException`.

**Method:** The same method as the Rust function `kruskal_wallis`; see the function reference.

### FTestVariances

`FTestResult FTestVariances(ReadOnlySpan<double> x, ReadOnlySpan<double> y)`

**In plain words:** Compare the spread of two samples with the F test. Use it when you want to know whether two groups have the same variance; it is sensitive to data that are not bell-shaped.

**Inputs:** `x`; `y`. Units are those of your data; `confidence` is a fraction.

**Result:** A `FTestResult` record with `statistic`, `df1`, `df2`, `pLess`, `pGreater`, `pTwoSided`. The `float` overload gives a `FTestResultF32` result.

**It fails when:** a sample has fewer than 2 values, a value is not finite, or the variance of `y` is 0. The method throws `StatsException`.

**Method:** The same method as the Rust function `f_test_variances`; see the function reference.

### Levene

`LeveneResult Levene(ReadOnlySpan<double> values, ReadOnlySpan<nuint> sizes, nuint groupCount, int centre, double trim, Span<double> work)`

**In plain words:** Check whether several groups have the same spread. Choose the centre of each group: the mean, the median or a trimmed mean.

**Inputs:** `values`; `sizes`; `group_count`; `centre`; `trim`; `work`. Units are those of your data; `confidence` is a fraction. `centre`: 0 mean, 1 median, 2 trimmed by the fraction `trim`. `scratch`, `order` and `work` are buffers that you own; see the Rust page for their sizes. The groups are one flat array `values` of all groups end to end and an array `sizes` with the length of each group; `group_count` is the number of groups.

**Result:** A `LeveneResult` record with `statistic`, `df1`, `df2`, `p`. The `float` overload gives a `LeveneResultF32` result.

**It fails when:** there are fewer than 2 groups, a group has fewer than 2 values, a value is not finite, `work` is too short, the trim fraction is invalid, or all Z values are equal. The method throws `StatsException`.

**Method:** The same method as the Rust function `levene`; see the function reference.

### BrownForsythe

`LeveneResult BrownForsythe(ReadOnlySpan<double> values, ReadOnlySpan<nuint> sizes, nuint groupCount, Span<double> work)`

**In plain words:** Check whether several groups have the same spread, with the median as the centre of each group. It is the Levene test with the median.

**Inputs:** `values`; `sizes`; `group_count`; `work`. Units are those of your data; `confidence` is a fraction. `scratch`, `order` and `work` are buffers that you own; see the Rust page for their sizes. The groups are one flat array `values` of all groups end to end and an array `sizes` with the length of each group; `group_count` is the number of groups.

**Result:** A `LeveneResult` record with `statistic`, `df1`, `df2`, `p`. The `float` overload gives a `LeveneResultF32` result.

**It fails when:** the inputs of `levene` are invalid. The method throws `StatsException`.

**Method:** The same method as the Rust function `brown_forsythe`; see the function reference.

### Bartlett

`BartlettResult Bartlett(ReadOnlySpan<double> values, ReadOnlySpan<nuint> sizes, nuint groupCount)`

**In plain words:** Check whether several groups have the same variance with Bartlett's test. It is sensitive to data that are not bell-shaped.

**Inputs:** `values`; `sizes`; `group_count`. Units are those of your data; `confidence` is a fraction. The groups are one flat array `values` of all groups end to end and an array `sizes` with the length of each group; `group_count` is the number of groups.

**Result:** A `BartlettResult` record with `statistic`, `df`, `p`. The `float` overload gives a `BartlettResultF32` result.

**It fails when:** there are fewer than 2 groups, a group has fewer than 2 values, a value is not finite, or a group has zero variance. The method throws `StatsException`.

**Method:** The same method as the Rust function `bartlett`; see the function reference.

### BartlettFromSummary

`BartlettResult BartlettFromSummary(ReadOnlySpan<nuint> n, ReadOnlySpan<double> variance, nuint groupCount)`

**In plain words:** Run Bartlett's test when you have only the size and the variance of each group.

**Inputs:** `n`; `variance`; `group_count`. Units are those of your data; `confidence` is a fraction.

**Result:** A `BartlettResult` record with `statistic`, `df`, `p`. The `float` overload gives a `BartlettResultF32` result.

**It fails when:** there are fewer than 2 groups, `n` and `variance` differ in length, a size is below 2, or a variance is not finite and above 0. The method throws `StatsException`.

**Method:** The same method as the Rust function `bartlett_from_summary`; see the function reference.

### LinearFit

`LineFit LinearFit(ReadOnlySpan<double> x, ReadOnlySpan<double> y)` Straight-line fit of y on x: slope, intercept, errors, r squared and slope test. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

**In plain words:** Draw the best straight line through paired points, with how sure the line is. Use this for a trend of `y` against `x`.

### LinearFitWeighted

`LineFit LinearFitWeighted(ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> weights)` Weighted straight-line fit of y on x; the weights are not negative. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

**In plain words:** Fit the best straight line when some points count more than others. Use this when each point has its own reliability.

### LinearFitOrigin

`OriginFit LinearFitOrigin(ReadOnlySpan<double> x, ReadOnlySpan<double> y)` Fit of a line through the origin: slope, error, r squared and slope test. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

**In plain words:** Fit a straight line that must pass through the point (0, 0). Use this when zero input must give zero output.

### LinearBand

`Band LinearBand(ReadOnlySpan<double> x, ReadOnlySpan<double> y, double at, double level)` Fitted value at one x with confidence and prediction limits, in the unit of y. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

**In plain words:** Give the range around the line at one `x`. Use this to show where the line, or a new observation, is likely to fall.

### PolyFit

`FitSummary PolyFit(ReadOnlySpan<double> x, ReadOnlySpan<double> y, nuint degree, double center, Span<double> work, Span<double> coef, Span<double> se)` Polynomial fit in powers of x minus the center; the caller gives the work, coefficient and error buffers. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

**In plain words:** Fit a curve of chosen degree through paired points. Use this for a curved trend.

### MultiFit

`FitSummary MultiFit(ReadOnlySpan<double> design, nuint columns, ReadOnlySpan<double> y, Span<double> work, Span<double> coef, Span<double> se)` Multiple linear fit of a row-major design matrix; the caller gives the work, coefficient and error buffers. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

**In plain words:** Fit several predictors at once. Use this when `y` depends on more than one measurement.

### TheilSen

`TheilSen TheilSen(ReadOnlySpan<double> x, ReadOnlySpan<double> y, double level, Span<double> work)` Theil-Sen line with a slope range at a confidence level; the work buffer is overwritten. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

**In plain words:** Fit a line that outliers hardly move, with a range for the slope. Use this when some points may be wrong.

### HistogramCounts

`nuint HistogramCounts(ReadOnlySpan<double> data, ReadOnlySpan<double> edges, Span<nuint> counts)` Histogram counts for the bin edges; inside is the number of values inside the edges. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

**In plain words:** Count how many values fall in each interval you choose. Use this to see how data spread over your own bins.

### HistogramDensity

`void HistogramDensity(ReadOnlySpan<double> data, ReadOnlySpan<double> edges, Span<nuint> counts, Span<double> density)` Histogram density for the bin edges, in 1 per unit of the data. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

**In plain words:** Turn bin counts into a density that adds up to 1. Use this to compare data with a density curve.

### HistogramEqualCounts

`nuint HistogramEqualCounts(ReadOnlySpan<double> data, double lo, double hi, nuint bins, Span<nuint> counts)` Histogram counts for equal bins from lo to hi; inside is the number of values inside. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

**In plain words:** Count values in bins of equal width between two limits. Use this for a quick histogram of a known range.

### HistogramEqualDensity

`void HistogramEqualDensity(ReadOnlySpan<double> data, double lo, double hi, nuint bins, Span<nuint> counts, Span<double> density)` Histogram density for equal bins from lo to hi, in 1 per unit of the data. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

**In plain words:** Turn counts in equal bins into a density that adds up to 1. Use this to plot a density from a known range.

### HistogramWeighted

`double HistogramWeighted(ReadOnlySpan<double> data, ReadOnlySpan<double> weights, ReadOnlySpan<double> edges, Span<double> sums)` Weighted histogram sums; the result is the total weight inside the edges. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

**In plain words:** Add up the weights of the values in each interval. Use this when every value stands for several observations.

### HistogramWeightedDensity

`void HistogramWeightedDensity(ReadOnlySpan<double> data, ReadOnlySpan<double> weights, ReadOnlySpan<double> edges, Span<double> density)` Weighted histogram density for the bin edges, in 1 per unit of the data. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

**In plain words:** Turn weighted bin totals into a density that adds up to 1. Use this for weighted data and a density plot.

### BinWidthSturges

`double BinWidthSturges(ReadOnlySpan<double> data)` Sturges bin width, in the unit of the data. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

**In plain words:** Suggest a bin width from the number of values. Use this for a first look at roughly normal data.

### BinWidthScott

`double BinWidthScott(ReadOnlySpan<double> data)` Scott bin width, in the unit of the data. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

**In plain words:** Suggest a bin width from the spread of the data. Use this for smooth, roughly normal data.

### BinWidthFreedmanDiaconis

`double BinWidthFreedmanDiaconis(Span<double> data)` Freedman-Diaconis bin width, in the unit of the data; sorts the data in place. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

**In plain words:** Suggest a bin width from the interquartile range. Use this when outliers may be present.

### BandwidthScott

`double BandwidthScott(ReadOnlySpan<double> data)` Scott kernel bandwidth, in the unit of the data. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

**In plain words:** Choose how much to smooth a density estimate, by the rule of Scott. Use this as the default smoothing.

### BandwidthSilverman

`double BandwidthSilverman(ReadOnlySpan<double> data)` Silverman kernel bandwidth, in the unit of the data. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

**In plain words:** Choose how much to smooth a density estimate, by the normal-reference rule. Use this for smooth, roughly normal data.

### KdeGaussian

`double KdeGaussian(ReadOnlySpan<double> data, double bandwidth, double at)` Gaussian kernel density at one point, in 1 per unit of the data. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

**In plain words:** Estimate the density of the data at a point with a smooth bump on every value. Use this for a smooth density curve.

### KdeGaussianCdf

`double KdeGaussianCdf(ReadOnlySpan<double> data, double bandwidth, double at)` Gaussian kernel cumulative distribution at one point, unitless. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

**In plain words:** Estimate the share of the data below a point, smoothed. Use this for a smooth cumulative curve.

### AutocovarianceBiased

`void AutocovarianceBiased(ReadOnlySpan<double> data, nuint maxLag, Span<double> output)` Biased autocovariance for lags 0 to `max_lag`, in the squared unit of the data. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

**In plain words:** How a series moves with its own past, dividing by `n`. Use this for the usual autocovariance function.

### AutocovarianceUnbiased

`void AutocovarianceUnbiased(ReadOnlySpan<double> data, nuint maxLag, Span<double> output)` Unbiased autocovariance for lags 0 to `max_lag`, in the squared unit of the data. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

**In plain words:** How a series moves with its own past, dividing by `n - k`. Use this for short lags when bias matters more than a positive semidefinite result.

### AutocorrelationBiased

`void AutocorrelationBiased(ReadOnlySpan<double> data, nuint maxLag, Span<double> output)` Biased autocorrelation for lags 0 to `max_lag`, unitless. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

**In plain words:** How strongly a series follows its own past, from -1 to 1. Use this for the usual autocorrelation function.

### AutocorrelationUnbiased

`void AutocorrelationUnbiased(ReadOnlySpan<double> data, nuint maxLag, Span<double> output)` Unbiased autocorrelation for lags 0 to `max_lag`, unitless. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

**In plain words:** How strongly a series follows its own past, with divisor `n - k`. Use this when the lag is a large share of the length.

### LjungBox

`double LjungBox(ReadOnlySpan<double> data, nuint maxLag)` Ljung-Box statistic for lags 1 to `max_lag`, unitless. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

**In plain words:** Test whether a series has autocorrelation at any of the first lags. Use this to check that residuals look like noise.

### RunningMomentsInit

`void RunningMomentsInit(Span<double> state)` Start a running mean, variance, skewness and kurtosis. Call it before the first push. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

### RunningMomentsPush

`void RunningMomentsPush(Span<double> state, double x)` Add one finite value, in the unit of the data. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

### RunningMomentsPushArray

`void RunningMomentsPushArray(Span<double> state, ReadOnlySpan<double> data)` Add `data_len` finite values in order. A failing value stops the call; earlier values stay in the state. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

### RunningMomentsMerge

`void RunningMomentsMerge(Span<double> state, ReadOnlySpan<double> other)` Merge the state `other` into `state`, as if its values had been pushed. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

### RunningMomentsCount

`uint64_t RunningMomentsCount(ReadOnlySpan<double> state)` Number of values pushed. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

### RunningMomentsMean

`double RunningMomentsMean(ReadOnlySpan<double> state)` Mean, in the unit of the data. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

### RunningMomentsVariance

`double RunningMomentsVariance(ReadOnlySpan<double> state)` Sample variance (divisor n - 1), in the squared unit. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

### RunningMomentsVariancePopulation

`double RunningMomentsVariancePopulation(ReadOnlySpan<double> state)` Population variance (divisor n), in the squared unit. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

### RunningMomentsStandardDeviation

`double RunningMomentsStandardDeviation(ReadOnlySpan<double> state)` Sample standard deviation, in the unit of the data. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

### RunningMomentsStandardError

`double RunningMomentsStandardError(ReadOnlySpan<double> state)` Standard error of the mean, in the unit of the data. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

### RunningMomentsMin

`double RunningMomentsMin(ReadOnlySpan<double> state)` Smallest value, in the unit of the data. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

### RunningMomentsMax

`double RunningMomentsMax(ReadOnlySpan<double> state)` Largest value, in the unit of the data. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

### RunningMomentsSkewness

`double RunningMomentsSkewness(ReadOnlySpan<double> state, int bias)` Skewness of the stream, unitless; `bias` 0 is biased, 1 is corrected. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

### RunningMomentsKurtosis

`double RunningMomentsKurtosis(ReadOnlySpan<double> state, int bias)` Excess kurtosis of the stream, unitless; `bias` 0 is biased, 1 is corrected. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

### RunningWeightedInit

`void RunningWeightedInit(Span<double> state)` Start a running weighted mean and variance. Call it before the first push. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

### RunningWeightedPush

`void RunningWeightedPush(Span<double> state, double x, double w)` Add one finite value with a finite weight above or equal to zero. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

### RunningWeightedPushArray

`void RunningWeightedPushArray(Span<double> state, ReadOnlySpan<double> x, ReadOnlySpan<double> w)` Add `x_len` values with their weights; the two lengths must be equal. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

### RunningWeightedMerge

`void RunningWeightedMerge(Span<double> state, ReadOnlySpan<double> other)` Merge the state `other` into `state`. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

### RunningWeightedCount

`uint64_t RunningWeightedCount(ReadOnlySpan<double> state)` Number of values pushed. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

### RunningWeightedSumOfWeights

`double RunningWeightedSumOfWeights(ReadOnlySpan<double> state)` Sum of the weights. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

### RunningWeightedMean

`double RunningWeightedMean(ReadOnlySpan<double> state)` Weighted mean, in the unit of the data. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

### RunningWeightedVariance

`double RunningWeightedVariance(ReadOnlySpan<double> state)` Weighted variance (weighted sum divided by the sum of weights), in the squared unit. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

### RunningCovarianceInit

`void RunningCovarianceInit(Span<double> state)` Start a running covariance and correlation of pairs. Call it before the first push. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

### RunningCovariancePush

`void RunningCovariancePush(Span<double> state, double x, double y)` Add one pair of finite values. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

### RunningCovariancePushArray

`void RunningCovariancePushArray(Span<double> state, ReadOnlySpan<double> x, ReadOnlySpan<double> y)` Add `x_len` pairs; the two lengths must be equal. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

### RunningCovarianceMerge

`void RunningCovarianceMerge(Span<double> state, ReadOnlySpan<double> other)` Merge the state `other` into `state`. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

### RunningCovarianceCount

`uint64_t RunningCovarianceCount(ReadOnlySpan<double> state)` Number of pairs pushed. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

### RunningCovarianceCovariance

`double RunningCovarianceCovariance(ReadOnlySpan<double> state)` Sample covariance, in the product of the units of x and y. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

### RunningCovarianceCorrelation

`double RunningCovarianceCorrelation(ReadOnlySpan<double> state)` Pearson correlation of the pairs, unitless. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

### RunningCovarianceSlope

`double RunningCovarianceSlope(ReadOnlySpan<double> state)` Least squares slope of y on x, in the unit of y per unit of x. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

### RunningCovarianceIntercept

`double RunningCovarianceIntercept(ReadOnlySpan<double> state)` Least squares intercept of y on x, in the unit of y. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

### ExponentialMomentsInit

`void ExponentialMomentsInit(Span<double> state, double alpha)` Start an exponentially weighted mean and variance with the smoothing factor `alpha`, above 0 and at most 1. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

### ExponentialMomentsPush

`void ExponentialMomentsPush(Span<double> state, double x)` Add one finite value. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

### ExponentialMomentsPushArray

`void ExponentialMomentsPushArray(Span<double> state, ReadOnlySpan<double> data)` Add `data_len` finite values in order. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

### ExponentialMomentsCount

`uint64_t ExponentialMomentsCount(ReadOnlySpan<double> state)` Number of values pushed. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

### ExponentialMomentsMean

`double ExponentialMomentsMean(ReadOnlySpan<double> state)` Exponentially weighted mean, in the unit of the data. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

### ExponentialMomentsVariance

`double ExponentialMomentsVariance(ReadOnlySpan<double> state)` Exponentially weighted variance, in the squared unit. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

### ExponentialMomentsStandardDeviation

`double ExponentialMomentsStandardDeviation(ReadOnlySpan<double> state)` Exponentially weighted standard deviation, in the unit of the data. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

### KolmogorovSf

`double KolmogorovSf(double x)` Kolmogorov limit-law tail probability, unitless. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

**In plain words:** Find the tail probability of the Kolmogorov limit law.

### KuiperSf

`double KuiperSf(double x)` Kuiper limit-law tail probability, unitless. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

**In plain words:** Find the tail probability of the Kuiper limit law.

### KolmogorovExactSf

`double KolmogorovExactSf(nuint n, double d, Span<double> scratch)` Exact Kolmogorov tail probability of n values at distance d, unitless. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

**In plain words:** Find the exact tail probability of the one-sample Kolmogorov-Smirnov statistic for n values.

### AndersonDarlingSf

`double AndersonDarlingSf(double x, nuint copies)` Anderson-Darling limit-law tail probability, unitless. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

**In plain words:** Find the tail probability of the limit law of the Anderson-Darling statistic.

### AndersonDarlingSfAt

`double AndersonDarlingSfAt(double x, nuint copies, double c)` Anderson-Darling limit-law tail probability on a chosen contour position, unitless. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

**In plain words:** Find the Anderson-Darling tail probability with a chosen contour position.

### KuiperOneSample

`TestResult KuiperOneSample(Span<double> cdfValues)` Kuiper one-sample test of CDF values (the input is reordered): statistic and p-value. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

**In plain words:** Test one sample against a fixed model with the Kuiper test.

### AndersonDarlingOneSample

`TestResult AndersonDarlingOneSample(Span<double> cdfValues)` Anderson-Darling one-sample test of CDF values (the input is reordered): statistic and p-value. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

**In plain words:** Test one sample against a fixed model with the Anderson-Darling test.

### KsOneSample

`TestResult KsOneSample(Span<double> cdfValues, int method, Span<double> scratch)` Kolmogorov-Smirnov one-sample test of CDF values (the input is reordered): statistic and p-value. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

**In plain words:** Find the scratch length that the exact one-sample Kolmogorov-Smirnov test needs for every statistic.

### KsTwoSample

`TestResult KsTwoSample(ReadOnlySpan<double> x, ReadOnlySpan<double> y, int method, Span<double> scratch)` Kolmogorov-Smirnov two-sample test: statistic and p-value. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

**In plain words:** Test whether two independent samples come from the same distribution with the Kolmogorov-Smirnov test.

### KuiperTwoSample

`TestResult KuiperTwoSample(ReadOnlySpan<double> x, ReadOnlySpan<double> y, Span<double> scratch)` Kuiper two-sample test: statistic and p-value. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

**In plain words:** Test whether two independent samples come from the same distribution with the Kuiper test.

### AndersonDarlingKSample

`AdK AndersonDarlingKSample(ReadOnlySpan<double> data, ReadOnlySpan<nuint> sizes, Span<double> scratch)` Anderson-Darling k-sample test of pooled data cut into samples by sizes. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

**In plain words:** Test whether k samples come from the same distribution with the Anderson-Darling test.

### KaplanMeier

`KaplanMeier KaplanMeier(ReadOnlySpan<double> values, ReadOnlySpan<byte> detected, int censoring, Span<nuint> order, Span<double> outValues, Span<double> outCdf, Span<double> outVariance)` Product-limit estimate: steps written to the three output buffers and a summary. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

**In plain words:** Estimate how the values of a set with limits are spread, when some values are only known to be above or below a limit. Use this for survival times, detection limits and similar data.

### KaplanMeierAt

`double KaplanMeierAt(double t, ReadOnlySpan<double> stepsValues, ReadOnlySpan<double> stepsCdf, double belowFirst)` Product-limit estimate of P(X &lt; t), unitless. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

**In plain words:** Read the estimated share of the population at or below a point from the result of `kaplan_meier`.

### KaplanMeierQuantile

`double KaplanMeierQuantile(double p, ReadOnlySpan<double> stepsValues, ReadOnlySpan<double> stepsCdf, double belowFirst)` Quantile of the product-limit estimate, in the unit of the data. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

**In plain words:** Find the smallest measured value below which a chosen share of the population lies, from the result of `kaplan_meier`. Use 0.5 for the median.

### KaplanMeierMean

`KaplanMeierMean KaplanMeierMean(ReadOnlySpan<double> values, ReadOnlySpan<byte> detected, int censoring, Span<nuint> order)` Mean of the product-limit estimate and the variance of the mean. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

**In plain words:** Estimate the mean of a set of values with limits, with its variance. The mean is a bound when the largest values are limits.

### KaplanMeierInterval

`Interval KaplanMeierInterval(double cdf, double variance, int censoring, double level)` Confidence interval of a product-limit value, unitless. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

**In plain words:** Give a confidence interval for the estimated share at one point that always stays between 0 and 1.

### LogrankTest

`Logrank LogrankTest(ReadOnlySpan<double> x, ReadOnlySpan<byte> xDetected, ReadOnlySpan<double> y, ReadOnlySpan<byte> yDetected, int censoring, int weight, int alternative, Span<nuint> order)` Two-sample test with limits (weight 0 log-rank, 1 Gehan): score, variance, statistic and p-value. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

**In plain words:** Check whether two groups with limits differ in how their values are spread. Use this to compare survival times or measurements with detection limits.

### GeneralizedKendall

`CensoredKendall GeneralizedKendall(ReadOnlySpan<double> x, ReadOnlySpan<byte> xDetected, int xCensoring, ReadOnlySpan<double> y, ReadOnlySpan<byte> yDetected, int yCensoring, int alternative)` Generalized Kendall test with limits in both variables: coefficient, score, variance, statistic and p-value. Throws `StatsException` when the library rejects the call; the `float` overload gives single precision.

**In plain words:** Measure how two paired variables move together when some values are limits. Use this when one or both variables have detection limits.

### ChiSquareGof

`ChiSquareGof(ReadOnlySpan<ulong> observed, ReadOnlySpan<double> expected, nuint estimatedParameters = 0)`

**In plain words:** Check whether counts in classes match the counts that you expected. Use this to test a model for the shares of the classes.

**Inputs:**

- `observed`: counts per class, u64 values; total below 2^24 for f32 or 2^53 for f64.
- `expected`: expected counts, finite values above 0, the length of `observed`, with the same sum within 1e-8 relative.
- `estimated_parameters`: unit-free count of parameters estimated from the data.

**Result:** A `CategoricalTest` with the statistic, the degrees of freedom k - 1 - estimated_parameters, the upper-tail p-value in [0, 1] and the smallest expected count.

**It fails when:** An expected value is not above 0 or not finite; the lengths differ; the sums differ by more than 1e-8 relative; the degrees of freedom are below 1.

**Method:** Sum the terms with compensation and take the upper tail of the chi-square distribution.

### ChiSquareGofUniform

`ChiSquareGofUniform(ReadOnlySpan<ulong> observed)`

**In plain words:** Check whether counts in classes are spread evenly. Use this to test for equal shares, for example the faces of a die.

**Inputs:**

- `observed`: counts per class, at least 2 u64 values with a total above 0; total below 2^24 for f32 or 2^53 for f64.

**Result:** A `CategoricalTest` with the statistic, k - 1 degrees of freedom, the upper-tail p-value in [0, 1] and the expected count N / k.

**It fails when:** There are fewer than 2 classes, the total is 0, or the total overflows or is too large for the type.

**Method:** Set E = N / k for every class, sum (O - E)^2 / E and take the chi-square tail.

### ChiSquareIndependence

`ChiSquareIndependence(ReadOnlySpan<ulong> table, nuint rows, nuint cols, bool yates = false)`

**In plain words:** Check whether the rows and the columns of a table of counts are independent. Use this to compare how a count splits across groups.

**Inputs:**

- `table`: counts, row by row, `rows * cols` values of type u64; each row and each column sum above 0; total below 2^24 for f32 or 2^53 for f64.
- `rows`, `cols`: unit-free sizes, each at least 2.
- `yates`: true applies the continuity correction; allowed for 2 x 2 only.

**Result:** A `CategoricalTest` with the unit-free statistic, the degrees of freedom (rows - 1)(cols - 1), the upper-tail p-value in [0, 1] and the smallest expected count. An independent table gives 0 and 1.

**It fails when:** The table has the wrong length, a zero row or column sum, a zero total or a count the type cannot hold; rows or cols is below 2; yates is set for a table that is not 2 x 2.

**Method:** Form each expected count from the integer margins and each difference from exact integers, sum the terms, and take the upper tail of the chi-square distribution with the incomplete gamma function.

### GTestGof

`GTestGof(ReadOnlySpan<ulong> observed, ReadOnlySpan<double> expected, nuint estimatedParameters = 0)`

**In plain words:** Check whether counts in classes match the counts that you expected, with the likelihood-ratio form. Use this when you prefer G to chi-square.

**Inputs:**

- `observed`: counts per class, u64 values.
- `expected`: expected counts, finite values above 0, with the same sum as `observed` within 1e-8 relative.
- `estimated_parameters`: unit-free count of parameters estimated from the data.

**Result:** A `CategoricalTest` with G, the degrees of freedom k - 1 - estimated_parameters, the upper-tail p-value in [0, 1] and the smallest expected count.

**It fails when:** The same inputs as `chi_square_gof` are rejected.

**Method:** Sum each term as O (ln(1 + x) - x) + (O - E)^2 / E with x = (O - E) / E, which is equal and does not cancel, add back the sum of O - E, and take the chi-square tail.

### GTestIndependence

`GTestIndependence(ReadOnlySpan<ulong> table, nuint rows, nuint cols)`

**In plain words:** Check whether the rows and the columns of a table of counts are independent, with the likelihood-ratio form. Use this when you prefer G to chi-square.

**Inputs:**

- `table`: counts, row by row, `rows * cols` values of type u64; no zero row or column sum; total below 2^24 for f32 or 2^53 for f64.
- `rows`, `cols`: unit-free sizes, each at least 2.

**Result:** A `CategoricalTest` with G, the degrees of freedom (rows - 1)(cols - 1), the upper-tail p-value in [0, 1] and the smallest expected count.

**It fails when:** The table is rejected for the reasons of `chi_square_independence`.

**Method:** Sum each cell as O ln(O / E) - (O - E), which has the same total because the sums of O and E are equal, double it and take the chi-square tail.

### ExpectedCounts

`ExpectedCounts(ReadOnlySpan<ulong> table, nuint rows, nuint cols, Span<double> output)`

**In plain words:** Compute the counts that a table would hold if its rows and columns were independent. Use this to see which cells differ most from independence.

**Inputs:**

- `table`: counts, row by row, `rows * cols` values of type u64; no zero row or column sum.
- `rows`, `cols`: unit-free sizes, each at least 1.
- `out`: output slice of at least `rows * cols` values of type T.

**Result:** Nothing; the first `rows * cols` values of `out` hold the expected counts, row by row.

**It fails when:** The table has the wrong length, a zero row or column sum or a zero total; out is shorter than rows * cols.

**Method:** Divide the product of the integer margins by the total in the type T.

### CramersV

`CramersV(ReadOnlySpan<ulong> table, nuint rows, nuint cols)`

**In plain words:** Measure how strongly the rows and the columns of a table of counts are associated. Use this to compare association across tables of different sizes.

**Inputs:**

- `table`: counts, row by row, `rows * cols` values of type u64; no zero row or column sum.
- `rows`, `cols`: unit-free sizes, each at least 2.

**Result:** A unit-free value in [0, 1].

**It fails when:** The table is rejected for the reasons of `chi_square_independence`.

**Method:** Divide the chi-square statistic by N times min(rows - 1, cols - 1) and take the square root.

### PhiCoefficient

`PhiCoefficient(ulong a, ulong b, ulong c, ulong d)`

**In plain words:** Measure the association of two yes/no variables, with a sign. Use this for a two-by-two table of counts.

**Inputs:**

- `a`, `b`, `c`, `d`: the four cells of [[a, b], [c, d]], u64 counts; no margin is 0.

**Result:** A unit-free value in [-1, 1].

**It fails when:** A margin of the table is 0 (no value), or a product of counts is too large.

**Method:** Form a d - b c from exact integers and divide by the root of the product of the margins.

### Mcnemar

`Mcnemar(ulong b, ulong c, bool exact = false)`

**In plain words:** Check whether paired yes/no results changed in one direction more than in the other. Use this for before-and-after data on the same subjects.

**Inputs:**

- `b`, `c`: the two discordant counts, u64; b + c above 0 and below 2^24 for f32 or 2^53 for f64.
- `exact`: true for the exact binomial p-value, false for the chi-square form.

**Result:** A TestResult with the unit-free statistic ((b - c)^2 / (b + c), or min(b, c) when exact) and the p-value in [0, 1].

**It fails when:** b + c is 0, or it overflows or is too large for the type.

**Method:** Exact: p = min(1, 2 P(X <= min(b, c))) with X binomial(b + c, 1/2); beyond 1000 use the regularised incomplete beta function.

### PAdjust

`PAdjust(ReadOnlySpan<double> p, AdjustMethod method, Span<double> output)`

**In plain words:** Correct many p-values at once, so that false findings stay under control. Use Bonferroni, Sidak, Holm or Holm-Sidak to control the chance of any false finding; use Benjamini-Hochberg or Benjamini-Yekutieli to control the share of false findings.

**Inputs:**

- `p`: unit-free p-values, each finite and in [0, 1], at least one; `method`: one of the seven unit-free `AdjustMethod` choices.
- `alpha` (for `reject` only): unit-free level, above 0 and below 1.
- `out` (or `out_flags`) and `work`: writable slices of at least `p.len()` elements each; the crate does not allocate.

**Result:** `p_adjust` writes the adjusted p-values, in the input order, each in [0, 1]. `reject` writes the flags and returns the number of rejections.

**It fails when:** `p` is empty, or holds a NaN, an infinite value or a value outside [0, 1]; `alpha` is not in (0, 1); an output or `work` slice is shorter than `p`.

**Method:** Bonferroni `min(1, m p_i)`; Sidak `1 - (1 - p_i)^m`; Holm and Holm-Sidak take running maxima over the sorted p-values; Hochberg, Benjamini-Hochberg and Benjamini-Yekutieli take running minima from the largest value. Hochberg needs independent tests or some positive dependence; Benjamini-Yekutieli works under any dependence. There is no `_u` form: the adjusted values are probabilities.

### Reject

`Reject(ReadOnlySpan<double> p, double alpha, AdjustMethod method, Span<byte> flags)`

**In plain words:** Decide which tests stay significant after the correction, at a level you choose. It uses the same methods as `p_adjust`, applied to the p-values directly, and returns how many tests are rejected.

**Inputs:**

- `p`: unit-free p-values, each finite and in [0, 1], at least one; `method`: one of the seven unit-free `AdjustMethod` choices.
- `alpha` (for `reject` only): unit-free level, above 0 and below 1.
- `out` (or `out_flags`) and `work`: writable slices of at least `p.len()` elements each; the crate does not allocate.

**Result:** `reject` writes one flag per p-value, in the input order: 1 for a rejected test, 0 otherwise; it returns the number of rejections.

**It fails when:** `p` is empty, or holds a NaN, an infinite value or a value outside [0, 1]; `alpha` is not in (0, 1); an output or `work` slice is shorter than `p`.

**Method:** Bonferroni `min(1, m p_i)`; Sidak `1 - (1 - p_i)^m`; Holm and Holm-Sidak take running maxima over the sorted p-values; Hochberg, Benjamini-Hochberg and Benjamini-Yekutieli take running minima from the largest value. Hochberg needs independent tests or some positive dependence; Benjamini-Yekutieli works under any dependence. There is no `_u` form: the adjusted values are probabilities.

## C function coverage

Each function of the C header and its C# method. Every function has a method.

| C function | C# |
| --- | --- |
| `rm_stats_pearson_test` | `PearsonTest` |
| `rm_stats_pearson_test_f32` | `PearsonTest` |
| `rm_stats_spearman_test` | `SpearmanTest` |
| `rm_stats_spearman_test_f32` | `SpearmanTest` |
| `rm_stats_pearson` | `Pearson` |
| `rm_stats_pearson_f32` | `Pearson` |
| `rm_stats_spearman` | `Spearman` |
| `rm_stats_spearman_f32` | `Spearman` |
| `rm_stats_kendall_tau_b` | `KendallTauB` |
| `rm_stats_kendall_tau_b_f32` | `KendallTauB` |
| `rm_stats_kendall_tau_b_merge` | `KendallTauBMerge` |
| `rm_stats_kendall_tau_b_merge_f32` | `KendallTauBMerge` |
| `rm_stats_fisher_exact` | `FisherExact` |
| `rm_stats_fisher_exact_f32` | `FisherExactF32` |
| `rm_stats_fisher_conditional_odds_ratio` | `FisherConditionalOddsRatio` |
| `rm_stats_fisher_conditional_odds_ratio_f32` | `FisherConditionalOddsRatioF32` |
| `rm_stats_fisher_odds_ratio_interval` | `FisherOddsRatioInterval` |
| `rm_stats_fisher_odds_ratio_interval_f32` | `FisherOddsRatioInterval` |
| `rm_stats_mann_whitney` | `MannWhitney` |
| `rm_stats_mann_whitney_f32` | `MannWhitney` |
| `rm_stats_mean` | `Mean` |
| `rm_stats_mean_f32` | `Mean` |
| `rm_stats_variance` | `Variance` |
| `rm_stats_variance_f32` | `Variance` |
| `rm_stats_skewness` | `Skewness` |
| `rm_stats_skewness_f32` | `Skewness` |
| `rm_stats_kurtosis` | `Kurtosis` |
| `rm_stats_kurtosis_f32` | `Kurtosis` |
| `rm_stats_weighted_mean` | `WeightedMean` |
| `rm_stats_weighted_mean_f32` | `WeightedMean` |
| `rm_stats_weighted_variance` | `WeightedVariance` |
| `rm_stats_weighted_variance_f32` | `WeightedVariance` |
| `rm_stats_weighted_variance_frequency` | `WeightedVarianceFrequency` |
| `rm_stats_weighted_variance_frequency_f32` | `WeightedVarianceFrequency` |
| `rm_stats_weighted_variance_reliability` | `WeightedVarianceReliability` |
| `rm_stats_weighted_variance_reliability_f32` | `WeightedVarianceReliability` |
| `rm_stats_sort_values` | `SortValues` |
| `rm_stats_sort_values_f32` | `SortValues` |
| `rm_stats_median` | `Median` |
| `rm_stats_median_f32` | `Median` |
| `rm_stats_rank` | `Rank` |
| `rm_stats_rank_f32` | `Rank` |
| `rm_stats_trimmed_mean` | `TrimmedMean` |
| `rm_stats_trimmed_mean_f32` | `TrimmedMean` |
| `rm_stats_winsorized_mean` | `WinsorizedMean` |
| `rm_stats_winsorized_mean_f32` | `WinsorizedMean` |
| `rm_stats_hodges_lehmann` | `HodgesLehmann` |
| `rm_stats_hodges_lehmann_f32` | `HodgesLehmann` |
| `rm_stats_hodges_lehmann_shift` | `HodgesLehmannShift` |
| `rm_stats_hodges_lehmann_shift_f32` | `HodgesLehmannShift` |
| `rm_stats_quantile` | `Quantile` |
| `rm_stats_quantile_f32` | `Quantile` |
| `rm_stats_quantile_sorted` | `QuantileSorted` |
| `rm_stats_quantile_sorted_f32` | `QuantileSorted` |
| `rm_stats_iqr` | `Iqr` |
| `rm_stats_iqr_f32` | `Iqr` |
| `rm_stats_weighted_quantile` | `WeightedQuantile` |
| `rm_stats_weighted_quantile_f32` | `WeightedQuantile` |
| `rm_stats_weighted_quantile_sorted` | `WeightedQuantileSorted` |
| `rm_stats_weighted_quantile_sorted_f32` | `WeightedQuantileSorted` |
| `rm_stats_weighted_median` | `WeightedMedian` |
| `rm_stats_weighted_median_f32` | `WeightedMedian` |
| `rm_stats_mad` | `Mad` |
| `rm_stats_mad_f32` | `Mad` |
| `rm_stats_mad_normal` | `MadNormal` |
| `rm_stats_mad_normal_f32` | `MadNormal` |
| `rm_stats_sn` | `Sn` |
| `rm_stats_sn_f32` | `Sn` |
| `rm_stats_qn` | `Qn` |
| `rm_stats_qn_f32` | `Qn` |
| `rm_stats_wilcoxon` | `Wilcoxon` |
| `rm_stats_wilcoxon_f32` | `Wilcoxon` |
| `rm_stats_linear_fit` | `LinearFit` |
| `rm_stats_linear_fit_f32` | `LinearFit` |
| `rm_stats_linear_fit_weighted` | `LinearFitWeighted` |
| `rm_stats_linear_fit_weighted_f32` | `LinearFitWeighted` |
| `rm_stats_linear_fit_origin` | `LinearFitOrigin` |
| `rm_stats_linear_fit_origin_f32` | `LinearFitOrigin` |
| `rm_stats_linear_band` | `LinearBand` |
| `rm_stats_linear_band_f32` | `LinearBand` |
| `rm_stats_poly_fit` | `PolyFit` |
| `rm_stats_poly_fit_f32` | `PolyFit` |
| `rm_stats_multi_fit` | `MultiFit` |
| `rm_stats_multi_fit_f32` | `MultiFit` |
| `rm_stats_theil_sen` | `TheilSen` |
| `rm_stats_theil_sen_f32` | `TheilSen` |
| `rm_stats_histogram_counts` | `HistogramCounts` |
| `rm_stats_histogram_counts_f32` | `HistogramCounts` |
| `rm_stats_histogram_density` | `HistogramDensity` |
| `rm_stats_histogram_density_f32` | `HistogramDensity` |
| `rm_stats_histogram_equal_counts` | `HistogramEqualCounts` |
| `rm_stats_histogram_equal_counts_f32` | `HistogramEqualCounts` |
| `rm_stats_histogram_equal_density` | `HistogramEqualDensity` |
| `rm_stats_histogram_equal_density_f32` | `HistogramEqualDensity` |
| `rm_stats_histogram_weighted` | `HistogramWeighted` |
| `rm_stats_histogram_weighted_f32` | `HistogramWeighted` |
| `rm_stats_histogram_weighted_density` | `HistogramWeightedDensity` |
| `rm_stats_histogram_weighted_density_f32` | `HistogramWeightedDensity` |
| `rm_stats_bin_width_sturges` | `BinWidthSturges` |
| `rm_stats_bin_width_sturges_f32` | `BinWidthSturges` |
| `rm_stats_bin_width_scott` | `BinWidthScott` |
| `rm_stats_bin_width_scott_f32` | `BinWidthScott` |
| `rm_stats_bin_width_freedman_diaconis` | `BinWidthFreedmanDiaconis` |
| `rm_stats_bin_width_freedman_diaconis_f32` | `BinWidthFreedmanDiaconis` |
| `rm_stats_bandwidth_scott` | `BandwidthScott` |
| `rm_stats_bandwidth_scott_f32` | `BandwidthScott` |
| `rm_stats_bandwidth_silverman` | `BandwidthSilverman` |
| `rm_stats_bandwidth_silverman_f32` | `BandwidthSilverman` |
| `rm_stats_kde_gaussian` | `KdeGaussian` |
| `rm_stats_kde_gaussian_f32` | `KdeGaussian` |
| `rm_stats_kde_gaussian_cdf` | `KdeGaussianCdf` |
| `rm_stats_kde_gaussian_cdf_f32` | `KdeGaussianCdf` |
| `rm_stats_autocovariance_biased` | `AutocovarianceBiased` |
| `rm_stats_autocovariance_biased_f32` | `AutocovarianceBiased` |
| `rm_stats_autocovariance_unbiased` | `AutocovarianceUnbiased` |
| `rm_stats_autocovariance_unbiased_f32` | `AutocovarianceUnbiased` |
| `rm_stats_autocorrelation_biased` | `AutocorrelationBiased` |
| `rm_stats_autocorrelation_biased_f32` | `AutocorrelationBiased` |
| `rm_stats_autocorrelation_unbiased` | `AutocorrelationUnbiased` |
| `rm_stats_autocorrelation_unbiased_f32` | `AutocorrelationUnbiased` |
| `rm_stats_ljung_box` | `LjungBox` |
| `rm_stats_ljung_box_f32` | `LjungBox` |
| `rm_stats_running_moments_init` | `RunningMomentsInit` |
| `rm_stats_running_moments_init_f32` | `RunningMomentsInit` |
| `rm_stats_running_moments_push` | `RunningMomentsPush` |
| `rm_stats_running_moments_push_f32` | `RunningMomentsPush` |
| `rm_stats_running_moments_push_array` | `RunningMomentsPushArray` |
| `rm_stats_running_moments_push_array_f32` | `RunningMomentsPushArray` |
| `rm_stats_running_moments_merge` | `RunningMomentsMerge` |
| `rm_stats_running_moments_merge_f32` | `RunningMomentsMerge` |
| `rm_stats_running_moments_count` | `RunningMomentsCount` |
| `rm_stats_running_moments_count_f32` | `RunningMomentsCount` |
| `rm_stats_running_moments_mean` | `RunningMomentsMean` |
| `rm_stats_running_moments_mean_f32` | `RunningMomentsMean` |
| `rm_stats_running_moments_variance` | `RunningMomentsVariance` |
| `rm_stats_running_moments_variance_f32` | `RunningMomentsVariance` |
| `rm_stats_running_moments_variance_population` | `RunningMomentsVariancePopulation` |
| `rm_stats_running_moments_variance_population_f32` | `RunningMomentsVariancePopulation` |
| `rm_stats_running_moments_standard_deviation` | `RunningMomentsStandardDeviation` |
| `rm_stats_running_moments_standard_deviation_f32` | `RunningMomentsStandardDeviation` |
| `rm_stats_running_moments_standard_error` | `RunningMomentsStandardError` |
| `rm_stats_running_moments_standard_error_f32` | `RunningMomentsStandardError` |
| `rm_stats_running_moments_min` | `RunningMomentsMin` |
| `rm_stats_running_moments_min_f32` | `RunningMomentsMin` |
| `rm_stats_running_moments_max` | `RunningMomentsMax` |
| `rm_stats_running_moments_max_f32` | `RunningMomentsMax` |
| `rm_stats_running_moments_skewness` | `RunningMomentsSkewness` |
| `rm_stats_running_moments_skewness_f32` | `RunningMomentsSkewness` |
| `rm_stats_running_moments_kurtosis` | `RunningMomentsKurtosis` |
| `rm_stats_running_moments_kurtosis_f32` | `RunningMomentsKurtosis` |
| `rm_stats_running_weighted_init` | `RunningWeightedInit` |
| `rm_stats_running_weighted_init_f32` | `RunningWeightedInit` |
| `rm_stats_running_weighted_push` | `RunningWeightedPush` |
| `rm_stats_running_weighted_push_f32` | `RunningWeightedPush` |
| `rm_stats_running_weighted_push_array` | `RunningWeightedPushArray` |
| `rm_stats_running_weighted_push_array_f32` | `RunningWeightedPushArray` |
| `rm_stats_running_weighted_merge` | `RunningWeightedMerge` |
| `rm_stats_running_weighted_merge_f32` | `RunningWeightedMerge` |
| `rm_stats_running_weighted_count` | `RunningWeightedCount` |
| `rm_stats_running_weighted_count_f32` | `RunningWeightedCount` |
| `rm_stats_running_weighted_sum_of_weights` | `RunningWeightedSumOfWeights` |
| `rm_stats_running_weighted_sum_of_weights_f32` | `RunningWeightedSumOfWeights` |
| `rm_stats_running_weighted_mean` | `RunningWeightedMean` |
| `rm_stats_running_weighted_mean_f32` | `RunningWeightedMean` |
| `rm_stats_running_weighted_variance` | `RunningWeightedVariance` |
| `rm_stats_running_weighted_variance_f32` | `RunningWeightedVariance` |
| `rm_stats_running_covariance_init` | `RunningCovarianceInit` |
| `rm_stats_running_covariance_init_f32` | `RunningCovarianceInit` |
| `rm_stats_running_covariance_push` | `RunningCovariancePush` |
| `rm_stats_running_covariance_push_f32` | `RunningCovariancePush` |
| `rm_stats_running_covariance_push_array` | `RunningCovariancePushArray` |
| `rm_stats_running_covariance_push_array_f32` | `RunningCovariancePushArray` |
| `rm_stats_running_covariance_merge` | `RunningCovarianceMerge` |
| `rm_stats_running_covariance_merge_f32` | `RunningCovarianceMerge` |
| `rm_stats_running_covariance_count` | `RunningCovarianceCount` |
| `rm_stats_running_covariance_count_f32` | `RunningCovarianceCount` |
| `rm_stats_running_covariance_covariance` | `RunningCovarianceCovariance` |
| `rm_stats_running_covariance_covariance_f32` | `RunningCovarianceCovariance` |
| `rm_stats_running_covariance_correlation` | `RunningCovarianceCorrelation` |
| `rm_stats_running_covariance_correlation_f32` | `RunningCovarianceCorrelation` |
| `rm_stats_running_covariance_slope` | `RunningCovarianceSlope` |
| `rm_stats_running_covariance_slope_f32` | `RunningCovarianceSlope` |
| `rm_stats_running_covariance_intercept` | `RunningCovarianceIntercept` |
| `rm_stats_running_covariance_intercept_f32` | `RunningCovarianceIntercept` |
| `rm_stats_exponential_moments_init` | `ExponentialMomentsInit` |
| `rm_stats_exponential_moments_init_f32` | `ExponentialMomentsInit` |
| `rm_stats_exponential_moments_push` | `ExponentialMomentsPush` |
| `rm_stats_exponential_moments_push_f32` | `ExponentialMomentsPush` |
| `rm_stats_exponential_moments_push_array` | `ExponentialMomentsPushArray` |
| `rm_stats_exponential_moments_push_array_f32` | `ExponentialMomentsPushArray` |
| `rm_stats_exponential_moments_count` | `ExponentialMomentsCount` |
| `rm_stats_exponential_moments_count_f32` | `ExponentialMomentsCount` |
| `rm_stats_exponential_moments_mean` | `ExponentialMomentsMean` |
| `rm_stats_exponential_moments_mean_f32` | `ExponentialMomentsMean` |
| `rm_stats_exponential_moments_variance` | `ExponentialMomentsVariance` |
| `rm_stats_exponential_moments_variance_f32` | `ExponentialMomentsVariance` |
| `rm_stats_exponential_moments_standard_deviation` | `ExponentialMomentsStandardDeviation` |
| `rm_stats_exponential_moments_standard_deviation_f32` | `ExponentialMomentsStandardDeviation` |
| `rm_stats_t_test_one_sample` | `TTestOneSample` |
| `rm_stats_t_test_one_sample_f32` | `TTestOneSample` |
| `rm_stats_t_test_two_sample` | `TTestTwoSample` |
| `rm_stats_t_test_two_sample_f32` | `TTestTwoSample` |
| `rm_stats_t_test_paired` | `TTestPaired` |
| `rm_stats_t_test_paired_f32` | `TTestPaired` |
| `rm_stats_t_test_one_sample_from_summary` | `TTestOneSampleFromSummary` |
| `rm_stats_t_test_one_sample_from_summary_f32` | `TTestOneSampleFromSummary` |
| `rm_stats_t_test_two_sample_from_summary` | `TTestTwoSampleFromSummary` |
| `rm_stats_t_test_two_sample_from_summary_f32` | `TTestTwoSampleFromSummary` |
| `rm_stats_cohen_d` | `CohenD` |
| `rm_stats_cohen_d_f32` | `CohenD` |
| `rm_stats_hedges_g` | `HedgesG` |
| `rm_stats_hedges_g_f32` | `HedgesG` |
| `rm_stats_anova_one_way` | `AnovaOneWay` |
| `rm_stats_anova_one_way_f32` | `AnovaOneWay` |
| `rm_stats_anova_one_way_from_summary` | `AnovaOneWayFromSummary` |
| `rm_stats_anova_one_way_from_summary_f32` | `AnovaOneWayFromSummary` |
| `rm_stats_kruskal_wallis` | `KruskalWallis` |
| `rm_stats_kruskal_wallis_f32` | `KruskalWallis` |
| `rm_stats_f_test_variances` | `FTestVariances` |
| `rm_stats_f_test_variances_f32` | `FTestVariances` |
| `rm_stats_levene` | `Levene` |
| `rm_stats_levene_f32` | `Levene` |
| `rm_stats_brown_forsythe` | `BrownForsythe` |
| `rm_stats_brown_forsythe_f32` | `BrownForsythe` |
| `rm_stats_bartlett` | `Bartlett` |
| `rm_stats_bartlett_f32` | `Bartlett` |
| `rm_stats_bartlett_from_summary` | `BartlettFromSummary` |
| `rm_stats_bartlett_from_summary_f32` | `BartlettFromSummary` |
| `rm_stats_kolmogorov_sf` | `KolmogorovSf` |
| `rm_stats_kolmogorov_sf_f32` | `KolmogorovSf` |
| `rm_stats_kuiper_sf` | `KuiperSf` |
| `rm_stats_kuiper_sf_f32` | `KuiperSf` |
| `rm_stats_kolmogorov_exact_sf` | `KolmogorovExactSf` |
| `rm_stats_kolmogorov_exact_sf_f32` | `KolmogorovExactSf` |
| `rm_stats_anderson_darling_sf` | `AndersonDarlingSf` |
| `rm_stats_anderson_darling_sf_f32` | `AndersonDarlingSf` |
| `rm_stats_anderson_darling_sf_at` | `AndersonDarlingSfAt` |
| `rm_stats_anderson_darling_sf_at_f32` | `AndersonDarlingSfAt` |
| `rm_stats_kuiper_one_sample` | `KuiperOneSample` |
| `rm_stats_kuiper_one_sample_f32` | `KuiperOneSample` |
| `rm_stats_anderson_darling_one_sample` | `AndersonDarlingOneSample` |
| `rm_stats_anderson_darling_one_sample_f32` | `AndersonDarlingOneSample` |
| `rm_stats_ks_one_sample` | `KsOneSample` |
| `rm_stats_ks_one_sample_f32` | `KsOneSample` |
| `rm_stats_ks_two_sample` | `KsTwoSample` |
| `rm_stats_ks_two_sample_f32` | `KsTwoSample` |
| `rm_stats_kuiper_two_sample` | `KuiperTwoSample` |
| `rm_stats_kuiper_two_sample_f32` | `KuiperTwoSample` |
| `rm_stats_anderson_darling_k_sample` | `AndersonDarlingKSample` |
| `rm_stats_anderson_darling_k_sample_f32` | `AndersonDarlingKSample` |
| `rm_stats_kaplan_meier` | `KaplanMeier` |
| `rm_stats_kaplan_meier_f32` | `KaplanMeier` |
| `rm_stats_kaplan_meier_at` | `KaplanMeierAt` |
| `rm_stats_kaplan_meier_at_f32` | `KaplanMeierAt` |
| `rm_stats_kaplan_meier_quantile` | `KaplanMeierQuantile` |
| `rm_stats_kaplan_meier_quantile_f32` | `KaplanMeierQuantile` |
| `rm_stats_kaplan_meier_mean` | `KaplanMeierMean` |
| `rm_stats_kaplan_meier_mean_f32` | `KaplanMeierMean` |
| `rm_stats_kaplan_meier_interval` | `KaplanMeierInterval` |
| `rm_stats_kaplan_meier_interval_f32` | `KaplanMeierInterval` |
| `rm_stats_logrank_test` | `LogrankTest` |
| `rm_stats_logrank_test_f32` | `LogrankTest` |
| `rm_stats_generalized_kendall` | `GeneralizedKendall` |
| `rm_stats_generalized_kendall_f32` | `GeneralizedKendall` |
| `rm_stats_chi_square_gof` | `ChiSquareGof` |
| `rm_stats_chi_square_gof_f32` | `ChiSquareGof` (`float` overload) |
| `rm_stats_chi_square_gof_uniform` | `ChiSquareGofUniform` |
| `rm_stats_chi_square_gof_uniform_f32` | `ChiSquareGofUniform` (`float` overload) |
| `rm_stats_chi_square_independence` | `ChiSquareIndependence` |
| `rm_stats_chi_square_independence_f32` | `ChiSquareIndependence` (`float` overload) |
| `rm_stats_g_test_gof` | `GTestGof` |
| `rm_stats_g_test_gof_f32` | `GTestGof` (`float` overload) |
| `rm_stats_g_test_independence` | `GTestIndependence` |
| `rm_stats_g_test_independence_f32` | `GTestIndependence` (`float` overload) |
| `rm_stats_expected_counts` | `ExpectedCounts` |
| `rm_stats_expected_counts_f32` | `ExpectedCounts` (`float` overload) |
| `rm_stats_cramers_v` | `CramersV` |
| `rm_stats_cramers_v_f32` | `CramersV` (`float` overload) |
| `rm_stats_phi_coefficient` | `PhiCoefficient` |
| `rm_stats_phi_coefficient_f32` | `PhiCoefficient` (`float` overload) |
| `rm_stats_mcnemar` | `Mcnemar` |
| `rm_stats_mcnemar_f32` | `Mcnemar` (`float` overload) |
| `rm_stats_p_adjust` | `PAdjust` |
| `rm_stats_p_adjust_f32` | `PAdjust` (`float` overload) |
| `rm_stats_reject` | `Reject` |
| `rm_stats_reject_f32` | `Reject` (`float` overload) |
| `rm_stats_error_kind` | `Stats.ErrorKind(int code)` |
| `rm_stats_error_kind_name` | `Stats.ErrorKindName(int code)` |
| `rm_stats_version` | `Stats.Version()` |
| `rm_stats_fit_work_len` | `Stats.FitWorkLen(nuint n, nuint p)` |
| `rm_stats_theil_sen_work_len` | `Stats.TheilSenWorkLen(nuint n)` |
| `rm_stats_ks_one_sample_work_len` | `Stats.KsOneSampleWorkLen(nuint n)` |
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

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
