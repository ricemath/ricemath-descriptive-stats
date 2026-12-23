# ricemath-descriptive-stats

**Languages:** [Rust](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/pages/under-construction.md#vb)

## In plain words

Numbers from the real world are messy. This library helps you make sense of them.

It finds a typical value. It shows how far the values spread. It checks whether two things move together.
You give it your numbers. It gives back one answer, or tells you why it cannot.
Terms such as <abbr title="the middle value of a sorted list">median</abbr> and <abbr title="a value far from most of the other values">outlier</abbr> are explained in Words to know below.

### What you can do with it

- Find a typical wait or price with [<abbr title="the sum of values divided by their count">mean</abbr>](#mean) or [`median`](#median).
- Put values in order and give each a position with [`sort_values`](#sort_values) and [<abbr title="a value’s position when the data are put in increasing order">rank</abbr>](#rank).
- Find the value below which a chosen share of your data falls with [<abbr title="a value at a chosen fraction of the sorted data">quantile</abbr>](#quantile).
- Measure how spread out values are with [<abbr title="a measure of spread in the square of the data unit">variance</abbr>](#variance) or [`mad`](#mad).
- Ignore a few extreme values with [`trimmed_mean`](#trimmed_mean).
- Ask whether two groups differ with [`mann_whitney`](#mann_whitney).
- Ask whether two measurements rise together with [`pearson`](#pearson) or [`spearman`](#spearman).
- Test a table of counts with [`fisher_exact`](#fisher_exact).

### Who uses it

- Workshop managers compare delivery times from two suppliers.
- Lab scientists check whether a treatment changes a measurement.
- Software engineers summarise response times and find slow outliers.
- Teachers and students check whether study time and test marks move together.

### Main topics

- Order and ranks: [Ranking](https://en.wikipedia.org/wiki/Ranking) puts values in sequence.
- Quantiles: a [quantile](https://en.wikipedia.org/wiki/Quantile) marks a value at a chosen fraction of the data.
- Means and shape: the mean and [<abbr title="summaries based on powers of distances from the mean">moments</abbr>](https://en.wikipedia.org/wiki/Moment_(mathematics)) summarise the centre and shape.
- <abbr title="less sensitive to a few outliers">Robust</abbr> summaries: [robust statistics](https://en.wikipedia.org/wiki/Robust_statistics) resist a few extreme values.
- Group comparison: the [Mann-Whitney U test](https://en.wikipedia.org/wiki/Mann%E2%80%93Whitney_U_test) compares two groups.
- Counts and odds: [Fisher's exact test](https://en.wikipedia.org/wiki/Fisher%27s_exact_test) tests a table of counts.
- Association: [<abbr title="a measure of how two measurements vary together">correlation</abbr>](https://en.wikipedia.org/wiki/Correlation) measures how two things vary together.

### Worked example

A workshop records five delivery times in days: 3, 5, 4, 9 and 4.
The `mean` is 5 days. The `median` is 4 days.
One late delivery of 9 days pulls the mean up but leaves the median at 4.

## Words to know

- **[Sample](https://en.wikipedia.org/wiki/Sample_(statistics)):** a set of measured or observed values.
- **[Unit](https://en.wikipedia.org/wiki/Unit_of_measurement):** the measure attached to a value, such as seconds or metres.
- **[Slice](https://en.wikipedia.org/wiki/Array_slicing):** a view of a sequence of values stored by your program.
- **[Finite](https://en.wikipedia.org/wiki/IEEE_754):** a number that is neither infinity nor NaN, the marker for an undefined number.
- **[Float](https://en.wikipedia.org/wiki/Floating-point_arithmetic):** a number stored with limited precision, using Rust's `f32` or `f64` type.
- **[Precision](https://en.wikipedia.org/wiki/Floating-point_arithmetic):** the amount of detail a stored number can keep.
- **[Mean](https://en.wikipedia.org/wiki/Mean):** the sum of values divided by their count.
- **[Median](https://en.wikipedia.org/wiki/Median):** the middle sorted value, or the average of the two middle values.
- **[Rank](https://en.wikipedia.org/wiki/Ranking):** a value's position when the sample is put in increasing order.
- **[Tie](https://en.wikipedia.org/wiki/Ranking):** two or more equal values, including negative and positive zero.
- **[Quantile](https://en.wikipedia.org/wiki/Quantile):** a value at a chosen fraction of the sorted sample.
- **[Percentile](https://en.wikipedia.org/wiki/Percentile):** a quantile whose fraction is written as a percentage.
- **[Quartile](https://en.wikipedia.org/wiki/Quartile):** a quantile at one quarter, one half or three quarters of the sample.
- **[Interpolation](https://en.wikipedia.org/wiki/Interpolation):** choosing a value between two known values.
- **[Weight](https://en.wikipedia.org/wiki/Weighted_arithmetic_mean):** a number that sets how much an observation contributes.
- **[Variance](https://en.wikipedia.org/wiki/Variance):** a measure of spread in the square of the data unit.
- **[Standard deviation](https://en.wikipedia.org/wiki/Standard_deviation):** the square root of variance, in the data unit.
- **[Bias correction](https://en.wikipedia.org/wiki/Bias_of_an_estimator):** an adjustment for estimating a population from a sample.
- **[Moment](https://en.wikipedia.org/wiki/Moment_(mathematics)):** a summary based on powers of distances from the mean.
- **[Skewness](https://en.wikipedia.org/wiki/Skewness):** a measure of how uneven the two sides of a distribution are.
- **[Excess kurtosis](https://en.wikipedia.org/wiki/Kurtosis):** a measure of tail weight relative to a normal distribution.
- **[Distribution](https://en.wikipedia.org/wiki/Probability_distribution):** a description of how values or probabilities are spread.
- **[Normal distribution](https://en.wikipedia.org/wiki/Normal_distribution):** the symmetric bell-shaped distribution used by some methods.
- **[Outlier](https://en.wikipedia.org/wiki/Outlier):** a value far from most of the other values.
- **[Robust](https://en.wikipedia.org/wiki/Robust_statistics):** less sensitive to a few outliers.
- **[Location](https://en.wikipedia.org/wiki/Location_parameter):** a typical value of a sample.
- **[Scale](https://en.wikipedia.org/wiki/Statistical_dispersion):** a measure of how far values spread.
- **[Correlation](https://en.wikipedia.org/wiki/Correlation):** a measure of how two measurements vary together.
- **[Coefficient](https://en.wikipedia.org/wiki/Correlation_coefficient):** the number that describes the strength and direction of a relation.
- **[Statistic](https://en.wikipedia.org/wiki/Statistic):** a number calculated from observations for a test.
- **[Null assumption](https://en.wikipedia.org/wiki/Null_hypothesis):** the no-change or no-association assumption used by a test.
- **[P-value](https://en.wikipedia.org/wiki/P-value):** the probability, under the null assumption, of results at least as extreme as those observed.
- **[Alternative](https://en.wikipedia.org/wiki/Alternative_hypothesis):** the direction of difference or association that a test checks.
- **[Exact test](https://en.wikipedia.org/wiki/Exact_test):** a test that counts possible results under the null assumption.
- **[Approximation](https://en.wikipedia.org/wiki/Approximation):** a calculation that replaces a more detailed probability model.
- **[Continuity correction](https://en.wikipedia.org/wiki/Continuity_correction):** a half-step adjustment when a smooth model represents discrete ranks.
- **[Odds](https://en.wikipedia.org/wiki/Odds):** the chance of an event divided by the chance of its absence.
- **[Odds ratio](https://en.wikipedia.org/wiki/Odds_ratio):** the odds in one group divided by the odds in another group.
- **[Margin](https://en.wikipedia.org/wiki/Contingency_table):** a row or column total of a table.
- **[Conditional](https://en.wikipedia.org/wiki/Conditional_probability):** calculated with the table margins held fixed.
- **[Confidence interval](https://en.wikipedia.org/wiki/Confidence_interval):** bounds made by a method that covers the true value at the stated rate in repeated use.
- **[Scratch](https://en.wikipedia.org/wiki/Scratch_space):** caller-owned space that a function can overwrite while it works.
- **[Overflow](https://en.wikipedia.org/wiki/Arithmetic_overflow):** a number or storage size that is too large for its type.
- **[Population](https://en.wikipedia.org/wiki/Statistical_population):** the larger set of values that a sample is used to describe.
- **[Student-t distribution](https://en.wikipedia.org/wiki/Student%27s_t-distribution):** a symmetric probability model used here to test correlation coefficients.
- **[Degrees of freedom](https://en.wikipedia.org/wiki/Degrees_of_freedom_(statistics)):** the independent information count used to choose a test distribution.
- **[Gamma function](https://en.wikipedia.org/wiki/Gamma_function):** an extension of factorials to noninteger inputs.
- **[Complementary error function](https://en.wikipedia.org/wiki/Error_function):** a function used to calculate normal tail probabilities.
- **[Logarithm](https://en.wikipedia.org/wiki/Logarithm):** the power needed to obtain a number from a given base.

## How the parts fit together

![Routes from measurements to summaries, tests and sorted quantiles; counts feed Fisher functions](../images/function-flow.svg)

- Start with the common input rules: finite values and enough of them. Choose the question you want to answer before choosing a function.
- Order and ranks: `sort_values` and `median` sort the data in place. `rank` leaves the data unchanged and fills `order` and `out`.
- Quantiles: use `quantile` on unsorted data. For several fractions, call `sort_values` once, then pass the sorted slice to `quantile_sorted` for each fraction. Use the weighted forms when each value has a weight.
- Means and moments: `mean`, `variance`, `skewness` and `kurtosis` describe the centre, spread and shape.
- Choose a robust form when outliers worry you: `trimmed_mean`, `winsorized_mean` or `hodges_lehmann` for the centre, and `mad`, `sn` or `qn` for spread.
- Compare groups: `mann_whitney` for two separate groups and `wilcoxon` for paired changes. These take observations or differences and do not need summary results. They calculate ranks internally. Choose the exact method for eligible data without ties; otherwise choose the normal approximation with tie adjustment.
- Tables of counts: `fisher_exact` gives a p-value. `fisher_conditional_odds_ratio` and `fisher_odds_ratio_interval` describe the effect size.
- Association: `pearson` for straight-line links, `spearman` and `kendall_tau_b` for rank links. `pearson_test` and `spearman_test` take the original paired measurements and return both a coefficient and a p-value. They do not take a precomputed coefficient. Spearman functions calculate ranks internally, so pass measurements rather than the output of `rank`.
- Result flows: summaries describe your data; group tests and table tests take the original observations or counts. There is no required pipeline through all groups. A positive `variance` can feed `sqrt` to express spread in the original unit.
- Quantile rules: `from_number` and `number` convert between a rule and its number; pass the rule to the quantile functions.

![Mean and median of five delivery times; the late value pulls the mean up](../images/mean-median.svg)

## Common input rules

Unless a section says otherwise, data values must be finite.
A data slice must have fewer than `2^24` values for `f32` or `2^53` values for `f64`.
Each section gives its minimum length.
The symbol `n` means the number of data values.
The symbol `U` means the unit of your data.
All option inputs have no unit.
Scratch lengths count elements, not bytes; the initial contents do not matter.
Storage sizes must fit Rust's `usize` type.
A function returns `InvalidInput` for a broken input rule.
It returns `NoValue` when valid inputs cannot give the required finite result.
The Fisher functions explicitly permit infinity or NaN in their odds results.

Option choices:

- `kind`: `QuantileType::Type1` through `Type9` choose the nine Hyndman-Fan quantile rules.
- `bias`: `Bias::Biased` describes the supplied sample; `Bias::Corrected` adjusts for estimating a population.
- `alternative`: `TwoSided` checks either direction, `Less` checks a lower first sample or negative association, and `Greater` checks a higher first sample or positive association.
- `method`: `Method::Exact` counts possible rank outcomes; `Method::Asymptotic` uses a normal approximation with tie adjustment.
- `continuity`: `true` applies the half-step correction to an approximation; `false` omits it, and exact tests ignore it.

## Order and ranks

### sort_values

**In plain words:** Put measurements in order from smallest to largest. Use this before you inspect a list or call a function that needs sorted values.

**Inputs:**

- `data`: values in U; zero or more finite values, subject to the common count limit.

**Result:** No value; it sorts `data` in place, with negative zero before positive zero.

**It fails when:** A common data rule is broken.

**Method:** Check the input, then sort by the total order of floating-point values.

### median

**In plain words:** Find a typical middle value. Use this when a few very large or small measurements could distort an average.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit.

**Result:** The median in U; it sorts `data` in place.

**It fails when:** A common data rule is broken.

**Method:** Sort the data and select the middle value or the midpoint of the two middle values.

### rank

**In plain words:** Find where each measurement stands in a sorted list. Choose how equal values share their positions.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit.
- `method`: unit-free `TieMethod::Average`, `Min`, `Max`, `Dense` or `Ordinal`.
- `order`: writable index storage, at least n elements; no unit.
- `out`: writable rank storage, at least n elements; no unit.

**Result:** No return value; `out[..n]` holds unit-free ranks starting at 1, and `order[..n]` holds sorted input positions. Data stay unchanged. Average shares the mean rank; Min and Max share the end ranks; Dense uses consecutive group ranks; Ordinal breaks ties by input position.

**It fails when:** A common data rule is broken. Either output buffer is too short.

**Method:** Sort input positions and assign ranks to each group of equal values.

## Quantiles and middle spread

### quantile

**In plain words:** Find a value at a chosen point in a sorted sample. Use this for a delivery-time percentile or a lower or upper quartile.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit.
- `p`: a unit-free fraction; finite and in [0, 1].
- `kind`: a unit-free quantile rule, `Type1` through `Type9`.

**Result:** A quantile in U. It sorts `data` in place.

**It fails when:** A common data rule is broken. The probability is invalid.

**Method:** Select or interpolate sorted values using the chosen Hyndman-Fan rule.

### quantile_sorted

**In plain words:** Find a percentile when your measurements are already in order. This avoids sorting them again.

**Inputs:**

- `sorted`: values in U; at least one finite value, subject to the common count limit. Values must be in increasing order.
- `p`: a unit-free fraction; finite and in [0, 1].
- `kind`: a unit-free quantile rule, `Type1` through `Type9`.

**Result:** A quantile in U. The input stays unchanged.

**It fails when:** A common data rule is broken. The probability is invalid. The input is not in increasing order.

**Method:** Select or interpolate sorted values using the chosen Hyndman-Fan rule.

### iqr

**In plain words:** Measure the width of the middle half of your measurements. Use this to describe spread when extreme values are a concern.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit.
- `kind`: a unit-free quantile rule, `Type1` through `Type9`.

**Result:** The interquartile range in U; it sorts `data` in place.

**It fails when:** A common data rule is broken. The calculated result is not finite.

**Method:** Subtract the lower quartile from the upper quartile using the chosen rule.

### weighted_quantile

**In plain words:** Find a percentile when observations have different weights. Use this when some observations must count more than others.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit.
- `weights`: unit-free contributions, one per data value; finite and nonnegative, with a positive finite sum.
- `p`: a unit-free fraction; finite and in [0, 1].

**Result:** A selected data value in U; zero-weight values are never selected. It sorts data and matching weights in place.

**It fails when:** A common data rule is broken. A weight rule is broken. The probability is invalid.

**Method:** Select the first positive-weight value whose accumulated weight reaches the requested fraction.

### weighted_quantile_sorted

**In plain words:** Find a percentile when observations have different weights. Use this when some observations must count more than others.

**Inputs:**

- `sorted`: values in U; at least one finite value, subject to the common count limit. Values must be in increasing order.
- `weights`: unit-free contributions, one per data value; finite and nonnegative, with a positive finite sum.
- `p`: a unit-free fraction; finite and in [0, 1].

**Result:** A selected data value in U; zero-weight values are never selected. Both inputs stay unchanged.

**It fails when:** A common data rule is broken. A weight rule is broken. The probability is invalid. Values are not sorted.

**Method:** Select the first positive-weight value whose accumulated weight reaches the requested fraction.

### weighted_median

**In plain words:** Find a middle value when observations have different weights. Use this when some observations must count more than others.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit.
- `weights`: unit-free contributions, one per data value; finite and nonnegative, with a positive finite sum.

**Result:** A selected data value in U; zero-weight values are never selected. It sorts data and matching weights in place.

**It fails when:** A common data rule is broken. A weight rule is broken.

**Method:** Select the first positive-weight value whose accumulated weight reaches the requested fraction of one half.

## Means and moments

### mean

**In plain words:** Find the average measurement. Use this to describe the overall level when all observations should count equally.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit.

**Result:** The arithmetic mean in U; data stay unchanged.

**It fails when:** A common data rule is broken. The calculated result is not finite.

**Method:** Sum with rounding compensation and correct the mean in a second pass.

### variance

**In plain words:** Measure how widely your measurements vary around their average. Use the corrected choice to estimate spread in a larger population.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit. With `Corrected`, at least 2 values are required.
- `bias`: the unit-free choice `Biased` or `Corrected`.

**Result:** The variance in U squared; constant data give zero. Data stay unchanged.

**It fails when:** A common data rule is broken. The calculated result is not finite.

**Method:** Use corrected two-pass squared distances from the mean.

### skewness

**In plain words:** Check whether one side of your measurements stretches farther than the other. Use this to describe an uneven distribution.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit. With `Corrected`, at least 3 values are required.
- `bias`: the unit-free choice `Biased` or `Corrected`.

**Result:** Unit-free skewness; positive values indicate a longer upper side. Data stay unchanged.

**It fails when:** A common data rule is broken. The calculated result is not finite. Zero spread prevents this result.

**Method:** Use scaled third and second moments, with the selected bias adjustment.

### kurtosis

**In plain words:** Measure how strongly the tails of your measurements differ from a bell-shaped distribution. Use this to describe the influence of unusually distant values.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit. With `Corrected`, at least 4 values are required.
- `bias`: the unit-free choice `Biased` or `Corrected`.

**Result:** Unit-free excess kurtosis; a normal distribution has reference value zero. Data stay unchanged.

**It fails when:** A common data rule is broken. The calculated result is not finite. Zero spread prevents this result.

**Method:** Use scaled fourth and second moments, with the selected bias adjustment.

### weighted_mean

**In plain words:** Find an average when observations have different weights. Use this when some measurements must contribute more than others.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit.
- `weights`: unit-free contributions, one per data value; finite and nonnegative, with a positive finite sum.

**Result:** The weighted mean in U. Data stay unchanged.

**It fails when:** A common data rule is broken. The calculated result is not finite. A weight rule is broken.

**Method:** Use compensated weighted sums and a second correction pass.

### weighted_variance

**In plain words:** Measure spread when observations have different weights. Use this to describe the supplied weighted data without a sample correction.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit.
- `weights`: unit-free contributions, one per data value; finite and nonnegative, with a positive finite sum.

**Result:** The weighted variance in U squared. Data stay unchanged.

**It fails when:** A common data rule is broken. The calculated result is not finite. A weight rule is broken.

**Method:** Divide the weighted squared distances from the weighted mean by the total weight.

### weighted_variance_frequency

**In plain words:** Estimate spread when weights describe how often observations occur. Use this for data collected as values and counts.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit.
- `weights`: unit-free contributions, one per data value; finite and nonnegative, with a positive finite sum. Real, noninteger weights are also accepted.

**Result:** The weighted variance in U squared. Data stay unchanged.

**It fails when:** A common data rule is broken. The calculated result is not finite. A weight rule is broken. The total weight is at most one.

**Method:** Divide weighted squared distances by the total weight minus one.

### weighted_variance_reliability

**In plain words:** Estimate spread when weights describe the relative reliability of measurements. Use this when more reliable measurements have more influence.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit.
- `weights`: unit-free contributions, one per data value; finite and nonnegative, with a positive finite sum.

**Result:** The weighted variance in U squared. Data stay unchanged.

**It fails when:** A common data rule is broken. The calculated result is not finite. A weight rule is broken. The corrected denominator is nonpositive or nonfinite, including when only one weight is nonzero.

**Method:** Adjust the weighted variance denominator using the sum of squared weights.

## Typical values with less influence from extremes

### trimmed_mean

**In plain words:** Find an average after removing the smallest and largest observations. Use this to reduce the effect of extreme values.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit.
- `proportion`: unit-free fraction to cut from each end; finite, at least 0 and below 0.5.

**Result:** A mean in U; it sorts `data` in place.

**It fails when:** A common data rule is broken. The calculated result is not finite. The cut proportion is invalid.

**Method:** Sort and remove the chosen count at each end before averaging.

### winsorized_mean

**In plain words:** Find an average after limiting the effect of the smallest and largest observations. Use this when you want to keep the observation count.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit.
- `proportion`: unit-free fraction to cut from each end; finite, at least 0 and below 0.5.

**Result:** A mean in U; it sorts `data` in place.

**It fails when:** A common data rule is broken. The calculated result is not finite. The cut proportion is invalid.

**Method:** Sort and replace each tail value by the nearest retained value before averaging.

### hodges_lehmann

**In plain words:** Find a typical value from the centres of pairs of observations. Use this as an alternative to the mean when extremes are a concern.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit.
- `scratch`: writable storage in U; at least n * (n + 1) / 2 elements.

**Result:** The median of all pair midpoints in U, including each value paired with itself; data stay unchanged.

**It fails when:** A common data rule is broken. The pair count overflows or reaches the common count limit, or scratch is too short.

**Method:** Build all pair midpoints in scratch and take their median.

### hodges_lehmann_shift

**In plain words:** Estimate how far one group lies above another. Use this to describe a difference in typical values with less influence from extremes.

**Inputs:**

- `x`, `y`: nonempty finite samples in the same unit U, under the common count limit.
- `scratch`: writable storage in U; at least x.len() * y.len() elements.

**Result:** The median difference x minus y in U; a positive value places x above y. Inputs stay unchanged.

**It fails when:** A common data rule is broken. The calculated result is not finite. The difference count overflows or reaches the common count limit, a difference is nonfinite, or scratch is too short.

**Method:** Form all cross-sample differences and take their median.

## Spread with less influence from extremes

### mad

**In plain words:** Measure a typical distance from the middle of your observations. Use this for spread when a few extreme values could dominate variance.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit.
- `scratch`: writable storage in U; at least n elements.

**Result:** A nonnegative spread in U. It sorts `data` in place.

**It fails when:** A common data rule is broken. The calculated result is not finite. The scratch size overflows or scratch is too short.

**Method:** Take the median of absolute distances from the sample median.

### mad_normal

**In plain words:** Measure spread with less influence from extremes, on the standard-deviation scale of bell-shaped data. Use this when you want to compare that spread with a standard deviation.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit.
- `scratch`: writable storage in U; at least n elements.

**Result:** A nonnegative spread in U. It sorts `data` in place.

**It fails when:** A common data rule is broken. The calculated result is not finite. The scratch size overflows or scratch is too short.

**Method:** Multiply the median absolute deviation by MAD_NORMAL.

### sn

**In plain words:** Measure spread from typical distances between observations. Use this when extreme values and an uneven distribution make distance from one centre less useful.

**Inputs:**

- `data`: values in U; at least two finite value, subject to the common count limit.
- `scratch`: writable storage in U; at least 2 * n elements.

**Result:** A nonnegative spread in U. Data stay unchanged; no small-sample correction is applied.

**It fails when:** A common data rule is broken. The calculated result is not finite. The scratch size overflows or scratch is too short.

**Method:** Take the lower median of the upper medians of pair distances and multiply by SN_NORMAL.

### qn

**In plain words:** Measure spread from the smaller distances between pairs of observations. Use this as another spread measure that resists extreme values.

**Inputs:**

- `data`: values in U; at least two finite value, subject to the common count limit.
- `scratch`: writable storage in U; at least n * (n - 1) / 2 elements.

**Result:** A nonnegative spread in U. Data stay unchanged; no small-sample correction is applied.

**It fails when:** A common data rule is broken. The calculated result is not finite. The scratch size overflows or scratch is too short.

**Method:** Select pair distance number h * (h - 1) / 2, with h = floor(n / 2) + 1, and multiply by QN_NORMAL.

## Compare groups and paired changes

### mann_whitney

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

### wilcoxon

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

## Tables of counts and odds

### fisher_exact

**In plain words:** Check whether two categories are associated in a table of counts. Use this to compare event rates in two groups, including small groups.

**Inputs:**

- `table`: [[a, b], [c, d]], four nonnegative u64 counts; total strictly below 2^24 for f32 or 2^53 for f64, with no u64 overflow.
- `alternative`: a unit-free choice, `TwoSided`, `Less` or `Greater`.

**Result:** A TestResult with unit-free sample odds ratio and p-value in [0, 1]. A zero margin gives p = 1; the ratio is infinity when only its denominator is zero and NaN when both products are zero.

**It fails when:** The table total overflows or exceeds its permitted range.

**Method:** Sum fixed-margin table probabilities in the requested tail; the two-sided test includes probabilities at most the observed probability times (1 + 1e-7).

### fisher_conditional_odds_ratio

**In plain words:** Estimate how much the odds differ between two groups while keeping the table totals fixed. Use this when you need the estimate that matches a conditional table analysis.

**Inputs:**

- `table`: [[a, b], [c, d]], four nonnegative u64 counts; total strictly below 2^24 for f32 or 2^53 for f64, with no u64 overflow.

**Result:** A unit-free odds ratio; endpoint tables give zero or infinity, and a zero margin gives NaN.

**It fails when:** The table total overflows or exceeds its permitted range.

**Method:** Search log odds until the conditional expected count equals the observed count.

### fisher_odds_ratio_interval

**In plain words:** Find bounds for the odds ratio between two groups. Use these bounds to show uncertainty in a table-based comparison.

**Inputs:**

- `table`: [[a, b], [c, d]], four nonnegative u64 counts; total strictly below 2^24 for f32 or 2^53 for f64, with no u64 overflow.
- `confidence`: unit-free confidence level; finite and strictly between 0 and 1.
- `alternative`: a unit-free choice, `TwoSided`, `Less` or `Greater`.

**Result:** Lower and upper unit-free bounds; Less starts at zero, Greater ends at infinity, and a zero margin gives (0, infinity).

**It fails when:** The table total overflows or exceeds its permitted range. Confidence is invalid.

**Method:** Invert inclusive fixed-margin probability tails by searching log odds.

## Association between paired measurements

### pearson

**In plain words:** Measure how closely two measurements follow a straight-line relation. Use this for paired values such as temperature and length.

**Inputs:**

- `x`, `y`: paired finite values, each in its own unit; equal lengths, at least two values each, under the common count limit.

**Result:** A unit-free coefficient in [-1, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.

**It fails when:** A common data rule is broken. Lengths differ, an input is constant, or the result is nonfinite.

**Method:** Use corrected sums of distances from the two means.

### spearman

**In plain words:** Measure whether larger values of one measurement tend to go with larger values of another. Use this when the relation can bend but keeps the same direction.

**Inputs:**

- `x`, `y`: paired finite values, each in its own unit; equal lengths, at least two values each, under the common count limit.
- `scratch`: writable work space, at least 3 * n elements; it holds copies in the input units and unit-free ranks or counts.

**Result:** A unit-free coefficient in [-1, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.

**It fails when:** A common data rule is broken. Lengths differ, an input is constant, or the result is nonfinite. Scratch is too short or its size overflows.

**Method:** Compute Pearson correlation of tie-averaged ranks.

### kendall_tau_b

**In plain words:** Measure whether pairs agree about the ordering of two measurements. Use this when ties must be included in a rank comparison.

**Inputs:**

- `x`, `y`: paired finite values, each in its own unit; equal lengths, at least two values each, under the common count limit.

**Result:** A unit-free coefficient in [-1, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.

**It fails when:** A common data rule is broken. Lengths differ, an input is constant, or the result is nonfinite. The pair count n * (n - 1) / 2 is not below the common count limit.

**Method:** Compare every pair and adjust agreement counts for ties.

### kendall_tau_b_merge

**In plain words:** Measure agreement in the ordering of two measurements for a larger sample. Use this when comparing every pair would take too long.

**Inputs:**

- `x`, `y`: paired finite values, each in its own unit; equal lengths, at least two values each, under the common count limit.
- `scratch`: writable work space, at least 3 * n elements; it holds copies in the input units and unit-free ranks or counts.

**Result:** A unit-free coefficient in [-1, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.

**It fails when:** A common data rule is broken. Lengths differ, an input is constant, or the result is nonfinite. The pair count n * (n - 1) / 2 is not below the common count limit. Scratch is too short or its size overflows.

**Method:** Sort paired values and count reversed pairs with merge sorting.

### pearson_test

**In plain words:** Check for evidence of a straight-line association between two measurements. Use this when you need a p-value as well as the strength of the relation.

**Inputs:**

- `x`, `y`: paired finite values, each in its own unit; equal lengths, at least three values each, under the common count limit.
- `alternative`: a unit-free choice, `TwoSided`, `Less` or `Greater`.

**Result:** A TestResult with a unit-free coefficient in [-1, 1] and p-value in [0, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.

**It fails when:** A common data rule is broken. Lengths differ, an input is constant, or the result is nonfinite.

**Method:** Compute Pearson correlation and a Student-t tail probability with n - 2 degrees of freedom.

### spearman_test

**In plain words:** Check for evidence that two measurements tend to move in the same direction. Use this when you need a p-value for a rank-based relation.

**Inputs:**

- `x`, `y`: paired finite values, each in its own unit; equal lengths, at least three values each, under the common count limit.
- `alternative`: a unit-free choice, `TwoSided`, `Less` or `Greater`.
- `scratch`: writable work space, at least 3 * n elements; it holds copies in the input units and unit-free ranks or counts.

**Result:** A TestResult with a unit-free coefficient in [-1, 1] and p-value in [0, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.

**It fails when:** A common data rule is broken. Lengths differ, an input is constant, or the result is nonfinite. Scratch is too short or its size overflows.

**Method:** Compute Spearman correlation and an approximate Student-t tail probability with n - 2 degrees of freedom.

## Choose a quantile rule

### from_number

**In plain words:** Choose a quantile rule from its number. Use this when a setting or user input gives the rule as a number.

**Inputs:**

- `n`: unit-free u32 rule number; 1 through 9 select a rule.

**Result:** Some(QuantileType) for 1 through 9; None for all other u32 values.

**It fails when:** It does not return an error; an unknown number gives None.

**Method:** Match the number to its named quantile rule.

### number

**In plain words:** Read the number of a quantile rule. Use this to display or save the choice made by a user.

**Inputs:**

- `self`: any QuantileType value; no unit.

**Result:** A unit-free u32 number from 1 through 9.

**It fails when:** It cannot fail.

**Method:** Match the named rule to its number.

## Float methods

These methods belong to `Float`, which only `f32` and `f64` implement.
They do not return `Result` or check statistical input rules.
They follow floating-point rules, so an invalid mathematical operation can give NaN or infinity.

### from_f64

**In plain words:** Convert a stored f64 number to the chosen number type. Use this when you need f32 input from an f64 value.

**Inputs:**

- `v`: any f64 value in U, including NaN and infinity.

**Result:** The nearest value in U; conversion to f32 can round or overflow.

**It fails when:** It does not return an error; the result can contain the special values described above.

**Method:** Use the built-in numeric conversion.

### to_f64

**In plain words:** Convert a stored number to f64. Use this when another calculation needs that type.

**Inputs:**

- `self`: any f32 or f64 value in U.

**Result:** The same value as f64, exactly for finite inputs.

**It fails when:** It does not return an error; the result can contain the special values described above.

**Method:** Use an exact widening conversion.

### abs

**In plain words:** Find the size of a number without its sign. Use this to describe a distance from zero.

**Inputs:**

- `self`: any float in U.

**Result:** The absolute value in U; NaN stays NaN.

**It fails when:** It does not return an error; the result can contain the special values described above.

**Method:** Clear the sign bit.

### min

**In plain words:** Choose the smaller of two numbers. Use this to keep the lower of two limits.

**Inputs:**

- `self`, `other`: any floats in the same unit U.

**Result:** The smaller value in U; it returns other when comparison is false, including NaN comparisons.

**It fails when:** It does not return an error; the result can contain the special values described above.

**Method:** Compare the values and select one.

### max

**In plain words:** Choose the larger of two numbers. Use this to keep the higher of two limits.

**Inputs:**

- `self`, `other`: any floats in the same unit U.

**Result:** The larger value in U; it returns other when comparison is false, including NaN comparisons.

**It fails when:** It does not return an error; the result can contain the special values described above.

**Method:** Compare the values and select one.

### floor

**In plain words:** Round a number down to a whole number. Use this when a fractional count must not be rounded up.

**Inputs:**

- `self`: any float in U.

**Result:** The largest integer not above the input, in U; infinity and NaN propagate.

**It fails when:** It does not return an error; the result can contain the special values described above.

**Method:** Call the libm floor operation.

### mul_add

**In plain words:** Multiply two numbers and add a third with one rounding. Use this when separate operations would lose useful detail.

**Inputs:**

- `self`, `a`: any floats; their units multiply.
- `b`: any float with the unit of self times a.

**Result:** The product plus b, in the product unit; special values follow floating-point rules.

**It fails when:** It does not return an error; the result can contain the special values described above.

**Method:** Call the libm fused multiply-add operation.

### sqrt

**In plain words:** Find the square root of a number. Use this to turn variance into a standard deviation.

**Inputs:**

- `self`: a float in U squared; nonnegative values have a real root.

**Result:** The square root in U; a negative input gives NaN.

**It fails when:** It does not return an error; the result can contain the special values described above.

**Method:** Call the libm square root operation.

### exp

**In plain words:** Raise the natural base e to a chosen power. Use this to undo a natural logarithm.

**Inputs:**

- `self`: any unit-free float.

**Result:** A unit-free exponential; it can underflow to zero or overflow to infinity.

**It fails when:** It does not return an error; the result can contain the special values described above.

**Method:** Call the libm exponential operation.

### ln

**In plain words:** Find a natural logarithm. Use this to work with ratios that span a wide range.

**Inputs:**

- `self`: a unit-free float; positive values have a finite logarithm.

**Result:** A unit-free logarithm; zero gives negative infinity and negative inputs give NaN.

**It fails when:** It does not return an error; the result can contain the special values described above.

**Method:** Call the libm natural logarithm operation.

### ln_gamma

**In plain words:** Find the logarithm of the size of the gamma function. Use this for probability calculations with very large intermediate values.

**Inputs:**

- `self`: any unit-free float; positive inputs avoid gamma poles.

**Result:** The unit-free logarithm of the absolute gamma value; poles give infinity and NaN propagates.

**It fails when:** It does not return an error; the result can contain the special values described above.

**Method:** Call the libm log-gamma operation and discard its sign result.

### erfc

**In plain words:** Find a complementary error-function value. Use this when you calculate probabilities in a normal tail.

**Inputs:**

- `self`: any unit-free float.

**Result:** A unit-free value from 0 to 2 for real inputs; NaN propagates.

**It fails when:** It does not return an error; the result can contain the special values described above.

**Method:** Call the libm complementary error function.

### total_cmp

**In plain words:** Compare any two stored numbers in a fixed order. Use this when a sort must also handle signed zeros and NaN values.

**Inputs:**

- `self`, `other`: references to any floats in the same unit U.

**Result:** Unit-free Less, Equal or Greater; negative zero precedes positive zero and NaN values have ordered positions.

**It fails when:** It does not return an error; the result can contain the special values described above.

**Method:** Use the IEEE 754 total order.

### is_nan

**In plain words:** Check whether a number marks an undefined result. Use this before you accept a value from another calculation.

**Inputs:**

- `self`: any float in any unit.

**Result:** A unit-free boolean, true only for NaN.

**It fails when:** It does not return an error; the result can contain the special values described above.

**Method:** Inspect the floating-point value class.

### is_finite

**In plain words:** Check whether a number is finite. Use this to reject infinity and undefined results.

**Inputs:**

- `self`: any float in any unit.

**Result:** A unit-free boolean, false for infinity and NaN.

**It fails when:** It does not return an error; the result can contain the special values described above.

**Method:** Inspect the floating-point value class.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
