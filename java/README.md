# Java descriptive statistics

**Languages:** [Rust](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/vb/README.md)

This library helps programs describe a set of numbers and compare two sets.
It finds typical values, spread, ranks, correlations and test probabilities.
The package is `com.ricemath.descriptivestats`.

## Install

Use JDK 22 or later. No Java dependency is needed.

### From Maven Central

The jar holds the C library for each platform, so you install nothing else.

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-descriptive-stats</artifactId>
  <version>0.1.2</version>
</dependency>
```

```groovy
implementation 'com.ricemath:ricemath-descriptive-stats:0.1.2'
```

If the registry does not have this version, build it from the source:

```sh
cargo build --release -p ricemath-descriptive-stats-capi
mkdir -p classes
javac --release 22 -d classes java/src/main/java/com/ricemath/descriptivestats/*.java
jar --create --file ricemath-descriptive-stats.jar -C classes .
```

Run Java with `-Dricemath.descriptive-stats.lib=/absolute/path/to/libricemath_descriptive_stats_capi.so` and put the jar on the class path.

Platforms in the jar: linux-x86_64, linux-aarch64, macos-x86_64, macos-aarch64 and windows-x86_64.
On another platform the loader throws an error that names the platform and the property
`ricemath.descriptive-stats.lib`.

### From the sources

Get the [Java sources](https://github.com/ricemath/ricemath-descriptive-stats/tree/main/java)
and the C library for your platform. Build the C library with
`cargo build --release -p ricemath-descriptive-stats-capi` if you use a source checkout.
Compile the Java sources into a directory of your choice:

```sh
mkdir -p classes
javac --release 22 -d classes java/src/main/java/com/ricemath/descriptivestats/*.java
```

The native file is `libricemath_descriptive_stats_capi.so` on Linux,
`libricemath_descriptive_stats_capi.dylib` on macOS, or
`ricemath_descriptive_stats_capi.dll` on Windows.
Set `-Dricemath.descriptive-stats.lib=/absolute/path/to/file` when you run Java.
The loader tries that property, `RICEMATH_DESCRIPTIVE_STATS_LIB`, a jar resource at
`/native/<os>-<arch>/<native filename>` (copied to a private temporary folder and removed at exit), then the system library path, in that order.
Use `--enable-native-access=ALL-UNNAMED` when running on the class path.

## Complete example

Save this as `Example.java`:

```java
import com.ricemath.descriptivestats.Stats;
import com.ricemath.descriptivestats.StatsException;

public class Example {
    public static void main(String[] args) {
        double[] data = {4, 1, 3, 2};
        System.out.println("mean: " + Stats.mean(data));
        System.out.println("quantile: " + Stats.quantile(data, 0.75, 6));
        try {
            Stats.mean(new double[0]);
        } catch (StatsException error) {
            System.out.println(error.kind + ": " + error.field + ": " + error.reason);
        }
    }
}
```

Compile and run it on Linux (use `;` in the class path on Windows):

```sh
javac --release 22 -cp classes Example.java
java --enable-native-access=ALL-UNNAMED -Dricemath.descriptive-stats.lib=/absolute/path/to/libricemath_descriptive_stats_capi.so -cp classes:. Example
```

Output:

```text
mean: 2.5
quantile: 3.25
INVALID_INPUT: data: has too few values
```

## Errors and memory

A failed calculation throws the unchecked `StatsException`.
Its `kind` is an enum: `INVALID_INPUT`, `NO_VALUE`, `NULL_POINTER`, `PANIC` or `UNKNOWN_ERROR`.
`field` names the argument and `reason` explains the failure.
`code` is the encoded detail code; no method returns a failure status.
The `set` bits 1, 2, 4, 8 and 16 mark `expected`, `found`, `index`,
`expectedValue` and `foundValue`. Unset fields are zero.
Count fields are unsigned 64-bit bit patterns in Java `long`; use `Long.toUnsignedString` to print them.
All detail is copied before native storage closes.

Each calculation uses its own confined arena and retains no call memory.
Separate arrays can be used from different threads. Synchronize access to arrays shared with a sorting or writing call.
Writable arrays, including scratch, order and rank output, are copied back on success.
Inputs declared read-only stay unchanged. A failed call leaves Java arrays unchanged.
Use `double[]` or `float[]` for data, and `long[]` for index buffers.
Tables are `long[4]` in row order, with unsigned 64-bit count bits.

## Functions

The sections below give the inputs, units and results. `U` means the unit of your data.
Each method has a `float` overload, with `float[]` arrays and `float` scalar inputs.
Struct outputs are records: `TestResult(statistic, pValue)` and `Interval(lower, upper)`;
the float forms are `TestResultF32` and `IntervalF32`.
`sortValues` and `rank` return `void` and update their arrays.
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

### describeSample

`describeSample(double[] data, double confidence, double[] work)`

**In plain words:** Describe one sample in one record: count, mean, spread, interval of the mean, quartiles and shape.

**More detail:** The record holds the mean, the spread and a t interval of the mean, as in a [Student's t-test](https://en.wikipedia.org/wiki/Student%27s_t-test). The quartiles use quantile type 7. Skewness and kurtosis use the bias-corrected form.

**How it fits:** It calls [`t_test_one_sample`](#tTestOneSample) for the interval of the mean. For two groups use [`compare_two_groups`](#compareTwoGroups).

**Inputs:** `data` (2 or more finite values), `confidence` (a fraction such as 0.95), `work` (a slice as long as `data` or longer, used for the sorted copy).

**Result:** count, mean, variance, std_dev, std_error, mean_low, mean_high, smallest, q1, median, q3, largest, iqr, skewness and kurtosis (both None for too few values or equal values).

**It fails when:** `data`, `confidence` or `work` is invalid (names the argument).

**Method:** see [the method description](../docs/methods/whole_task.md).

The `float[]` overload uses `float confidence` and returns the corresponding `F32` record.

`SampleSummary` returns `hasSkewness` and `hasKurtosis` flags. A zero flag means that the corresponding value is NaN. Counts are unsigned 64-bit bit patterns in `long`. The input stays unchanged; `work` receives the sorted copy on success.


### compareTwoGroups

`compareTwoGroups(double[] x, double[] y, double confidence)`

**In plain words:** Compare the means of two groups with the Welch test, with the effect sizes of Cohen and Hedges.

**More detail:** The test is [Welch's t-test](https://en.wikipedia.org/wiki/Welch%27s_t-test), which does not need equal variances. The effect sizes are Cohen's d and Hedges' g. The interval of g is a large-sample normal interval and is approximate.

**How it fits:** It joins the Welch test and the effect sizes in one record. For matched items use [`compare_paired`](#comparePaired).

**Inputs:** `x`, `y` (2 or more finite values each), `confidence`.

**Result:** counts, means, difference, t, df, p_two_sided, interval of the difference, cohen_d, hedges_g and an approximate interval of g.

**It fails when:** `x`, `y` or `confidence` is invalid (names the argument); both groups are constant (`NoValue`).

**Method:** see [the method description](../docs/methods/whole_task.md).

The `float[]` overload uses `float confidence` and returns the corresponding `F32` record.

The result is `GroupComparison`; the difference is the mean of `x` minus the mean of `y`.


### comparePaired

`comparePaired(double[] before, double[] after, double confidence)`

**In plain words:** Compare before and after values of the same items in one record.

**More detail:** The test is a [paired t-test](https://en.wikipedia.org/wiki/Student%27s_t-test#Dependent_t-test_for_paired_samples) on the differences after minus before. The effect size dz is the mean difference divided by its standard deviation. The interval of dz is approximate.

**How it fits:** It is the paired form of [`compare_two_groups`](#compareTwoGroups). One sample is described by [`describe_sample`](#describe_sample).

**Inputs:** `before`, `after` (equal length, 2 or more finite values), `confidence`.

**Result:** count, mean_difference (after minus before), sd_difference, t, df, p_two_sided, interval, effect_dz and an approximate interval of dz.

**It fails when:** `before`, `after` or `confidence` is invalid (names the argument); all differences are equal (`NoValue`).

**Method:** see [the method description](../docs/methods/whole_task.md).

The `float[]` overload uses `float confidence` and returns the corresponding `F32` record.

The result is `PairedComparison`; the differences are `after` minus `before`.

### pearsonTest

`pearsonTest(double[] x, double[] y, int alternative)`

**In plain words:** Check for evidence of a straight-line association between two measurements. Use this when you need a p-value as well as the strength of the relation.

**Inputs:**

- `x`, `y`: paired finite values, each in its own unit; equal lengths, at least three values each, under the common count limit.
- `alternative`: a unit-free choice, `TwoSided`, `Less` or `Greater`.

**Result:** A TestResult with a unit-free coefficient in [-1, 1] and p-value in [0, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.

**It fails when:** A common data rule is broken. Lengths differ, an input is constant, or the result is nonfinite.

**Method:** Compute Pearson correlation and a Student-t tail probability with n - 2 degrees of freedom.


### spearmanTest

`spearmanTest(double[] x, double[] y, int alternative, double[] scratch)`

**In plain words:** Check for evidence that two measurements tend to move in the same direction. Use this when you need a p-value for a rank-based relation.

**Inputs:**

- `x`, `y`: paired finite values, each in its own unit; equal lengths, at least three values each, under the common count limit.
- `alternative`: a unit-free choice, `TwoSided`, `Less` or `Greater`.
- `scratch`: writable work space, at least 3 * n elements; it holds copies in the input units and unit-free ranks or counts.

**Result:** A TestResult with a unit-free coefficient in [-1, 1] and p-value in [0, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.

**It fails when:** A common data rule is broken. Lengths differ, an input is constant, or the result is nonfinite. Scratch is too short or its size overflows.

**Method:** Compute Spearman correlation and an approximate Student-t tail probability with n - 2 degrees of freedom.


### pearson

`pearson(double[] x, double[] y)`

**In plain words:** Measure how closely two measurements follow a straight-line relation. Use this for paired values such as temperature and length.

**Inputs:**

- `x`, `y`: paired finite values, each in its own unit; equal lengths, at least two values each, under the common count limit.

**Result:** A unit-free coefficient in [-1, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.

**It fails when:** A common data rule is broken. Lengths differ, an input is constant, or the result is nonfinite.

**Method:** Use corrected sums of distances from the two means.


### spearman

`spearman(double[] x, double[] y, double[] scratch)`

**In plain words:** Measure whether larger values of one measurement tend to go with larger values of another. Use this when the relation can bend but keeps the same direction.

**Inputs:**

- `x`, `y`: paired finite values, each in its own unit; equal lengths, at least two values each, under the common count limit.
- `scratch`: writable work space, at least 3 * n elements; it holds copies in the input units and unit-free ranks or counts.

**Result:** A unit-free coefficient in [-1, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.

**It fails when:** A common data rule is broken. Lengths differ, an input is constant, or the result is nonfinite. Scratch is too short or its size overflows.

**Method:** Compute Pearson correlation of tie-averaged ranks.


### kendallTauB

`kendallTauB(double[] x, double[] y)`

**In plain words:** Measure whether pairs agree about the ordering of two measurements. Use this when ties must be included in a rank comparison.

**Inputs:**

- `x`, `y`: paired finite values, each in its own unit; equal lengths, at least two values each, under the common count limit.

**Result:** A unit-free coefficient in [-1, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.

**It fails when:** A common data rule is broken. Lengths differ, an input is constant, or the result is nonfinite. The pair count n * (n - 1) / 2 is not below the common count limit.

**Method:** Compare every pair and adjust agreement counts for ties.


### kendallTauBMerge

`kendallTauBMerge(double[] x, double[] y, double[] scratch)`

**In plain words:** Measure agreement in the ordering of two measurements for a larger sample. Use this when comparing every pair would take too long.

**Inputs:**

- `x`, `y`: paired finite values, each in its own unit; equal lengths, at least two values each, under the common count limit.
- `scratch`: writable work space, at least 3 * n elements; it holds copies in the input units and unit-free ranks or counts.

**Result:** A unit-free coefficient in [-1, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.

**It fails when:** A common data rule is broken. Lengths differ, an input is constant, or the result is nonfinite. The pair count n * (n - 1) / 2 is not below the common count limit. Scratch is too short or its size overflows.

**Method:** Sort paired values and count reversed pairs with merge sorting.


### fisherExact

`fisherExact(long[] table, int alternative)`

**In plain words:** Check whether two categories are associated in a table of counts. Use this to compare event rates in two groups, including small groups.

**Inputs:**

- `table`: [[a, b], [c, d]], four nonnegative u64 counts; total strictly below 2^24 for f32 or 2^53 for f64, with no u64 overflow.
- `alternative`: a unit-free choice, `TwoSided`, `Less` or `Greater`.

**Result:** A TestResult with unit-free sample odds ratio and p-value in [0, 1]. A zero margin gives p = 1; the ratio is infinity when only its denominator is zero and NaN when both products are zero.

**It fails when:** The table total overflows or exceeds its permitted range.

**Method:** Sum fixed-margin table probabilities in the requested tail; the two-sided test includes probabilities at most the observed probability times (1 + 1e-7).


### fisherConditionalOddsRatio

`fisherConditionalOddsRatio(long[] table)`

**In plain words:** Estimate how much the odds differ between two groups while keeping the table totals fixed. Use this when you need the estimate that matches a conditional table analysis.

**Inputs:**

- `table`: [[a, b], [c, d]], four nonnegative u64 counts; total strictly below 2^24 for f32 or 2^53 for f64, with no u64 overflow.

**Result:** A unit-free odds ratio; endpoint tables give zero or infinity, and a zero margin gives NaN.

**It fails when:** The table total overflows or exceeds its permitted range.

**Method:** Search log odds until the conditional expected count equals the observed count.


### fisherOddsRatioInterval

`fisherOddsRatioInterval(long[] table, double confidence, int alternative)`

**In plain words:** Find bounds for the odds ratio between two groups. Use these bounds to show uncertainty in a table-based comparison.

**Inputs:**

- `table`: [[a, b], [c, d]], four nonnegative u64 counts; total strictly below 2^24 for f32 or 2^53 for f64, with no u64 overflow.
- `confidence`: unit-free confidence level; finite and strictly between 0 and 1.
- `alternative`: a unit-free choice, `TwoSided`, `Less` or `Greater`.

**Result:** Lower and upper unit-free bounds; Less starts at zero, Greater ends at infinity, and a zero margin gives (0, infinity).

**It fails when:** The table total overflows or exceeds its permitted range. Confidence is invalid.

**Method:** Invert inclusive fixed-margin probability tails by searching log odds.


### mannWhitney

`mannWhitney(double[] x, double[] y, int alternative, int method, int continuity, double[] scratch)`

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


### mean

`mean(double[] data)`

**In plain words:** Find the average measurement. Use this to describe the overall level when all observations should count equally.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit.

**Result:** The arithmetic mean in U; data stay unchanged.

**It fails when:** A common data rule is broken. The calculated result is not finite.

**Method:** Sum with rounding compensation and correct the mean in a second pass.


### variance

`variance(double[] data, int bias)`

**In plain words:** Measure how widely your measurements vary around their average. Use the corrected choice to estimate spread in a larger population.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit. With `Corrected`, at least 2 values are required.
- `bias`: the unit-free choice `Biased` or `Corrected`.

**Result:** The variance in U squared; constant data give zero. Data stay unchanged.

**It fails when:** A common data rule is broken. The calculated result is not finite.

**Method:** Use corrected two-pass squared distances from the mean.


### skewness

`skewness(double[] data, int bias)`

**In plain words:** Check whether one side of your measurements stretches farther than the other. Use this to describe an uneven distribution.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit. With `Corrected`, at least 3 values are required.
- `bias`: the unit-free choice `Biased` or `Corrected`.

**Result:** Unit-free skewness; positive values indicate a longer upper side. Data stay unchanged.

**It fails when:** A common data rule is broken. The calculated result is not finite. Zero spread prevents this result.

**Method:** Use scaled third and second moments, with the selected bias adjustment.


### kurtosis

`kurtosis(double[] data, int bias)`

**In plain words:** Measure how strongly the tails of your measurements differ from a bell-shaped distribution. Use this to describe the influence of unusually distant values.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit. With `Corrected`, at least 4 values are required.
- `bias`: the unit-free choice `Biased` or `Corrected`.

**Result:** Unit-free excess kurtosis; a normal distribution has reference value zero. Data stay unchanged.

**It fails when:** A common data rule is broken. The calculated result is not finite. Zero spread prevents this result.

**Method:** Use scaled fourth and second moments, with the selected bias adjustment.


### weightedMean

`weightedMean(double[] data, double[] weights)`

**In plain words:** Find an average when observations have different weights. Use this when some measurements must contribute more than others.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit.
- `weights`: unit-free contributions, one per data value; finite and nonnegative, with a positive finite sum.

**Result:** The weighted mean in U. Data stay unchanged.

**It fails when:** A common data rule is broken. The calculated result is not finite. A weight rule is broken.

**Method:** Use compensated weighted sums and a second correction pass.


### weightedVariance

`weightedVariance(double[] data, double[] weights)`

**In plain words:** Measure spread when observations have different weights. Use this to describe the supplied weighted data without a sample correction.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit.
- `weights`: unit-free contributions, one per data value; finite and nonnegative, with a positive finite sum.

**Result:** The weighted variance in U squared. Data stay unchanged.

**It fails when:** A common data rule is broken. The calculated result is not finite. A weight rule is broken.

**Method:** Divide the weighted squared distances from the weighted mean by the total weight.


### weightedVarianceFrequency

`weightedVarianceFrequency(double[] data, double[] weights)`

**In plain words:** Estimate spread when weights describe how often observations occur. Use this for data collected as values and counts.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit.
- `weights`: unit-free contributions, one per data value; finite and nonnegative, with a positive finite sum. Real, noninteger weights are also accepted.

**Result:** The weighted variance in U squared. Data stay unchanged.

**It fails when:** A common data rule is broken. The calculated result is not finite. A weight rule is broken. The total weight is at most one.

**Method:** Divide weighted squared distances by the total weight minus one.


### weightedVarianceReliability

`weightedVarianceReliability(double[] data, double[] weights)`

**In plain words:** Estimate spread when weights describe the relative reliability of measurements. Use this when more reliable measurements have more influence.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit.
- `weights`: unit-free contributions, one per data value; finite and nonnegative, with a positive finite sum.

**Result:** The weighted variance in U squared. Data stay unchanged.

**It fails when:** A common data rule is broken. The calculated result is not finite. A weight rule is broken. The corrected denominator is nonpositive or nonfinite, including when only one weight is nonzero.

**Method:** Adjust the weighted variance denominator using the sum of squared weights.


### sortValues

`sortValues(double[] data)`

**In plain words:** Put measurements in order from smallest to largest. Use this before you inspect a list or call a function that needs sorted values.

**Inputs:**

- `data`: values in U; zero or more finite values, subject to the common count limit.

**Result:** No value; it sorts `data` in place, with negative zero before positive zero.

**It fails when:** A common data rule is broken.

**Method:** Check the input, then sort by the total order of floating-point values.


### median

`median(double[] data)`

**In plain words:** Find a typical middle value. Use this when a few very large or small measurements could distort an average.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit.

**Result:** The median in U; it sorts `data` in place.

**It fails when:** A common data rule is broken.

**Method:** Sort the data and select the middle value or the midpoint of the two middle values.


### rank

`rank(double[] data, int method, long[] order, double[] out)`

**In plain words:** Find where each measurement stands in a sorted list. Choose how equal values share their positions.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit.
- `method`: unit-free `TieMethod::Average`, `Min`, `Max`, `Dense` or `Ordinal`.
- `order`: writable index storage, at least n elements; no unit.
- `out`: writable rank storage, at least n elements; no unit.

**Result:** No return value; `out[..n]` holds unit-free ranks starting at 1, and `order[..n]` holds sorted input positions. Data stay unchanged. Average shares the mean rank; Min and Max share the end ranks; Dense uses consecutive group ranks; Ordinal breaks ties by input position.

**It fails when:** A common data rule is broken. Either output buffer is too short.

**Method:** Sort input positions and assign ranks to each group of equal values.


### trimmedMean

`trimmedMean(double[] data, double proportion)`

**In plain words:** Find an average after removing the smallest and largest observations. Use this to reduce the effect of extreme values.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit.
- `proportion`: unit-free fraction to cut from each end; finite, at least 0 and below 0.5.

**Result:** A mean in U; it sorts `data` in place.

**It fails when:** A common data rule is broken. The calculated result is not finite. The cut proportion is invalid.

**Method:** Sort and remove the chosen count at each end before averaging.


### winsorizedMean

`winsorizedMean(double[] data, double proportion)`

**In plain words:** Find an average after limiting the effect of the smallest and largest observations. Use this when you want to keep the observation count.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit.
- `proportion`: unit-free fraction to cut from each end; finite, at least 0 and below 0.5.

**Result:** A mean in U; it sorts `data` in place.

**It fails when:** A common data rule is broken. The calculated result is not finite. The cut proportion is invalid.

**Method:** Sort and replace each tail value by the nearest retained value before averaging.


### hodgesLehmann

`hodgesLehmann(double[] data, double[] scratch)`

**In plain words:** Find a typical value from the centres of pairs of observations. Use this as an alternative to the mean when extremes are a concern.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit.
- `scratch`: writable storage in U; at least n * (n + 1) / 2 elements.

**Result:** The median of all pair midpoints in U, including each value paired with itself; data stay unchanged.

**It fails when:** A common data rule is broken. The pair count overflows or reaches the common count limit, or scratch is too short.

**Method:** Build all pair midpoints in scratch and take their median.


### hodgesLehmannShift

`hodgesLehmannShift(double[] x, double[] y, double[] scratch)`

**In plain words:** Estimate how far one group lies above another. Use this to describe a difference in typical values with less influence from extremes.

**Inputs:**

- `x`, `y`: nonempty finite samples in the same unit U, under the common count limit.
- `scratch`: writable storage in U; at least x.len() * y.len() elements.

**Result:** The median difference x minus y in U; a positive value places x above y. Inputs stay unchanged.

**It fails when:** A common data rule is broken. The calculated result is not finite. The difference count overflows or reaches the common count limit, a difference is nonfinite, or scratch is too short.

**Method:** Form all cross-sample differences and take their median.


### quantile

`quantile(double[] data, double p, int kind)`

**In plain words:** Find a value at a chosen point in a sorted sample. Use this for a delivery-time percentile or a lower or upper quartile.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit.
- `p`: a unit-free fraction; finite and in [0, 1].
- `kind`: a unit-free quantile rule, `Type1` through `Type9`.

**Result:** A quantile in U. It sorts `data` in place.

**It fails when:** A common data rule is broken. The probability is invalid.

**Method:** Select or interpolate sorted values using the chosen Hyndman-Fan rule.


### quantileSorted

`quantileSorted(double[] sorted, double p, int kind)`

**In plain words:** Find a percentile when your measurements are already in order. This avoids sorting them again.

**Inputs:**

- `sorted`: values in U; at least one finite value, subject to the common count limit. Values must be in increasing order.
- `p`: a unit-free fraction; finite and in [0, 1].
- `kind`: a unit-free quantile rule, `Type1` through `Type9`.

**Result:** A quantile in U. The input stays unchanged.

**It fails when:** A common data rule is broken. The probability is invalid. The input is not in increasing order.

**Method:** Select or interpolate sorted values using the chosen Hyndman-Fan rule.


### iqr

`iqr(double[] data, int kind)`

**In plain words:** Measure the width of the middle half of your measurements. Use this to describe spread when extreme values are a concern.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit.
- `kind`: a unit-free quantile rule, `Type1` through `Type9`.

**Result:** The interquartile range in U; it sorts `data` in place.

**It fails when:** A common data rule is broken. The calculated result is not finite.

**Method:** Subtract the lower quartile from the upper quartile using the chosen rule.


### weightedQuantile

`weightedQuantile(double[] data, double[] weights, double p)`

**In plain words:** Find a percentile when observations have different weights. Use this when some observations must count more than others.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit.
- `weights`: unit-free contributions, one per data value; finite and nonnegative, with a positive finite sum.
- `p`: a unit-free fraction; finite and in [0, 1].

**Result:** A selected data value in U; zero-weight values are never selected. It sorts data and matching weights in place.

**It fails when:** A common data rule is broken. A weight rule is broken. The probability is invalid.

**Method:** Select the first positive-weight value whose accumulated weight reaches the requested fraction.


### weightedQuantileSorted

`weightedQuantileSorted(double[] sorted, double[] weights, double p)`

**In plain words:** Find a percentile when observations have different weights. Use this when some observations must count more than others.

**Inputs:**

- `sorted`: values in U; at least one finite value, subject to the common count limit. Values must be in increasing order.
- `weights`: unit-free contributions, one per data value; finite and nonnegative, with a positive finite sum.
- `p`: a unit-free fraction; finite and in [0, 1].

**Result:** A selected data value in U; zero-weight values are never selected. Both inputs stay unchanged.

**It fails when:** A common data rule is broken. A weight rule is broken. The probability is invalid. Values are not sorted.

**Method:** Select the first positive-weight value whose accumulated weight reaches the requested fraction.


### weightedMedian

`weightedMedian(double[] data, double[] weights)`

**In plain words:** Find a middle value when observations have different weights. Use this when some observations must count more than others.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit.
- `weights`: unit-free contributions, one per data value; finite and nonnegative, with a positive finite sum.

**Result:** A selected data value in U; zero-weight values are never selected. It sorts data and matching weights in place.

**It fails when:** A common data rule is broken. A weight rule is broken.

**Method:** Select the first positive-weight value whose accumulated weight reaches the requested fraction of one half.


### mad

`mad(double[] data, double[] scratch)`

**In plain words:** Measure a typical distance from the middle of your observations. Use this for spread when a few extreme values could dominate variance.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit.
- `scratch`: writable storage in U; at least n elements.

**Result:** A nonnegative spread in U. It sorts `data` in place.

**It fails when:** A common data rule is broken. The calculated result is not finite. The scratch size overflows or scratch is too short.

**Method:** Take the median of absolute distances from the sample median.


### madNormal

`madNormal(double[] data, double[] scratch)`

**In plain words:** Measure spread with less influence from extremes, on the standard-deviation scale of bell-shaped data. Use this when you want to compare that spread with a standard deviation.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit.
- `scratch`: writable storage in U; at least n elements.

**Result:** A nonnegative spread in U. It sorts `data` in place.

**It fails when:** A common data rule is broken. The calculated result is not finite. The scratch size overflows or scratch is too short.

**Method:** Multiply the median absolute deviation by MAD_NORMAL.


### sn

`sn(double[] data, double[] scratch)`

**In plain words:** Measure spread from typical distances between observations. Use this when extreme values and an uneven distribution make distance from one centre less useful.

**Inputs:**

- `data`: values in U; at least two finite value, subject to the common count limit.
- `scratch`: writable storage in U; at least 2 * n elements.

**Result:** A nonnegative spread in U. Data stay unchanged; no small-sample correction is applied.

**It fails when:** A common data rule is broken. The calculated result is not finite. The scratch size overflows or scratch is too short.

**Method:** Take the lower median of the upper medians of pair distances and multiply by SN_NORMAL.


### qn

`qn(double[] data, double[] scratch)`

**In plain words:** Measure spread from the smaller distances between pairs of observations. Use this as another spread measure that resists extreme values.

**Inputs:**

- `data`: values in U; at least two finite value, subject to the common count limit.
- `scratch`: writable storage in U; at least n * (n - 1) / 2 elements.

**Result:** A nonnegative spread in U. Data stay unchanged; no small-sample correction is applied.

**It fails when:** A common data rule is broken. The calculated result is not finite. The scratch size overflows or scratch is too short.

**Method:** Select pair distance number h * (h - 1) / 2, with h = floor(n / 2) + 1, and multiply by QN_NORMAL.


### wilcoxon

`wilcoxon(double[] data, int zero, int alternative, int method, int continuity, double[] scratch)`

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


### errorKind

**Inputs:** An encoded C error code (`int`), with no unit.

**Result:** The matching `StatsException.Kind` enum, including `OK` for zero.
This helper is useful when you also call the C interface directly.

### errorKindName

**Inputs:** An encoded C error code (`int`), with no unit.

**Result:** The static C category name, copied to a Java `String`.

### version

**Inputs:** None.

**Result:** The native library version as a Java `String`.

### tTestOneSample

`tTestOneSample(double[] x, double mu0, double confidence)`

**In plain words:** Check whether the average of one group of measurements differs from a value that you expected. Use this to compare a batch against a target, and read the interval for the size of the gap.

**Inputs:** `x`; `mu0`; `confidence`. Units are those of your data; `confidence` is a fraction.

**Result:** A `TTestResult` record with `statistic`, `df`, `pTwoSided`, `pLess`, `pGreater`, `estimate`, `standardError`, `ciLow`, `ciHigh`. The `float` overload gives a `TTestResultF32` result.

**It fails when:** `x` has fewer than 2 values or a value that is not finite (name `x`). `mu0` is not finite (name `mu0`). `confidence` is outside (0, 1) or not finite (`InvalidInput`, name `confidence`). All values of `x` are equal, so the statistic is not defined (`NoValue`). The method throws `StatsException`.

**Method:** The same method as the Rust function `t_test_one_sample`; see the function reference.

### tTestTwoSample

`tTestTwoSample(double[] x, double[] y, int variances, double confidence)`

**In plain words:** Check whether the averages of two independent groups differ. Use this to compare two batches, and read the interval for the size of the difference.

**Inputs:** `x`; `y`; `variances`; `confidence`. Units are those of your data; `confidence` is a fraction. `variances`: 0 pooled, 1 Welch.

**Result:** A `TTestResult` record with `statistic`, `df`, `pTwoSided`, `pLess`, `pGreater`, `estimate`, `standardError`, `ciLow`, `ciHigh`. The `float` overload gives a `TTestResultF32` result.

**It fails when:** `x` or `y` has fewer than 2 values or a value that is not finite (names `x`, `y`). `confidence` is outside (0, 1) or not finite (`InvalidInput`, name `confidence`). Both groups have zero variance, so the statistic is not defined (`NoValue`). The method throws `StatsException`.

**Method:** The same method as the Rust function `t_test_two_sample`; see the function reference.

### tTestPaired

`tTestPaired(double[] x, double[] y, double confidence)`

**In plain words:** Check whether paired measurements changed on average, for example before and after a treatment on the same samples. Use this when each value of one list belongs to the same item as the value of the other list.

**Inputs:** `x`; `y`; `confidence`. Units are those of your data; `confidence` is a fraction.

**Result:** A `TTestResult` record with `statistic`, `df`, `pTwoSided`, `pLess`, `pGreater`, `estimate`, `standardError`, `ciLow`, `ciHigh`. The `float` overload gives a `TTestResultF32` result.

**It fails when:** `x` or `y` has fewer than 2 values or a value that is not finite (names `x`, `y`). `y` has another length than `x` (name `y`). `confidence` is outside (0, 1) or not finite (`InvalidInput`, name `confidence`). All differences are equal (`NoValue`). The method throws `StatsException`.

**Method:** The same method as the Rust function `t_test_paired`; see the function reference.

### tTestOneSampleFromSummary

`tTestOneSampleFromSummary(double mean, double sd, long n, double mu0, double confidence)`

**In plain words:** Run the one-sample t test when you only have the mean, the standard deviation and the count, as a paper often gives them.

**Inputs:** `mean`; `sd`; `n`; `mu0`; `confidence`. Units are those of your data; `confidence` is a fraction.

**Result:** A `TTestResult` record with `statistic`, `df`, `pTwoSided`, `pLess`, `pGreater`, `estimate`, `standardError`, `ciLow`, `ciHigh`. The `float` overload gives a `TTestResultF32` result.

**It fails when:** `mean`, `sd` or `mu0` is not finite, or `sd` is negative (names `mean`, `sd`, `mu0`). `n` is below 2 (name `n`). `confidence` is outside (0, 1) or not finite (`InvalidInput`, name `confidence`). `sd` is 0 (`NoValue`). The method throws `StatsException`.

**Method:** The same method as the Rust function `t_test_one_sample_from_summary`; see the function reference.

### tTestTwoSampleFromSummary

`tTestTwoSampleFromSummary(double mean1, double sd1, long n1, double mean2, double sd2, long n2, int variances, double confidence)`

**In plain words:** Run the two-sample t test when you only have the mean, the standard deviation and the count of each group, as a paper often gives them.

**Inputs:** `mean1`; `sd1`; `n1`; `mean2`; `sd2`; `n2`; `variances`; `confidence`. Units are those of your data; `confidence` is a fraction. `variances`: 0 pooled, 1 Welch.

**Result:** A `TTestResult` record with `statistic`, `df`, `pTwoSided`, `pLess`, `pGreater`, `estimate`, `standardError`, `ciLow`, `ciHigh`. The `float` overload gives a `TTestResultF32` result.

**It fails when:** A mean or a standard deviation is not finite, or a standard deviation is negative (names `mean1`, `sd1`, `mean2`, `sd2`). A count is below 2 (names `n1`, `n2`). `confidence` is outside (0, 1) or not finite (`InvalidInput`, name `confidence`). Both standard deviations are 0 (`NoValue`). The method throws `StatsException`.

**Method:** The same method as the Rust function `t_test_two_sample_from_summary`; see the function reference.

### cohenD

`cohenD(double[] x, double[] y)`

**In plain words:** Measure how big the difference between two groups is, in units of their spread. Use this next to a p-value, which does not say how large an effect is.

**Inputs:** `x`; `y`. Units are those of your data; `confidence` is a fraction.

**Result:** A `double` effect size, unitless. The `float` overload gives a `float` result.

**It fails when:** `x` or `y` has fewer than 2 values or a value that is not finite (names `x`, `y`). Both groups have zero variance (`NoValue`). The method throws `StatsException`.

**Method:** The same method as the Rust function `cohen_d`; see the function reference.

### hedgesG

`hedgesG(double[] x, double[] y)`

**In plain words:** Measure the size of the difference between two groups in units of their spread, with a small-sample correction. Use this instead of Cohen's d when the groups are small.

**Inputs:** `x`; `y`. Units are those of your data; `confidence` is a fraction.

**Result:** A `double` effect size, unitless. The `float` overload gives a `float` result.

**It fails when:** `x` or `y` has fewer than 2 values or a value that is not finite (names `x`, `y`). Both groups have zero variance (`NoValue`). The method throws `StatsException`.

**Method:** The same method as the Rust function `hedges_g`; see the function reference.

### anovaOneWay

`anovaOneWay(double[] values, long[] sizes, long group_count)`

**In plain words:** Check whether three or more groups share the same average. Use this after a two-group comparison when you have more groups.

**Inputs:** `values`; `sizes`; `group_count`. Units are those of your data; `confidence` is a fraction. The groups are one flat array `values` of all groups end to end and an array `sizes` with the length of each group; `group_count` is the number of groups.

**Result:** A `AnovaResult` record with `ssBetween`, `ssWithin`, `ssTotal`, `dfBetween`, `dfWithin`, `msBetween`, `msWithin`, `f`, `pValue`, `etaSquared`, `omegaSquared`. The `float` overload gives a `AnovaResultF32` result.

**It fails when:** A group count below 2, an empty group, a value that is not finite, or N not above k gives an input error named `groups`. All values equal gives a no-value error. The method throws `StatsException`.

**Method:** The same method as the Rust function `anova_one_way`; see the function reference.

### anovaOneWayFromSummary

`anovaOneWayFromSummary(long[] n, double[] mean, double[] sd, long group_count)`

**In plain words:** Check whether three or more groups share the same average when you only have each group's count, average and spread. Use this when the raw measurements are not at hand.

**Inputs:** `n`; `mean`; `sd`; `group_count`. Units are those of your data; `confidence` is a fraction.

**Result:** A `AnovaResult` record with `ssBetween`, `ssWithin`, `ssTotal`, `dfBetween`, `dfWithin`, `msBetween`, `msWithin`, `f`, `pValue`, `etaSquared`, `omegaSquared`. The `float` overload gives a `AnovaResultF32` result.

**It fails when:** `n` has fewer than 2 groups, a zero count, or a total not above k; `mean` or `sd` differ in length from `n`, are not finite, or `sd` is negative. All values equal gives a no-value error. The method throws `StatsException`.

**Method:** The same method as the Rust function `anova_one_way_from_summary`; see the function reference.

### kruskalWallis

`kruskalWallis(double[] values, long[] sizes, long group_count, double[] scratch, long[] order)`

**In plain words:** Check whether three or more groups tend to have larger or smaller values than each other, using ranks. Use this when the groups are not bell-shaped or the data are ordered.

**Inputs:** `values`; `sizes`; `group_count`; `scratch`; `order`. Units are those of your data; `confidence` is a fraction. `scratch`, `order` and `work` are buffers that you own; see the Rust page for their sizes. The groups are one flat array `values` of all groups end to end and an array `sizes` with the length of each group; `group_count` is the number of groups.

**Result:** A `KruskalWallisResult` record with `h`, `df`, `pValue`, `tieCorrection`. The `float` overload gives a `KruskalWallisResultF32` result.

**It fails when:** A group count below 2, an empty group, or a value that is not finite gives an input error named `groups`; a short `scratch` or `order` gives an input error with that name. All values equal gives a no-value error. The method throws `StatsException`.

**Method:** The same method as the Rust function `kruskal_wallis`; see the function reference.

### fTestVariances

`fTestVariances(double[] x, double[] y)`

**In plain words:** Compare the spread of two samples with the F test. Use it when you want to know whether two groups have the same variance; it is sensitive to data that are not bell-shaped.

**Inputs:** `x`; `y`. Units are those of your data; `confidence` is a fraction.

**Result:** A `FTestResult` record with `statistic`, `df1`, `df2`, `pLess`, `pGreater`, `pTwoSided`. The `float` overload gives a `FTestResultF32` result.

**It fails when:** a sample has fewer than 2 values, a value is not finite, or the variance of `y` is 0. The method throws `StatsException`.

**Method:** The same method as the Rust function `f_test_variances`; see the function reference.

### levene

`levene(double[] values, long[] sizes, long group_count, int centre, double trim, double[] work)`

**In plain words:** Check whether several groups have the same spread. Choose the centre of each group: the mean, the median or a trimmed mean.

**Inputs:** `values`; `sizes`; `group_count`; `centre`; `trim`; `work`. Units are those of your data; `confidence` is a fraction. `centre`: 0 mean, 1 median, 2 trimmed by the fraction `trim`. `scratch`, `order` and `work` are buffers that you own; see the Rust page for their sizes. The groups are one flat array `values` of all groups end to end and an array `sizes` with the length of each group; `group_count` is the number of groups.

**Result:** A `LeveneResult` record with `statistic`, `df1`, `df2`, `p`. The `float` overload gives a `LeveneResultF32` result.

**It fails when:** there are fewer than 2 groups, a group has fewer than 2 values, a value is not finite, `work` is too short, the trim fraction is invalid, or all Z values are equal. The method throws `StatsException`.

**Method:** The same method as the Rust function `levene`; see the function reference.

### brownForsythe

`brownForsythe(double[] values, long[] sizes, long group_count, double[] work)`

**In plain words:** Check whether several groups have the same spread, with the median as the centre of each group. It is the Levene test with the median.

**Inputs:** `values`; `sizes`; `group_count`; `work`. Units are those of your data; `confidence` is a fraction. `scratch`, `order` and `work` are buffers that you own; see the Rust page for their sizes. The groups are one flat array `values` of all groups end to end and an array `sizes` with the length of each group; `group_count` is the number of groups.

**Result:** A `LeveneResult` record with `statistic`, `df1`, `df2`, `p`. The `float` overload gives a `LeveneResultF32` result.

**It fails when:** the inputs of `levene` are invalid. The method throws `StatsException`.

**Method:** The same method as the Rust function `brown_forsythe`; see the function reference.

### bartlett

`bartlett(double[] values, long[] sizes, long group_count)`

**In plain words:** Check whether several groups have the same variance with Bartlett's test. It is sensitive to data that are not bell-shaped.

**Inputs:** `values`; `sizes`; `group_count`. Units are those of your data; `confidence` is a fraction. The groups are one flat array `values` of all groups end to end and an array `sizes` with the length of each group; `group_count` is the number of groups.

**Result:** A `BartlettResult` record with `statistic`, `df`, `p`. The `float` overload gives a `BartlettResultF32` result.

**It fails when:** there are fewer than 2 groups, a group has fewer than 2 values, a value is not finite, or a group has zero variance. The method throws `StatsException`.

**Method:** The same method as the Rust function `bartlett`; see the function reference.

### bartlettFromSummary

`bartlettFromSummary(long[] n, double[] variance, long group_count)`

**In plain words:** Run Bartlett's test when you have only the size and the variance of each group.

**Inputs:** `n`; `variance`; `group_count`. Units are those of your data; `confidence` is a fraction.

**Result:** A `BartlettResult` record with `statistic`, `df`, `p`. The `float` overload gives a `BartlettResultF32` result.

**It fails when:** there are fewer than 2 groups, `n` and `variance` differ in length, a size is below 2, or a variance is not finite and above 0. The method throws `StatsException`.

**Method:** The same method as the Rust function `bartlett_from_summary`; see the function reference.

### chiSquareGof

`chiSquareGof(long[] observed, double[] expected, long estimated_parameters)`

**In plain words:** Check whether counts in classes match the counts that you expected. Use this to test a model for the shares of the classes.

**Inputs:**

- `observed`: counts per class, u64 values; total below 2^24 for f32 or 2^53 for f64.
- `expected`: expected counts, finite values above 0, the length of `observed`, with the same sum within 1e-8 relative.
- `estimated_parameters`: unit-free count of parameters estimated from the data.

**Result:** A `CategoricalTest` with the statistic, the degrees of freedom k - 1 - estimated_parameters, the upper-tail p-value in [0, 1] and the smallest expected count.

**It fails when:** An expected value is not above 0 or not finite; the lengths differ; the sums differ by more than 1e-8 relative; the degrees of freedom are below 1.

**Method:** Sum the terms with compensation and take the upper tail of the chi-square distribution.


### chiSquareGofUniform

`chiSquareGofUniform(long[] observed)`

**In plain words:** Check whether counts in classes are spread evenly. Use this to test for equal shares, for example the faces of a die.

**Inputs:**

- `observed`: counts per class, at least 2 u64 values with a total above 0; total below 2^24 for f32 or 2^53 for f64.

**Result:** A `CategoricalTest` with the statistic, k - 1 degrees of freedom, the upper-tail p-value in [0, 1] and the expected count N / k.

**It fails when:** There are fewer than 2 classes, the total is 0, or the total overflows or is too large for the type.

**Method:** Set E = N / k for every class, sum (O - E)^2 / E and take the chi-square tail.


### chiSquareIndependence

`chiSquareIndependence(long[] table, long rows, long cols, int yates)`

**In plain words:** Check whether the rows and the columns of a table of counts are independent. Use this to compare how a count splits across groups.

**Inputs:**

- `table`: counts, row by row, `rows * cols` values of type u64; each row and each column sum above 0; total below 2^24 for f32 or 2^53 for f64.
- `rows`, `cols`: unit-free sizes, each at least 2.
- `yates`: true applies the continuity correction; allowed for 2 x 2 only.

**Result:** A `CategoricalTest` with the unit-free statistic, the degrees of freedom (rows - 1)(cols - 1), the upper-tail p-value in [0, 1] and the smallest expected count. An independent table gives 0 and 1.

**It fails when:** The table has the wrong length, a zero row or column sum, a zero total or a count the type cannot hold; rows or cols is below 2; yates is set for a table that is not 2 x 2.

**Method:** Form each expected count from the integer margins and each difference from exact integers, sum the terms, and take the upper tail of the chi-square distribution with the incomplete gamma function.


### expectedCounts

`expectedCounts(long[] table, long rows, long cols, double[] out)`

**In plain words:** Compute the counts that a table would hold if its rows and columns were independent. Use this to see which cells differ most from independence.

**Inputs:**

- `table`: counts, row by row, `rows * cols` values of type u64; no zero row or column sum.
- `rows`, `cols`: unit-free sizes, each at least 1.
- `out`: output slice of at least `rows * cols` values of type T.

**Result:** Nothing; the first `rows * cols` values of `out` hold the expected counts, row by row.

**It fails when:** The table has the wrong length, a zero row or column sum or a zero total; out is shorter than rows * cols.

**Method:** Divide the product of the integer margins by the total in the type T.


### gTestGof

`gTestGof(long[] observed, double[] expected, long estimated_parameters)`

**In plain words:** Check whether counts in classes match the counts that you expected, with the likelihood-ratio form. Use this when you prefer G to chi-square.

**Inputs:**

- `observed`: counts per class, u64 values.
- `expected`: expected counts, finite values above 0, with the same sum as `observed` within 1e-8 relative.
- `estimated_parameters`: unit-free count of parameters estimated from the data.

**Result:** A `CategoricalTest` with G, the degrees of freedom k - 1 - estimated_parameters, the upper-tail p-value in [0, 1] and the smallest expected count.

**It fails when:** The same inputs as `chi_square_gof` are rejected.

**Method:** Sum each term as O (ln(1 + x) - x) + (O - E)^2 / E with x = (O - E) / E, which is equal and does not cancel, add back the sum of O - E, and take the chi-square tail.


### gTestIndependence

`gTestIndependence(long[] table, long rows, long cols)`

**In plain words:** Check whether the rows and the columns of a table of counts are independent, with the likelihood-ratio form. Use this when you prefer G to chi-square.

**Inputs:**

- `table`: counts, row by row, `rows * cols` values of type u64; no zero row or column sum; total below 2^24 for f32 or 2^53 for f64.
- `rows`, `cols`: unit-free sizes, each at least 2.

**Result:** A `CategoricalTest` with G, the degrees of freedom (rows - 1)(cols - 1), the upper-tail p-value in [0, 1] and the smallest expected count.

**It fails when:** The table is rejected for the reasons of `chi_square_independence`.

**Method:** Sum each cell as O ln(O / E) - (O - E), which has the same total because the sums of O and E are equal, double it and take the chi-square tail.


### cramersV

`cramersV(long[] table, long rows, long cols)`

**In plain words:** Measure how strongly the rows and the columns of a table of counts are associated. Use this to compare association across tables of different sizes.

**Inputs:**

- `table`: counts, row by row, `rows * cols` values of type u64; no zero row or column sum.
- `rows`, `cols`: unit-free sizes, each at least 2.

**Result:** A unit-free value in [0, 1].

**It fails when:** The table is rejected for the reasons of `chi_square_independence`.

**Method:** Divide the chi-square statistic by N times min(rows - 1, cols - 1) and take the square root.


### phiCoefficient

`phiCoefficient(long a, long b, long cc, long d)`

**In plain words:** Measure the association of two yes/no variables, with a sign. Use this for a two-by-two table of counts.

**Inputs:**

- `a`, `b`, `c`, `d`: the four cells of [[a, b], [c, d]], u64 counts; no margin is 0.

**Result:** A unit-free value in [-1, 1].

**It fails when:** A margin of the table is 0 (no value), or a product of counts is too large.

**Method:** Form a d - b c from exact integers and divide by the root of the product of the margins.


### mcnemar

`mcnemar(long b, long cc, int exact)`

**In plain words:** Check whether paired yes/no results changed in one direction more than in the other. Use this for before-and-after data on the same subjects.

**Inputs:**

- `b`, `c`: the two discordant counts, u64; b + c above 0 and below 2^24 for f32 or 2^53 for f64.
- `exact`: true for the exact binomial p-value, false for the chi-square form.

**Result:** A TestResult with the unit-free statistic ((b - c)^2 / (b + c), or min(b, c) when exact) and the p-value in [0, 1].

**It fails when:** b + c is 0, or it overflows or is too large for the type.

**Method:** Exact: p = min(1, 2 P(X <= min(b, c))) with X binomial(b + c, 1/2); beyond 1000 use the regularised incomplete beta function.


### pAdjust

`pAdjust(double[] p, int method, double[] out, long[] work)`

**In plain words:** Correct many p-values at once, so that false findings stay under control. Use Bonferroni, Sidak, Holm or Holm-Sidak to control the chance of any false finding; use Benjamini-Hochberg or Benjamini-Yekutieli to control the share of false findings.

**Inputs:**

- `p`: unit-free p-values, each finite and in [0, 1], at least one; `method`: one of the seven unit-free `AdjustMethod` choices.
- `alpha` (for `reject` only): unit-free level, above 0 and below 1.
- `out` (or `out_flags`) and `work`: writable slices of at least `p.len()` elements each; the crate does not allocate.

**Result:** `p_adjust` writes the adjusted p-values, in the input order, each in [0, 1]. `reject` writes the flags and returns the number of rejections.

**It fails when:** `p` is empty, or holds a NaN, an infinite value or a value outside [0, 1]; `alpha` is not in (0, 1); an output or `work` slice is shorter than `p`.

**Method:** Bonferroni `min(1, m p_i)`; Sidak `1 - (1 - p_i)^m`; Holm and Holm-Sidak take running maxima over the sorted p-values; Hochberg, Benjamini-Hochberg and Benjamini-Yekutieli take running minima from the largest value. Hochberg needs independent tests or some positive dependence; Benjamini-Yekutieli works under any dependence. There is no `_u` form: the adjusted values are probabilities.


### reject

`reject(double[] p, double alpha, int method, byte[] flags, long[] work)`

**In plain words:** Decide which tests stay significant after the correction, at a level you choose. It uses the same methods as `p_adjust`, applied to the p-values directly, and returns how many tests are rejected.

**Inputs:**

- `p`: unit-free p-values, each finite and in [0, 1], at least one; `method`: one of the seven unit-free `AdjustMethod` choices.
- `alpha` (for `reject` only): unit-free level, above 0 and below 1.
- `out` (or `out_flags`) and `work`: writable slices of at least `p.len()` elements each; the crate does not allocate.

**Result:** `reject` writes one flag per p-value, in the input order: 1 for a rejected test, 0 otherwise; it returns the number of rejections.

**It fails when:** `p` is empty, or holds a NaN, an infinite value or a value outside [0, 1]; `alpha` is not in (0, 1); an output or `work` slice is shorter than `p`.

**Method:** Bonferroni `min(1, m p_i)`; Sidak `1 - (1 - p_i)^m`; Holm and Holm-Sidak take running maxima over the sorted p-values; Hochberg, Benjamini-Hochberg and Benjamini-Yekutieli take running minima from the largest value. Hochberg needs independent tests or some positive dependence; Benjamini-Yekutieli works under any dependence. There is no `_u` form: the adjusted values are probabilities.


### ratioOfMeans

`Ratio ratioOfMeans(double[] x, double[] y, int variances, double confidence)`

**In plain words:** Give honest limits for the ratio of the means of two independent groups, for example a treated and a control group. Use it when the usual `ratio +/- error` could mislead because the mean of the second group is uncertain.

**Result:** A `Ratio` with `ratio`, `df`, `tQuantile`, `lower`, `upper`, `upTo`, `from` and `kind` (`0` bounded, `1` outside, `2` at most, `3` at least, `4` unlimited). The methods `lowerLimit()`, `upperLimit()`, `upToLimit()` and `fromLimit()` return an `OptionalDouble`: empty when the limit does not exist, never NaN. The `float` overload gives a `RatioF32`.

### ratioOfMeansFromSummary

`Ratio ratioOfMeansFromSummary(double mean1, double sd1, long n1, double mean2, double sd2, long n2, int variances, double confidence)`

**In plain words:** Give honest limits for the ratio of two means when you only have the mean, the standard deviation and the count of each group, as a paper often gives them.

**Result:** A `Ratio` with `ratio`, `df`, `tQuantile`, `lower`, `upper`, `upTo`, `from` and `kind` (`0` bounded, `1` outside, `2` at most, `3` at least, `4` unlimited). The methods `lowerLimit()`, `upperLimit()`, `upToLimit()` and `fromLimit()` return an `OptionalDouble`: empty when the limit does not exist, never NaN. The `float` overload gives a `RatioF32`.

### ratioOfMeansPaired

`Ratio ratioOfMeansPaired(double[] x, double[] y, double confidence)`

**In plain words:** Give honest limits for the ratio of the means of paired measurements, for example the same items before and after a treatment.

**Result:** A `Ratio` with `ratio`, `df`, `tQuantile`, `lower`, `upper`, `upTo`, `from` and `kind` (`0` bounded, `1` outside, `2` at most, `3` at least, `4` unlimited). The methods `lowerLimit()`, `upperLimit()`, `upToLimit()` and `fromLimit()` return an `OptionalDouble`: empty when the limit does not exist, never NaN. The `float` overload gives a `RatioF32`.

## C function coverage

Every header function is callable. There are no omitted C functions and no callbacks in this header.
`rm_stats_fisher_exact_f32` maps to `fisherExactF32` and
`rm_stats_fisher_conditional_odds_ratio_f32` maps to `fisherConditionalOddsRatioF32`.
These functions have no floating input, so Java cannot distinguish float overloads by their arguments.
All other precision pairs use overloads with the same lowerCamelCase name.

| C function | Java method |
|---|---|
| `rm_stats_pearson_test` | `pearsonTest` |
| `rm_stats_anderson_darling_k_sample` | `andersonDarlingKSample` |
| `rm_stats_anderson_darling_k_sample_f32` | `andersonDarlingKSample` |
| `rm_stats_anderson_darling_one_sample` | `andersonDarlingOneSample` |
| `rm_stats_anderson_darling_one_sample_f32` | `andersonDarlingOneSample` |
| `rm_stats_anderson_darling_sf` | `andersonDarlingSf` |
| `rm_stats_anderson_darling_sf_at` | `andersonDarlingSfAt` |
| `rm_stats_anderson_darling_sf_at_f32` | `andersonDarlingSfAt` |
| `rm_stats_anderson_darling_sf_f32` | `andersonDarlingSf` |
| `rm_stats_generalized_kendall` | `generalizedKendall` |
| `rm_stats_generalized_kendall_f32` | `generalizedKendall` |
| `rm_stats_kaplan_meier` | `kaplanMeier` |
| `rm_stats_kaplan_meier_at` | `kaplanMeierAt` |
| `rm_stats_kaplan_meier_at_f32` | `kaplanMeierAt` |
| `rm_stats_kaplan_meier_f32` | `kaplanMeier` |
| `rm_stats_kaplan_meier_interval` | `kaplanMeierInterval` |
| `rm_stats_kaplan_meier_interval_f32` | `kaplanMeierInterval` |
| `rm_stats_kaplan_meier_mean` | `kaplanMeierMean` |
| `rm_stats_kaplan_meier_mean_f32` | `kaplanMeierMean` |
| `rm_stats_kaplan_meier_quantile` | `kaplanMeierQuantile` |
| `rm_stats_kaplan_meier_quantile_f32` | `kaplanMeierQuantile` |
| `rm_stats_kolmogorov_exact_sf` | `kolmogorovExactSf` |
| `rm_stats_kolmogorov_exact_sf_f32` | `kolmogorovExactSf` |
| `rm_stats_kolmogorov_sf` | `kolmogorovSf` |
| `rm_stats_kolmogorov_sf_f32` | `kolmogorovSf` |
| `rm_stats_ks_one_sample` | `ksOneSample` |
| `rm_stats_ks_one_sample_f32` | `ksOneSample` |
| `rm_stats_ks_one_sample_work_len` | `ksOneSampleWorkLen` |
| `rm_stats_ks_two_sample` | `ksTwoSample` |
| `rm_stats_ks_two_sample_f32` | `ksTwoSample` |
| `rm_stats_kuiper_one_sample` | `kuiperOneSample` |
| `rm_stats_kuiper_one_sample_f32` | `kuiperOneSample` |
| `rm_stats_kuiper_sf` | `kuiperSf` |
| `rm_stats_kuiper_sf_f32` | `kuiperSf` |
| `rm_stats_kuiper_two_sample` | `kuiperTwoSample` |
| `rm_stats_kuiper_two_sample_f32` | `kuiperTwoSample` |
| `rm_stats_logrank_test` | `logrankTest` |
| `rm_stats_logrank_test_f32` | `logrankTest` |
| `rm_stats_ratio_of_means` | `ratioOfMeans` |
| `rm_stats_ratio_of_means_f32` | `ratioOfMeans` |
| `rm_stats_ratio_of_means_from_summary` | `ratioOfMeansFromSummary` |
| `rm_stats_ratio_of_means_from_summary_f32` | `ratioOfMeansFromSummary` |
| `rm_stats_ratio_of_means_paired` | `ratioOfMeansPaired` |
| `rm_stats_ratio_of_means_paired_f32` | `ratioOfMeansPaired` |
| `rm_stats_pearson_test_f32` | `pearsonTest` |
| `rm_stats_spearman_test` | `spearmanTest` |
| `rm_stats_spearman_test_f32` | `spearmanTest` |
| `rm_stats_pearson` | `pearson` |
| `rm_stats_pearson_f32` | `pearson` |
| `rm_stats_spearman` | `spearman` |
| `rm_stats_spearman_f32` | `spearman` |
| `rm_stats_kendall_tau_b` | `kendallTauB` |
| `rm_stats_kendall_tau_b_f32` | `kendallTauB` |
| `rm_stats_kendall_tau_b_merge` | `kendallTauBMerge` |
| `rm_stats_kendall_tau_b_merge_f32` | `kendallTauBMerge` |
| `rm_stats_fisher_exact` | `fisherExact` |
| `rm_stats_fisher_exact_f32` | `fisherExactF32` |
| `rm_stats_fisher_conditional_odds_ratio` | `fisherConditionalOddsRatio` |
| `rm_stats_fisher_conditional_odds_ratio_f32` | `fisherConditionalOddsRatioF32` |
| `rm_stats_fisher_odds_ratio_interval` | `fisherOddsRatioInterval` |
| `rm_stats_fisher_odds_ratio_interval_f32` | `fisherOddsRatioInterval` |
| `rm_stats_mann_whitney` | `mannWhitney` |
| `rm_stats_mann_whitney_f32` | `mannWhitney` |
| `rm_stats_mean` | `mean` |
| `rm_stats_mean_f32` | `mean` |
| `rm_stats_variance` | `variance` |
| `rm_stats_variance_f32` | `variance` |
| `rm_stats_skewness` | `skewness` |
| `rm_stats_skewness_f32` | `skewness` |
| `rm_stats_kurtosis` | `kurtosis` |
| `rm_stats_kurtosis_f32` | `kurtosis` |
| `rm_stats_weighted_mean` | `weightedMean` |
| `rm_stats_weighted_mean_f32` | `weightedMean` |
| `rm_stats_weighted_variance` | `weightedVariance` |
| `rm_stats_weighted_variance_f32` | `weightedVariance` |
| `rm_stats_weighted_variance_frequency` | `weightedVarianceFrequency` |
| `rm_stats_weighted_variance_frequency_f32` | `weightedVarianceFrequency` |
| `rm_stats_weighted_variance_reliability` | `weightedVarianceReliability` |
| `rm_stats_weighted_variance_reliability_f32` | `weightedVarianceReliability` |
| `rm_stats_sort_values` | `sortValues` |
| `rm_stats_sort_values_f32` | `sortValues` |
| `rm_stats_median` | `median` |
| `rm_stats_median_f32` | `median` |
| `rm_stats_linear_fit` | `linearFit` |
| `rm_stats_linear_fit_f32` | `linearFit` |
| `rm_stats_linear_fit_weighted` | `linearFitWeighted` |
| `rm_stats_linear_fit_weighted_f32` | `linearFitWeighted` |
| `rm_stats_linear_fit_origin` | `linearFitOrigin` |
| `rm_stats_linear_fit_origin_f32` | `linearFitOrigin` |
| `rm_stats_linear_band` | `linearBand` |
| `rm_stats_linear_band_f32` | `linearBand` |
| `rm_stats_poly_fit` | `polyFit` |
| `rm_stats_poly_fit_f32` | `polyFit` |
| `rm_stats_multi_fit` | `multiFit` |
| `rm_stats_multi_fit_f32` | `multiFit` |
| `rm_stats_theil_sen` | `theilSen` |
| `rm_stats_theil_sen_f32` | `theilSen` |
| `rm_stats_histogram_counts` | `histogramCounts` |
| `rm_stats_histogram_counts_f32` | `histogramCounts` |
| `rm_stats_histogram_density` | `histogramDensity` |
| `rm_stats_histogram_density_f32` | `histogramDensity` |
| `rm_stats_histogram_equal_counts` | `histogramEqualCounts` |
| `rm_stats_histogram_equal_counts_f32` | `histogramEqualCounts` |
| `rm_stats_histogram_equal_density` | `histogramEqualDensity` |
| `rm_stats_histogram_equal_density_f32` | `histogramEqualDensity` |
| `rm_stats_histogram_weighted` | `histogramWeighted` |
| `rm_stats_histogram_weighted_f32` | `histogramWeighted` |
| `rm_stats_histogram_weighted_density` | `histogramWeightedDensity` |
| `rm_stats_histogram_weighted_density_f32` | `histogramWeightedDensity` |
| `rm_stats_bin_width_sturges` | `binWidthSturges` |
| `rm_stats_bin_width_sturges_f32` | `binWidthSturges` |
| `rm_stats_bin_width_scott` | `binWidthScott` |
| `rm_stats_bin_width_scott_f32` | `binWidthScott` |
| `rm_stats_bin_width_freedman_diaconis` | `binWidthFreedmanDiaconis` |
| `rm_stats_bin_width_freedman_diaconis_f32` | `binWidthFreedmanDiaconis` |
| `rm_stats_bandwidth_scott` | `bandwidthScott` |
| `rm_stats_bandwidth_scott_f32` | `bandwidthScott` |
| `rm_stats_bandwidth_silverman` | `bandwidthSilverman` |
| `rm_stats_bandwidth_silverman_f32` | `bandwidthSilverman` |
| `rm_stats_kde_gaussian` | `kdeGaussian` |
| `rm_stats_kde_gaussian_f32` | `kdeGaussian` |
| `rm_stats_kde_gaussian_cdf` | `kdeGaussianCdf` |
| `rm_stats_kde_gaussian_cdf_f32` | `kdeGaussianCdf` |
| `rm_stats_autocovariance_biased` | `autocovarianceBiased` |
| `rm_stats_autocovariance_biased_f32` | `autocovarianceBiased` |
| `rm_stats_autocovariance_unbiased` | `autocovarianceUnbiased` |
| `rm_stats_autocovariance_unbiased_f32` | `autocovarianceUnbiased` |
| `rm_stats_autocorrelation_biased` | `autocorrelationBiased` |
| `rm_stats_autocorrelation_biased_f32` | `autocorrelationBiased` |
| `rm_stats_autocorrelation_unbiased` | `autocorrelationUnbiased` |
| `rm_stats_autocorrelation_unbiased_f32` | `autocorrelationUnbiased` |
| `rm_stats_ljung_box` | `ljungBox` |
| `rm_stats_ljung_box_f32` | `ljungBox` |
| `rm_stats_fit_work_len` | `fitWorkLen` |
| `rm_stats_theil_sen_work_len` | `theilSenWorkLen` |
| `rm_stats_rank` | `rank` |
| `rm_stats_rank_f32` | `rank` |
| `rm_stats_trimmed_mean` | `trimmedMean` |
| `rm_stats_trimmed_mean_f32` | `trimmedMean` |
| `rm_stats_winsorized_mean` | `winsorizedMean` |
| `rm_stats_winsorized_mean_f32` | `winsorizedMean` |
| `rm_stats_hodges_lehmann` | `hodgesLehmann` |
| `rm_stats_hodges_lehmann_f32` | `hodgesLehmann` |
| `rm_stats_hodges_lehmann_shift` | `hodgesLehmannShift` |
| `rm_stats_hodges_lehmann_shift_f32` | `hodgesLehmannShift` |
| `rm_stats_quantile` | `quantile` |
| `rm_stats_quantile_f32` | `quantile` |
| `rm_stats_quantile_sorted` | `quantileSorted` |
| `rm_stats_quantile_sorted_f32` | `quantileSorted` |
| `rm_stats_iqr` | `iqr` |
| `rm_stats_iqr_f32` | `iqr` |
| `rm_stats_weighted_quantile` | `weightedQuantile` |
| `rm_stats_weighted_quantile_f32` | `weightedQuantile` |
| `rm_stats_weighted_quantile_sorted` | `weightedQuantileSorted` |
| `rm_stats_weighted_quantile_sorted_f32` | `weightedQuantileSorted` |
| `rm_stats_weighted_median` | `weightedMedian` |
| `rm_stats_weighted_median_f32` | `weightedMedian` |
| `rm_stats_mad` | `mad` |
| `rm_stats_mad_f32` | `mad` |
| `rm_stats_mad_normal` | `madNormal` |
| `rm_stats_mad_normal_f32` | `madNormal` |
| `rm_stats_sn` | `sn` |
| `rm_stats_sn_f32` | `sn` |
| `rm_stats_qn` | `qn` |
| `rm_stats_qn_f32` | `qn` |
| `rm_stats_wilcoxon` | `wilcoxon` |
| `rm_stats_wilcoxon_f32` | `wilcoxon` |
| `rm_stats_t_test_one_sample` | `tTestOneSample` |
| `rm_stats_t_test_one_sample_f32` | `tTestOneSample` |
| `rm_stats_t_test_two_sample` | `tTestTwoSample` |
| `rm_stats_t_test_two_sample_f32` | `tTestTwoSample` |
| `rm_stats_t_test_paired` | `tTestPaired` |
| `rm_stats_t_test_paired_f32` | `tTestPaired` |
| `rm_stats_t_test_one_sample_from_summary` | `tTestOneSampleFromSummary` |
| `rm_stats_t_test_one_sample_from_summary_f32` | `tTestOneSampleFromSummary` |
| `rm_stats_t_test_two_sample_from_summary` | `tTestTwoSampleFromSummary` |
| `rm_stats_t_test_two_sample_from_summary_f32` | `tTestTwoSampleFromSummary` |
| `rm_stats_cohen_d` | `cohenD` |
| `rm_stats_cohen_d_f32` | `cohenD` |
| `rm_stats_hedges_g` | `hedgesG` |
| `rm_stats_hedges_g_f32` | `hedgesG` |
| `rm_stats_anova_one_way` | `anovaOneWay` |
| `rm_stats_anova_one_way_f32` | `anovaOneWay` |
| `rm_stats_anova_one_way_from_summary` | `anovaOneWayFromSummary` |
| `rm_stats_anova_one_way_from_summary_f32` | `anovaOneWayFromSummary` |
| `rm_stats_kruskal_wallis` | `kruskalWallis` |
| `rm_stats_kruskal_wallis_f32` | `kruskalWallis` |
| `rm_stats_f_test_variances` | `fTestVariances` |
| `rm_stats_f_test_variances_f32` | `fTestVariances` |
| `rm_stats_levene` | `levene` |
| `rm_stats_levene_f32` | `levene` |
| `rm_stats_brown_forsythe` | `brownForsythe` |
| `rm_stats_brown_forsythe_f32` | `brownForsythe` |
| `rm_stats_bartlett` | `bartlett` |
| `rm_stats_bartlett_f32` | `bartlett` |
| `rm_stats_bartlett_from_summary` | `bartlettFromSummary` |
| `rm_stats_bartlett_from_summary_f32` | `bartlettFromSummary` |
| `rm_stats_chi_square_gof` | `chiSquareGof` |
| `rm_stats_chi_square_gof_f32` | `chiSquareGof` |
| `rm_stats_chi_square_gof_uniform` | `chiSquareGofUniform` |
| `rm_stats_chi_square_gof_uniform_f32` | `chiSquareGofUniform` |
| `rm_stats_chi_square_independence` | `chiSquareIndependence` |
| `rm_stats_chi_square_independence_f32` | `chiSquareIndependence` |
| `rm_stats_g_test_gof` | `gTestGof` |
| `rm_stats_g_test_gof_f32` | `gTestGof` |
| `rm_stats_g_test_independence` | `gTestIndependence` |
| `rm_stats_g_test_independence_f32` | `gTestIndependence` |
| `rm_stats_expected_counts` | `expectedCounts` |
| `rm_stats_expected_counts_f32` | `expectedCounts` |
| `rm_stats_cramers_v` | `cramersV` |
| `rm_stats_cramers_v_f32` | `cramersV` |
| `rm_stats_phi_coefficient` | `phiCoefficient` |
| `rm_stats_phi_coefficient_f32` | `phiCoefficient` |
| `rm_stats_mcnemar` | `mcnemar` |
| `rm_stats_mcnemar_f32` | `mcnemar` |
| `rm_stats_p_adjust` | `pAdjust` |
| `rm_stats_p_adjust_f32` | `pAdjust` |
| `rm_stats_reject` | `reject` |
| `rm_stats_reject_f32` | `reject` |
| `rm_stats_error_kind` | `errorKind(int code)` returns the error enum |
| `rm_stats_error_kind_name` | `errorKindName(int code)` returns its native name |
| `rm_stats_version` | `version()` returns the native version |

## Count tests and p-value adjustments

These methods take counts and p-values. The plain call comes first. Each has a `double` form and a `float` form. The `float` form of a method with no `float` argument ends in `F32`.

- `chiSquareGof(observed, expected, estimatedParameters)`, `chiSquareGofUniform(observed)`, `chiSquareIndependence(table, rows, cols, yates)`: chi-square tests of counts. Result: a record with `statistic`, `df`, `pValue` and `minExpected`, all unitless. `yates` is 0 or 1.
- `gTestGof(observed, expected, estimatedParameters)`, `gTestIndependence(table, rows, cols)`: G tests, same result.
- `expectedCounts(table, rows, cols, out)`: expected counts, written to `out` (rows times cols values).
- `cramersV(table, rows, cols)`, `phiCoefficient(a, b, c, d)`: association measures, unitless.
- `mcnemar(b, c, exact)`: McNemar test of the discordant counts; `exact` is 0 or 1. Result: `TestResult`.
- `pAdjust(p, method, out, work)`: adjusted p-values. `method` is a code: 0 bonferroni, 1 sidak, 2 holm, 3 holm-sidak, 4 hochberg, 5 bh, 6 by. `work` holds as many values as `p`.
- `reject(p, alpha, method, flags, work)`: writes 1 or 0 to `flags` and returns the number of rejected tests.

A table is a flat row-major `long[]` with its row and column counts. Each method throws `StatsException` when the library rejects the call (for example a p-value above 1, or a table with one row).

```java
double[] out = new double[4];
Stats.pAdjust(new double[] {0.01, 0.04, 0.03, 0.005}, 2, out, new long[4]);
System.out.println(Arrays.toString(out));
```

Output:

```text
[0.03, 0.06, 0.06, 0.02]
```

## Streaming classes

Four classes hold a running state that the object owns (a C struct of 64 bytes, no handle): `RunningMoments`, `RunningWeighted`, `RunningCovariance` and `ExponentialMoments`, each with an `F32` twin for `float`. The constructor calls `init`; `push`, `pushArray`, `merge` and one getter per result follow. They are made by `java/generate_streaming.py`. A bad value throws `StatsException`. Two more classes keep a running histogram and a quantile sketch: `RunningHistogram` and `QuantileSketch`, each with an `F32` twin. They are written by hand, not generated, because the state points to count buffers that the object owns and keeps alive. `pushArray` adds a whole array, `pushArraySkipping` adds the finite values and returns how many it skipped, `merge` joins two objects with equal setup, and `quantileBins` and `quantile` read a percentile.

```java
RunningMoments m = new RunningMoments();
m.pushArray(new double[] {1, 2, 3, 4});
System.out.println(m.mean()); // 2.5
```

The C functions that the classes call:

- `rm_stats_running_moments_init`
- `rm_stats_running_moments_init_f32`
- `rm_stats_running_moments_push`
- `rm_stats_running_moments_push_f32`
- `rm_stats_running_moments_push_array`
- `rm_stats_running_moments_push_array_f32`
- `rm_stats_running_moments_merge`
- `rm_stats_running_moments_merge_f32`
- `rm_stats_running_moments_count`
- `rm_stats_running_moments_count_f32`
- `rm_stats_running_moments_mean`
- `rm_stats_running_moments_mean_f32`
- `rm_stats_running_moments_variance`
- `rm_stats_running_moments_variance_f32`
- `rm_stats_running_moments_variance_population`
- `rm_stats_running_moments_variance_population_f32`
- `rm_stats_running_moments_standard_deviation`
- `rm_stats_running_moments_standard_deviation_f32`
- `rm_stats_running_moments_standard_error`
- `rm_stats_running_moments_standard_error_f32`
- `rm_stats_running_moments_min`
- `rm_stats_running_moments_min_f32`
- `rm_stats_running_moments_max`
- `rm_stats_running_moments_max_f32`
- `rm_stats_running_moments_skewness`
- `rm_stats_running_moments_skewness_f32`
- `rm_stats_running_moments_kurtosis`
- `rm_stats_running_moments_kurtosis_f32`
- `rm_stats_running_weighted_init`
- `rm_stats_running_weighted_init_f32`
- `rm_stats_running_weighted_push`
- `rm_stats_running_weighted_push_f32`
- `rm_stats_running_weighted_push_array`
- `rm_stats_running_weighted_push_array_f32`
- `rm_stats_running_weighted_merge`
- `rm_stats_running_weighted_merge_f32`
- `rm_stats_running_weighted_count`
- `rm_stats_running_weighted_count_f32`
- `rm_stats_running_weighted_sum_of_weights`
- `rm_stats_running_weighted_sum_of_weights_f32`
- `rm_stats_running_weighted_mean`
- `rm_stats_running_weighted_mean_f32`
- `rm_stats_running_weighted_variance`
- `rm_stats_running_weighted_variance_f32`
- `rm_stats_running_covariance_init`
- `rm_stats_running_covariance_init_f32`
- `rm_stats_running_covariance_push`
- `rm_stats_running_covariance_push_f32`
- `rm_stats_running_covariance_push_array`
- `rm_stats_running_covariance_push_array_f32`
- `rm_stats_running_covariance_merge`
- `rm_stats_running_covariance_merge_f32`
- `rm_stats_running_covariance_count`
- `rm_stats_running_covariance_count_f32`
- `rm_stats_running_covariance_covariance`
- `rm_stats_running_covariance_covariance_f32`
- `rm_stats_running_covariance_correlation`
- `rm_stats_running_covariance_correlation_f32`
- `rm_stats_running_covariance_slope`
- `rm_stats_running_covariance_slope_f32`
- `rm_stats_running_covariance_intercept`
- `rm_stats_running_covariance_intercept_f32`
- `rm_stats_exponential_moments_init`
- `rm_stats_exponential_moments_init_f32`
- `rm_stats_exponential_moments_push`
- `rm_stats_exponential_moments_push_f32`
- `rm_stats_exponential_moments_push_array`
- `rm_stats_exponential_moments_push_array_f32`
- `rm_stats_exponential_moments_count`
- `rm_stats_exponential_moments_count_f32`
- `rm_stats_exponential_moments_mean`
- `rm_stats_exponential_moments_mean_f32`
- `rm_stats_exponential_moments_variance`
- `rm_stats_exponential_moments_variance_f32`
- `rm_stats_exponential_moments_standard_deviation`
- `rm_stats_exponential_moments_standard_deviation_f32`
- `rm_stats_running_histogram_init`
- `rm_stats_running_histogram_init_f32`
- `rm_stats_running_histogram_merge`
- `rm_stats_running_histogram_merge_f32`
- `rm_stats_running_histogram_push_array`
- `rm_stats_running_histogram_push_array_f32`
- `rm_stats_running_histogram_push_array_skipping`
- `rm_stats_running_histogram_push_array_skipping_f32`
- `rm_stats_running_histogram_quantile_bins`
- `rm_stats_running_histogram_quantile_bins_f32`
- `rm_stats_running_sketch_init`
- `rm_stats_running_sketch_init_f32`
- `rm_stats_running_sketch_merge`
- `rm_stats_running_sketch_merge_f32`
- `rm_stats_running_sketch_push_array`
- `rm_stats_running_sketch_push_array_f32`
- `rm_stats_running_sketch_push_array_skipping`
- `rm_stats_running_sketch_push_array_skipping_f32`
- `rm_stats_running_sketch_quantile`
- `rm_stats_running_sketch_quantile_f32`

## Whole-task records

These C functions have no Java method. It gives a record of several results; the single functions that it joins are in this language. A measured input has the standard error and the intervals in the record itself.

- `rm_stats_describe_sample`
- `rm_stats_describe_sample_f32`
- `rm_stats_compare_two_groups`
- `rm_stats_compare_two_groups_f32`
- `rm_stats_compare_paired`
- `rm_stats_compare_paired_f32`

## Missing: running percentiles and histograms

Use `RunningHistogram` and `QuantileSketch` for running counts and quantiles. Their constructors initialize the state; `pushArraySkipping` adds finite values and returns the number skipped.

## Release notes

Version 0.1.2 provides all 36 statistical operations in double and float precision,
with records for test and interval results and caller-owned error details.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
