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

