# Ada package ricemath_descriptive_stats

**Languages:** [Rust](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/pages/under-construction.md#vb)

## What it does

This library describes measurements, compares groups and measures how values vary together. It is a native Ada 2022 port. It has no other dependency. An error is a value in the result, not an exception.

## Install

The library is not in the Alire index yet. Use a copy of this repository:

```sh
git clone https://github.com/ricemath/ricemath-descriptive-stats.git
```

Then, in your own crate, add the library with Alire and the path of the copy:

```sh
alr with ricemath_descriptive_stats --use=<path of the copy>/ada
```

Or build the project file `ada/ricemath_descriptive_stats.gpr` with `gprbuild` in the copy:

```sh
gprbuild -P ada/ricemath_descriptive_stats.gpr
```

Add `with Ricemath_Descriptive_Stats.Order;` and the other child packages that you need.

## Use

Each child package is generic over the float type. Make one instance for each type, for example `package Ord is new Ricemath_Descriptive_Stats.Order (Long_Float);`. The names `Error`, `Alternative`, `Method`, `Zero_Method`, `Tie_Method` and `Quantile_Type` are in the root package. `Display (Fault)` gives the text of an error.

Every call that needs space takes it from you: pass a `Scratch` vector of the size that the section names. Slices may have any positive lower bound.

Units: U is the unit of the data. A correlation or a test p value has no unit. Counts and ranks have no unit.

## Errors

A call returns a `Result` with a `Fault` of kind `Ok`, `Invalid_Input` or `No_Value`. `Invalid_Input` names the argument and the reason. `No_Value` means that the input is valid but no finite answer exists. `Display (Fault)` gives, for example, `invalid input data: has too few values`.

## Functions

### Sort_Values

**In plain words:** Put measurements in order from smallest to largest. Use this before you inspect a list or call a function that needs sorted values.

**Ada call:** in `Ricemath_Descriptive_Stats.Order`: `procedure Sort_Values (Data : in out Vector; Fault : out Error)`

**Inputs:** `Data`: the values, sorted in place.

**Units:** Data unit. Empty data is allowed.

**Result:** `Data` in ascending order; `Fault.Kind` is `Ok`.

**It fails when:** A value is NaN or infinite, or the length is not exact in the type.

**Method:** see `docs/pages/functions.md` for the formula.

**Example:** `Sort_Values (Data, Fault);`

### Median

**In plain words:** Find a typical middle value. Use this when a few very large or small measurements could distort an average.

**Ada call:** in `Ricemath_Descriptive_Stats.Order`: `function Median (Data : in out Vector) return Result`

**Inputs:** `Data`: at least one finite value; sorted in place.

**Units:** Data unit.

**Result:** `Result.Value`, the middle value.

**It fails when:** Data is empty, or a value is not finite.

**Method:** see `docs/pages/functions.md` for the formula.

**Example:** `R := Median (Data);`

### Rank

**In plain words:** Find where each measurement stands in a sorted list. Choose how equal values share their positions.

**Ada call:** in `Ricemath_Descriptive_Stats.Order`: `procedure Rank (Data : Vector; Method : Tie_Method; Work : in out Positions; Out_Data : in out Vector; Fault : out Error)`

**Inputs:** `Data`: values. `Method`: `Average`, `Min`, `Max`, `Dense` or `Ordinal`. `Work`: n positions. `Out_Data`: n slots.

**Units:** Ranks have no unit.

**Result:** The ranks in the first n slots of `Out_Data`.

**It fails when:** Data is empty or not finite, or `Work` or `Out_Data` is too short.

**Method:** see `docs/pages/functions.md` for the formula.

**Example:** `Rank (Data, Average, Work, Ranks, Fault);`

### Quantile

**In plain words:** Find a value at a chosen point in a sorted sample. Use this for a delivery-time percentile or a lower or upper quartile.

**Ada call:** in `Ricemath_Descriptive_Stats.Quantile`: `function Quantile (Data : in out Vector; P : Real; Kind : Quantile_Type) return Result`

**Inputs:** `Data`: values, sorted in place. `P`: a probability in [0, 1]. `Kind`: `Type_1` to `Type_9`.

**Units:** Data unit.

**Result:** `Result.Value`.

**It fails when:** Data is not valid, or `P` is outside [0, 1].

**Method:** see `docs/pages/functions.md` for the formula.

**Example:** `R := Quantile (Data, 0.25, Type_7);`

### Quantile_Sorted

**In plain words:** Find a percentile when your measurements are already in order. This avoids sorting them again.

**Ada call:** in `Ricemath_Descriptive_Stats.Quantile`: `function Quantile_Sorted (Sorted : Vector; P : Real; Kind : Quantile_Type) return Result`

**Inputs:** `Sorted`: ascending values. `P` and `Kind` as for `Quantile`.

**Units:** Data unit.

**Result:** `Result.Value`; the slice is not changed.

**It fails when:** Data is not valid or not ascending, or `P` is outside [0, 1].

**Method:** see `docs/pages/functions.md` for the formula.

**Example:** `R := Quantile_Sorted (Sorted, 0.5, Type_7);`

### Iqr

**In plain words:** Measure the width of the middle half of your measurements. Use this to describe spread when extreme values are a concern.

**Ada call:** in `Ricemath_Descriptive_Stats.Quantile`: `function Iqr (Data : in out Vector; Kind : Quantile_Type) return Result`

**Inputs:** `Data`: values, sorted in place. `Kind`: the quantile type.

**Units:** Data unit.

**Result:** The third quartile minus the first quartile.

**It fails when:** Data is not valid, or the range is too large for the type.

**Method:** see `docs/pages/functions.md` for the formula.

**Example:** `R := Iqr (Data, Type_7);`

### Trimmed_Mean

**In plain words:** Find an average after removing the smallest and largest observations. Use this to reduce the effect of extreme values.

**Ada call:** in `Ricemath_Descriptive_Stats.Location`: `function Trimmed_Mean (Data : in out Vector; Proportion : Real) return Result`

**Inputs:** `Data`: values, sorted in place. `Proportion`: the cut at each end, in [0, 1/2).

**Units:** Data unit.

**Result:** `Result.Value`.

**It fails when:** Data is not valid, or `Proportion` is out of range.

**Method:** see `docs/pages/functions.md` for the formula.

**Example:** `R := Trimmed_Mean (Data, 0.1);`

### Winsorized_Mean

**In plain words:** Find an average after limiting the effect of the smallest and largest observations. Use this when you want to keep the observation count.

**Ada call:** in `Ricemath_Descriptive_Stats.Location`: `function Winsorized_Mean (Data : in out Vector; Proportion : Real) return Result`

**Inputs:** As for `Trimmed_Mean`.

**Units:** Data unit.

**Result:** `Result.Value`.

**It fails when:** Data is not valid, or `Proportion` is out of range.

**Method:** see `docs/pages/functions.md` for the formula.

**Example:** `R := Winsorized_Mean (Data, 0.1);`

### Hodges_Lehmann

**In plain words:** Find a typical value from the centres of pairs of observations. Use this as an alternative to the mean when extremes are a concern.

**Ada call:** in `Ricemath_Descriptive_Stats.Location`: `function Hodges_Lehmann (Data : Vector; Scratch : in out Vector) return Result`

**Inputs:** `Data`: values. `Scratch`: n(n+1)/2 slots.

**Units:** Data unit.

**Result:** `Result.Value`.

**It fails when:** Data is not valid, or `Scratch` is too short.

**Method:** see `docs/pages/functions.md` for the formula.

**Example:** `R := Hodges_Lehmann (Data, Scratch);`

### Hodges_Lehmann_Shift

**In plain words:** Estimate how far one group lies above another. Use this to describe a difference in typical values with less influence from extremes.

**Ada call:** in `Ricemath_Descriptive_Stats.Location`: `function Hodges_Lehmann_Shift (X, Y : Vector; Scratch : in out Vector) return Result`

**Inputs:** `X`, `Y`: the two groups. `Scratch`: one slot for each pair.

**Units:** Data unit.

**Result:** `Result.Value`; positive when X lies above Y.

**It fails when:** A group is not valid, or `Scratch` is too short.

**Method:** see `docs/pages/functions.md` for the formula.

**Example:** `R := Hodges_Lehmann_Shift (X, Y, Scratch);`

### Mad

**In plain words:** Measure a typical distance from the middle of your observations. Use this for spread when a few extreme values could dominate variance.

**Ada call:** in `Ricemath_Descriptive_Stats.Scale`: `function Mad (Data : in out Vector; Scratch : in out Vector) return Result`

**Inputs:** `Data`: at least one value. `Scratch`: n slots.

**Units:** Data unit.

**Result:** `Result.Value`.

**It fails when:** Data is not valid, or `Scratch` is shorter than n.

**Method:** see `docs/pages/functions.md` for the formula.

**Example:** `R := Mad (Data, Scratch);`

### Mad_Normal

**In plain words:** Measure spread with less influence from extremes, on the standard-deviation scale of bell-shaped data. Use this when you want to compare that spread with a standard deviation.

**Ada call:** in `Ricemath_Descriptive_Stats.Scale`: `function Mad_Normal (Data : in out Vector; Scratch : in out Vector) return Result`

**Inputs:** As for `Mad`.

**Units:** Data unit.

**Result:** `Result.Value`, scaled to match a standard deviation.

**It fails when:** As for `Mad`, or the result is not finite.

**Method:** see `docs/pages/functions.md` for the formula.

**Example:** `R := Mad_Normal (Data, Scratch);`

### Sn

**In plain words:** Measure spread from typical distances between observations. Use this when extreme values and an uneven distribution make distance from one centre less useful.

**Ada call:** in `Ricemath_Descriptive_Stats.Scale`: `function Sn (Data : Vector; Scratch : in out Vector) return Result`

**Inputs:** `Data`: at least two values. `Scratch`: 2n slots.

**Units:** Data unit.

**Result:** `Result.Value`.

**It fails when:** Data is not valid, or `Scratch` is shorter than 2n.

**Method:** see `docs/pages/functions.md` for the formula.

**Example:** `R := Sn (Data, Scratch);`

### Qn

**In plain words:** Measure spread from the smaller distances between pairs of observations. Use this as another spread measure that resists extreme values.

**Ada call:** in `Ricemath_Descriptive_Stats.Scale`: `function Qn (Data : Vector; Scratch : in out Vector) return Result`

**Inputs:** `Data`: at least two values. `Scratch`: n(n-1)/2 slots.

**Units:** Data unit.

**Result:** `Result.Value`.

**It fails when:** Data is not valid, or `Scratch` is too short.

**Method:** see `docs/pages/functions.md` for the formula.

**Example:** `R := Qn (Data, Scratch);`

### Pearson

**In plain words:** Measure how closely two measurements follow a straight-line relation. Use this for paired values such as temperature and length.

**Ada call:** in `Ricemath_Descriptive_Stats.Correlation`: `function Pearson (X, Y : Vector) return Result`

**Inputs:** `X`, `Y`: two values or more, equal length.

**Units:** No unit; X and Y may differ in unit.

**Result:** `Result.Statistic` is r.

**It fails when:** A length differs or a value is not finite; no value if a variance is zero.

**Method:** see `docs/pages/functions.md` for the formula.

**Example:** `R := Pearson (X, Y);`

### Spearman

**In plain words:** Measure whether larger values of one measurement tend to go with larger values of another. Use this when the relation can bend but keeps the same direction.

**Ada call:** in `Ricemath_Descriptive_Stats.Correlation`: `function Spearman (X, Y : Vector; Scratch : in out Vector) return Result`

**Inputs:** `X`, `Y`: as for `Pearson`. `Scratch`: 3n slots.

**Units:** No unit.

**Result:** `Result.Statistic` is rho.

**It fails when:** As for `Pearson`, or `Scratch` is too short.

**Method:** see `docs/pages/functions.md` for the formula.

**Example:** `R := Spearman (X, Y, Scratch);`

### Kendall_Tau_B

**In plain words:** Measure whether pairs agree about the ordering of two measurements. Use this when ties must be included in a rank comparison.

**Ada call:** in `Ricemath_Descriptive_Stats.Correlation`: `function Kendall_Tau_B (X, Y : Vector) return Result`

**Inputs:** `X`, `Y`: as for `Pearson`. The work grows with n squared.

**Units:** No unit.

**Result:** `Result.Statistic` is tau-b.

**It fails when:** As for `Pearson`; no value if all values tie.

**Method:** see `docs/pages/functions.md` for the formula.

**Example:** `R := Kendall_Tau_B (X, Y);`

### Kendall_Tau_B_Merge

**In plain words:** Measure agreement in the ordering of two measurements for a larger sample. Use this when comparing every pair would take too long.

**Ada call:** in `Ricemath_Descriptive_Stats.Correlation`: `function Kendall_Tau_B_Merge (X, Y : Vector; Scratch : in out Vector) return Result`

**Inputs:** As for `Kendall_Tau_B`. `Scratch`: 3n slots.

**Units:** No unit.

**Result:** `Result.Statistic` is tau-b, the same value in n log n time.

**It fails when:** As for `Kendall_Tau_B`, or `Scratch` is too short.

**Method:** see `docs/pages/functions.md` for the formula.

**Example:** `R := Kendall_Tau_B_Merge (X, Y, Scratch);`

### Pearson_Test

**In plain words:** Check for evidence of a straight-line association between two measurements. Use this when you need a p-value as well as the strength of the relation.

**Ada call:** in `Ricemath_Descriptive_Stats.Correlation`: `function Pearson_Test (X, Y : Vector; Alt : Alternative) return Result`

**Inputs:** `X`, `Y`: three values or more. `Alt`: `Two_Sided`, `Less` or `Greater`.

**Units:** No unit.

**Result:** `Result.Statistic` is r; `Result.P_Value` is in [0, 1].

**It fails when:** As for `Pearson`, or there are fewer than three values.

**Method:** see `docs/pages/functions.md` for the formula.

**Example:** `R := Pearson_Test (X, Y, Two_Sided);`

### Spearman_Test

**In plain words:** Check for evidence that two measurements tend to move in the same direction. Use this when you need a p-value for a rank-based relation.

**Ada call:** in `Ricemath_Descriptive_Stats.Correlation`: `function Spearman_Test (X, Y : Vector; Alt : Alternative; Scratch : in out Vector) return Result`

**Inputs:** As for `Pearson_Test`. `Scratch`: 3n slots.

**Units:** No unit.

**Result:** `Result.Statistic` is rho; `Result.P_Value` is in [0, 1].

**It fails when:** As for `Spearman`, or there are fewer than three values.

**Method:** see `docs/pages/functions.md` for the formula.

**Example:** `R := Spearman_Test (X, Y, Greater, Scratch);`

### Fisher_Exact

**In plain words:** Check whether two categories are associated in a table of counts. Use this to compare event rates in two groups, including small groups.

**Ada call:** in `Ricemath_Descriptive_Stats.Fisher`: `function Fisher_Exact (Cells : Table; Alt : Alternative) return Result`

**Inputs:** `Cells`: the counts a, b, c, d of a two by two table, row by row.

**Units:** Counts have no unit.

**Result:** `Result.Statistic` is the odds ratio; `Result.P_Value` is in [0, 1].

**It fails when:** The total of the counts overflows or is too large for the type.

**Method:** see `docs/pages/functions.md` for the formula.

**Example:** `R := Fisher_Exact ([12, 5, 3, 10], Two_Sided);`

### Fisher_Conditional_Odds_Ratio

**In plain words:** Estimate how much the odds differ between two groups while keeping the table totals fixed. Use this when you need the estimate that matches a conditional table analysis.

**Ada call:** in `Ricemath_Descriptive_Stats.Fisher`: `function Fisher_Conditional_Odds_Ratio (Cells : Table) return Estimate_Result`

**Inputs:** `Cells`: the counts a, b, c, d, row by row.

**Units:** The odds ratio has no unit. The solver works in `Long_Float`; the result is rounded once to the type.

**Result:** `Estimate_Result.Value` is the odds ratio. It is zero or infinity at the end of the support, and NaN when a margin is zero.

**It fails when:** The total of the counts overflows or is too large for the type.

**Method:** see `docs/pages/functions.md` for the formula.

**Example:** `R := Fisher_Conditional_Odds_Ratio ([8, 2, 1, 5]);`

### Fisher_Odds_Ratio_Interval

**In plain words:** Find bounds for the odds ratio between two groups. Use these bounds to show uncertainty in a table-based comparison.

**Ada call:** in `Ricemath_Descriptive_Stats.Fisher`: `function Fisher_Odds_Ratio_Interval (Cells : Table; Confidence : Real; Alt : Alternative) return Interval_Result`

**Inputs:** `Cells`: the counts a, b, c, d. `Confidence`: a level above 0 and below 1. `Alt`: `Two_Sided`, `Less` or `Greater`.

**Units:** Bounds have no unit.

**Result:** `Interval_Result.Lower` and `Interval_Result.Upper`. `Less` starts at zero. `Greater` ends at infinity.

**It fails when:** The table is not valid, or `Confidence` is not finite and strictly between 0 and 1 (the error names `confidence`).

**Method:** see `docs/pages/functions.md` for the formula.

**Example:** `R := Fisher_Odds_Ratio_Interval ([8, 2, 1, 5], 0.95, Two_Sided);`

### Wilcoxon

**In plain words:** Check whether paired measurements tend to increase or decrease. Use this for before-and-after differences from the same subjects.

**Ada call:** in `Ricemath_Descriptive_Stats.Wilcoxon`: `function Wilcoxon (Data : Vector; Zero : Zero_Method; Alt : Alternative; How : Method; Continuity : Boolean; Scratch : in out Vector) return Outcome`

**Inputs:** `Data`: paired differences. `Zero`: `Wilcox`, `Pratt` or `Zsplit`. `How`: `Exact` or `Asymptotic`. `Scratch`: space for the exact count.

**Units:** Data unit for the input; the statistic is a sum of ranks.

**Result:** `Outcome.Value.Statistic` and `Outcome.Value.P_Value`.

**It fails when:** Data or `Scratch` is not valid, the exact rules fail, or no value remains.

**Method:** see `docs/pages/functions.md` for the formula.

**Example:** `O := Wilcoxon (D, Wilcox, Two_Sided, Exact, False, Scratch);`

### Mann_Whitney

**In plain words:** Check whether values in one independent group tend to be larger than values in another. Use this to compare two groups without assuming a bell-shaped distribution.

**Ada call:** in `Ricemath_Descriptive_Stats.Wilcoxon`: `function Mann_Whitney (X, Y : Vector; Alt : Alternative; How : Method; Continuity : Boolean; Scratch : in out Vector) return Outcome`

**Inputs:** `X`, `Y`: the two samples. `How`: `Exact` or `Asymptotic`. `Scratch`: at least m+n slots; `Exact` also needs floor(m n / 2) + 1.

**Units:** Data unit for the samples; the statistic U is a count of pairs.

**Result:** `Outcome.Value.Statistic` is U of `X`; `Outcome.Value.P_Value` is in [0, 1].

**It fails when:** A sample or `Scratch` is not valid, `Exact` is asked for pooled ties or too many arrangements, or the variance is zero.

**Method:** see `docs/pages/functions.md` for the formula.

**Example:** `O := Mann_Whitney (X, Y, Two_Sided, Exact, False, Scratch);`

### Ratio_Of_Means, Ratio_Of_Means_From_Summary and Ratio_Of_Means_Paired

**In plain words:** Give honest limits for the ratio of two sample means, mean(X) / mean(Y), from raw samples, from summary numbers or from paired samples. Use them when `ratio +/- error` could mislead.

**Ada call:** in the generic package `Ricemath_Descriptive_Stats.Ratio`: `function Ratio_Of_Means (X, Y : Vector; Variance : Variances; Confidence : Real) return Result`, `function Ratio_Of_Means_From_Summary (Mean1, SD1 : Real; N1 : Natural; Mean2, SD2 : Real; N2 : Natural; Variance : Variances; Confidence : Real) return Result` and `function Ratio_Of_Means_Paired (X, Y : Vector; Confidence : Real) return Result`. `Variances` is `Pooled` or `Welch`.

**Result:** `Result.Kind` is `Bounded`, `Outside`, `At_Most`, `At_Least`, `Unlimited` or `Failed` (then `Fault` says why). A limit that does not exist has no component in the record: `At_Most` has only `At_Most_Value`, `At_Least` has only `At_Least_Value`, `Unlimited` has none. `Bounded` and `Outside` have `Lower` and `Upper`. Read `Kind` first.

**It fails when:** a sample has fewer than 2 finite values, paired samples differ in length, `Confidence` is not in (0, 1), or the mean of Y is zero.

**Example:** `R := Ratio_Of_Means (X, Y, Pooled, 0.95);` then `case R.Kind is when Bounded => ... R.Lower ... R.Upper`.

### Normal_Sf

**In plain words:** Find the chance that a standard normal value is larger than Z. Use this to turn a z score into a p value.

**Ada call:** in `Ricemath_Descriptive_Stats.Wilcoxon`: `function Normal_Sf (Z : Real) return Real`

**Inputs:** `Z`: a number.

**Units:** No unit.

**Result:** The upper tail of the normal curve beyond Z.

**It fails when:** It does not fail.

**Example:** `P := Normal_Sf (1.96);`

### Weighted_Mean

**In plain words:** Find an average when observations have different weights. Use this when some measurements must contribute more than others.

**Ada call:** in `Ricemath_Descriptive_Stats.Weighted`: `function Weighted_Mean (Data, Weights : Vector) return Result`

**Inputs:** `Data` and `Weights`: same length; weights finite, not negative, with a positive sum.

**Units:** Data unit.

**Result:** `Result.Value`; on failure `Result.Fault` holds the error.

**It fails when:** Data or weights are not valid, or the result is not finite.

**Example:** `R := Weighted_Mean ([1.0, 3.0], [1.0, 3.0]);` gives 2.5.

### Weighted_Variance

**In plain words:** Measure spread when observations have different weights. Use this to describe the supplied weighted data without a sample correction.

**Ada call:** in `Ricemath_Descriptive_Stats.Weighted`: `function Weighted_Variance (Data, Weights : Vector) return Result`

**Inputs:** `Data` and `Weights`: same length; weights finite, not negative, with a positive sum.

**Units:** Data unit squared.

**Result:** `Result.Value`; on failure `Result.Fault` holds the error.

**It fails when:** Data or weights are not valid, or the result is not finite.

**Example:** `R := Weighted_Variance ([1.0, 3.0], [1.0, 1.0]);` gives 1.0.

### Weighted_Variance_Frequency

**In plain words:** Estimate spread when weights describe how often observations occur. Use this for data collected as values and counts.

**Ada call:** in `Ricemath_Descriptive_Stats.Weighted`: `function Weighted_Variance_Frequency (Data, Weights : Vector) return Result`

**Inputs:** `Data` and `Weights`: same length; weights finite, not negative, with a positive sum.

**Units:** Data unit squared.

**Result:** `Result.Value`; on failure `Result.Fault` holds the error.

**It fails when:** Data or weights are not valid, or the result is not finite. It gives no value when the sum of weights is 1 or less.

**Example:** `R := Weighted_Variance_Frequency ([1.0, 3.0], [1.0, 1.0]);` gives 2.0.

### Weighted_Variance_Reliability

**In plain words:** Estimate spread when weights describe the relative reliability of measurements. Use this when more reliable measurements have more influence.

**Ada call:** in `Ricemath_Descriptive_Stats.Weighted`: `function Weighted_Variance_Reliability (Data, Weights : Vector) return Result`

**Inputs:** `Data` and `Weights`: same length; weights finite, not negative, with a positive sum.

**Units:** Data unit squared.

**Result:** `Result.Value`; on failure `Result.Fault` holds the error.

**It fails when:** Data or weights are not valid, or the result is not finite. It gives no value when the corrected denominator is not positive.

**Example:** `R := Weighted_Variance_Reliability ([1.0, 3.0], [1.0, 3.0]);` gives 2.0.

### Skewness

**In plain words:** Check whether one side of your measurements stretches farther than the other. Use this to describe an uneven distribution.

**Ada call:** in `Ricemath_Descriptive_Stats.Moments`: `function Skewness (Data : Vector; Mode : Bias) return Result`

**Inputs:** `Data`: 1 value (`Corrected`: 3). `Mode`: `Biased` or `Corrected`.

**Units:** No unit.

**Result:** `Result.Value`; on failure `Result.Fault` holds the error.

**It fails when:** Data is not valid, the spread is 0, or the result is not finite.

**Example:** `R := Skewness ([1.0, 2.0, 4.0], Biased);` gives 0.381802.

### Kurtosis

**In plain words:** Measure how strongly the tails of your measurements differ from a bell-shaped distribution. Use this to describe the influence of unusually distant values.

**Ada call:** in `Ricemath_Descriptive_Stats.Moments`: `function Kurtosis (Data : Vector; Mode : Bias) return Result`

**Inputs:** `Data`: 1 value (`Corrected`: 4). `Mode`: `Biased` or `Corrected`.

**Units:** No unit.

**Result:** `Result.Value`; on failure `Result.Fault` holds the error.

**It fails when:** Same as `Skewness`.

**Example:** `R := Kurtosis ([1.0, 2.0, 4.0, 8.0], Biased);` gives -1.098979 (Long_Float).

### Bin_Width_Sturges

**In plain words:** Pick a histogram bin width from the number of values. Use this for a first look at roughly normal data.

**Ada call:** in `Ricemath_Descriptive_Stats.Histogram`: `function Bin_Width_Sturges (Data : Vector) return Result`

**Inputs:** `Data`: the values (kept unchanged).

**Units:** Data unit.

**Result:** `Result.Value`; on failure `Result.Fault` holds the error.

**It fails when:** Data has no value or a nonfinite value, or all values are equal.

**Example:** `R := Bin_Width_Sturges ([0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0]);` gives 1.75 (checked by `ada/tests/check_histogram.adb`).

### Bin_Width_Scott

**In plain words:** Pick a bin width from the standard deviation. Use this for smooth, roughly normal data.

**Ada call:** in `Ricemath_Descriptive_Stats.Histogram`: `function Bin_Width_Scott (Data : Vector) return Result`

**Inputs:** `Data`: at least 2 values.

**Units:** Data unit.

**Result:** `Result.Value`; on failure `Result.Fault` holds the error.

**It fails when:** Data has fewer than 2 values or a nonfinite value, or all values are equal.

**Example:** `R := Bin_Width_Scott ([1.0, 2.0, 3.0, 4.0, 5.0]);` gives 3.227816.

### Bin_Width_Freedman_Diaconis

**In plain words:** Pick a bin width from the interquartile range. Use this when outliers may be present.

**Ada call:** in `Ricemath_Descriptive_Stats.Histogram`: `function Bin_Width_Freedman_Diaconis (Data : in out Vector) return Result`

**Inputs:** `Data`: at least 2 values; sorted in place.

**Units:** Data unit.

**Result:** `Result.Value`; on failure `Result.Fault` holds the error.

**It fails when:** Data has fewer than 2 values or a nonfinite value, or the interquartile range is 0.

**Example:** `R := Bin_Width_Freedman_Diaconis (D);   --  D = 1 .. 8` gives 3.5.

### Bandwidth_Scott

**In plain words:** Pick a kernel smoothing width by the rule of Scott.

**Ada call:** in `Ricemath_Descriptive_Stats.Histogram`: `function Bandwidth_Scott (Data : Vector) return Result`

**Inputs:** `Data`: at least 2 values.

**Units:** Data unit.

**Result:** `Result.Value`; on failure `Result.Fault` holds the error.

**It fails when:** Data has fewer than 2 values or a nonfinite value, or all values are equal.

**Example:** `R := Bandwidth_Scott ([1.0, 2.0, 3.0, 4.0, 5.0]);` gives 1.145977.

### Bandwidth_Silverman

**In plain words:** Pick a kernel smoothing width by the normal-reference rule of Silverman.

**Ada call:** in `Ricemath_Descriptive_Stats.Histogram`: `function Bandwidth_Silverman (Data : Vector) return Result`

**Inputs:** `Data`: at least 2 values.

**Units:** Data unit.

**Result:** `Result.Value`; on failure `Result.Fault` holds the error.

**It fails when:** Same as `Bandwidth_Scott`.

**Example:** `R := Bandwidth_Silverman ([1.0, 2.0, 3.0, 4.0, 5.0]);` gives 1.213846.

### Weighted_Quantile

**In plain words:** Find a percentile when observations have different weights. Use this when some observations must count more than others.

**Ada call:** in `Ricemath_Descriptive_Stats.Quantile`: `function Weighted_Quantile (Data, Weights : in out Vector; P : Real) return Result`

**Inputs:** `Data` and `Weights` of the same length; `P` from 0 to 1.

**Units:** Data unit.

**Result:** `Result.Value`; on failure `Result.Fault` holds the error.

**It fails when:** Data or weights are empty, not finite, of different length or negative, the weights sum to 0, or `P` is outside 0 to 1. Both inputs stay unchanged then.

### Weighted_Quantile_Sorted

**In plain words:** Find a percentile when observations have different weights. Use this when some observations must count more than others.

**Ada call:** in `Ricemath_Descriptive_Stats.Quantile`: `function Weighted_Quantile_Sorted (Sorted, Weights : Vector; P : Real) return Result`

**Inputs:** `Sorted` in ascending order, `Weights`, `P` from 0 to 1.

**Units:** Data unit.

**Result:** `Result.Value`; on failure `Result.Fault` holds the error.

**It fails when:** Same as `Weighted_Quantile`, or `Sorted` is not in ascending order.

### Weighted_Median

**In plain words:** Find a middle value when observations have different weights. Use this when some observations must count more than others.

**Ada call:** in `Ricemath_Descriptive_Stats.Quantile`: `function Weighted_Median (Data, Weights : in out Vector) return Result`

**Inputs:** `Data` and `Weights` of the same length.

**Units:** Data unit.

**Result:** `Result.Value`; on failure `Result.Fault` holds the error.

**It fails when:** Same as `Weighted_Quantile`, without the `P` rule.

### Histogram_Counts

**In plain words:** Count the values in each bin between the edges. The last bin includes its upper edge.

**Ada call:** in `Ricemath_Descriptive_Stats.Histogram`: `procedure Histogram_Counts (Data, Edges : Vector; Counts : in out Count_Vector; Inside : out Natural; Fault : out Error)`

**Inputs:** `Edges` increase strictly, at least 2 values. `Counts` (at least one item for each bin), `Inside` gives the number of values inside the bins.

**Units:** Counts have no unit.

**Result:** `Counts` and `Inside`; on failure `Fault` holds the error.

**It fails when:** Data or edges are empty or not finite, edges do not increase, or `Counts` is too short.

### Histogram_Density

**In plain words:** Give the share of the inside values for each bin, divided by the bin width.

**Ada call:** in `Ricemath_Descriptive_Stats.Histogram`: `procedure Histogram_Density (Data, Edges : Vector; Counts : in out Count_Vector; Density : in out Vector; Fault : out Error)`

**Inputs:** Same as `Histogram_Counts`, and `Density` with one item for each bin.

**Units:** 1 per data unit.

**Result:** `Density`; on failure `Fault` holds the error.

**It fails when:** Same as `Histogram_Counts`, `Density` is too short, or no value is inside the edges (no value).

### Histogram_Equal_Counts

**In plain words:** Count the values in `Bins` bins of equal width from `Lo` to `Hi`.

**Ada call:** in `Ricemath_Descriptive_Stats.Histogram`: `procedure Histogram_Equal_Counts (Data : Vector; Lo, Hi : Real; Bins : Natural; Counts : in out Count_Vector; Inside : out Natural; Fault : out Error)`

**Inputs:** `Lo` below `Hi`, both finite; `Bins` at least 1.

**Units:** Counts have no unit.

**Result:** `Counts` and `Inside`; on failure `Fault` holds the error.

**It fails when:** Data is empty or not finite, `Lo` or `Hi` is not finite, `Hi` is not above `Lo`, `Bins` is 0, or `Counts` is too short.

### Histogram_Equal_Density

**In plain words:** Give the density for `Bins` bins of equal width.

**Ada call:** in `Ricemath_Descriptive_Stats.Histogram`: `procedure Histogram_Equal_Density (Data : Vector; Lo, Hi : Real; Bins : Natural; Counts : in out Count_Vector; Density : in out Vector; Fault : out Error)`

**Inputs:** Same as `Histogram_Equal_Counts`, and `Density`.

**Units:** 1 per data unit.

**Result:** `Density`; on failure `Fault` holds the error.

**It fails when:** Same as `Histogram_Equal_Counts`, `Density` is too short, or no value is inside (no value).

### Histogram_Weighted

**In plain words:** Add the weights of the values in each bin. `Total` is the weight inside the edges.

**Ada call:** in `Ricemath_Descriptive_Stats.Histogram`: `procedure Histogram_Weighted (Data, Weights, Edges : Vector; Sums : in out Vector; Total : out Real; Fault : out Error)`

**Inputs:** `Weights` of the length of `Data`, not negative; `Edges`; `Sums` with one item for each bin.

**Units:** Weight unit.

**Result:** `Sums` and `Total`; on failure `Fault` holds the error.

**It fails when:** Data, weights or edges are not valid, a weight is negative, or `Sums` is too short.

### Histogram_Weighted_Density

**In plain words:** Give the weighted share of each bin, divided by the bin width.

**Ada call:** in `Ricemath_Descriptive_Stats.Histogram`: `procedure Histogram_Weighted_Density (Data, Weights, Edges : Vector; Density : in out Vector; Fault : out Error)`

**Inputs:** Same as `Histogram_Weighted`, and `Density`.

**Units:** 1 per data unit.

**Result:** `Density`; on failure `Fault` holds the error.

**It fails when:** Same as `Histogram_Weighted`, or the weight inside the edges is not positive (no value).

### Kde_Gaussian

**In plain words:** Estimate the density at `X` with a Gaussian kernel.

**Ada call:** in `Ricemath_Descriptive_Stats.Histogram`: `function Kde_Gaussian (Data : Vector; Bandwidth, X : Real) return Result`

**Inputs:** `Bandwidth` finite and above 0; `X` finite.

**Units:** 1 per data unit.

**Result:** `Result.Value`; on failure `Result.Fault` holds the error.

**It fails when:** Data is empty or not finite, `Bandwidth` is not above 0, or `X` is not finite.

### Kde_Gaussian_Cdf

**In plain words:** Estimate the distribution function at `X` with a Gaussian kernel.

**Ada call:** in `Ricemath_Descriptive_Stats.Histogram`: `function Kde_Gaussian_Cdf (Data : Vector; Bandwidth, X : Real) return Result`

**Inputs:** Same as `Kde_Gaussian`.

**Units:** No unit; the value is from 0 to 1.

**Result:** `Result.Value`; on failure `Result.Fault` holds the error.

**It fails when:** Same as `Kde_Gaussian`.

### Kaplan_Meier

**In plain words:** Estimate how the values of a set with limits are spread, when some values are only known to be above or below a limit. Use this for survival times, detection limits and similar data.

**Ada call:** in `Ricemath_Descriptive_Stats.Censored`: `function Kaplan_Meier (Values : Vector; Detected : Flags; Kind : Censoring; Order : in out Order_Array; Out_Values, Out_Cdf, Out_Variance : in out Vector) return Step_Result`

**Inputs:** `Values`: the values. `Detected`: `True` for an exact value, `False` for a limit. `Kind`: `Right` or `Left`. `Order`: n work slots. The three output vectors: one slot per step.

**Units:** `Out_Values` has the data unit; `Out_Cdf` and `Out_Variance` have no unit.

**Result:** `Step_Result.Steps` is the number of steps; the outputs hold the step values, estimates and Greenwood variances. `Below_First` and `Below_First_Variance` are the estimate and variance before the first step.

**It fails when:** An input is not valid, a buffer is too short, or no value is detected.

**Method:** see `docs/pages/functions.md` for the formula.

**Example:** `R := Kaplan_Meier (V, D, Right, Order, Ov, Oc, Oa);`

### Kaplan_Meier_At

**In plain words:** Read the estimated share of the population at or below a point from the result of `kaplan_meier`.

**Ada call:** in `Ricemath_Descriptive_Stats.Censored`: `function Kaplan_Meier_At (T : Real; Steps_Values, Steps_Cdf : Vector; Below_First : Real) return Value_Result`

**Inputs:** `T`: the point. `Steps_Values`, `Steps_Cdf`: the steps. `Below_First`: the estimate before the first step.

**Units:** No unit.

**Result:** `Value_Result.Value`.

**It fails when:** `T` or `Below_First` is not finite, or the steps are not valid.

**Method:** see `docs/pages/functions.md` for the formula.

**Example:** `R := Kaplan_Meier_At (3.0, Sv, Sc, 0.0);`

### Kaplan_Meier_Quantile

**In plain words:** Find the smallest measured value below which a chosen share of the population lies, from the result of `kaplan_meier`. Use 0.5 for the median.

**Ada call:** in `Ricemath_Descriptive_Stats.Censored`: `function Kaplan_Meier_Quantile (P : Real; Steps_Values, Steps_Cdf : Vector; Below_First : Real) return Value_Result`

**Inputs:** `P`: above 0 and below 1. The steps as for `Kaplan_Meier_At`.

**Units:** Data unit.

**Result:** `Value_Result.Value`.

**It fails when:** `P` is not valid, the steps are not valid, or the estimate does not reach `P` (`No_Value`).

**Method:** see `docs/pages/functions.md` for the formula.

**Example:** `R := Kaplan_Meier_Quantile (0.5, Sv, Sc, 0.0);`

### Kaplan_Meier_Mean

**In plain words:** Estimate the mean of a set of values with limits, with its variance. The mean is a bound when the largest values are limits.

**Ada call:** in `Ricemath_Descriptive_Stats.Censored`: `function Kaplan_Meier_Mean (Values : Vector; Detected : Flags; Kind : Censoring; Order : in out Order_Array) return Mean_Result`

**Inputs:** As for `Kaplan_Meier`.

**Units:** Data unit for the mean; the variance has the square of that unit.

**Result:** `Mean_Result.Mean`, `Variance` and `Restricted`; `Restricted` is `True` when the last estimate is above zero.

**It fails when:** An input is not valid, or no value is detected.

**Method:** see `docs/pages/functions.md` for the formula.

**Example:** `R := Kaplan_Meier_Mean (V, D, Right, Order);`

### Kaplan_Meier_Interval

**In plain words:** Give a confidence interval for the estimated share at one point that always stays between 0 and 1.

**Ada call:** in `Ricemath_Descriptive_Stats.Censored`: `function Kaplan_Meier_Interval (Cdf, Variance : Real; Kind : Censoring; Level : Real) return Interval_Result`

**Inputs:** `Cdf`: the estimate in [0, 1]. `Variance`: not negative. `Level`: above 0 and below 1.

**Units:** No unit.

**Result:** `Interval_Result.Low` and `High`.

**It fails when:** An input is not valid, or the estimate is 0 or 1 for the kind (`No_Value`).

**Method:** see `docs/pages/functions.md` for the formula.

**Example:** `R := Kaplan_Meier_Interval (0.4, 0.02, Right, 0.95);`

### Logrank_Test

**In plain words:** Check whether two groups with limits differ in how their values are spread. Use this to compare survival times or measurements with detection limits.

**Ada call:** in `Ricemath_Descriptive_Stats.Censored`: `function Logrank_Test (X, Y : Vector; X_Detected, Y_Detected : Flags; Kind : Censoring; How : Weight; Alt : Alternative; Order : in out Order_Array) return Logrank_Result`

**Inputs:** The two samples with their flags. `How`: `Logrank` or `Gehan`. `Order`: m+n slots.

**Units:** Score and variance have no unit.

**Result:** `Logrank_Result.Score`, `Variance`, `Statistic` and `P_Value`.

**It fails when:** An input is not valid, or no value is detected or the variance is zero.

**Method:** see `docs/pages/functions.md` for the formula.

**Example:** `R := Logrank_Test (X, Y, Xd, Yd, Right, Logrank, Two_Sided, Order);`

### Generalized_Kendall

**In plain words:** Measure how two paired variables move together when some values are limits. Use this when one or both variables have detection limits.

**Ada call:** in `Ricemath_Descriptive_Stats.Censored`: `function Generalized_Kendall (X, Y : Vector; X_Detected, Y_Detected : Flags; X_Kind, Y_Kind : Censoring; Alt : Alternative) return Kendall_Result`

**Inputs:** The two samples (at least 3 pairs) with their flags and kinds.

**Units:** No unit.

**Result:** `Kendall_Result.Tau`, `Score`, `Variance`, `Statistic` and `P_Value`.

**It fails when:** An input is not valid, no pair has a known order, or the variance is zero.

**Method:** see `docs/pages/functions.md` for the formula.

**Example:** `R := Generalized_Kendall (X, Y, Xd, Yd, Right, Right, Two_Sided);`

### Kolmogorov_Sf

**In plain words:** Find the tail probability of the Kolmogorov limit law.

**Ada call:** in `Ricemath_Descriptive_Stats.Ecdf`: `function Kolmogorov_Sf (X : Real) return Result`

**Inputs:** `X`: at least 0, no unit.

**Units:** No unit, except that the samples keep the data unit.

**Result:** `Result.Value` is the upper tail P(K > x) of the Kolmogorov limit law.

**It fails when:** Invalid input names `x` when it is negative or not finite.

**Method:** see `docs/pages/functions.md` for the formula.

**Example:** `R := Kolmogorov_Sf (1.0);` gives about 0.27.

### Kuiper_Sf

**In plain words:** Find the tail probability of the Kuiper limit law.

**Ada call:** in `Ricemath_Descriptive_Stats.Ecdf`: `function Kuiper_Sf (X : Real) return Result`

**Inputs:** `X`: at least 0, no unit.

**Units:** No unit, except that the samples keep the data unit.

**Result:** `Result.Value` is the upper tail of the Kuiper limit law.

**It fails when:** Invalid input names `x` when it is negative or not finite.

**Method:** see `docs/pages/functions.md` for the formula.

**Example:** `R := Kuiper_Sf (1.5);`

### Kolmogorov_Exact_Sf

**In plain words:** Find the exact tail probability of the one-sample Kolmogorov-Smirnov statistic for n values.

**Ada call:** in `Ricemath_Descriptive_Stats.Ecdf`: `function Kolmogorov_Exact_Sf (N : Natural; D : Real; Scratch : in out Vector) return Result`

**Inputs:** `N`: the number of values. `D`: the distance, at least 0. `Scratch`: work space of 3 (2k - 1)^2 values.

**Units:** No unit, except that the samples keep the data unit.

**Result:** `Result.Value` is P(D_n >= d); 0 when d is at least 1.

**It fails when:** Invalid input names `n`, `d` or `scratch`.

**Method:** see `docs/pages/functions.md` for the formula.

**Example:** `R := Kolmogorov_Exact_Sf (1, 0.75, Work);` gives 0.5.

### Ks_One_Sample_Work_Len

**In plain words:** Find the scratch length that the exact one-sample Kolmogorov-Smirnov test needs for every statistic.

**Ada call:** in `Ricemath_Descriptive_Stats.Ecdf`: `function Ks_One_Sample_Work_Len (N : Natural) return Natural`

**Inputs:** `N`: the number of values.

**Units:** No unit, except that the samples keep the data unit.

**Result:** The scratch length 3 (2n - 1)^2.

**It fails when:** It does not fail.

**Method:** see `docs/pages/functions.md` for the formula.

**Example:** `L := Ks_One_Sample_Work_Len (1);` gives 3.

### Ks_One_Sample

**In plain words:** Test one sample against a fixed model with the Kolmogorov-Smirnov test.

**Ada call:** in `Ricemath_Descriptive_Stats.Ecdf`: `function Ks_One_Sample (Cdf_Values : in out Vector; How : Method; Scratch : in out Vector) return Outcome`

**Inputs:** `Cdf_Values`: model distribution values from 0 to 1, sorted in place. `How`: `Exact` or `Asymptotic`. `Scratch`: used by `Exact` only.

**Units:** No unit, except that the samples keep the data unit.

**Result:** `Outcome.Value` has the statistic D and the p-value, both without unit.

**It fails when:** Invalid input names `cdf_values` or `scratch`.

**Method:** see `docs/pages/functions.md` for the formula.

**Example:** `R := Ks_One_Sample (U, Exact, Work);`

### Ks_Two_Sample

**In plain words:** Test whether two independent samples come from the same distribution with the Kolmogorov-Smirnov test.

**Ada call:** in `Ricemath_Descriptive_Stats.Ecdf`: `function Ks_Two_Sample (X, Y : Vector; How : Method; Scratch : in out Vector) return Outcome`

**Inputs:** `X`, `Y`: the samples. `Scratch`: sorted copies; `Exact` needs Length (Y) + 1 more values and no pooled ties.

**Units:** No unit, except that the samples keep the data unit.

**Result:** `Outcome.Value` has the statistic D and the p-value.

**It fails when:** Invalid input names `x`, `y`, `scratch` or `method`.

**Method:** see `docs/pages/functions.md` for the formula.

**Example:** `R := Ks_Two_Sample (A, B, Exact, Work);`

### Kuiper_One_Sample

**In plain words:** Test one sample against a fixed model with the Kuiper test.

**Ada call:** in `Ricemath_Descriptive_Stats.Ecdf`: `function Kuiper_One_Sample (Cdf_Values : in out Vector) return Outcome`

**Inputs:** `Cdf_Values`: model distribution values from 0 to 1, sorted in place.

**Units:** No unit, except that the samples keep the data unit.

**Result:** `Outcome.Value` has the Kuiper statistic and the p-value.

**It fails when:** Invalid input names `cdf_values`.

**Method:** see `docs/pages/functions.md` for the formula.

**Example:** `R := Kuiper_One_Sample (U);`

### Kuiper_Two_Sample

**In plain words:** Test whether two independent samples come from the same distribution with the Kuiper test.

**Ada call:** in `Ricemath_Descriptive_Stats.Ecdf`: `function Kuiper_Two_Sample (X, Y : Vector; Scratch : in out Vector) return Outcome`

**Inputs:** `X`, `Y`: the samples. `Scratch`: Length (X) + Length (Y) values.

**Units:** No unit, except that the samples keep the data unit.

**Result:** `Outcome.Value` has the Kuiper statistic and the p-value.

**It fails when:** Invalid input names `x`, `y` or `scratch`.

**Method:** see `docs/pages/functions.md` for the formula.

**Example:** `R := Kuiper_Two_Sample (A, B, Work);`

## Running statistics

The generic package `Ricemath_Descriptive_Stats.Streaming (Real)` holds four record types for values that arrive one at a time: `Running_Moments`, `Running_Weighted`, `Running_Covariance` and `Exponential_Moments`. A record has a default value that is an empty state. `Push (S, X, Fault)` adds one value (`X, Y` for the covariance, `X, W` for the weighted type) and sets `Fault`; a failed push leaves the state as it was. `Merge (S, Other, Fault)` joins two parts (not for the exponential type). `Create (S, Alpha, Fault)` makes an exponential state. The getters return a `Result`: `Size`, `Mean`, `Variance`, `Variance_Population`, `Standard_Deviation`, `Standard_Error`, `Skewness (S, Mode)`, `Kurtosis (S, Mode)`, `Minimum` and `Maximum` for `Running_Moments`; `Sum_Of_Weights`, `Mean` and `Variance` for `Running_Weighted`; `Covariance`, `Correlation`, `Slope` and `Intercept` for `Running_Covariance`; `Mean`, `Variance` and `Standard_Deviation` for `Exponential_Moments`. `Reset` empties a state.

Units: a mean, minimum, maximum and standard deviation are in data units; a variance is in squared units; a skewness, a kurtosis and a correlation have no unit. Errors are values: `Invalid_Input` for a value that is not finite or too few values, `No_Value` for zero spread. The package has `SPARK_Mode => Off` because floating arithmetic is not modeled by the proof tools. `ada/tests/check_streaming.adb` replays `tests/data/streaming.tsv` and `tests/data/streaming_f32.tsv`.

**Example:** after `S.Push (M, 1.0, F)`, `S.Push (M, 2.0, F)` and `S.Push (M, 4.0, F)`, `S.Mean (M).Value` gives 2.333333 and `S.Variance (M).Value` gives 2.333333; the test checks both values.

## Not in this language

Not in this language: abs, erfc, exp, floor, from_f64, from_number, is_finite, is_nan, kurtosis, ln, ln_gamma, max, mean, min, mul_add, number, skewness, sqrt, to_f64, total_cmp, variance, weighted_mean, weighted_variance, weighted_variance_frequency, weighted_variance_reliability, p_adjust, reject, linear_band, linear_fit, linear_fit_origin, linear_fit_weighted, multi_fit, poly_fit, theil_sen, f_test_variances, levene, brown_forsythe, bartlett, bartlett_from_summary, chi_square_gof, chi_square_gof_uniform, chi_square_independence, cramers_v, expected_counts, g_test_gof, g_test_independence, mcnemar, phi_coefficient, cohen_d, hedges_g, t_test_one_sample, t_test_one_sample_from_summary, t_test_paired, t_test_two_sample, t_test_two_sample_from_summary, anova_one_way, anova_one_way_from_summary, kruskal_wallis, anderson_darling_sf, anderson_darling_sf_at, anderson_darling_one_sample, anderson_darling_k_sample

## Example

The program is `ada/examples/doc_example.adb`. A test keeps this code and this output equal to the files.

<!-- source of ada/examples/doc_example.adb -->
```ada
with Ricemath_Descriptive_Stats;
with Ricemath_Descriptive_Stats.Correlation;
with Ricemath_Descriptive_Stats.Order;

package body Doc_Example is
   use Ricemath_Descriptive_Stats;
   package Corr is new Ricemath_Descriptive_Stats.Correlation (Long_Float);
   package Ord is new Ricemath_Descriptive_Stats.Order (Long_Float);

   LF : constant Character := Character'Val (10);

   --  Four decimals of a value in [0, 10), without an exponent.
   function Fixed (V : Long_Float) return String is
      Scaled      : constant Natural :=
        Natural (Long_Float'Rounding (V * 1.0E4));
      Digits_Text : constant String := Natural'Image (Scaled + 100_000);
   begin
      return
        Digits_Text (Digits_Text'Last - 4)
        & "."
        & Digits_Text (Digits_Text'Last - 3 .. Digits_Text'Last);
   end Fixed;

   function Output return String is
      X     : constant Corr.Vector := [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
      Y     : constant Corr.Vector := [2.0, 1.0, 4.0, 3.0, 7.0, 5.0];
      Data  : Ord.Vector := [9.0, 1.0, 5.0, 3.0, 7.0];
      Empty : Ord.Vector (1 .. 0);
      Test  : constant Corr.Result := Corr.Pearson_Test (X, Y, Two_Sided);
      Mid   : constant Ord.Result := Ord.Median (Data);
      Bad   : constant Ord.Result := Ord.Median (Empty);
   begin
      return
        "median="
        & Fixed (Mid.Value)
        & LF
        & "r="
        & Fixed (Test.Statistic)
        & " p="
        & Fixed (Test.P_Value)
        & LF
        & "error: "
        & Display (Bad.Fault)
        & LF;
   end Output;
end Doc_Example;
```

<!-- expected output of ada/examples/doc_example.adb -->
```text
median=5.0000
r=0.7918 p=0.0605
error: invalid input data: has too few values
```

## Release notes

- 0.1.1: the first Ada release. It has the order, quantile, location, scale, correlation, Fisher and Wilcoxon functions.
- Unreleased: the `Ecdf` package. It has `Kolmogorov_Sf`, `Kuiper_Sf`, `Kolmogorov_Exact_Sf`, `Ks_One_Sample`, `Ks_Two_Sample`, `Kuiper_One_Sample` and `Kuiper_Two_Sample`. The four Anderson-Darling functions are not written yet.

## Licence

MIT or Apache-2.0, at your option.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
