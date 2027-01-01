# Visual Basic descriptive statistics

**Languages:** [Rust](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/vb/README.md)

This library helps programs describe a set of numbers and compare two sets.
It finds typical values, spread, ranks, correlations and test probabilities.
This page is for VB.NET on .NET 10 or newer. A Visual Basic program calls the assembly `RiceMath.DescriptiveStats` of the page [C# and .NET](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/csharp/README.md). The calls are the static methods of the class `Stats`.

VBA in Office is not covered by this page. For Excel, use the page [Excel](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/excel.md).

## Install

Use .NET 10 or newer.

```sh
dotnet add package RiceMath.DescriptiveStats --version 0.1.2
```

If the registry does not have this version, build it from the source:

```sh
cargo build --release -p ricemath-descriptive-stats-capi
export RICEMATH_DESCRIPTIVE_STATS_LIB="$PWD/target/release/libricemath_descriptive_stats_capi.so"
```

In the project file of your program, add a project reference to the assembly. Give the path of the file in the copy:

```xml
<ItemGroup>
  <ProjectReference Include="path/to/csharp/src/RiceMath.DescriptiveStats.csproj" />
</ItemGroup>
```

The environment variable `RICEMATH_DESCRIPTIVE_STATS_LIB` names the C library file. On macOS the file is `libricemath_descriptive_stats_capi.dylib`. On Windows it is `ricemath_descriptive_stats_capi.dll`.
When the library is not found, the error names the variable.

## Complete example

Save this as `Program.vb`:

```vb
Imports System
Imports RiceMath.DescriptiveStats

Module Example
    Sub Main()
        Dim data As Double() = {4, 1, 3, 2}
        Console.WriteLine("mean: " & Stats.Mean(data).ToString(Globalization.CultureInfo.InvariantCulture))
        Console.WriteLine("quantile: " & Stats.Quantile(data, 0.75, 6).ToString(Globalization.CultureInfo.InvariantCulture))
        Try
            Stats.Mean(New Double() {})
        Catch failure As StatsException
            Console.WriteLine(failure.Kind.ToString() & ": " & failure.Field & ": " & failure.Reason)
        End Try
    End Sub
End Module
```

Output:

```text
mean: 2.5
quantile: 3.25
InvalidInput: data: has too few values
```

## How to read an error

A failed calculation throws a `StatsException`. No method returns a status code.
Its `Kind` is one of `StatsErrorKind`: `InvalidInput`, `NoValue`, `NullPointer`, `Panic` or `UnknownError`.
`Field` names the argument and `Reason` tells why the call failed.
After the exception, the program keeps running and a later call works as usual.

```vb
Try
    Stats.Mean(New Double() {Double.NaN})
Catch failure As StatsException
    Console.WriteLine(failure.Kind.ToString() & ": " & failure.Field)
End Try
```

A table of counts that does not have four values throws an `ArgumentException`.

## How to read a result

A test method returns a structure, for example `TestResult` with `Statistic` and `PValue`. A method for an interval returns `Interval` with `Lower` and `Upper`.
Each method also has a `Single` form for arrays of `Single`. Its result types end in `F32`.
Some results hold a standard error, for example `StandardError` of `TTestResult`. It has the same unit as the estimate.
Inputs are not changed, except the data of a call that sorts and the output buffers.

## Functions

The table has one line for each function. The sections below give the plain words for each function. Option inputs are whole-number codes as on the page [C# and .NET](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/csharp/README.md): see its section Functions.

Not in this language: from_number, number, from_f64, to_f64, abs, min, max, floor, mul_add, sqrt, exp, ln, ln_gamma, erfc, total_cmp, is_nan, is_finite, kaplan_meier, kaplan_meier_at, kaplan_meier_quantile, kaplan_meier_mean, kaplan_meier_interval, logrank_test, generalized_kendall

| Function | Call in Visual Basic |
| --- | --- |
| `PearsonTest` | `Stats.PearsonTest` |
| `SpearmanTest` | `Stats.SpearmanTest` |
| `Pearson` | `Stats.Pearson` |
| `Spearman` | `Stats.Spearman` |
| `KendallTauB` | `Stats.KendallTauB` |
| `KendallTauBMerge` | `Stats.KendallTauBMerge` |
| `FisherExact` | `Stats.FisherExact` |
| `FisherConditionalOddsRatio` | `Stats.FisherConditionalOddsRatio` |
| `FisherOddsRatioInterval` | `Stats.FisherOddsRatioInterval` |
| `MannWhitney` | `Stats.MannWhitney` |
| `Mean` | `Stats.Mean` |
| `Variance` | `Stats.Variance` |
| `Skewness` | `Stats.Skewness` |
| `Kurtosis` | `Stats.Kurtosis` |
| `WeightedMean` | `Stats.WeightedMean` |
| `WeightedVariance` | `Stats.WeightedVariance` |
| `WeightedVarianceFrequency` | `Stats.WeightedVarianceFrequency` |
| `WeightedVarianceReliability` | `Stats.WeightedVarianceReliability` |
| `SortValues` | `Stats.SortValues` |
| `Median` | `Stats.Median` |
| `Rank` | `Stats.Rank` |
| `TrimmedMean` | `Stats.TrimmedMean` |
| `WinsorizedMean` | `Stats.WinsorizedMean` |
| `HodgesLehmann` | `Stats.HodgesLehmann` |
| `HodgesLehmannShift` | `Stats.HodgesLehmannShift` |
| `Quantile` | `Stats.Quantile` |
| `QuantileSorted` | `Stats.QuantileSorted` |
| `Iqr` | `Stats.Iqr` |
| `WeightedQuantile` | `Stats.WeightedQuantile` |
| `WeightedQuantileSorted` | `Stats.WeightedQuantileSorted` |
| `WeightedMedian` | `Stats.WeightedMedian` |
| `Mad` | `Stats.Mad` |
| `MadNormal` | `Stats.MadNormal` |
| `Sn` | `Stats.Sn` |
| `Qn` | `Stats.Qn` |
| `Wilcoxon` | `Stats.Wilcoxon` |
| `TTestOneSample` | `Stats.TTestOneSample` |
| `TTestTwoSample` | `Stats.TTestTwoSample` |
| `TTestPaired` | `Stats.TTestPaired` |
| `TTestOneSampleFromSummary` | `Stats.TTestOneSampleFromSummary` |
| `TTestTwoSampleFromSummary` | `Stats.TTestTwoSampleFromSummary` |
| `CohenD` | `Stats.CohenD` |
| `HedgesG` | `Stats.HedgesG` |
| `AnovaOneWay` | `Stats.AnovaOneWay` |
| `AnovaOneWayFromSummary` | `Stats.AnovaOneWayFromSummary` |
| `KruskalWallis` | `Stats.KruskalWallis` |
| `FTestVariances` | `Stats.FTestVariances` |
| `Levene` | `Stats.Levene` |
| `BrownForsythe` | `Stats.BrownForsythe` |
| `Bartlett` | `Stats.Bartlett` |
| `BartlettFromSummary` | `Stats.BartlettFromSummary` |
| `RatioOfMeans` | `Stats.RatioOfMeans` |
| `RatioOfMeansFromSummary` | `Stats.RatioOfMeansFromSummary` |
| `RatioOfMeansPaired` | `Stats.RatioOfMeansPaired` |
| `ChiSquareGof` | `Stats.ChiSquareGof` |
| `ChiSquareGofUniform` | `Stats.ChiSquareGofUniform` |
| `ChiSquareIndependence` | `Stats.ChiSquareIndependence` |
| `GTestGof` | `Stats.GTestGof` |
| `GTestIndependence` | `Stats.GTestIndependence` |
| `ExpectedCounts` | `Stats.ExpectedCounts` |
| `CramersV` | `Stats.CramersV` |
| `PhiCoefficient` | `Stats.PhiCoefficient` |
| `Mcnemar` | `Stats.Mcnemar` |
| `PAdjust` | `Stats.PAdjust` |
| `Reject` | `Stats.Reject` |

### PearsonTest

**In plain words:** Check for evidence of a straight-line association between two measurements. Use this when you need a p-value as well as the strength of the relation.

### SpearmanTest

**In plain words:** Check for evidence that two measurements tend to move in the same direction. Use this when you need a p-value for a rank-based relation.

### Pearson

**In plain words:** Measure how closely two measurements follow a straight-line relation. Use this for paired values such as temperature and length.

### Spearman

**In plain words:** Measure whether larger values of one measurement tend to go with larger values of another. Use this when the relation can bend but keeps the same direction.

### KendallTauB

**In plain words:** Measure whether pairs agree about the ordering of two measurements. Use this when ties must be included in a rank comparison.

### KendallTauBMerge

**In plain words:** Measure agreement in the ordering of two measurements for a larger sample. Use this when comparing every pair would take too long.

### FisherExact

**In plain words:** Check whether two categories are associated in a table of counts. Use this to compare event rates in two groups, including small groups.

### FisherConditionalOddsRatio

**In plain words:** Estimate how much the odds differ between two groups while keeping the table totals fixed. Use this when you need the estimate that matches a conditional table analysis.

### FisherOddsRatioInterval

**In plain words:** Find bounds for the odds ratio between two groups. Use these bounds to show uncertainty in a table-based comparison.

### MannWhitney

**In plain words:** Check whether values in one independent group tend to be larger than values in another. Use this to compare two groups without assuming a bell-shaped distribution.

### Mean

**In plain words:** Find the average measurement. Use this to describe the overall level when all observations should count equally.

### Variance

**In plain words:** Measure how widely your measurements vary around their average. Use the corrected choice to estimate spread in a larger population.

### Skewness

**In plain words:** Check whether one side of your measurements stretches farther than the other. Use this to describe an uneven distribution.

### Kurtosis

**In plain words:** Measure how strongly the tails of your measurements differ from a bell-shaped distribution. Use this to describe the influence of unusually distant values.

### WeightedMean

**In plain words:** Find an average when observations have different weights. Use this when some measurements must contribute more than others.

### WeightedVariance

**In plain words:** Measure spread when observations have different weights. Use this to describe the supplied weighted data without a sample correction.

### WeightedVarianceFrequency

**In plain words:** Estimate spread when weights describe how often observations occur. Use this for data collected as values and counts.

### WeightedVarianceReliability

**In plain words:** Estimate spread when weights describe the relative reliability of measurements. Use this when more reliable measurements have more influence.

### SortValues

**In plain words:** Put measurements in order from smallest to largest. Use this before you inspect a list or call a function that needs sorted values.

### Median

**In plain words:** Find a typical middle value. Use this when a few very large or small measurements could distort an average.

### Rank

**In plain words:** Find where each measurement stands in a sorted list. Choose how equal values share their positions.

### TrimmedMean

**In plain words:** Find an average after removing the smallest and largest observations. Use this to reduce the effect of extreme values.

### WinsorizedMean

**In plain words:** Find an average after limiting the effect of the smallest and largest observations. Use this when you want to keep the observation count.

### HodgesLehmann

**In plain words:** Find a typical value from the centres of pairs of observations. Use this as an alternative to the mean when extremes are a concern.

### HodgesLehmannShift

**In plain words:** Estimate how far one group lies above another. Use this to describe a difference in typical values with less influence from extremes.

### Quantile

**In plain words:** Find a value at a chosen point in a sorted sample. Use this for a delivery-time percentile or a lower or upper quartile.

### QuantileSorted

**In plain words:** Find a percentile when your measurements are already in order. This avoids sorting them again.

### Iqr

**In plain words:** Measure the width of the middle half of your measurements. Use this to describe spread when extreme values are a concern.

### WeightedQuantile

**In plain words:** Find a percentile when observations have different weights. Use this when some observations must count more than others.

### WeightedQuantileSorted

**In plain words:** Find a percentile when observations have different weights. Use this when some observations must count more than others.

### WeightedMedian

**In plain words:** Find a middle value when observations have different weights. Use this when some observations must count more than others.

### Mad

**In plain words:** Measure a typical distance from the middle of your observations. Use this for spread when a few extreme values could dominate variance.

### MadNormal

**In plain words:** Measure spread with less influence from extremes, on the standard-deviation scale of bell-shaped data. Use this when you want to compare that spread with a standard deviation.

### Sn

**In plain words:** Measure spread from typical distances between observations. Use this when extreme values and an uneven distribution make distance from one centre less useful.

### Qn

**In plain words:** Measure spread from the smaller distances between pairs of observations. Use this as another spread measure that resists extreme values.

### Wilcoxon

**In plain words:** Check whether paired measurements tend to increase or decrease. Use this for before-and-after differences from the same subjects.

### TTestOneSample

**In plain words:** Check whether the average of one group of measurements differs from a value that you expected. Use this to compare a batch against a target, and read the interval for the size of the gap.

### TTestTwoSample

**In plain words:** Check whether the averages of two independent groups differ. Use this to compare two batches, and read the interval for the size of the difference.

### TTestPaired

**In plain words:** Check whether paired measurements changed on average, for example before and after a treatment on the same samples. Use this when each value of one list belongs to the same item as the value of the other list.

### TTestOneSampleFromSummary

**In plain words:** Run the one-sample t test when you only have the mean, the standard deviation and the count, as a paper often gives them.

### TTestTwoSampleFromSummary

**In plain words:** Run the two-sample t test when you only have the mean, the standard deviation and the count of each group, as a paper often gives them.

### CohenD

**In plain words:** Measure how big the difference between two groups is, in units of their spread. Use this next to a p-value, which does not say how large an effect is.

### HedgesG

**In plain words:** Measure the size of the difference between two groups in units of their spread, with a small-sample correction. Use this instead of Cohen's d when the groups are small.

### AnovaOneWay

**In plain words:** Check whether three or more groups share the same average. Use this after a two-group comparison when you have more groups.

### AnovaOneWayFromSummary

**In plain words:** Check whether three or more groups share the same average when you only have each group's count, average and spread. Use this when the raw measurements are not at hand.

### KruskalWallis

**In plain words:** Check whether three or more groups tend to have larger or smaller values than each other, using ranks. Use this when the groups are not bell-shaped or the data are ordered.

### FTestVariances

**In plain words:** Compare the spread of two samples with the F test. Use it when you want to know whether two groups have the same variance; it is sensitive to data that are not bell-shaped.

### Levene

**In plain words:** Check whether several groups have the same spread. Choose the centre of each group: the mean, the median or a trimmed mean.

### BrownForsythe

**In plain words:** Check whether several groups have the same spread, with the median as the centre of each group. It is the Levene test with the median.

### Bartlett

**In plain words:** Check whether several groups have the same variance with Bartlett's test. It is sensitive to data that are not bell-shaped.

### BartlettFromSummary

**In plain words:** Run Bartlett's test when you have only the size and the variance of each group.

### RatioOfMeans

**In plain words:** Give honest limits for the ratio of the means of two independent groups, for example a treated and a control group. Use it when the usual `ratio +/- error` could mislead because the mean of the second group is uncertain.

### RatioOfMeansFromSummary

**In plain words:** Give honest limits for the ratio of two means when you only have the mean, the standard deviation and the count of each group, as a paper often gives them.

### RatioOfMeansPaired

**In plain words:** Give honest limits for the ratio of the means of paired measurements, for example the same items before and after a treatment.

### ChiSquareGof

**In plain words:** Check whether counts in classes match the counts that you expected. Use this to test a model for the shares of the classes.

### ChiSquareGofUniform

**In plain words:** Check whether counts in classes are spread evenly. Use this to test for equal shares, for example the faces of a die.

### ChiSquareIndependence

**In plain words:** Check whether the rows and the columns of a table of counts are independent. Use this to compare how a count splits across groups.

### GTestGof

**In plain words:** Check whether counts in classes match the counts that you expected, with the likelihood-ratio form. Use this when you prefer G to chi-square.

### GTestIndependence

**In plain words:** Check whether the rows and the columns of a table of counts are independent, with the likelihood-ratio form. Use this when you prefer G to chi-square.

### ExpectedCounts

**In plain words:** Compute the counts that a table would hold if its rows and columns were independent. Use this to see which cells differ most from independence.

### CramersV

**In plain words:** Measure how strongly the rows and the columns of a table of counts are associated. Use this to compare association across tables of different sizes.

### PhiCoefficient

**In plain words:** Measure the association of two yes/no variables, with a sign. Use this for a two-by-two table of counts.

### Mcnemar

**In plain words:** Check whether paired yes/no results changed in one direction more than in the other. Use this for before-and-after data on the same subjects.

### PAdjust

**In plain words:** Correct many p-values at once, so that false findings stay under control. Use Bonferroni, Sidak, Holm or Holm-Sidak to control the chance of any false finding; use Benjamini-Hochberg or Benjamini-Yekutieli to control the share of false findings.

### Reject

**In plain words:** Decide which tests stay significant after the correction, at a level you choose. It uses the same methods as `p_adjust`, applied to the p-values directly, and returns how many tests are rejected.

## Release notes

No release yet. The Visual Basic page and its tests are in this repository.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->