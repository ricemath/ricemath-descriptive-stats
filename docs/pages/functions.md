# ricemath-descriptive-stats

**Languages:** [Rust](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/vb/README.md)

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

**Number types.** Each function `name` takes `f64`. Where its list row says `native`, the same name also takes `f32`.
Where its row says `rounded`, the `name_ratio` form takes integers and exact ratios, and rounds one time to `f64` at the end.
The ratio result is exact when the true answer is a number that `f64` holds, for example `1.5`.
A 64-bit integer that `f64` cannot hold is an error, not a silent rounding.
The file `docs/number-forms.tsv` has the list of all forms.

Examples, with their outputs:

- `moments::mean(&[1.0_f64, 3.0])` gives `Ok(2.0)`.
- `moments::mean_ratio(&[1_i64, 2], &mut [0.0; 2])` gives `Ok(1.5)`, exact.
- `moments::mean_ratio(&[9_007_199_254_740_993_i64, 1], &mut [0.0; 2])` is an error, because `f64` cannot hold `9007199254740993`.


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
- Uncertainty: [numbers with an uncertainty](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/guide/numbers-with-an-uncertainty.md) says that no function of this library takes one.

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

## Exact numbers

The formulas of the newer functions (`ecdf_tests`, `censored`) hold exact numbers such as 1/10 or 4/405. The library keeps each as two integers and one division, so the result is rounded once to `f32` or `f64`, never from rounded decimal text. The gate checks this.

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

**More detail:** The function puts the values in increasing order and changes your slice. It uses a [sorting algorithm](https://en.wikipedia.org/wiki/Sorting_algorithm) on the IEEE total order, so negative zero comes before positive zero. The result has the same values in a new order.

**How it fits:** Call it before [`quantile_sorted`](#quantile_sorted) or [`weighted_quantile_sorted`](#weighted_quantile_sorted), which need sorted input. Functions such as [`median`](#median) sort the data for you.

**Inputs:**

- `data`: values in U; zero or more finite values, subject to the common count limit.

**Result:** No value; it sorts `data` in place, with negative zero before positive zero.

**It fails when:** A common data rule is broken.

**Method:** Check the input, then sort by the total order of floating-point values.

### median

**In plain words:** Find a typical middle value. Use this when a few very large or small measurements could distort an average.

**More detail:** The result is the middle value of the sorted data, or the midpoint of the two middle values when the count is even. The method follows the [median](https://en.wikipedia.org/wiki/Median) definition. Because it ignores how far the extreme values lie, the result changes little when one value is very large.

**How it fits:** Use [`mean`](#mean) when you want every value to count, and [`weighted_median`](#weighted_median) when values carry weights. [`mad`](#mad) measures spread around this median.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit.

**Result:** The median in U; it sorts `data` in place.

**It fails when:** A common data rule is broken.

**Method:** Sort the data and select the middle value or the midpoint of the two middle values.

### rank

**In plain words:** Find where each measurement stands in a sorted list. Choose how equal values share their positions.

**More detail:** The result gives each value its position in the sorted order. Equal values share positions as the chosen tie method says. The method follows [ranking](https://en.wikipedia.org/wiki/Ranking), and the ranks start at 1.

**How it fits:** The ranks feed rank-based tools such as [`spearman`](#spearman) and [`mann_whitney`](#mann_whitney). Use [`sort_values`](#sort_values) when you need the sorted values and not the positions.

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

**More detail:** The result is the value below which the chosen fraction of the data falls. When the fraction lies between two sorted values, the rule picks one or blends them by [linear interpolation](https://en.wikipedia.org/wiki/Linear_interpolation). The nine rules of [Hyndman and Fan](https://en.wikipedia.org/wiki/Quantile#Estimating_quantiles_from_a_sample) differ only in how they place that fraction.

**How it fits:** This function sorts your data first. If the data are already sorted, call [`quantile_sorted`](#quantile_sorted); for weighted data, call [`weighted_quantile`](#weighted_quantile). Choose a rule with [`from_number`](#from_number).

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit.
- `p`: a unit-free fraction; finite and in [0, 1].
- `kind`: a unit-free quantile rule, `Type1` through `Type9`.

**Result:** A quantile in U. It sorts `data` in place.

**It fails when:** A common data rule is broken. The probability is invalid.

**Method:** Select or interpolate sorted values using the chosen Hyndman-Fan rule.

### quantile_sorted

**In plain words:** Find a percentile when your measurements are already in order. This avoids sorting them again.

**More detail:** The result is the same quantile as [`quantile`](#quantile), but the function trusts that the data are already sorted and leaves them unchanged. It applies a [Hyndman and Fan](https://en.wikipedia.org/wiki/Quantile#Estimating_quantiles_from_a_sample) rule with [interpolation](https://en.wikipedia.org/wiki/Linear_interpolation) between neighbours.

**How it fits:** Use it when you ask for many quantiles of one sample, after one call to [`sort_values`](#sort_values). Use [`quantile`](#quantile) when the data are not sorted.

**Inputs:**

- `sorted`: values in U; at least one finite value, subject to the common count limit. Values must be in increasing order.
- `p`: a unit-free fraction; finite and in [0, 1].
- `kind`: a unit-free quantile rule, `Type1` through `Type9`.

**Result:** A quantile in U. The input stays unchanged.

**It fails when:** A common data rule is broken. The probability is invalid. The input is not in increasing order.

**Method:** Select or interpolate sorted values using the chosen Hyndman-Fan rule.

### iqr

**In plain words:** Measure the width of the middle half of your measurements. Use this to describe spread when extreme values are a concern.

**More detail:** The result is the distance between the upper and lower [quartiles](https://en.wikipedia.org/wiki/Quartile). It describes the width of the middle half of the data. A few extreme values do not change it much.

**How it fits:** It uses the same rules as [`quantile`](#quantile). For another robust spread, see [`mad`](#mad), and for the usual spread see [`variance`](#variance).

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit.
- `kind`: a unit-free quantile rule, `Type1` through `Type9`.

**Result:** The interquartile range in U; it sorts `data` in place.

**It fails when:** A common data rule is broken. The calculated result is not finite.

**Method:** Subtract the lower quartile from the upper quartile using the chosen rule.

### weighted_quantile

**In plain words:** Find a percentile when observations have different weights. Use this when some observations must count more than others.

**More detail:** The result is a data value, not an interpolated number. The function adds weights in sorted order and picks the first value with positive weight where the total reaches the requested fraction. The idea is the [weighted median](https://en.wikipedia.org/wiki/Weighted_median) extended to any fraction.

**How it fits:** Use it when values carry weights. For equal weights, [`quantile`](#quantile) can interpolate. For presorted data, call [`weighted_quantile_sorted`](#weighted_quantile_sorted); for the 0.5 fraction, call [`weighted_median`](#weighted_median).

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit.
- `weights`: unit-free contributions, one per data value; finite and nonnegative, with a positive finite sum.
- `p`: a unit-free fraction; finite and in [0, 1].

**Result:** A selected data value in U; zero-weight values are never selected. It sorts data and matching weights in place.

**It fails when:** A common data rule is broken. A weight rule is broken. The probability is invalid.

**Method:** Select the first positive-weight value whose accumulated weight reaches the requested fraction.

### weighted_quantile_sorted

**In plain words:** Find a percentile when observations have different weights. Use this when some observations must count more than others.

**More detail:** The result is the same data value as [`weighted_quantile`](#weighted_quantile). The function expects data sorted with matching weights and leaves both slices unchanged. It follows the [weighted median](https://en.wikipedia.org/wiki/Weighted_median) idea of adding weights until the fraction is reached.

**How it fits:** Use it to take many quantiles from one weighted sample without sorting each time. Use [`weighted_quantile`](#weighted_quantile) when the data are not sorted.

**Inputs:**

- `sorted`: values in U; at least one finite value, subject to the common count limit. Values must be in increasing order.
- `weights`: unit-free contributions, one per data value; finite and nonnegative, with a positive finite sum.
- `p`: a unit-free fraction; finite and in [0, 1].

**Result:** A selected data value in U; zero-weight values are never selected. Both inputs stay unchanged.

**It fails when:** A common data rule is broken. A weight rule is broken. The probability is invalid. Values are not sorted.

**Method:** Select the first positive-weight value whose accumulated weight reaches the requested fraction.

### weighted_median

**In plain words:** Find a middle value when observations have different weights. Use this when some observations must count more than others.

**More detail:** The result is the data value where the added weight first reaches half of the total. It is the [weighted median](https://en.wikipedia.org/wiki/Weighted_median). Values with zero weight are never chosen.

**How it fits:** It is [`weighted_quantile`](#weighted_quantile) with fraction one half. With equal weights, compare [`median`](#median); for the weighted average, see [`weighted_mean`](#weighted_mean).

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit.
- `weights`: unit-free contributions, one per data value; finite and nonnegative, with a positive finite sum.

**Result:** A selected data value in U; zero-weight values are never selected. It sorts data and matching weights in place.

**It fails when:** A common data rule is broken. A weight rule is broken.

**Method:** Select the first positive-weight value whose accumulated weight reaches the requested fraction of one half.

## Means and moments

### mean

**In plain words:** Find the average measurement. Use this to describe the overall level when all observations should count equally.

**More detail:** The result is the sum of the values divided by their count, the [arithmetic mean](https://en.wikipedia.org/wiki/Arithmetic_mean). The sum uses [compensated summation](https://en.wikipedia.org/wiki/Kahan_summation_algorithm) and a second pass that corrects the mean. Every value counts, so one extreme value can move the result a lot.

**How it fits:** Use [`median`](#median) or [`trimmed_mean`](#trimmed_mean) when extremes may mislead. Use [`weighted_mean`](#weighted_mean) when values have weights. [`variance`](#variance) then measures spread about this mean.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit.

**Result:** The arithmetic mean in U; data stay unchanged.

**It fails when:** A common data rule is broken. The calculated result is not finite.

**Method:** Sum with rounding compensation and correct the mean in a second pass.

### variance

**In plain words:** Measure how widely your measurements vary around their average. Use the corrected choice to estimate spread in a larger population.

**More detail:** The result is the average squared distance from the mean, with the divisor set by the function's bias choice. It follows the [variance](https://en.wikipedia.org/wiki/Variance) definition and its unit is the data unit squared. The two-pass method with correction keeps rounding error small.

**How it fits:** It uses [`mean`](#mean) inside. Take its square root with [`sqrt`](#sqrt) to get the [standard deviation](https://en.wikipedia.org/wiki/Standard_deviation). For a spread that resists outliers, see [`mad`](#mad) or [`iqr`](#iqr).

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit. With `Corrected`, at least 2 values are required.
- `bias`: the unit-free choice `Biased` or `Corrected`.

**Result:** The variance in U squared; constant data give zero. Data stay unchanged.

**It fails when:** A common data rule is broken. The calculated result is not finite.

**Method:** Use corrected two-pass squared distances from the mean.

### skewness

**In plain words:** Check whether one side of your measurements stretches farther than the other. Use this to describe an uneven distribution.

**More detail:** The result is a unit-free number that says which side of the data has the longer tail. It is built from the third central moment divided by the second moment to the power 1.5, as in [skewness](https://en.wikipedia.org/wiki/Skewness). Zero means a balanced shape; the bias setting adjusts small samples.

**How it fits:** It builds on the same moments as [`variance`](#variance) and pairs with [`kurtosis`](#kurtosis), which describes tail weight.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit. With `Corrected`, at least 3 values are required.
- `bias`: the unit-free choice `Biased` or `Corrected`.

**Result:** Unit-free skewness; positive values indicate a longer upper side. Data stay unchanged.

**It fails when:** A common data rule is broken. The calculated result is not finite. Zero spread prevents this result.

**Method:** Use scaled third and second moments, with the selected bias adjustment.

### kurtosis

**In plain words:** Measure how strongly the tails of your measurements differ from a bell-shaped distribution. Use this to describe the influence of unusually distant values.

**More detail:** The result is the excess [kurtosis](https://en.wikipedia.org/wiki/Kurtosis), a unit-free number for tail weight. It divides the fourth central moment by the square of the second moment and subtracts a reference of three, so a normal distribution gives zero. The bias setting adjusts for small samples.

**How it fits:** Read it with [`skewness`](#skewness) for the shape of the data and [`variance`](#variance) for the spread.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit. With `Corrected`, at least 4 values are required.
- `bias`: the unit-free choice `Biased` or `Corrected`.

**Result:** Unit-free excess kurtosis; a normal distribution has reference value zero. Data stay unchanged.

**It fails when:** A common data rule is broken. The calculated result is not finite. Zero spread prevents this result.

**Method:** Use scaled fourth and second moments, with the selected bias adjustment.

### weighted_mean

**In plain words:** Find an average when observations have different weights. Use this when some measurements must contribute more than others.

**More detail:** The result is the sum of each value times its weight, divided by the total weight. This is the [weighted arithmetic mean](https://en.wikipedia.org/wiki/Weighted_arithmetic_mean). The sums use [compensated summation](https://en.wikipedia.org/wiki/Kahan_summation_algorithm) and a correction pass.

**How it fits:** With equal weights it matches [`mean`](#mean). For the weighted spread, use [`weighted_variance`](#weighted_variance); for a weighted middle value that resists extremes, use [`weighted_median`](#weighted_median).

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit.
- `weights`: unit-free contributions, one per data value; finite and nonnegative, with a positive finite sum.

**Result:** The weighted mean in U. Data stay unchanged.

**It fails when:** A common data rule is broken. The calculated result is not finite. A weight rule is broken.

**Method:** Use compensated weighted sums and a second correction pass.

### weighted_variance

**In plain words:** Measure spread when observations have different weights. Use this to describe the supplied weighted data without a sample correction.

**More detail:** The result is the weighted average of squared distances from the weighted mean, divided by the total weight. This is the population form of the [weighted variance](https://en.wikipedia.org/wiki/Weighted_arithmetic_mean#Weighted_sample_variance), with no small-sample correction. Its unit is the data unit squared.

**How it fits:** It uses [`weighted_mean`](#weighted_mean). For frequency weights that count repeats, use [`weighted_variance_frequency`](#weighted_variance_frequency); for reliability weights, use [`weighted_variance_reliability`](#weighted_variance_reliability).

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit.
- `weights`: unit-free contributions, one per data value; finite and nonnegative, with a positive finite sum.

**Result:** The weighted variance in U squared. Data stay unchanged.

**It fails when:** A common data rule is broken. The calculated result is not finite. A weight rule is broken.

**Method:** Divide the weighted squared distances from the weighted mean by the total weight.

### weighted_variance_frequency

**In plain words:** Estimate spread when weights describe how often observations occur. Use this for data collected as values and counts.

**More detail:** The result is the weighted sum of squared distances from the weighted mean, divided by the total weight minus one. It treats each weight as a count of repeated observations, as in the [weighted variance](https://en.wikipedia.org/wiki/Weighted_arithmetic_mean#Weighted_sample_variance) for frequency weights. The unit is the data unit squared.

**How it fits:** Choose it when the weights count copies. Choose [`weighted_variance`](#weighted_variance) for the population form and [`weighted_variance_reliability`](#weighted_variance_reliability) when weights show trust in each value.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit.
- `weights`: unit-free contributions, one per data value; finite and nonnegative, with a positive finite sum. Real, noninteger weights are also accepted.

**Result:** The weighted variance in U squared. Data stay unchanged.

**It fails when:** A common data rule is broken. The calculated result is not finite. A weight rule is broken. The total weight is at most one.

**Method:** Divide weighted squared distances by the total weight minus one.

### weighted_variance_reliability

**In plain words:** Estimate spread when weights describe the relative reliability of measurements. Use this when more reliable measurements have more influence.

**More detail:** The result changes the divisor of the weighted sum of squared distances by using the sum of squared weights, the form for [reliability weights](https://en.wikipedia.org/wiki/Weighted_arithmetic_mean#Reliability_weights). This removes the bias that unequal weights cause. The unit is the data unit squared.

**How it fits:** Choose it when weights show how much to trust each value. Choose [`weighted_variance_frequency`](#weighted_variance_frequency) when weights count repeats, or [`weighted_variance`](#weighted_variance) for the population form.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit.
- `weights`: unit-free contributions, one per data value; finite and nonnegative, with a positive finite sum.

**Result:** The weighted variance in U squared. Data stay unchanged.

**It fails when:** A common data rule is broken. The calculated result is not finite. A weight rule is broken. The corrected denominator is nonpositive or nonfinite, including when only one weight is nonzero.

**Method:** Adjust the weighted variance denominator using the sum of squared weights.

## Running statistics for values that arrive one at a time

These types live in the module `streaming`. Each holds a few numbers, allocates nothing, and takes one value at a time.

Go (`NewRunningMoments[T]()` and the other three types, with methods; also `NewRunningHistogram` and `NewQuantileSketch` with `PushSliceSkipping` and `Merge`) and JavaScript (the classes `RunningHistogram` and `QuantileSketch` with `pushSliceSkipping` and `merge`) offer the running histogram and the running percentiles of the sections below; the other languages do not have these two types yet. Go, Ada (the generic package `Streaming`) and JavaScript (the classes of `wasm/js/streaming.js`) offer the same four types, with the results and errors of this page. The Excel add-in does not: a worksheet cell holds no state. The C library and Python offer the same four types. In C each type is a plain struct that the caller owns, with `init`, `push`, `push_array`, `merge` (not for the exponential type) and one getter for each result, for example `rm_stats_running_moments_push` and `rm_stats_running_moments_mean`; each call returns a status code and fills an error detail. In Python the classes `RunningMoments`, `RunningWeighted`, `RunningCovariance` and `ExponentialMoments` have the same method names as in Rust. The same types are in C#, Java, Perl, MATLAB and Octave, R, Fortran and COBOL, with the same method names (in Fortran and COBOL as derived types and records with subroutines named after the C exports; see their pages). The Excel add-in does not have them: a worksheet cell holds no state.

### RunningMoments

**In plain words:** Keep the count, mean, spread, skewness and kurtosis of values that arrive one at a time. Use this when you cannot store every value, for example on a logger.

**More detail:** The state holds the count, the mean, the smallest and largest value and the central sums of the second, third and fourth power of the distance to the mean. Each new value updates them in constant time and fixed memory, and two states from separate parts can be joined with `merge`. The results follow the batch [variance](https://en.wikipedia.org/wiki/Variance) rules of this crate, with the divisor n - 1. The state of `f64` is 64 bytes.

**How it fits:** Use [`variance`](#variance), [`skewness`](#skewness) and [`kurtosis`](#kurtosis) when you hold the whole sample. This type gives the same results one value at a time.

**Inputs:**

- `x`: a finite value in U, given to `push`; `push_slice` takes a slice and `merge` takes another state.
- `bias`: `Bias::Biased` or `Bias::Corrected`, for `skewness` and `kurtosis`.

**Result:** `mean`, `min`, `max`, `standard_deviation` and `standard_error` in U; `variance` and `variance_population` in U squared; `skewness` and `kurtosis` without unit; `count` as a number.

**It fails when:** A pushed value is NaN or infinite, or the count passes the exact limit of the type. A result needs more values than the state holds (variance 2, corrected skewness 3, corrected kurtosis 4). The spread is zero for a skewness or a kurtosis. The result is not finite.

**Method:** Update the central sums with the derived rules in `spec/derivations/streaming.md`, and join states with two shifts of the mean.

**Example:**

```rust
use ricemath_descriptive_stats::streaming::RunningMoments;

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let mut m = RunningMoments::<f64>::new();
    m.push_slice(&[1.0, 2.0, 4.0, 8.0])?;
    println!("{} {}", m.count(), m.mean()?);
    println!("{}", m.variance()?);
    Ok(())
}
```

Printed result:

```text
4 3.75
9.583333333333334
```

### RunningWeighted

**In plain words:** Keep a weighted mean and weighted variance of values that arrive one at a time with a weight each. Use this when each reading has its own positive weight.

**More detail:** The state holds the sum of weights, the sum of squared weights, the weighted mean and the weighted sum of squared distances. The variance has the meaning of the [weighted variance](https://en.wikipedia.org/wiki/Weighted_arithmetic_mean#Weighted_sample_variance) of this crate, the weighted sum divided by the total weight. `variance_reliability` gives the corrected form for reliability weights. Two states can be joined with `merge`.

**How it fits:** It is the running form of [`weighted_variance`](#weighted_variance). Use [`weighted_variance`](#weighted_variance) when you hold the whole sample.

**Inputs:**

- `x`: a finite value in U.
- `w`: a finite weight above zero, without unit.

**Result:** `mean` in U; `variance` in U squared; `sum_of_weights` without unit.

**It fails when:** A value is NaN or infinite, a weight is not finite or not above zero, or the sum of weights is not finite. The state is empty when a result is read. The corrected denominator of `variance_reliability` is not above zero.

**Method:** Update the weighted mean and the weighted central sum with the weight of the new value; join states with the shift of the means.

**Example:**

```rust
use ricemath_descriptive_stats::streaming::RunningWeighted;

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let mut r = RunningWeighted::<f64>::new();
    r.push(1.0, 1.0)?;
    r.push(3.0, 3.0)?;
    println!("{} {}", r.mean()?, r.variance()?);
    Ok(())
}
```

Printed result:

```text
2.5 0.75
```

### RunningCovariance

**In plain words:** Keep the covariance, correlation and best-fit line of pairs that arrive one at a time. Use this to follow how two measurements move together without storing them.

**More detail:** The state holds the count, both means and the sums of squared distances and of products of distances. The [covariance](https://en.wikipedia.org/wiki/Covariance) uses the divisor n - 1, the correlation is the Pearson coefficient, and the slope and intercept are the least-squares line of y on x. Two states can be joined with `merge`.

**How it fits:** Use [`pearson`](#pearson) when you hold both whole samples. This type gives the same value one pair at a time.

**Inputs:**

- `x`: a finite value in the unit of x.
- `y`: a finite value in the unit of y.

**Result:** `covariance` in the unit of x times the unit of y; `correlation` without unit; `slope` in the unit of y per unit of x; `intercept` in the unit of y.

**It fails when:** A value is NaN or infinite, or the count passes the exact limit of the type. Fewer than two pairs are in the state. A correlation needs x and y that both vary, and a slope needs x that varies.

**Method:** Update the means and the sums of products with the distance to the old and the new mean; join states with the shift of the means.

**Example:**

```rust
use ricemath_descriptive_stats::streaming::RunningCovariance;

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let mut c = RunningCovariance::<f64>::new();
    for (x, y) in [(1.0, 2.0), (2.0, 4.0), (3.0, 6.0)] {
        c.push(x, y)?;
    }
    println!("{} {}", c.covariance()?, c.slope()?);
    Ok(())
}
```

Printed result:

```text
2 2
```

### ExponentialMoments

**In plain words:** Keep a mean and a variance that give more weight to recent values. Use this to follow a signal that drifts.

**More detail:** The first value sets the mean to that value and the variance to zero. After that, with the distance d of a new value to the mean, the mean grows by alpha times d and the variance becomes (1 - alpha) times the old variance plus alpha d squared. The result equals the [exponential moving](https://en.wikipedia.org/wiki/Moving_average#Exponentially_weighted_moving_variance_and_standard_deviation) mean and variance with the weight alpha for the newest value.

**How it fits:** Use [`mean`](#mean) and [`variance`](#variance) when every value must count the same. Alpha near 1 follows the last value, and alpha near 0 forgets slowly.

**Inputs:**

- `alpha`: a finite number above 0 and at most 1, without unit, given to `new`.
- `x`: a finite value in U.

**Result:** `mean` and `standard_deviation` in U; `variance` in U squared.

**It fails when:** Alpha is not finite, not above 0 or above 1. A value is NaN or infinite. The state is empty when a result is read.

**Method:** Apply the two update rules of the text to each new value.

**Example:**

```rust
use ricemath_descriptive_stats::streaming::ExponentialMoments;

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let mut e = ExponentialMoments::<f64>::new(0.5)?;
    e.push(1.0)?;
    e.push(3.0)?;
    println!("{} {}", e.mean()?, e.variance()?);
    Ok(())
}
```

Printed result:

```text
2 1
```

## Data that does not fit in memory

Two types in the module `streaming` give counts, percentiles and densities of data that you cannot hold in memory. You give them the memory (slices of counts), they allocate nothing, and each takes one value or one block of values at a time. Read the data in chunks, push each chunk, and read the answer at the end:

```rust
use ricemath_descriptive_stats::streaming::QuantileSketch;

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let mut pos = [0u64; 2000];
    let mut neg = [0u64; 2000];
    let mut sketch = QuantileSketch::<f64>::new(0.01, 1e-3, &mut pos, &mut neg)?;
    let mut chunk = [0.0f64; 4];
    for start in 0..3u32 {
        // Replace this loop body by a read of the next block of your file.
        for (slot, k) in chunk.iter_mut().zip(1..) {
            *slot = f64::from(start * 4 + k);
        }
        let skipped = sketch.push_slice_skipping(&chunk)?;
        assert_eq!(skipped, 0);
    }
    let median = sketch.quantile(0.5)?;
    println!("{:.1} {}", median.value, median.bound_holds);
    Ok(())
}
```

Printed result:

```text
5.9 true
```

Each running type also has `push_slice_skipping`: it adds the finite values of a slice, skips the others and returns how many it skipped. The strict `push_slice` still fails on the first NaN or infinite value.

### RunningHistogram

**In plain words:** Count how many values fall in each bin of a fixed list of bin edges, one value or one block at a time. Use this when the data is too large for memory and you want a histogram, a density or the bin that holds a percentile.

**More detail:** You give the edges and a slice for the counts. A value goes to the bin from its lower edge up to, but not including, its upper edge, and the last bin also holds its upper edge. Values under the first edge and over the last edge are counted apart, so no value is lost. Two histograms with equal edges join by adding their counts, and the result equals one pass over all data; see [Histogram](https://en.wikipedia.org/wiki/Histogram).

**How it fits:** Use [`histogram_counts`](#histogram_counts) and [`histogram_density`](#histogram_density) when you hold the whole sample. This type gives the same counts one block at a time. Python, R, Java, C#, Fortran and MATLAB call it over the C library with one call for a whole array (`RunningHistogram`; `rm_running_histogram` in R; `rm_histogram_push_array` in Fortran; `ricemath.stats.running_histogram` in MATLAB); the skip form is `push_array_skipping` there.

**Inputs:**

- `edges`: finite values in U, strictly increasing, one more than the bins.
- `counts`: a slice of counts, one for each bin, owned by you.
- `x`: a finite value in U, given to `push`; `push_slice` and `push_slice_skipping` take a slice and `merge` takes another histogram with equal edges.
- `q`: a number from 0 to 1, without unit, for `quantile_bins`.

**Result:** `counts`, `below`, `above` and `count` as numbers; `density` in the inverse of U (count divided by the total and the bin width); `quantile_bins` as the two edges in U of the bin that holds the quantile.

**It fails when:** The edges are not finite, not increasing or the wrong number. A pushed value is NaN or infinite (not for `push_slice_skipping`). The edges differ in a merge. The density is read with no value pushed or with a slice that is too short. The quantile lies under the first edge or over the last edge.

**Method:** Find the bin with a binary search over the edges and add 1 to its count.

**Sources:** No paper was read for this method; it is the definition of a histogram. The sources are listed in `spec/derivations/streaming_quantiles.md`.

**Example:**

```rust
use ricemath_descriptive_stats::streaming::RunningHistogram;

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let edges = [0.0, 10.0, 20.0];
    let mut counts = [0u64; 2];
    let mut h = RunningHistogram::new(&edges, &mut counts)?;
    h.push_slice(&[1.0, 5.0, 12.0, 30.0])?;
    println!("{:?} {} {}", h.counts(), h.above(), h.count());
    Ok(())
}
```

Printed result:

```text
[2, 1] 1 4
```

### QuantileSketch

**In plain words:** Find a percentile, such as the median or the 95th percentile, of data that is too large for memory, with a stated largest relative error such as 1 %. Use this when you cannot sort the data.

**More detail:** The sketch counts values in bins whose width grows by a constant factor, so a bin is as wide as a fixed fraction of the values in it. It has bins for positive values, for negative values and a count of zeros. A percentile is the bin where the running count reaches the wanted rank, and the bin gives a value within the stated relative error of the exact percentile. If your values need more range than your memory covers, the result says that the bound does not hold; see [Quantile](https://en.wikipedia.org/wiki/Quantile).

**How it fits:** Use [`quantile`](#quantile) when you hold the whole sample. Use [`RunningHistogram`](#RunningHistogram) when you know good bin edges and want counts or a density. Python, R, Java, C#, Fortran and MATLAB call it over the C library with one call for a whole array (`QuantileSketch`; `rm_quantile_sketch` in R; `rm_sketch_push_array` in Fortran; `ricemath.stats.quantile_sketch` in MATLAB).

**Inputs:**

- `relative_error`: a number above 0 and under 1, without unit, for example 0.01.
- `min_abs`: the smallest absolute value that you want covered, finite and above 0, in U.
- `pos` and `neg`: two slices of counts of equal length, owned by you. The covered range is `min_abs` up to `min_abs` times the growth factor to the power of the length minus one.
- `x`: a finite value in U, given to `push`; `push_slice` and `push_slice_skipping` take a slice and `merge` takes another sketch with the same error, `min_abs` and length.
- `q`: a number from 0 to 1, without unit.

**Result:** `quantile` gives a value in U and a mark `bound_holds`. When the mark is true, the value is within `relative_error` of the exact quantile, measured relative to the exact quantile. When it is false, the quantile lies in a value outside the covered range and the value is the nearest end of the range. `outside_count` says how many values were outside the range.

**It fails when:** The error is not in (0, 1), `min_abs` is not above 0, the slices differ in length or the range is too large for the type. A pushed value is NaN or infinite (not for `push_slice_skipping`). A merge has different settings. A quantile is read with no value pushed.

**Method:** Give each value to the bin whose range holds it, with bin limits that grow by the factor (1 + error) / (1 - error), and read the bin where the running count reaches the rank. No random number is used, so equal data in any order gives equal results. The derivation is in `docs/expansion/quantile-sketch-rs.md`.

**Sources:** The method is derived in the repository; the paper below was not read and is named only as a method of the same kind. Masson, C., Rim, J. E. and Lee, H. K. (2019). DDSketch. Proceedings of the VLDB Endowment 12(12), 2195-2205. doi:10.14778/3352063.3352135. The update and merge rules of the running moments follow the derivation in `spec/derivations/streaming.md`; Welford (1962), doi:10.1080/00401706.1962.10490022, and Chan, Golub and LeVeque (1983), doi:10.1080/00031305.1983.10483115, are named for those rules only. No page or equation of these works was read.

**Example:**

```rust
use ricemath_descriptive_stats::streaming::QuantileSketch;

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let mut pos = [0u64; 100];
    let mut neg = [0u64; 100];
    let mut s = QuantileSketch::<f64>::new(0.01, 1.0, &mut pos, &mut neg)?;
    s.push_slice(&[1.0, 2.0, 3.0, 4.0, 5.0])?;
    let m = s.quantile(0.5)?;
    println!("{:.1} {}", m.value, m.bound_holds);
    Ok(())
}
```

Printed result:

```text
3.0 true
```

## Typical values with less influence from extremes

### trimmed_mean

**In plain words:** Find an average after removing the smallest and largest observations. Use this to reduce the effect of extreme values.

**More detail:** The result is the mean after the chosen number of smallest and largest values are removed. This is the [truncated mean](https://en.wikipedia.org/wiki/Truncated_mean). Dropping the tails makes the result less sensitive to outliers.

**How it fits:** It sits between [`mean`](#mean), which keeps every value, and [`median`](#median), which keeps one. [`winsorized_mean`](#winsorized_mean) replaces the tails and keeps the count.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit.
- `proportion`: unit-free fraction to cut from each end; finite, at least 0 and below 0.5.

**Result:** A mean in U; it sorts `data` in place.

**It fails when:** A common data rule is broken. The calculated result is not finite. The cut proportion is invalid.

**Method:** Sort and remove the chosen count at each end before averaging.

### winsorized_mean

**In plain words:** Find an average after limiting the effect of the smallest and largest observations. Use this when you want to keep the observation count.

**More detail:** The result is the mean after each tail value is replaced by the nearest value that stays. This is [winsorizing](https://en.wikipedia.org/wiki/Winsorizing). The count of values does not change, so extremes still count, but only at the tail edge.

**How it fits:** Compare [`trimmed_mean`](#trimmed_mean), which removes the tails, and [`mean`](#mean), which keeps them unchanged.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit.
- `proportion`: unit-free fraction to cut from each end; finite, at least 0 and below 0.5.

**Result:** A mean in U; it sorts `data` in place.

**It fails when:** A common data rule is broken. The calculated result is not finite. The cut proportion is invalid.

**Method:** Sort and replace each tail value by the nearest retained value before averaging.

### hodges_lehmann

**In plain words:** Find a typical value from the centres of pairs of observations. Use this as an alternative to the mean when extremes are a concern.

**More detail:** The result is the median of the midpoints of all pairs of values, including each value paired with itself. This is the [Hodges-Lehmann estimator](https://en.wikipedia.org/wiki/Hodges%E2%80%93Lehmann_estimator) of location. It resists outliers yet uses more of the data than the plain median.

**How it fits:** It is an alternative to [`median`](#median) and [`trimmed_mean`](#trimmed_mean). For the gap between two samples, use [`hodges_lehmann_shift`](#hodges_lehmann_shift).

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit.
- `scratch`: writable storage in U; at least n * (n + 1) / 2 elements.

**Result:** The median of all pair midpoints in U, including each value paired with itself; data stay unchanged.

**It fails when:** A common data rule is broken. The pair count overflows or reaches the common count limit, or scratch is too short.

**Method:** Build all pair midpoints in scratch and take their median.

### hodges_lehmann_shift

**In plain words:** Estimate how far one group lies above another. Use this to describe a difference in typical values with less influence from extremes.

**More detail:** The result is the median of all differences between a value of x and a value of y. This is the [Hodges-Lehmann estimator](https://en.wikipedia.org/wiki/Hodges%E2%80%93Lehmann_estimator) of the shift between two samples. A positive result places x above y.

**How it fits:** It pairs with [`mann_whitney`](#mann_whitney), which tests the same kind of shift. For one sample, use [`hodges_lehmann`](#hodges_lehmann).

**Inputs:**

- `x`, `y`: nonempty finite samples in the same unit U, under the common count limit.
- `scratch`: writable storage in U; at least x.len() * y.len() elements.

**Result:** The median difference x minus y in U; a positive value places x above y. Inputs stay unchanged.

**It fails when:** A common data rule is broken. The calculated result is not finite. The difference count overflows or reaches the common count limit, a difference is nonfinite, or scratch is too short.

**Method:** Form all cross-sample differences and take their median.

## Spread with less influence from extremes

### mad

**In plain words:** Measure a typical distance from the middle of your observations. Use this for spread when a few extreme values could dominate variance.

**More detail:** The result is the median of the absolute distances between each value and the sample median. This is the [median absolute deviation](https://en.wikipedia.org/wiki/Median_absolute_deviation). It is a spread measure that resists outliers.

**How it fits:** It builds on [`median`](#median). To compare it with a standard deviation, use [`mad_normal`](#mad_normal). For other robust spreads, see [`iqr`](#iqr), [`sn`](#sn) and [`qn`](#qn).

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit.
- `scratch`: writable storage in U; at least n elements.

**Result:** A nonnegative spread in U. It sorts `data` in place.

**It fails when:** A common data rule is broken. The calculated result is not finite. The scratch size overflows or scratch is too short.

**Method:** Take the median of absolute distances from the sample median.

### mad_normal

**In plain words:** Measure spread with less influence from extremes, on the standard-deviation scale of bell-shaped data. Use this when you want to compare that spread with a standard deviation.

**More detail:** The result is the [median absolute deviation](https://en.wikipedia.org/wiki/Median_absolute_deviation) multiplied by a constant. The constant makes the result match the standard deviation when the data follow a normal distribution. Its unit is the data unit.

**How it fits:** It scales [`mad`](#mad). Compare it with the square root of [`variance`](#variance) (see [`sqrt`](#sqrt)) to see whether outliers are present.

**Inputs:**

- `data`: values in U; at least one finite value, subject to the common count limit.
- `scratch`: writable storage in U; at least n elements.

**Result:** A nonnegative spread in U. It sorts `data` in place.

**It fails when:** A common data rule is broken. The calculated result is not finite. The scratch size overflows or scratch is too short.

**Method:** Multiply the median absolute deviation by MAD_NORMAL.

### sn

**In plain words:** Measure spread from typical distances between observations. Use this when extreme values and an uneven distribution make distance from one centre less useful.

**More detail:** The result is a robust spread built from pair distances: for each value, take the median distance to all values, then take a median of those medians. This is the Sn estimator of Rousseeuw and Croux, a [robust measure of scale](https://en.wikipedia.org/wiki/Robust_measures_of_scale). A constant scales it to match the standard deviation for normal data.

**How it fits:** It is an alternative to [`mad_normal`](#mad_normal) that does not centre on the median. See [`qn`](#qn) for a related estimator.

**Inputs:**

- `data`: values in U; at least two finite value, subject to the common count limit.
- `scratch`: writable storage in U; at least 2 * n elements.

**Result:** A nonnegative spread in U. Data stay unchanged; no small-sample correction is applied.

**It fails when:** A common data rule is broken. The calculated result is not finite. The scratch size overflows or scratch is too short.

**Method:** Take the lower median of the upper medians of pair distances and multiply by SN_NORMAL.

### qn

**In plain words:** Measure spread from the smaller distances between pairs of observations. Use this as another spread measure that resists extreme values.

**More detail:** The result is a robust spread: the chosen order statistic of all pair distances, scaled by a constant. This is the Qn estimator of Rousseeuw and Croux, a [robust measure of scale](https://en.wikipedia.org/wiki/Robust_measures_of_scale). It resists outliers and needs no centre value.

**How it fits:** Use it as an alternative to [`sn`](#sn) and [`mad_normal`](#mad_normal). For a simple spread, see [`iqr`](#iqr).

**Inputs:**

- `data`: values in U; at least two finite value, subject to the common count limit.
- `scratch`: writable storage in U; at least n * (n - 1) / 2 elements.

**Result:** A nonnegative spread in U. Data stay unchanged; no small-sample correction is applied.

**It fails when:** A common data rule is broken. The calculated result is not finite. The scratch size overflows or scratch is too short.

**Method:** Select pair distance number h * (h - 1) / 2, with h = floor(n / 2) + 1, and multiply by QN_NORMAL.

## Compare groups and paired changes

### mann_whitney

**In plain words:** Check whether values in one independent group tend to be larger than values in another. Use this to compare two groups without assuming a bell-shaped distribution.

**More detail:** The result is the U statistic from the ranks of the first sample and a p-value for the chosen alternative. The test is the [Mann-Whitney U test](https://en.wikipedia.org/wiki/Mann%E2%80%93Whitney_U_test). It uses exact counts or a tie-adjusted normal approximation.

**How it fits:** It compares two independent groups. For paired measurements, use [`wilcoxon`](#wilcoxon). It uses the ranking idea of [`rank`](#rank), and [`hodges_lehmann_shift`](#hodges_lehmann_shift) estimates the size of the shift.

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

**More detail:** The result is the sum of the ranks of positive differences and a p-value. The test is the [Wilcoxon signed-rank test](https://en.wikipedia.org/wiki/Wilcoxon_signed-rank_test). It ranks absolute differences, then uses exact counts or a normal approximation with tie adjustment.

**How it fits:** It compares paired measurements. For two independent groups, use [`mann_whitney`](#mann_whitney). See [`rank`](#rank) for how ranks form.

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

### t_test_one_sample

**In plain words:** Check whether the average of one group of measurements differs from a value that you expected. Use this to compare a batch against a target, and read the interval for the size of the gap.

**More detail:** The result holds the t statistic, the degrees of freedom, three p-values and a confidence interval for the mean. The test is the one-sample [Student's t-test](https://en.wikipedia.org/wiki/Student%27s_t-test). The interval is more useful than the p-value when you need the size of the gap.

**How it fits:** Compare with [`mann_whitney`](#mann_whitney) and [`wilcoxon`](#wilcoxon), the rank tests that need no bell-shaped distribution. Intervals and p-values use the Student t distribution.

**Inputs:**

- `x`: finite measurements, at least 2, under the common count limit.
- `mu0`: the mean that the null hypothesis states; finite.
- `confidence`: the level of the interval: finite, above 0 and below 1.

**Result:** A `TTestResult`: unit-free `statistic`, `df` and the three p-values (each in [0, 1]) `p_two_sided`, `p_less`, `p_greater`; `estimate`, `standard_error`, `ci_low` and `ci_high` in the unit U of the data. The estimate is the mean.

**It fails when:** `x` has fewer than 2 values or a value that is not finite (name `x`). `mu0` is not finite (name `mu0`). `confidence` is outside (0, 1) or not finite (`InvalidInput`, name `confidence`). All values of `x` are equal, so the statistic is not defined (`NoValue`).

**Example:**

```rust
use ricemath_descriptive_stats::{t_test_one_sample};

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let x = [4.8_f64, 5.1, 5.3, 4.9, 5.2, 5.0];
    let r = t_test_one_sample(&x, 5.0, 0.95)?;
    println!("t = {:.4}", r.statistic);
    println!("df = {:.4}", r.df);
    println!("p = {:.4}", r.p_two_sided);
    println!("interval = ({:.4}, {:.4})", r.ci_low, r.ci_high);
    Ok(())
}
```

Printed result:

```text
t = 0.6547
df = 5.0000
p = 0.5416
interval = (4.8537, 5.2463)
```

**Method:** t = (mean - mu0) / (s / sqrt(n)) with s the sample standard deviation (divisor n - 1) and df = n - 1. The p-values come from the Student t distribution; the interval is the mean plus and minus the t quantile at (1 + confidence) / 2 times s / sqrt(n).

**In other languages:** Go has `TTestOneSample` (see the Go page).

### t_test_paired

**In plain words:** Check whether paired measurements changed on average, for example before and after a treatment on the same samples. Use this when each value of one list belongs to the same item as the value of the other list.

**More detail:** The result is the one-sample [Student's t-test](https://en.wikipedia.org/wiki/Student%27s_t-test) applied to the differences of the pairs. It holds the t statistic, three p-values and a confidence interval for the mean change. Use it only when each value of the first list belongs to the same item as the value of the second list.

**How it fits:** Compare with [`mann_whitney`](#mann_whitney) and [`wilcoxon`](#wilcoxon), the rank tests that need no bell-shaped distribution. Intervals and p-values use the Student t distribution.

**Inputs:**

- `x`: finite values, at least 2.
- `y`: finite values with the length of `x`.
- `confidence`: the level of the interval: finite, above 0 and below 1.

**Result:** A `TTestResult`: unit-free `statistic`, `df` and the three p-values (each in [0, 1]) `p_two_sided`, `p_less`, `p_greater`; `estimate`, `standard_error`, `ci_low` and `ci_high` in the unit U of the data. The estimate is the mean of x_i - y_i.

**It fails when:** `x` or `y` has fewer than 2 values or a value that is not finite (names `x`, `y`). `y` has another length than `x` (name `y`). `confidence` is outside (0, 1) or not finite (`InvalidInput`, name `confidence`). All differences are equal (`NoValue`).

**Example:**

```rust
use ricemath_descriptive_stats::{t_test_paired};

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let x = [12.1_f64, 11.4, 13.0, 12.7, 11.9];
    let y = [11.2_f64, 11.0, 12.1, 12.5, 11.1];
    let r = t_test_paired(&x, &y, 0.95)?;
    println!("t = {:.4}", r.statistic);
    println!("df = {:.4}", r.df);
    println!("p = {:.4}", r.p_two_sided);
    println!("interval = ({:.4}, {:.4})", r.ci_low, r.ci_high);
    Ok(())
}
```

Printed result:

```text
t = 4.4591
df = 4.0000
p = 0.0112
interval = (0.2415, 1.0385)
```

**Method:** The one-sample test of the differences x_i - y_i against 0.

**In other languages:** Go has `TTestPaired` (see the Go page).

### t_test_two_sample

**In plain words:** Check whether the averages of two independent groups differ. Use this to compare two batches, and read the interval for the size of the difference.

**More detail:** The result holds the t statistic, the degrees of freedom, three p-values and a confidence interval for the difference of means. The Welch form is [Welch's t-test](https://en.wikipedia.org/wiki/Welch%27s_t-test) and does not assume equal variances. The pooled form is the classic [Student's t-test](https://en.wikipedia.org/wiki/Student%27s_t-test).

**How it fits:** Compare with [`mann_whitney`](#mann_whitney) and [`wilcoxon`](#wilcoxon), the rank tests that need no bell-shaped distribution. Intervals and p-values use the Student t distribution.

**Inputs:**

- `x`: finite values of the first group, at least 2.
- `y`: finite values of the second group, at least 2.
- `variances`: `Pooled` for equal variances, `Welch` for unequal variances.
- `confidence`: the level of the interval: finite, above 0 and below 1.

**Result:** A `TTestResult`: unit-free `statistic`, `df` and the three p-values (each in [0, 1]) `p_two_sided`, `p_less`, `p_greater`; `estimate`, `standard_error`, `ci_low` and `ci_high` in the unit U of the data. The estimate is mean(x) - mean(y). `df` is a float; the Welch value is not a whole number in general.

**It fails when:** `x` or `y` has fewer than 2 values or a value that is not finite (names `x`, `y`). `confidence` is outside (0, 1) or not finite (`InvalidInput`, name `confidence`). Both groups have zero variance, so the statistic is not defined (`NoValue`).

**Example:**

```rust
use ricemath_descriptive_stats::{Variances, t_test_two_sample};

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let x = [5.1_f64, 4.9, 5.6, 5.2, 5.0];
    let y = [6.0, 6.4, 5.8, 6.9, 6.1, 6.5];
    let r = t_test_two_sample(&x, &y, Variances::Welch, 0.95)?;
    println!("t = {:.4}", r.statistic);
    println!("df = {:.4}", r.df);
    println!("p = {:.4}", r.p_two_sided);
    println!("interval = ({:.4}, {:.4})", r.ci_low, r.ci_high);
    Ok(())
}
```

Printed result:

```text
t = -5.5560
df = 8.7306
p = 0.0004
interval = (-1.5829, -0.6638)
```

**Method:** Welch: t = (m1 - m2) / sqrt(s1^2/n1 + s2^2/n2) with the Welch-Satterthwaite degrees of freedom. Pooled: sp^2 = ((n1 - 1) s1^2 + (n2 - 1) s2^2) / (n1 + n2 - 2), t = (m1 - m2) / (sp sqrt(1/n1 + 1/n2)), df = n1 + n2 - 2. Source: NIST/SEMATECH e-Handbook of Statistical Methods, section 1.3.5.3.

**In other languages:** Go has `TTestTwoSample` (see the Go page).

### t_test_one_sample_from_summary

**In plain words:** Run the one-sample t test when you only have the mean, the standard deviation and the count, as a paper often gives them.

**More detail:** The result is the same as `t_test_one_sample` would give for data with this mean, standard deviation and count. The test is the one-sample [Student's t-test](https://en.wikipedia.org/wiki/Student%27s_t-test). Use it when only the summary numbers of a paper are known.

**How it fits:** Compare with [`mann_whitney`](#mann_whitney) and [`wilcoxon`](#wilcoxon), the rank tests that need no bell-shaped distribution. Intervals and p-values use the Student t distribution.

**Inputs:**

- `mean`: the sample mean; finite.
- `sd`: the sample standard deviation with divisor n - 1; finite, not negative.
- `n`: the count, at least 2.
- `mu0`: the mean that the null hypothesis states; finite.
- `confidence`: the level of the interval: finite, above 0 and below 1.

**Result:** A `TTestResult`: unit-free `statistic`, `df` and the three p-values (each in [0, 1]) `p_two_sided`, `p_less`, `p_greater`; `estimate`, `standard_error`, `ci_low` and `ci_high` in the unit U of the data.

**It fails when:** `mean`, `sd` or `mu0` is not finite, or `sd` is negative (names `mean`, `sd`, `mu0`). `n` is below 2 (name `n`). `confidence` is outside (0, 1) or not finite (`InvalidInput`, name `confidence`). `sd` is 0 (`NoValue`).

**Example:**

```rust
use ricemath_descriptive_stats::{t_test_one_sample_from_summary};

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let r = t_test_one_sample_from_summary(5.2_f64, 0.8, 25, 5.0, 0.95)?;
    println!("t = {:.4}", r.statistic);
    println!("df = {:.4}", r.df);
    println!("p = {:.4}", r.p_two_sided);
    println!("interval = ({:.4}, {:.4})", r.ci_low, r.ci_high);
    Ok(())
}
```

Printed result:

```text
t = 1.2500
df = 24.0000
p = 0.2234
interval = (4.8698, 5.5302)
```

**Method:** The formulas of `t_test_one_sample` with the given mean, standard deviation and count.

**In other languages:** Go has `TTestOneSampleFromSummary` (see the Go page).

### t_test_two_sample_from_summary

**In plain words:** Run the two-sample t test when you only have the mean, the standard deviation and the count of each group, as a paper often gives them.

**More detail:** The result is the same as `t_test_two_sample` would give for data with these summary numbers. The test is the two-sample [Student's t-test](https://en.wikipedia.org/wiki/Student%27s_t-test), in the pooled or the [Welch's t-test](https://en.wikipedia.org/wiki/Welch%27s_t-test) form. Use it when only the summary numbers of a paper are known.

**How it fits:** Compare with [`mann_whitney`](#mann_whitney) and [`wilcoxon`](#wilcoxon), the rank tests that need no bell-shaped distribution. Intervals and p-values use the Student t distribution.

**Inputs:**

- `mean1`: mean of the first group; finite.
- `sd1`: standard deviation (divisor n - 1) of the first group; finite, not negative.
- `n1`: count of the first group, at least 2.
- `mean2`: mean of the second group; finite.
- `sd2`: standard deviation of the second group; finite, not negative.
- `n2`: count of the second group, at least 2.
- `variances`: `Pooled` or `Welch`.
- `confidence`: the level of the interval: finite, above 0 and below 1.

**Result:** A `TTestResult`: unit-free `statistic`, `df` and the three p-values (each in [0, 1]) `p_two_sided`, `p_less`, `p_greater`; `estimate`, `standard_error`, `ci_low` and `ci_high` in the unit U of the data.

**It fails when:** A mean or a standard deviation is not finite, or a standard deviation is negative (names `mean1`, `sd1`, `mean2`, `sd2`). A count is below 2 (names `n1`, `n2`). `confidence` is outside (0, 1) or not finite (`InvalidInput`, name `confidence`). Both standard deviations are 0 (`NoValue`).

**Example:**

```rust
use ricemath_descriptive_stats::{Variances, t_test_two_sample_from_summary};

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let r = t_test_two_sample_from_summary(
        20.14458_f64, 6.4147, 249, 30.48101, 6.10771, 79, Variances::Pooled, 0.95,
    )?;
    println!("t = {:.4}", r.statistic);
    println!("df = {:.4}", r.df);
    println!("p = {:.4}", r.p_two_sided);
    println!("interval = ({:.4}, {:.4})", r.ci_low, r.ci_high);
    Ok(())
}
```

Printed result:

```text
t = -12.6206
df = 326.0000
p = 0.0000
interval = (-11.9476, -8.7252)
```

**Method:** The formulas of `t_test_two_sample` with the given summary numbers.

**In other languages:** Go has `TTestTwoSampleFromSummary` (see the Go page).

### ratio_of_means

**In plain words:** Give honest limits for the ratio of the means of two independent groups, for example a treated and a control group. Use it when the usual `ratio +/- error` could mislead because the mean of the second group is uncertain.

**More detail:** The limits are every ratio r for which the t test of mean(x) - r mean(y) = 0 is not refused (see [Fieller's theorem](https://en.wikipedia.org/wiki/Fieller%27s_theorem)). When the mean of `y` is clearly not zero the limits are an ordinary interval. When it may be zero the true range is not symmetric and can have no end; the `kind` of the result says so (`Bounded`, `Outside`, `AtMost`, `AtLeast` or `Unlimited`). `Pooled` uses one variance and n1 + n2 - 2 degrees of freedom, exact for normal data; `Welch` uses the Welch degrees of freedom at the estimated ratio, which is an approximation.

**How it fits:** Compare with [`t_test_two_sample`](#t_test_two_sample), the test of a difference. Use [`ratio_of_means_paired`](#ratio_of_means_paired) when the values come in pairs.

**Inputs:**

- `x`: the first group (the numerator); finite values, at least 2.
- `y`: the second group (the mean below the line); finite values, at least 2.
- `variances`: `Pooled` or `Welch`.
- `confidence`: the level of the limits: finite, above 0 and below 1.

**Result:** A `RatioResult`: `ratio` (mean of x divided by mean of y), `df`, `t_quantile` (all unit-free) and `kind`, the shape of the limits: `Bounded { lower, upper }`, `Outside { up_to, from }` (two half-lines), `AtMost(v)`, `AtLeast(v)` or `Unlimited`. Read the limits only through `kind`; `kind.contains(r)` tells whether a ratio is inside.

**It fails when:** `x` or `y` has fewer than 2 values or a value that is not finite (names `x`, `y`). `confidence` is outside (0, 1) or not finite (`InvalidInput`, name `confidence`). The mean of `y` is 0 (`NoValue`).

**Example:**

```rust
use ricemath_descriptive_stats::{RatioKind, Variances, ratio_of_means};

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let treated = [12.1_f64, 13.4, 11.8, 12.9, 13.1, 12.5];
    let control = [6.1_f64, 5.8, 6.4, 6.0, 5.7, 6.2];
    let r = ratio_of_means(&treated, &control, Variances::Pooled, 0.95)?;
    println!("ratio = {:.4}", r.ratio);
    if let RatioKind::Bounded { lower, upper } = r.kind {
        println!("between {lower:.4} and {upper:.4}");
    }
    Ok(())
}
```

Printed result:

```text
ratio = 2.0939
between 1.9394 and 2.2696
```

**Method:** The roots of (my^2 - t^2 vy) r^2 - 2 (mx my - t^2 c) r + (mx^2 - t^2 vx) = 0, with the discriminant written so that the large terms cancel by algebra.

**Sources:** Fieller, E. C. (1954), Some Problems in Interval Estimation, Journal of the Royal Statistical Society Series B 16(2), 175-185, doi:10.1111/j.2517-6161.1954.tb00159.x (the method of the interval) and Welch, B. L. (1947), The generalization of 'Student's' problem when several different population variances are involved, Biometrika 34(1-2), 28-35, doi:10.1093/biomet/34.1-2.28 (the degrees of freedom of the `Welch` form). The derivation of the quadratic and of its discriminant is in `docs/expansion/ratio-of-means-rs.md`. These works were not read for this function (locator missing, `read: none`); see `spec/ratio.yaml`.


**In MATLAB, COBOL, the Excel XLL and Perl:** `ricemath.stats.ratio_of_means`, `ricemath.stats.ratio_of_means_from_summary` and `ricemath.stats.ratio_of_means_paired` (MATLAB); `rm_stats_ratio_of_means`, `rm_stats_ratio_of_means_from_summary` and `rm_stats_ratio_of_means_paired` (COBOL); `STATS.RATIO_OF_MEANS`, `STATS.RATIO_OF_MEANS_FROM_SUMMARY` and `STATS.RATIO_OF_MEANS_PAIRED` (Excel XLL); `ratio_of_means`, `ratio_of_means_from_summary` and `ratio_of_means_paired` (Perl). A limit that does not exist is NaN in MATLAB and COBOL (read `kind` first), `#N/A` in the XLL and `undef` in Perl; it is never a number.

### ratio_of_means_from_summary

**In plain words:** Give honest limits for the ratio of two means when you only have the mean, the standard deviation and the count of each group, as a paper often gives them.

**More detail:** The result is the same as `ratio_of_means` would give for data with these summary numbers; for the method see [Fieller's theorem](https://en.wikipedia.org/wiki/Fieller%27s_theorem). The limits are every ratio for which the t test of mean1 - r mean2 = 0 is not refused; the `kind` says whether they are an interval, two half-lines, one half-line or no limit.

**How it fits:** Compare with [`ratio_of_means`](#ratio_of_means), the form for raw data, and [`t_test_two_sample_from_summary`](#t_test_two_sample_from_summary).

**Inputs:**

- `mean1`, `sd1`, `n1`: mean, standard deviation (divisor n - 1) and count of the first group; finite, not negative, at least 2.
- `mean2`, `sd2`, `n2`: the same for the second group (the mean below the line).
- `variances`: `Pooled` or `Welch`.
- `confidence`: finite, above 0 and below 1.

**Result:** A `RatioResult`: `ratio` (mean of x divided by mean of y), `df`, `t_quantile` (all unit-free) and `kind`, the shape of the limits: `Bounded { lower, upper }`, `Outside { up_to, from }` (two half-lines), `AtMost(v)`, `AtLeast(v)` or `Unlimited`. Read the limits only through `kind`; `kind.contains(r)` tells whether a ratio is inside.

**It fails when:** A mean or a standard deviation is not finite, or a standard deviation is negative (names `mean1`, `sd1`, `mean2`, `sd2`). A count is below 2 (names `n1`, `n2`). `confidence` is outside (0, 1) (`InvalidInput`). `mean2` is 0 (`NoValue`).

**Example:**

```rust
use ricemath_descriptive_stats::{RatioKind, Variances, ratio_of_means_from_summary};

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let r = ratio_of_means_from_summary(12.5_f64, 0.7, 5, 6.0, 0.3, 5, Variances::Welch, 0.95)?;
    println!("ratio = {:.4}", r.ratio);
    println!("df = {:.2}", r.df);
    if let RatioKind::Bounded { lower, upper } = r.kind {
        println!("between {lower:.4} and {upper:.4}");
    }
    Ok(())
}
```

Printed result:

```text
ratio = 2.0833
df = 7.90
between 1.9269 and 2.2509
```

**Method:** The roots of (my^2 - t^2 vy) r^2 - 2 (mx my - t^2 c) r + (mx^2 - t^2 vx) = 0, with the discriminant written so that the large terms cancel by algebra.

**Sources:** Fieller, E. C. (1954), Some Problems in Interval Estimation, Journal of the Royal Statistical Society Series B 16(2), 175-185, doi:10.1111/j.2517-6161.1954.tb00159.x (the method of the interval) and Welch, B. L. (1947), The generalization of 'Student's' problem when several different population variances are involved, Biometrika 34(1-2), 28-35, doi:10.1093/biomet/34.1-2.28 (the degrees of freedom of the `Welch` form). The derivation of the quadratic and of its discriminant is in `docs/expansion/ratio-of-means-rs.md`. These works were not read for this function (locator missing, `read: none`); see `spec/ratio.yaml`.

### ratio_of_means_paired

**In plain words:** Give honest limits for the ratio of the means of paired measurements, for example the same items before and after a treatment.

**More detail:** The variance of each mean and their covariance come from the pairs (see [Fieller's theorem](https://en.wikipedia.org/wiki/Fieller%27s_theorem)), with n - 1 degrees of freedom (exact for normal data). The limits are every ratio r for which the paired t test of x - r y is not refused; the `kind` says whether they are an interval, two half-lines, one half-line or no limit.

**How it fits:** Compare with [`t_test_paired`](#t_test_paired), the test of the mean change, and [`ratio_of_means`](#ratio_of_means) for independent groups.

**Inputs:**

- `x`: finite values, at least 2 (the numerator).
- `y`: finite values with the length of `x` (the mean below the line).
- `confidence`: finite, above 0 and below 1.

**Result:** A `RatioResult`: `ratio` (mean of x divided by mean of y), `df`, `t_quantile` (all unit-free) and `kind`, the shape of the limits: `Bounded { lower, upper }`, `Outside { up_to, from }` (two half-lines), `AtMost(v)`, `AtLeast(v)` or `Unlimited`. Read the limits only through `kind`; `kind.contains(r)` tells whether a ratio is inside.

**It fails when:** `x` or `y` has fewer than 2 values or a value that is not finite (names `x`, `y`). `y` has another length than `x` (name `y`). `confidence` is outside (0, 1) (`InvalidInput`). The mean of `y` is 0 (`NoValue`).

**Example:**

```rust
use ricemath_descriptive_stats::{RatioKind, ratio_of_means_paired};

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let before = [10.0_f64, 12.0, 9.5, 11.0, 10.5, 12.5];
    let after = [5.2_f64, 6.1, 4.6, 5.8, 5.1, 6.4];
    let r = ratio_of_means_paired(&before, &after, 0.95)?;
    println!("ratio = {:.4}", r.ratio);
    if let RatioKind::Bounded { lower, upper } = r.kind {
        println!("between {lower:.4} and {upper:.4}");
    }
    Ok(())
}
```

Printed result:

```text
ratio = 1.9729
between 1.9090 and 2.0477
```

**Method:** The roots of (my^2 - t^2 vy) r^2 - 2 (mx my - t^2 c) r + (mx^2 - t^2 vx) = 0, with the discriminant written so that the large terms cancel by algebra.

**Sources:** Fieller, E. C. (1954), Some Problems in Interval Estimation, Journal of the Royal Statistical Society Series B 16(2), 175-185, doi:10.1111/j.2517-6161.1954.tb00159.x (the method of the interval). The derivation of the quadratic and of its discriminant is in `docs/expansion/ratio-of-means-rs.md`. These works were not read for this function (locator missing, `read: none`); see `spec/ratio.yaml`.

**In other languages:** The three forms are in Go (`RatioOfMeans`, `RatioOfMeansFromSummary`, `RatioOfMeansPaired`), Ada (`Ratio_Of_Means`, `Ratio_Of_Means_From_Summary`, `Ratio_Of_Means_Paired`, in the generic package `Ratio`), JavaScript (`ratioOfMeans`, `ratioOfMeansFromSummary`, `ratioOfMeansPaired`) and Excel (`STATS.RATIO_OF_MEANS`, `STATS.RATIO_OF_MEANS_FROM_SUMMARY`, `STATS.RATIO_OF_MEANS_PAIRED`). A limit that does not exist is shown as NaN in Go, as a missing record component in Ada (read `Kind`), as `null` in JavaScript and as `#N/A` in an Excel cell; the kind or status name (`bounded`, `outside`, `at_most`, `at_least`, `unlimited`) tells the shape. The XLL does not have these functions.

### cohen_d

**In plain words:** Measure how big the difference between two groups is, in units of their spread. Use this next to a p-value, which does not say how large an effect is.

**More detail:** The result is the difference of the two means divided by the pooled standard deviation. It is an [effect size](https://en.wikipedia.org/wiki/Effect_size) that does not depend on the unit of the data. The definition is in common use and was not read from a source.

**How it fits:** Compare with [`mann_whitney`](#mann_whitney) and [`wilcoxon`](#wilcoxon), the rank tests that need no bell-shaped distribution. Intervals and p-values use the Student t distribution.

**Inputs:**

- `x`: finite values of the first group, at least 2.
- `y`: finite values of the second group, at least 2.

**Result:** Cohen's d, unit-free: (mean(x) - mean(y)) / sp with the pooled standard deviation sp. This is a definition in common use; it was not read from a source.

**It fails when:** `x` or `y` has fewer than 2 values or a value that is not finite (names `x`, `y`). Both groups have zero variance (`NoValue`).

**Example:**

```rust
use ricemath_descriptive_stats::{cohen_d};

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let x = [5.1_f64, 4.9, 5.6, 5.2, 5.0];
    let y = [6.0, 6.4, 5.8, 6.9, 6.1, 6.5];
    let d = cohen_d(&x, &y)?;
    println!("d = {:.4}", d);
    Ok(())
}
```

Printed result:

```text
d = -3.2423
```

**Method:** (m1 - m2) / sp with sp^2 = ((n1 - 1) s1^2 + (n2 - 1) s2^2) / (n1 + n2 - 2).

**In other languages:** Go has `CohenD` (see the Go page).

### hedges_g

**In plain words:** Measure the size of the difference between two groups in units of their spread, with a small-sample correction. Use this instead of Cohen's d when the groups are small.

**More detail:** The result is Cohen's d times a factor that is a little below 1 and removes most of the bias of d in small samples. It is an [effect size](https://en.wikipedia.org/wiki/Effect_size) that does not depend on the unit of the data. The definition is in common use and was not read from a source.

**How it fits:** Compare with [`mann_whitney`](#mann_whitney) and [`wilcoxon`](#wilcoxon), the rank tests that need no bell-shaped distribution. Intervals and p-values use the Student t distribution.

**Inputs:**

- `x`: finite values of the first group, at least 2.
- `y`: finite values of the second group, at least 2.

**Result:** Hedges' g, unit-free: `cohen_d` times (1 - 3 / (4 (n1 + n2) - 9)). This is a definition in common use; it was not read from a source.

**It fails when:** `x` or `y` has fewer than 2 values or a value that is not finite (names `x`, `y`). Both groups have zero variance (`NoValue`).

**Example:**

```rust
use ricemath_descriptive_stats::{hedges_g};

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let x = [5.1_f64, 4.9, 5.6, 5.2, 5.0];
    let y = [6.0, 6.4, 5.8, 6.9, 6.1, 6.5];
    let g = hedges_g(&x, &y)?;
    println!("g = {:.4}", g);
    Ok(())
}
```

Printed result:

```text
g = -2.9644
```

**Method:** cohen_d * (1 - 3 / (4 (n1 + n2) - 9)).

**In other languages:** Go has `HedgesG` (see the Go page).

### anova_one_way

**In plain words:** Check whether three or more groups share the same average. Use this after a two-group comparison when you have more groups.

**More detail:** The result holds the sums of squares between and within the groups, their degrees of freedom and mean squares, the F statistic and its p-value. The test is the [one-way analysis of variance](https://en.wikipedia.org/wiki/One-way_analysis_of_variance). The p-value is the upper tail of the F distribution. The two effect sizes `eta_squared` and `omega_squared` are two definitions in common use; they were not read from a source.

**How it fits:** It compares the averages of k groups. For ranks instead of values, use [`kruskal_wallis`](#kruskal_wallis); for only two groups, see [`mann_whitney`](#mann_whitney).

**Inputs:**

- `groups`: a slice of k slices; unit U; k at least 2, each group at least one finite value, and the total count N above k.

**Result:** An `AnovaResult`: `ss_between`, `ss_within` and `ss_total` in U squared; `df_between` = k - 1 and `df_within` = N - k; `ms_between`, `ms_within`, `f`, `p_value` in [0, 1], `eta_squared` and `omega_squared`, all unit-free except the sums and mean squares. When the within variance is zero and the means differ, `f` is infinity and `p_value` is 0. Inputs stay unchanged. The p-value is computed in `f64`.

**It fails when:** A group count below 2, an empty group, a value that is not finite, or N not above k gives an input error named `groups`. All values equal gives a no-value error.

**Method:** Shift the data by one of their values, sum the mean-centred squares in two passes, and take the upper F tail.

**Example:**

```rust
use ricemath_descriptive_stats::anova_one_way;

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let r = anova_one_way(&[&[1.0_f64, 2.0, 3.0][..], &[2.0, 3.0, 4.0], &[7.0, 8.0, 9.0]])?;
    println!("F = {}, p-value = {:.6}", r.f, r.p_value);
    Ok(())
}
```

```text
F = 31, p-value = 0.000687
```

**In other languages:** Go has `AnovaOneWay` (see the Go page).

### anova_one_way_from_summary

**In plain words:** Check whether three or more groups share the same average when you only have each group's count, average and spread. Use this when the raw measurements are not at hand.

**More detail:** The result is the same `AnovaResult` as for the raw values. The within sum of squares is the sum of (n - 1) times the squared standard deviation of each group. The test is the [one-way analysis of variance](https://en.wikipedia.org/wiki/One-way_analysis_of_variance).

**How it fits:** It gives the result of [`anova_one_way`](#anova_one_way) from a table of summaries. For a rank test of raw values, use [`kruskal_wallis`](#kruskal_wallis).

**Inputs:**

- `n`: group counts, at least 2 groups, each at least 1, total above k.
- `mean`: group averages in U, finite, one for each group.
- `sd`: group sample standard deviations in U, finite and at least 0, one for each group.

**Result:** An `AnovaResult`, as for `anova_one_way`.

**It fails when:** `n` has fewer than 2 groups, a zero count, or a total not above k; `mean` or `sd` differ in length from `n`, are not finite, or `sd` is negative. All values equal gives a no-value error.

**Method:** Combine the weighted averages for the grand mean, then sum the between and within squares from the summaries.

**Example:**

```rust
use ricemath_descriptive_stats::anova_one_way_from_summary;

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let r = anova_one_way_from_summary(&[3, 3], &[2.0_f64, 5.0], &[1.0, 1.0])?;
    println!("F = {}", r.f);
    Ok(())
}
```

```text
F = 13.5
```

**In other languages:** Go has `AnovaOneWayFromSummary` (see the Go page).

### kruskal_wallis

**In plain words:** Check whether three or more groups tend to have larger or smaller values than each other, using ranks. Use this when the groups are not bell-shaped or the data are ordered.

**More detail:** The result holds the statistic H, its degrees of freedom, a p-value and the tie correction. The test is the [Kruskal-Wallis test](https://en.wikipedia.org/wiki/Kruskal%E2%80%93Wallis_one-way_analysis_of_variance). The p-value uses the chi-square approximation, which is poor for groups of fewer than 5 values.

**How it fits:** It is the rank form of [`anova_one_way`](#anova_one_way) and it uses the ranks of [`rank`](#rank). For two groups use [`mann_whitney`](#mann_whitney).

**Inputs:**

- `groups`: a slice of k slices; unit U; k at least 2, each group at least one finite value.
- `scratch`: writable work space, at least 2 N elements of U, where N is the total count.
- `order`: writable index storage, at least N elements.

**Result:** A `KruskalWallisResult`: unit-free `h`, `df` = k - 1, `p_value` in [0, 1] and `tie_correction` (1 without ties). Inputs stay unchanged.

**It fails when:** A group count below 2, an empty group, or a value that is not finite gives an input error named `groups`; a short `scratch` or `order` gives an input error with that name. All values equal gives a no-value error.

**Method:** Rank all values with mid-ranks, compare each group's mean rank with (N + 1) / 2, divide by the rank spread, and take the upper chi-square tail.

**Example:**

```rust
use ricemath_descriptive_stats::kruskal_wallis;

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let groups: [&[f64]; 3] = [&[1.0, 2.0, 3.0], &[4.0, 5.0, 6.0], &[7.0, 8.0, 9.0]];
    let r = kruskal_wallis(&groups, &mut [0.0; 18], &mut [0; 9])?;
    println!("H = {}, p-value = {:.6}", r.h, r.p_value);
    Ok(())
}
```

```text
H = 7.2, p-value = 0.027324
```

**In other languages:** Go has `KruskalWallis` (see the Go page).

### p_adjust

**In plain words:** Correct many p-values at once, so that false findings stay under control. Use Bonferroni, Sidak, Holm or Holm-Sidak to control the chance of any false finding; use Benjamini-Hochberg or Benjamini-Yekutieli to control the share of false findings.

**More detail:** Pass the p-values of one family of tests and one method. The adjusted values keep the input order, and each is cut at 1. The methods are the [Holm-Bonferroni method](https://en.wikipedia.org/wiki/Holm%E2%80%93Bonferroni_method) and the [false discovery rate](https://en.wikipedia.org/wiki/False_discovery_rate) of the Wikipedia articles.

**How it fits:** Call it once for the whole family of tests, after every p-value of the family is known. Use [`reject`](#reject) when you need only the decisions at a level alpha.

**Inputs:**

- `p`: unit-free p-values, each finite and in [0, 1], at least one; `method`: one of the seven unit-free `AdjustMethod` choices.
- `alpha` (for `reject` only): unit-free level, above 0 and below 1.
- `out` (or `out_flags`) and `work`: writable slices of at least `p.len()` elements each; the crate does not allocate.

**Result:** `p_adjust` writes the adjusted p-values, in the input order, each in [0, 1]. `reject` writes the flags and returns the number of rejections.

**It fails when:** `p` is empty, or holds a NaN, an infinite value or a value outside [0, 1]; `alpha` is not in (0, 1); an output or `work` slice is shorter than `p`.

**Method:** Bonferroni `min(1, m p_i)`; Sidak `1 - (1 - p_i)^m`; Holm and Holm-Sidak take running maxima over the sorted p-values; Hochberg, Benjamini-Hochberg and Benjamini-Yekutieli take running minima from the largest value. Hochberg needs independent tests or some positive dependence; Benjamini-Yekutieli works under any dependence. There is no `_u` form: the adjusted values are probabilities.

**Example:**

```rust
use ricemath_descriptive_stats::{AdjustMethod, p_adjust};
let p = [0.01_f64, 0.04, 0.03, 0.005];
let (mut out, mut work) = ([0.0_f64; 4], [0_usize; 4]);
p_adjust(&p, AdjustMethod::Holm, &mut out, &mut work).unwrap();
// out is about [0.03, 0.06, 0.06, 0.02]
```

### reject

**In plain words:** Decide which tests stay significant after the correction, at a level you choose. It uses the same methods as `p_adjust`, applied to the p-values directly, and returns how many tests are rejected.

**More detail:** The rule is the step rule of the method (for example `alpha / m` for Bonferroni, or the largest `k` with `p_(k) <= k alpha / m` for Benjamini-Hochberg); the flags follow the input order. The rules are those of the [false discovery rate](https://en.wikipedia.org/wiki/False_discovery_rate) article and of the [Holm-Bonferroni method](https://en.wikipedia.org/wiki/Holm%E2%80%93Bonferroni_method) article.

**How it fits:** Use [`reject`](#reject) for the decisions, and [`p_adjust`](#p_adjust) when you need the corrected p-values themselves.

**Inputs:**

- `p`: unit-free p-values, each finite and in [0, 1], at least one; `method`: one of the seven unit-free `AdjustMethod` choices.
- `alpha` (for `reject` only): unit-free level, above 0 and below 1.
- `out` (or `out_flags`) and `work`: writable slices of at least `p.len()` elements each; the crate does not allocate.

**Result:** `reject` writes one flag per p-value, in the input order: 1 for a rejected test, 0 otherwise; it returns the number of rejections.

**It fails when:** `p` is empty, or holds a NaN, an infinite value or a value outside [0, 1]; `alpha` is not in (0, 1); an output or `work` slice is shorter than `p`.

**Method:** Bonferroni `min(1, m p_i)`; Sidak `1 - (1 - p_i)^m`; Holm and Holm-Sidak take running maxima over the sorted p-values; Hochberg, Benjamini-Hochberg and Benjamini-Yekutieli take running minima from the largest value. Hochberg needs independent tests or some positive dependence; Benjamini-Yekutieli works under any dependence. There is no `_u` form: the adjusted values are probabilities.

**Example:**

```rust
use ricemath_descriptive_stats::{AdjustMethod, reject};
let p = [0.01_f64, 0.04, 0.03, 0.005];
let (mut flags, mut work) = ([false; 4], [0_usize; 4]);
let count = reject(&p, 0.05, AdjustMethod::BenjaminiHochberg, &mut flags, &mut work).unwrap();
// count is 4
```

## Whole tasks in one call

These functions are in Rust now, in the module `whole_task` (`ricemath_descriptive_stats::whole_task`). The other languages do not have them yet. Each returns one record, so you do not select and join small functions. This library has no `Measured` type: the spread of the values is the uncertainty, and the record gives the standard error and the intervals. The interval of an effect size is a large-sample normal interval; it is approximate, and more so below 20 values in a group.

### describe_sample

**In plain words:** Describe one sample in one record: count, mean, spread, interval of the mean, quartiles and shape.

**More detail:** The record holds the mean, the spread and a t interval of the mean, as in a [Student's t-test](https://en.wikipedia.org/wiki/Student%27s_t-test). The quartiles use quantile type 7. Skewness and kurtosis use the bias-corrected form.

**How it fits:** It calls [`t_test_one_sample`](#t_test_one_sample) for the interval of the mean. For two groups use [`compare_two_groups`](#compare_two_groups).

**Inputs:** `data` (2 or more finite values), `confidence` (a fraction such as 0.95), `work` (a slice as long as `data` or longer, used for the sorted copy).

**Result:** count, mean, variance, std_dev, std_error, mean_low, mean_high, smallest, q1, median, q3, largest, iqr, skewness and kurtosis (both None for too few values or equal values).

**It fails when:** `data`, `confidence` or `work` is invalid (names the argument).

**Method:** see `docs/methods/whole_task.md`.

### compare_two_groups

**In plain words:** Compare the means of two groups with the Welch test, with the effect sizes of Cohen and Hedges.

**More detail:** The test is [Welch's t-test](https://en.wikipedia.org/wiki/Welch%27s_t-test), which does not need equal variances. The effect sizes are Cohen's d and Hedges' g. The interval of g is a large-sample normal interval and is approximate.

**How it fits:** It joins the Welch test and the effect sizes in one record. For matched items use [`compare_paired`](#compare_paired).

**Inputs:** `x`, `y` (2 or more finite values each), `confidence`.

**Result:** counts, means, difference, t, df, p_two_sided, interval of the difference, cohen_d, hedges_g and an approximate interval of g.

**It fails when:** `x`, `y` or `confidence` is invalid (names the argument); both groups are constant (`NoValue`).

**Method:** see `docs/methods/whole_task.md`.

### compare_paired

**In plain words:** Compare before and after values of the same items in one record.

**More detail:** The test is a [paired t-test](https://en.wikipedia.org/wiki/Student%27s_t-test#Dependent_t-test_for_paired_samples) on the differences after minus before. The effect size dz is the mean difference divided by its standard deviation. The interval of dz is approximate.

**How it fits:** It is the paired form of [`compare_two_groups`](#compare_two_groups). One sample is described by [`describe_sample`](#describe_sample).

**Inputs:** `before`, `after` (equal length, 2 or more finite values), `confidence`.

**Result:** count, mean_difference (after minus before), sd_difference, t, df, p_two_sided, interval, effect_dz and an approximate interval of dz.

**It fails when:** `before`, `after` or `confidence` is invalid (names the argument); all differences are equal (`NoValue`).

**Method:** see `docs/methods/whole_task.md`.

## Tables of counts and odds

### fisher_exact

**In plain words:** Check whether two categories are associated in a table of counts. Use this to compare event rates in two groups, including small groups.

**More detail:** The result is the sample odds ratio and a p-value from [Fisher's exact test](https://en.wikipedia.org/wiki/Fisher%27s_exact_test) on a two-by-two table. The p-value adds the probabilities of tables with the same margins that are as extreme as the observed one. No large-sample approximation is used.

**How it fits:** It tests a table of counts. For an estimate of the odds ratio, use [`fisher_conditional_odds_ratio`](#fisher_conditional_odds_ratio), and for its range use [`fisher_odds_ratio_interval`](#fisher_odds_ratio_interval).

**Inputs:**

- `table`: [[a, b], [c, d]], four nonnegative u64 counts; total strictly below 2^24 for f32 or 2^53 for f64, with no u64 overflow.
- `alternative`: a unit-free choice, `TwoSided`, `Less` or `Greater`.

**Result:** A TestResult with unit-free sample odds ratio and p-value in [0, 1]. A zero margin gives p = 1; the ratio is infinity when only its denominator is zero and NaN when both products are zero.

**It fails when:** The table total overflows or exceeds its permitted range.

**Method:** Sum fixed-margin table probabilities in the requested tail; the two-sided test includes probabilities at most the observed probability times (1 + 1e-7).

### fisher_conditional_odds_ratio

**In plain words:** Estimate how much the odds differ between two groups while keeping the table totals fixed. Use this when you need the estimate that matches a conditional table analysis.

**More detail:** The result is the odds ratio that makes the expected count in one cell equal the observed count, given the table margins. This is the conditional [odds ratio](https://en.wikipedia.org/wiki/Odds_ratio) estimate. The method searches on the log scale.

**How it fits:** It differs from the sample ratio returned by [`fisher_exact`](#fisher_exact). Add [`fisher_odds_ratio_interval`](#fisher_odds_ratio_interval) to see how uncertain the estimate is.

**Inputs:**

- `table`: [[a, b], [c, d]], four nonnegative u64 counts; total strictly below 2^24 for f32 or 2^53 for f64, with no u64 overflow.

**Result:** A unit-free odds ratio; endpoint tables give zero or infinity, and a zero margin gives NaN.

**It fails when:** The table total overflows or exceeds its permitted range.

**Method:** Search log odds until the conditional expected count equals the observed count.

### fisher_odds_ratio_interval

**In plain words:** Find bounds for the odds ratio between two groups. Use these bounds to show uncertainty in a table-based comparison.

**More detail:** The result is a lower and an upper bound for the odds ratio. The bounds come from inverting the tails of Fisher's [noncentral hypergeometric distribution](https://en.wikipedia.org/wiki/Fisher%27s_noncentral_hypergeometric_distribution) by searching on the log scale. The result is a confidence interval.

**How it fits:** It surrounds the point estimate of [`fisher_conditional_odds_ratio`](#fisher_conditional_odds_ratio) and matches the tests of [`fisher_exact`](#fisher_exact).

**Inputs:**

- `table`: [[a, b], [c, d]], four nonnegative u64 counts; total strictly below 2^24 for f32 or 2^53 for f64, with no u64 overflow.
- `confidence`: unit-free confidence level; finite and strictly between 0 and 1.
- `alternative`: a unit-free choice, `TwoSided`, `Less` or `Greater`.

**Result:** Lower and upper unit-free bounds; Less starts at zero, Greater ends at infinity, and a zero margin gives (0, infinity).

**It fails when:** The table total overflows or exceeds its permitted range. Confidence is invalid.

**Method:** Invert inclusive fixed-margin probability tails by searching log odds.

## Association between paired measurements

### chi_square_independence

**In plain words:** Check whether the rows and the columns of a table of counts are independent. Use this to compare how a count splits across groups.

**More detail:** The result is Pearson's chi-square statistic, the sum of (observed - expected)^2 / expected over the cells, with its [chi-square](https://en.wikipedia.org/wiki/Chi-squared_test) p-value. Each expected count is the row sum times the column sum divided by the total. The optional Yates correction applies to a two-by-two table only. The definition is in common use; no source text was read for it.

**How it fits:** It tests counts in a table. For small tables with fixed margins use [`fisher_exact`](#fisher_exact). For the strength of the association, use [`cramers_v`](#cramers_v); `min_expected` under 5 warns of a weak approximation.

**Inputs:**

- `table`: counts, row by row, `rows * cols` values of type u64; each row and each column sum above 0; total below 2^24 for f32 or 2^53 for f64.
- `rows`, `cols`: unit-free sizes, each at least 2.
- `yates`: true applies the continuity correction; allowed for 2 x 2 only.

**Result:** A `CategoricalTest` with the unit-free statistic, the degrees of freedom (rows - 1)(cols - 1), the upper-tail p-value in [0, 1] and the smallest expected count. An independent table gives 0 and 1.

**It fails when:** The table has the wrong length, a zero row or column sum, a zero total or a count the type cannot hold; rows or cols is below 2; yates is set for a table that is not 2 x 2.

**Method:** Form each expected count from the integer margins and each difference from exact integers, sum the terms, and take the upper tail of the chi-square distribution with the incomplete gamma function.

### expected_counts

**In plain words:** Compute the counts that a table would hold if its rows and columns were independent. Use this to see which cells differ most from independence.

**More detail:** Each expected count is the row sum times the column sum divided by the total. The values are the ones that [`chi_square_independence`](#chi_square_independence) uses for the [chi-square test](https://en.wikipedia.org/wiki/Chi-squared_test). The caller gives the output slice, so no memory is allocated.

**How it fits:** It gives the cell values behind [`chi_square_independence`](#chi_square_independence) and [`g_test_independence`](#g_test_independence).

**Inputs:**

- `table`: counts, row by row, `rows * cols` values of type u64; no zero row or column sum.
- `rows`, `cols`: unit-free sizes, each at least 1.
- `out`: output slice of at least `rows * cols` values of type T.

**Result:** Nothing; the first `rows * cols` values of `out` hold the expected counts, row by row.

**It fails when:** The table has the wrong length, a zero row or column sum or a zero total; out is shorter than rows * cols.

**Method:** Divide the product of the integer margins by the total in the type T.

### chi_square_gof

**In plain words:** Check whether counts in classes match the counts that you expected. Use this to test a model for the shares of the classes.

**More detail:** The result is the chi-square statistic, the sum of (observed - expected)^2 / expected, and its [p-value](https://en.wikipedia.org/wiki/Chi-squared_test). The degrees of freedom are the number of classes minus 1 minus the number of parameters that you estimated from the data. The rule follows the NIST/SEMATECH e-Handbook, section 1.3.5.15, read through the task text.

**How it fits:** For equal expected shares use [`chi_square_gof_uniform`](#chi_square_gof_uniform). For the likelihood-ratio form use [`g_test_gof`](#g_test_gof).

**Inputs:**

- `observed`: counts per class, u64 values; total below 2^24 for f32 or 2^53 for f64.
- `expected`: expected counts, finite values above 0, the length of `observed`, with the same sum within 1e-8 relative.
- `estimated_parameters`: unit-free count of parameters estimated from the data.

**Result:** A `CategoricalTest` with the statistic, the degrees of freedom k - 1 - estimated_parameters, the upper-tail p-value in [0, 1] and the smallest expected count.

**It fails when:** An expected value is not above 0 or not finite; the lengths differ; the sums differ by more than 1e-8 relative; the degrees of freedom are below 1.

**Method:** Sum the terms with compensation and take the upper tail of the chi-square distribution.

### chi_square_gof_uniform

**In plain words:** Check whether counts in classes are spread evenly. Use this to test for equal shares, for example the faces of a die.

**More detail:** Each expected count is the total divided by the number of classes. The result is then the same as [`chi_square_gof`](#chi_square_gof) with those expected counts and no estimated parameter. The p-value uses the [chi-square](https://en.wikipedia.org/wiki/Chi-squared_test) tail.

**How it fits:** It is the short form of [`chi_square_gof`](#chi_square_gof) for equal shares.

**Inputs:**

- `observed`: counts per class, at least 2 u64 values with a total above 0; total below 2^24 for f32 or 2^53 for f64.

**Result:** A `CategoricalTest` with the statistic, k - 1 degrees of freedom, the upper-tail p-value in [0, 1] and the expected count N / k.

**It fails when:** There are fewer than 2 classes, the total is 0, or the total overflows or is too large for the type.

**Method:** Set E = N / k for every class, sum (O - E)^2 / E and take the chi-square tail.

### g_test_gof

**In plain words:** Check whether counts in classes match the counts that you expected, with the likelihood-ratio form. Use this when you prefer G to chi-square.

**More detail:** The statistic is G = 2 times the sum of observed times ln(observed / expected); a class with no count adds 0. The p-value uses the [chi-square](https://en.wikipedia.org/wiki/G-test) tail with the same degrees of freedom as [`chi_square_gof`](#chi_square_gof). The definition is in common use; no source text was read for it.

**How it fits:** It answers the same question as [`chi_square_gof`](#chi_square_gof). For large expected counts the two values are close.

**Inputs:**

- `observed`: counts per class, u64 values.
- `expected`: expected counts, finite values above 0, with the same sum as `observed` within 1e-8 relative.
- `estimated_parameters`: unit-free count of parameters estimated from the data.

**Result:** A `CategoricalTest` with G, the degrees of freedom k - 1 - estimated_parameters, the upper-tail p-value in [0, 1] and the smallest expected count.

**It fails when:** The same inputs as `chi_square_gof` are rejected.

**Method:** Sum each term as O (ln(1 + x) - x) + (O - E)^2 / E with x = (O - E) / E, which is equal and does not cancel, add back the sum of O - E, and take the chi-square tail.

### g_test_independence

**In plain words:** Check whether the rows and the columns of a table of counts are independent, with the likelihood-ratio form. Use this when you prefer G to chi-square.

**More detail:** The statistic is G = 2 times the sum of observed times ln(observed / expected) over the cells; a cell with no count adds 0 there. The expected counts and the degrees of freedom are those of [`chi_square_independence`](#chi_square_independence). The p-value uses the [chi-square](https://en.wikipedia.org/wiki/G-test) tail.

**How it fits:** It answers the same question as [`chi_square_independence`](#chi_square_independence) without the Yates correction.

**Inputs:**

- `table`: counts, row by row, `rows * cols` values of type u64; no zero row or column sum; total below 2^24 for f32 or 2^53 for f64.
- `rows`, `cols`: unit-free sizes, each at least 2.

**Result:** A `CategoricalTest` with G, the degrees of freedom (rows - 1)(cols - 1), the upper-tail p-value in [0, 1] and the smallest expected count.

**It fails when:** The table is rejected for the reasons of `chi_square_independence`.

**Method:** Sum each cell as O ln(O / E) - (O - E), which has the same total because the sums of O and E are equal, double it and take the chi-square tail.

### cramers_v

**In plain words:** Measure how strongly the rows and the columns of a table of counts are associated. Use this to compare association across tables of different sizes.

**More detail:** [Cramer's V](https://en.wikipedia.org/wiki/Cram%C3%A9r%27s_V) is the square root of chi-square divided by N times the smaller of (rows - 1) and (cols - 1), with chi-square taken without the Yates correction. It lies in [0, 1]: 0 means independent and 1 means complete association. The definition is in common use; no source text was read for it.

**How it fits:** It scales the statistic of [`chi_square_independence`](#chi_square_independence). For a 2 x 2 table [`phi_coefficient`](#phi_coefficient) also gives the sign.

**Inputs:**

- `table`: counts, row by row, `rows * cols` values of type u64; no zero row or column sum.
- `rows`, `cols`: unit-free sizes, each at least 2.

**Result:** A unit-free value in [0, 1].

**It fails when:** The table is rejected for the reasons of `chi_square_independence`.

**Method:** Divide the chi-square statistic by N times min(rows - 1, cols - 1) and take the square root.

### phi_coefficient

**In plain words:** Measure the association of two yes/no variables, with a sign. Use this for a two-by-two table of counts.

**More detail:** For the table [[a, b], [c, d]] the coefficient is (a d - b c) divided by the square root of the product of the four margins. It lies in [-1, 1] and equals the Pearson correlation of two 0/1 variables (the [phi coefficient](https://en.wikipedia.org/wiki/Phi_coefficient)). The definition is in common use; no source text was read for it.

**How it fits:** It has the size of [`cramers_v`](#cramers_v) for a 2 x 2 table, plus a sign.

**Inputs:**

- `a`, `b`, `c`, `d`: the four cells of [[a, b], [c, d]], u64 counts; no margin is 0.

**Result:** A unit-free value in [-1, 1].

**It fails when:** A margin of the table is 0 (no value), or a product of counts is too large.

**Method:** Form a d - b c from exact integers and divide by the root of the product of the margins.

### mcnemar

**In plain words:** Check whether paired yes/no results changed in one direction more than in the other. Use this for before-and-after data on the same subjects.

**More detail:** Only the two discordant counts b and c enter. The plain form uses (b - c)^2 / (b + c) with 1 degree of freedom. The exact form is a two-sided [binomial](https://en.wikipedia.org/wiki/McNemar%27s_test) p-value with probability 1/2, summed in exact integers for b + c up to 1000. The definition is in common use; no source text was read for it.

**How it fits:** It is a test on paired counts. For two independent groups use [`chi_square_independence`](#chi_square_independence) or [`fisher_exact`](#fisher_exact).

**Inputs:**

- `b`, `c`: the two discordant counts, u64; b + c above 0 and below 2^24 for f32 or 2^53 for f64.
- `exact`: true for the exact binomial p-value, false for the chi-square form.

**Result:** A TestResult with the unit-free statistic ((b - c)^2 / (b + c), or min(b, c) when exact) and the p-value in [0, 1].

**It fails when:** b + c is 0, or it overflows or is too large for the type.

**Method:** Exact: p = min(1, 2 P(X <= min(b, c))) with X binomial(b + c, 1/2); beyond 1000 use the regularised incomplete beta function.

### pearson

**In plain words:** Measure how closely two measurements follow a straight-line relation. Use this for paired values such as temperature and length.

**More detail:** The result is the [Pearson correlation coefficient](https://en.wikipedia.org/wiki/Pearson_correlation_coefficient) of two measurements: the shared movement of the two sets divided by their separate spreads. It lies from -1 to 1 and measures straight-line association. Outliers can change it a lot.

**How it fits:** For a rank-based alternative that follows any rising trend, use [`spearman`](#spearman) or [`kendall_tau_b`](#kendall_tau_b). For a p-value, use [`pearson_test`](#pearson_test).

**Inputs:**

- `x`, `y`: paired finite values, each in its own unit; equal lengths, at least two values each, under the common count limit.

**Result:** A unit-free coefficient in [-1, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.

**It fails when:** A common data rule is broken. Lengths differ, an input is constant, or the result is nonfinite.

**Method:** Use corrected sums of distances from the two means.

### spearman

**In plain words:** Measure whether larger values of one measurement tend to go with larger values of another. Use this when the relation can bend but keeps the same direction.

**More detail:** The result is the [Spearman correlation](https://en.wikipedia.org/wiki/Spearman%27s_rank_correlation_coefficient): the Pearson correlation of the ranks, where tied values share an average rank. It lies from -1 to 1 and detects any steadily rising or falling pattern.

**How it fits:** It uses [`rank`](#rank) and [`pearson`](#pearson). Add a p-value with [`spearman_test`](#spearman_test). [`kendall_tau_b`](#kendall_tau_b) is another rank-based choice.

**Inputs:**

- `x`, `y`: paired finite values, each in its own unit; equal lengths, at least two values each, under the common count limit.
- `scratch`: writable work space, at least 3 * n elements; it holds copies in the input units and unit-free ranks or counts.

**Result:** A unit-free coefficient in [-1, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.

**It fails when:** A common data rule is broken. Lengths differ, an input is constant, or the result is nonfinite. Scratch is too short or its size overflows.

**Method:** Compute Pearson correlation of tie-averaged ranks.

### kendall_tau_b

**In plain words:** Measure whether pairs agree about the ordering of two measurements. Use this when ties must be included in a rank comparison.

**More detail:** The result is [Kendall's tau-b](https://en.wikipedia.org/wiki/Kendall_rank_correlation_coefficient), found by comparing every pair of observations and counting pairs that agree and disagree. The tau-b form adjusts for ties. It lies from -1 to 1.

**How it fits:** Use [`kendall_tau_b_merge`](#kendall_tau_b_merge) for the same answer on large data. Compare [`spearman`](#spearman) and [`pearson`](#pearson).

**Inputs:**

- `x`, `y`: paired finite values, each in its own unit; equal lengths, at least two values each, under the common count limit.

**Result:** A unit-free coefficient in [-1, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.

**It fails when:** A common data rule is broken. Lengths differ, an input is constant, or the result is nonfinite. The pair count n * (n - 1) / 2 is not below the common count limit.

**Method:** Compare every pair and adjust agreement counts for ties.

### kendall_tau_b_merge

**In plain words:** Measure agreement in the ordering of two measurements for a larger sample. Use this when comparing every pair would take too long.

**More detail:** The result is the same coefficient as [`kendall_tau_b`](#kendall_tau_b), but it counts reversed pairs with a [merge sort](https://en.wikipedia.org/wiki/Merge_sort). This takes about n log n steps, not n squared. The coefficient is [Kendall's tau-b](https://en.wikipedia.org/wiki/Kendall_rank_correlation_coefficient).

**How it fits:** Prefer it to [`kendall_tau_b`](#kendall_tau_b) when the sample is large. It needs working storage for the sort.

**Inputs:**

- `x`, `y`: paired finite values, each in its own unit; equal lengths, at least two values each, under the common count limit.
- `scratch`: writable work space, at least 3 * n elements; it holds copies in the input units and unit-free ranks or counts.

**Result:** A unit-free coefficient in [-1, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.

**It fails when:** A common data rule is broken. Lengths differ, an input is constant, or the result is nonfinite. The pair count n * (n - 1) / 2 is not below the common count limit. Scratch is too short or its size overflows.

**Method:** Sort paired values and count reversed pairs with merge sorting.

### pearson_test

**In plain words:** Check for evidence of a straight-line association between two measurements. Use this when you need a p-value as well as the strength of the relation.

**More detail:** The result is the Pearson coefficient and a p-value. The p-value comes from a [Student's t-distribution](https://en.wikipedia.org/wiki/Student%27s_t-distribution) with n - 2 degrees of freedom, as in the usual correlation test.

**How it fits:** It adds a p-value to [`pearson`](#pearson). For rank data, see [`spearman_test`](#spearman_test).

**Inputs:**

- `x`, `y`: paired finite values, each in its own unit; equal lengths, at least three values each, under the common count limit.
- `alternative`: a unit-free choice, `TwoSided`, `Less` or `Greater`.

**Result:** A TestResult with a unit-free coefficient in [-1, 1] and p-value in [0, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.

**It fails when:** A common data rule is broken. Lengths differ, an input is constant, or the result is nonfinite.

**Method:** Compute Pearson correlation and a Student-t tail probability with n - 2 degrees of freedom.

### spearman_test

**In plain words:** Check for evidence that two measurements tend to move in the same direction. Use this when you need a p-value for a rank-based relation.

**More detail:** The result is the Spearman coefficient and an approximate p-value. The p-value uses a [Student's t-distribution](https://en.wikipedia.org/wiki/Student%27s_t-distribution) with n - 2 degrees of freedom, so it is an approximation.

**How it fits:** It adds a p-value to [`spearman`](#spearman). For linear association, see [`pearson_test`](#pearson_test).

**Inputs:**

- `x`, `y`: paired finite values, each in its own unit; equal lengths, at least three values each, under the common count limit.
- `alternative`: a unit-free choice, `TwoSided`, `Less` or `Greater`.
- `scratch`: writable work space, at least 3 * n elements; it holds copies in the input units and unit-free ranks or counts.

**Result:** A TestResult with a unit-free coefficient in [-1, 1] and p-value in [0, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.

**It fails when:** A common data rule is broken. Lengths differ, an input is constant, or the result is nonfinite. Scratch is too short or its size overflows.

**Method:** Compute Spearman correlation and an approximate Student-t tail probability with n - 2 degrees of freedom.

## Fit lines and curves

### linear_fit

**In plain words:** Draw the best straight line through paired points, with how sure the line is. Use this for a trend of `y` against `x`.

**More detail:** The line minimises the sum of squared vertical distances ([simple linear regression](https://en.wikipedia.org/wiki/Simple_linear_regression)). The result holds the slope, the intercept, their standard errors and covariance, `r_squared`, the residual standard deviation, and the t statistic and p-value of the slope. The sums are centred, so `x` values such as years keep their digits.

**How it fits:** Choose it for the plain line. Choose [`linear_fit_weighted`](#linear_fit_weighted) when points differ in reliability, or [`theil_sen`](#theil_sen) when outliers matter.

**Inputs:**

- `x`, `y`: values in X and Y; equal length, finite, at least 3 points.
- The result is in Y per X for the slope, and in Y for the intercept.

**Result:** A `LineFit` with the slope, intercept, `slope_se`, `intercept_se`, `covariance`, `r_squared`, `residual_sd`, `t_slope`, `p_slope` and `df` (`n - 2`).

**It fails when:** A common data rule is broken. The lengths differ. All `x` are equal. `y` is constant, so `r_squared` has no value. A result is not finite.

**Method:** Centred sums; `slope = Sxy / Sxx`; the p-value is the two-sided Student t tail.

**Example:**

```rust
use ricemath_descriptive_stats::regression::linear_fit;
let fit = linear_fit(&[1.0_f64, 2.0, 3.0, 4.0], &[2.0, 4.1, 5.9, 8.0]).unwrap();
assert!((fit.slope - 1.98).abs() < 1e-12);
```

### linear_fit_weighted

**In plain words:** Fit the best straight line when some points count more than others. Use this when each point has its own reliability.

**More detail:** The line minimises the weighted sum of squared distances ([weighted least squares](https://en.wikipedia.org/wiki/Weighted_least_squares)). Weights are reliability weights, so a point with weight 0 is left out. Equal weights give the result of the plain line, and a common factor on all weights changes nothing.

**How it fits:** Choose it when weights say how much to trust each point. Choose [`linear_fit`](#linear_fit) when all points count the same.

**Inputs:**

- `x`, `y`: values in X and Y; equal length, finite, at least 3 points.
- `weights`: unit-free, one per point; finite and not negative, with a positive sum and at least 3 positive values.

**Result:** A `LineFit`, as for [`linear_fit`](#linear_fit), with `df` equal to the number of positive weights minus 2.

**It fails when:** A common data rule or a weight rule is broken. Fewer than 3 weights are positive. All `x` are equal. `y` is constant.

**Method:** Weighted centred sums; the residual variance divides by the degrees of freedom.

**Example:**

```rust
use ricemath_descriptive_stats::regression::linear_fit_weighted;
let x = [1.0_f64, 2.0, 3.0, 4.0];
let fit = linear_fit_weighted(&x, &[2.0, 4.1, 5.9, 8.0], &[1.0; 4]).unwrap();
assert!((fit.slope - 1.98).abs() < 1e-12);
```

### linear_fit_origin

**In plain words:** Fit a straight line that must pass through the point (0, 0). Use this when zero input must give zero output.

**More detail:** The slope is `sum x y / sum x^2` ([regression through the origin](https://en.wikipedia.org/wiki/Regression_toward_the_mean)). The degrees of freedom are `n - 1`. The `r_squared` is the uncentred form, so it is not comparable with the centred value of the plain line.

**How it fits:** Choose it only when physics or definition forces the origin. Choose [`linear_fit`](#linear_fit) when the intercept is free.

**Inputs:**

- `x`, `y`: values in X and Y; equal length, finite, at least 2 points.

**Result:** An `OriginFit` with `slope`, `slope_se`, `r_squared`, `residual_sd`, `t_slope`, `p_slope` and `df`.

**It fails when:** A common data rule is broken. All `x` are zero. All `y` are zero. A result is not finite.

**Method:** Direct sums of products; two-sided Student t tail for the slope.

**Example:**

```rust
use ricemath_descriptive_stats::regression::linear_fit_origin;
let fit = linear_fit_origin(&[1.0_f64, 2.0, 3.0], &[2.0, 4.0, 6.0]).unwrap();
assert!((fit.slope - 2.0).abs() < 1e-14);
```

### linear_band

**In plain words:** Give the range around the line at one `x`. Use this to show where the line, or a new observation, is likely to fall.

**More detail:** The confidence band is for the mean line and the prediction band is for one new observation ([confidence and prediction bands](https://en.wikipedia.org/wiki/Confidence_and_prediction_bands)). Both use the two-sided Student t quantile for the chosen level. The prediction band is always wider.

**How it fits:** Choose it after [`linear_fit`](#linear_fit) when you need a range at a chosen `x`.

**Inputs:**

- `x`, `y`: values in X and Y; equal length, finite, at least 3 points.
- `at`: the `x` where the band is wanted; finite.
- `level`: a probability above 0 and below 1, for example 0.95.

**Result:** A `Band` with `estimate`, `conf_lower`, `conf_upper`, `pred_lower` and `pred_upper`, in Y.

**It fails when:** A data rule of the line is broken. `at` is not finite. `level` is outside (0, 1).

**Method:** Half width `t sd sqrt(h)` and `t sd sqrt(1 + h)` with `h = 1/n + (at - mean)^2 / Sxx`.

**Example:**

```rust
use ricemath_descriptive_stats::regression::linear_band;
let b = linear_band(&[1.0_f64, 2.0, 3.0, 4.0], &[2.0, 4.1, 5.9, 8.0], 2.5, 0.95).unwrap();
assert!(b.pred_lower < b.conf_lower && b.conf_upper < b.pred_upper);
```

### poly_fit

**In plain words:** Fit a curve of chosen degree through paired points. Use this for a curved trend.

**More detail:** The fit uses powers of `x - center` and a QR factorisation, so the normal equations are never formed ([polynomial regression](https://en.wikipedia.org/wiki/Polynomial_regression)). Pick `center` near the mean of `x` when `x` is far from 0. The coefficients run from the constant term upward, and the caller gives the work memory.

**How it fits:** Choose it for one predictor with a curve. Choose [`multi_fit`](#multi_fit) for several predictors, or [`linear_fit`](#linear_fit) for a line.

**Inputs:**

- `x`, `y`: finite, equal length, more than `degree + 1` points.
- `degree`: the highest power.
- `center`: finite shift of `x`.
- `work`, `coef`, `se`: caller slices; `work` has at least `fit_work_len(n, degree + 1)` values and `coef` and `se` have at least `degree + 1`.

**Result:** A `FitSummary` with `r_squared`, `residual_sd` and `df`; `coef` and `se` hold the coefficients and their standard errors.

**It fails when:** A common data rule is broken. Too few points. `center` is not finite. A slice is too short. The design is rank deficient. `y` is constant.

**Method:** Householder QR; `R c = Q'y`; standard errors from the rows of the inverse of `R`.

**Example:**

```rust
use ricemath_descriptive_stats::regression::poly_fit;
let x = [0.0_f64, 1.0, 2.0, 3.0, 4.0];
let y = [1.0, 2.0, 5.0, 10.0, 17.0];
let (mut work, mut c, mut se) = ([0.0; 32], [0.0; 3], [0.0; 3]);
poly_fit(&x, &y, 2, 0.0, &mut work, &mut c, &mut se).unwrap();
assert!((c[2] - 1.0).abs() < 1e-12);
```

### multi_fit

**In plain words:** Fit several predictors at once. Use this when `y` depends on more than one measurement.

**More detail:** The design matrix is factored by Householder reflections, so the normal equations are never formed ([linear regression](https://en.wikipedia.org/wiki/Linear_regression)). Add a column of ones for a constant term. A nearly dependent column gives a larger error, and an exactly dependent one gives an error result.

**How it fits:** Choose it for general designs. Choose [`poly_fit`](#poly_fit) for powers of one variable.

**Inputs:**

- `design`: row-major matrix with `y.len()` rows and `columns` columns; finite.
- `columns`: at least 1.
- `y`: finite, more than `columns` values.
- `work`, `coef`, `se`: caller slices; `work` has at least `fit_work_len(n, columns)` values.

**Result:** A `FitSummary`; `coef` and `se` hold the coefficients and standard errors.

**It fails when:** The design size is not `n * columns`. A data rule is broken. A slice is too short. The design is rank deficient. `y` is constant.

**Method:** Householder QR with a back substitution.

**Example:**

```rust
use ricemath_descriptive_stats::regression::multi_fit;
let design = [1.0_f64, 0.0, 1.0, 1.0, 1.0, 2.0, 1.0, 3.0];
let (mut work, mut c, mut se) = ([0.0; 32], [0.0; 2], [0.0; 2]);
multi_fit(&design, 2, &[1.0, 3.0, 5.0, 7.1], &mut work, &mut c, &mut se).unwrap();
assert!((c[1] - 2.03).abs() < 1e-12);
```

### fit_work_len

**In plain words:** Tell how much work memory a QR fit needs. Use this to size the work slice.

**More detail:** The length is `n p + n + 3 p` values for `n` points and `p` coefficients ([QR decomposition](https://en.wikipedia.org/wiki/QR_decomposition)). It gives the largest `usize` when the size overflows.

**How it fits:** Call it before [`poly_fit`](#poly_fit) or [`multi_fit`](#multi_fit).

**Inputs:**

- `n`: the number of points.
- `p`: the number of coefficients.

**Result:** The number of values the work slice needs.

**It fails when:** It does not fail.

**Method:** Integer arithmetic with overflow checks.

**Example:**

```rust
use ricemath_descriptive_stats::regression::fit_work_len;
assert_eq!(fit_work_len(10, 3), 49);
```

### theil_sen

**In plain words:** Fit a line that outliers hardly move, with a range for the slope. Use this when some points may be wrong.

**More detail:** The slope is the median of the slopes of all pairs of points ([Theil-Sen estimator](https://en.wikipedia.org/wiki/Theil%E2%80%93Sen_estimator)). The range of the slope uses the normal approximation for Kendall's S, at positions `floor((N - C) / 2)` of the sorted slopes. The intercept is the median of `y - slope x`.

**How it fits:** Choose it when outliers matter. Choose [`linear_fit`](#linear_fit) when errors are normal and you need standard errors.

**Inputs:**

- `x`, `y`: finite, equal length, at least 2 points.
- `level`: above 0 and below 1.
- `work`: at least `theil_sen_work_len(n)` values.

**Result:** A `TheilSen` with `slope`, `intercept`, `slope_lower` and `slope_upper`.

**It fails when:** A common data rule is broken. All `x` are equal. `level` is outside (0, 1). `work` is too short. A slope is not finite.

**Method:** Sort the pair slopes; take the median and two ranks from the normal quantile.

**Example:**

```rust
use ricemath_descriptive_stats::regression::theil_sen;
let mut work = [0.0_f64; 16];
let t = theil_sen(&[1.0, 2.0, 3.0, 4.0, 5.0], &[2.0, 4.0, 6.0, 8.0, 100.0], 0.9, &mut work).unwrap();
assert!((t.slope - 2.0).abs() < 1e-12);
```

### theil_sen_work_len

**In plain words:** Tell how much work memory the Theil-Sen line needs. Use this to size the work slice.

**More detail:** The length is the larger of `n (n - 1) / 2` and `n` ([Theil-Sen estimator](https://en.wikipedia.org/wiki/Theil%E2%80%93Sen_estimator)). It gives the largest `usize` when the size overflows.

**How it fits:** Call it before [`theil_sen`](#theil_sen).

**Inputs:**

- `n`: the number of points.

**Result:** The number of values the work slice needs.

**It fails when:** It does not fail.

**Method:** Integer arithmetic with overflow checks.

**Example:**

```rust
use ricemath_descriptive_stats::regression::theil_sen_work_len;
assert_eq!(theil_sen_work_len(5), 10);
```

## Histograms and density estimates

### histogram_counts

**In plain words:** Count how many values fall in each interval you choose. Use this to see how data spread over your own bins.

**More detail:** A bin `[edge_i, edge_i+1)` holds a value equal to its lower edge, and the last bin also holds its upper edge. Values outside the edges are not counted ([histogram](https://en.wikipedia.org/wiki/Histogram)). The count is exact.

**How it fits:** Choose it when you know the edges. Choose [`histogram_equal_counts`](#histogram_equal_counts) for equal-width bins, or [`histogram_density`](#histogram_density) for a density.

**Inputs:**

- `data`: values in X; finite, not empty.
- `edges`: bin limits in X; finite, strictly increasing, at least 2.
- `counts`: work slice of `edges.len() - 1` whole numbers; the function overwrites it.

**Result:** The number of values inside the edges. `counts` holds one whole number per bin.

**It fails when:** `data` is empty or not finite. `edges` has fewer than 2 values or does not increase. `counts` is too short.

**Method:** Each value goes to the bin found by bisection on the edges.

**Example:**

```rust
use ricemath_descriptive_stats::histogram::histogram_counts;
let mut counts = [0_usize; 2];
let inside = histogram_counts(&[0.5_f64, 1.0, 2.0, 9.0], &[0.0, 1.0, 2.0], &mut counts).unwrap();
assert_eq!((inside, counts), (3, [1, 2]));
```

### histogram_density

**In plain words:** Turn bin counts into a density that adds up to 1. Use this to compare data with a density curve.

**More detail:** The density of a bin is its count divided by the number of values inside the edges and by the bin width. The area under all bars is 1 ([histogram](https://en.wikipedia.org/wiki/Histogram)). The unit is one over the unit of `data`.

**How it fits:** Choose it with your own edges. Choose [`histogram_equal_density`](#histogram_equal_density) for equal bins, or [`kde_gaussian`](#kde_gaussian) for a smooth curve.

**Inputs:**

- `data`: values in X; finite, not empty.
- `edges`: bin limits in X; finite, strictly increasing.
- `counts`: work slice of `edges.len() - 1` whole numbers.
- `density`: output slice of `edges.len() - 1` values, in 1 per X.

**Result:** `density` holds one value per bin.

**It fails when:** An input rule of `histogram_counts` is broken, `density` is too short, or no value lies inside the edges.

**Method:** `count_i / (m (e_i+1 - e_i))`, with `m` the number of values inside the edges.

**Example:**

```rust
use ricemath_descriptive_stats::histogram::histogram_density;
let (mut counts, mut density) = ([0_usize; 2], [0.0_f64; 2]);
histogram_density(&[0.5_f64, 1.5, 1.5, 1.75], &[0.0, 1.0, 3.0], &mut counts, &mut density).unwrap();
assert_eq!(density, [0.25, 0.375]);
```

### histogram_equal_counts

**In plain words:** Count values in bins of equal width between two limits. Use this for a quick histogram of a known range.

**More detail:** The edges are `lo + (hi - lo) i / bins`. The edge rule is the same as for given edges: a value on an inner edge goes to the bin on its right ([histogram](https://en.wikipedia.org/wiki/Histogram)). The last edge belongs to the last bin.

**How it fits:** Choose it for equal bins. Choose [`histogram_counts`](#histogram_counts) for edges of your own.

**Inputs:**

- `data`: values in X; finite, not empty.
- `lo`, `hi`: limits in X; finite, `hi` above `lo`.
- `bins`: number of bins, at least 1.
- `counts`: work slice of at least `bins` whole numbers.

**Result:** The number of values inside `[lo, hi]`. `counts` holds one whole number per bin.

**It fails when:** `data` is empty or not finite. `lo` is not finite. `hi` is not above `lo`. `bins` is 0. `counts` is too short.

**Method:** Bisection on the equal edges.

**Example:**

```rust
use ricemath_descriptive_stats::histogram::histogram_equal_counts;
let mut counts = [0_usize; 4];
histogram_equal_counts(&[0.0_f64, 1.0, 1.5, 3.0, 4.0], 0.0, 4.0, 4, &mut counts).unwrap();
assert_eq!(counts, [1, 2, 0, 2]);
```

### histogram_equal_density

**In plain words:** Turn counts in equal bins into a density that adds up to 1. Use this to plot a density from a known range.

**More detail:** The density of a bin is its count divided by the number of values in `[lo, hi]` and by the bin width. The area under all bars is 1 ([histogram](https://en.wikipedia.org/wiki/Histogram)). The unit is one over the unit of `data`.

**How it fits:** Choose it for equal bins. Choose [`histogram_density`](#histogram_density) for edges of your own.

**Inputs:**

- `data`: values in X; finite, not empty.
- `lo`, `hi`: limits in X; finite, `hi` above `lo`.
- `bins`: number of bins, at least 1.
- `counts`: work slice of `bins` whole numbers.
- `density`: output slice of `bins` values.

**Result:** `density` holds one value per bin.

**It fails when:** An input rule of `histogram_equal_counts` is broken, `density` is too short, or no value lies in `[lo, hi]`.

**Method:** `count_i / (m w)`, with `w = (hi - lo) / bins`.

**Example:**

```rust
use ricemath_descriptive_stats::histogram::histogram_equal_density;
let (mut counts, mut density) = ([0_usize; 2], [0.0_f64; 2]);
histogram_equal_density(&[0.5_f64, 1.5, 1.75, 1.9], 0.0, 2.0, 2, &mut counts, &mut density).unwrap();
assert_eq!(density, [0.25, 0.75]);
```

### histogram_weighted

**In plain words:** Add up the weights of the values in each interval. Use this when every value stands for several observations.

**More detail:** Each value adds its weight to its bin, with the same edge rule as `histogram_counts`. A weight of 0 adds nothing ([histogram](https://en.wikipedia.org/wiki/Histogram)). Values outside the edges add nothing.

**How it fits:** Choose it for weighted data. Choose [`histogram_weighted_density`](#histogram_weighted_density) for a density, or [`histogram_counts`](#histogram_counts) when every weight is 1.

**Inputs:**

- `data`: values in X; finite, not empty.
- `weights`: finite, not negative, same length as `data`.
- `edges`: bin limits in X; finite, strictly increasing.
- `sums`: output slice of `edges.len() - 1` values, in the unit of the weights.

**Result:** The total weight inside the edges. `sums` holds one total per bin.

**It fails when:** `data`, `weights` or `edges` break an input rule, the lengths differ, or `sums` is too short.

**Method:** `sums[i]` is the sum of the weights of the values in bin `i`.

**Example:**

```rust
use ricemath_descriptive_stats::histogram::histogram_weighted;
let mut sums = [0.0_f64; 2];
let total = histogram_weighted(&[0.5_f64, 1.5], &[2.0, 3.0], &[0.0, 1.0, 2.0], &mut sums).unwrap();
assert_eq!((total, sums), (5.0, [2.0, 3.0]));
```

### histogram_weighted_density

**In plain words:** Turn weighted bin totals into a density that adds up to 1. Use this for weighted data and a density plot.

**More detail:** The density of a bin is its weight total divided by the total weight inside the edges and by the bin width. The area under all bars is 1 ([histogram](https://en.wikipedia.org/wiki/Histogram)). The unit is one over the unit of `data`.

**How it fits:** Choose it for weighted data. Choose [`histogram_density`](#histogram_density) when every weight is 1.

**Inputs:**

- `data`: values in X; finite, not empty.
- `weights`: finite, not negative, same length as `data`.
- `edges`: bin limits in X; finite, strictly increasing.
- `density`: output slice of `edges.len() - 1` values.

**Result:** `density` holds one value per bin.

**It fails when:** An input rule of `histogram_weighted` is broken, or the weight inside the edges is 0.

**Method:** `sums_i / (W (e_i+1 - e_i))`, with `W` the total weight inside the edges.

**Example:**

```rust
use ricemath_descriptive_stats::histogram::histogram_weighted_density;
let mut density = [0.0_f64; 2];
histogram_weighted_density(&[0.5_f64, 1.5], &[1.0, 3.0], &[0.0, 1.0, 2.0], &mut density).unwrap();
assert_eq!(density, [0.25, 0.75]);
```

### bin_width_sturges

**In plain words:** Suggest a bin width from the number of values. Use this for a first look at roughly normal data.

**More detail:** The rule uses `k = ceil(log2 n) + 1` bins over the range of the data ([Sturges' rule](https://en.wikipedia.org/wiki/Histogram#Sturges's_formula)). The width is the range divided by `k`. It works best for data close to normal and not too many values.

**How it fits:** Choose it for a quick start. Choose [`bin_width_scott`](#bin_width_scott) when the spread matters, or [`bin_width_freedman_diaconis`](#bin_width_freedman_diaconis) with outliers.

**Inputs:**

- `data`: values in X; finite, not empty. The result is in X.

**Result:** A bin width in X.

**It fails when:** `data` is empty or not finite. All values are equal.

**Method:** `(max - min) / (ceil(log2 n) + 1)`.

**Example:**

```rust
use ricemath_descriptive_stats::histogram::bin_width_sturges;
let w = bin_width_sturges(&[0.0_f64, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0]).unwrap();
assert_eq!(w, 1.75);
```

### bin_width_scott

**In plain words:** Suggest a bin width from the spread of the data. Use this for smooth, roughly normal data.

**More detail:** The width `(24 sqrt(pi))^(1/3) s n^(-1/3)` minimises the integrated squared error for a normal density with standard deviation `s` ([Scott's rule](https://en.wikipedia.org/wiki/Histogram#Scott's_normal_reference_rule)). The constant is computed, not stored. `s` uses the divisor `n - 1`.

**How it fits:** Choose it for smooth data. Choose [`bin_width_freedman_diaconis`](#bin_width_freedman_diaconis) when outliers may inflate `s`.

**Inputs:**

- `data`: values in X; finite, at least 2. The result is in X.

**Result:** A bin width in X.

**It fails when:** `data` has fewer than 2 values or is not finite. All values are equal.

**Method:** `(24 sqrt(pi))^(1/3) s / n^(1/3)`.

**Example:**

```rust
use ricemath_descriptive_stats::histogram::bin_width_scott;
let w = bin_width_scott(&[1.0_f64, 2.0, 3.0, 4.0, 5.0]).unwrap();
assert!(w > 1.0 && w < 3.0);
```

### bin_width_freedman_diaconis

**In plain words:** Suggest a bin width from the interquartile range. Use this when outliers may be present.

**More detail:** The width is `2 IQR n^(-1/3)`, and the IQR does not move much when a few values are extreme ([Freedman-Diaconis rule](https://en.wikipedia.org/wiki/Histogram#Freedman%E2%80%93Diaconis'_rule)). The IQR is the type 7 quantile range. The function sorts `data` in place.

**How it fits:** Choose it with outliers. Choose [`bin_width_scott`](#bin_width_scott) for clean, roughly normal data.

**Inputs:**

- `data`: values in X; finite, at least 2; sorted in place. The result is in X.

**Result:** A bin width in X.

**It fails when:** `data` has fewer than 2 values or is not finite. The interquartile range is 0.

**Method:** `2 IQR / n^(1/3)`.

**Example:**

```rust
use ricemath_descriptive_stats::histogram::bin_width_freedman_diaconis;
let mut d = [1.0_f64, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];
assert_eq!(bin_width_freedman_diaconis(&mut d).unwrap(), 3.5);
```

### bandwidth_scott

**In plain words:** Choose how much to smooth a density estimate, by the rule of Scott. Use this as the default smoothing.

**More detail:** The bandwidth is `s n^(-1/5)`, with `s` the sample standard deviation ([bandwidth rule](https://en.wikipedia.org/wiki/Kernel_density_estimation#A_rule-of-thumb_bandwidth_estimator)). A larger bandwidth gives a smoother curve. The value is in the unit of the data.

**How it fits:** Pass the result to [`kde_gaussian`](#kde_gaussian). Choose [`bandwidth_silverman`](#bandwidth_silverman) for the normal-reference rule.

**Inputs:**

- `data`: values in X; finite, at least 2. The result is in X.

**Result:** A bandwidth in X.

**It fails when:** `data` has fewer than 2 values or is not finite. All values are equal.

**Method:** `s / n^(1/5)`.

**Example:**

```rust
use ricemath_descriptive_stats::histogram::bandwidth_scott;
let h = bandwidth_scott(&[1.0_f64, 2.0, 3.0, 4.0, 5.0]).unwrap();
assert!(h > 0.0 && h < 2.0);
```

### bandwidth_silverman

**In plain words:** Choose how much to smooth a density estimate, by the normal-reference rule. Use this for smooth, roughly normal data.

**More detail:** The bandwidth is `(4/3)^(1/5) s n^(-1/5)`, the value that minimises the asymptotic error for a normal density ([bandwidth rule](https://en.wikipedia.org/wiki/Kernel_density_estimation#A_rule-of-thumb_bandwidth_estimator)). It is `(4/3)^(1/5)` times the rule of Scott. The factor is computed, not stored.

**How it fits:** Pass the result to [`kde_gaussian`](#kde_gaussian). Choose [`bandwidth_scott`](#bandwidth_scott) for a smaller factor.

**Inputs:**

- `data`: values in X; finite, at least 2. The result is in X.

**Result:** A bandwidth in X.

**It fails when:** `data` has fewer than 2 values or is not finite. All values are equal.

**Method:** `(4/3)^(1/5) s / n^(1/5)`.

**Example:**

```rust
use ricemath_descriptive_stats::histogram::{bandwidth_scott, bandwidth_silverman};
let d = [1.0_f64, 2.0, 3.0, 4.0, 5.0];
assert!(bandwidth_silverman(&d).unwrap() > bandwidth_scott(&d).unwrap());
```

### kde_gaussian

**In plain words:** Estimate the density of the data at a point with a smooth bump on every value. Use this for a smooth density curve.

**More detail:** Each value adds a normal bump of width `bandwidth`, and the estimate is the average of the bumps ([kernel density estimate](https://en.wikipedia.org/wiki/Kernel_density_estimation)). It integrates to 1. The unit is one over the unit of `data`.

**How it fits:** Get the bandwidth from [`bandwidth_scott`](#bandwidth_scott). Use [`kde_gaussian_cdf`](#kde_gaussian_cdf) for the cumulative form.

**Inputs:**

- `data`: values in X; finite, not empty.
- `bandwidth`: in X; finite, above 0.
- `at`: the point in X; finite.

**Result:** The density at `at`, in 1 per X.

**It fails when:** `data` is empty or not finite. `bandwidth` is not above 0. `at` is not finite.

**Method:** `sum exp(-z^2 / 2) / (n h sqrt(2 pi))`, with `z = (at - x_i) / h`.

**Example:**

```rust
use ricemath_descriptive_stats::histogram::kde_gaussian;
let f = kde_gaussian(&[0.0_f64], 1.0, 0.0).unwrap();
assert!((f - 0.398_942_280_401_432_7).abs() < 1e-15);
```

### kde_gaussian_cdf

**In plain words:** Estimate the share of the data below a point, smoothed. Use this for a smooth cumulative curve.

**More detail:** It is the integral of the kernel density estimate up to the point ([kernel density estimate](https://en.wikipedia.org/wiki/Kernel_density_estimation)). It rises from 0 to 1. It has no unit.

**How it fits:** Use it with the same bandwidth as [`kde_gaussian`](#kde_gaussian).

**Inputs:**

- `data`: values in X; finite, not empty.
- `bandwidth`: in X; finite, above 0.
- `at`: the point in X; finite.

**Result:** A value in [0, 1].

**It fails when:** `data` is empty or not finite. `bandwidth` is not above 0. `at` is not finite.

**Method:** `mean of Phi((at - x_i) / h)`, with `Phi` the standard normal distribution function.

**Example:**

```rust
use ricemath_descriptive_stats::histogram::kde_gaussian_cdf;
assert_eq!(kde_gaussian_cdf(&[0.0_f64], 1.0, 0.0).unwrap(), 0.5);
```

## Autocorrelation

### autocovariance_biased

**In plain words:** How a series moves with its own past, dividing by `n`. Use this for the usual autocovariance function.

**More detail:** At lag `k` it averages the products of centred values `k` steps apart, with divisor `n` ([autocovariance](https://en.wikipedia.org/wiki/Autocovariance)). The result is a positive semidefinite sequence. The unit is the unit of the data squared.

**How it fits:** Choose it for the standard estimate. Choose [`autocovariance_unbiased`](#autocovariance_unbiased) for divisor `n - k`, or [`autocorrelation_biased`](#autocorrelation_biased) for a unit-free form.

**Inputs:**

- `data`: the series in X; finite, not constant.
- `max_lag`: the largest lag; below the length of `data`.
- `out`: output slice of at least `max_lag + 1` elements (values in X squared).

**Result:** `out[k]` holds the value at lag `k`, for `k` from 0 to `max_lag`.

**It fails when:** `data` is empty, not finite or constant. `max_lag` is not below the length. `out` is too short.

**Method:** `c_k = sum (x_t - m)(x_t+k - m) / n`.

**Example:**

```rust
use ricemath_descriptive_stats::autocorr::autocovariance_biased;
let mut out = [0.0_f64; 2];
autocovariance_biased(&[1.0_f64, 2.0, 3.0, 4.0], 1, &mut out).unwrap();
assert_eq!(out, [1.25, 0.3125]);
```

### autocovariance_unbiased

**In plain words:** How a series moves with its own past, dividing by `n - k`. Use this for short lags when bias matters more than a positive semidefinite result.

**More detail:** At lag `k` it averages the products of centred values `k` steps apart, with divisor `n - k` ([autocovariance](https://en.wikipedia.org/wiki/Autocovariance)). The unit is the unit of the data squared. The result at large lags is noisy.

**How it fits:** Choose it for small lags. Choose [`autocovariance_biased`](#autocovariance_biased) for the usual form.

**Inputs:**

- `data`: the series in X; finite, not constant.
- `max_lag`: the largest lag; below the length of `data`.
- `out`: output slice of at least `max_lag + 1` elements (values in X squared).

**Result:** `out[k]` holds the value at lag `k`, for `k` from 0 to `max_lag`.

**It fails when:** `data` is empty, not finite or constant. `max_lag` is not below the length. `out` is too short.

**Method:** `c_k = sum (x_t - m)(x_t+k - m) / (n - k)`.

**Example:**

```rust
use ricemath_descriptive_stats::autocorr::autocovariance_unbiased;
let mut out = [0.0_f64; 2];
autocovariance_unbiased(&[1.0_f64, 2.0, 3.0, 4.0], 1, &mut out).unwrap();
assert_eq!(out[0], 1.25);
```

### autocorrelation_biased

**In plain words:** How strongly a series follows its own past, from -1 to 1. Use this for the usual autocorrelation function.

**More detail:** It is the biased autocovariance at lag `k` divided by the one at lag 0 ([autocorrelation](https://en.wikipedia.org/wiki/Autocorrelation)). The value at lag 0 is 1. It has no unit.

**How it fits:** Choose it for the standard plot. Choose [`autocorrelation_unbiased`](#autocorrelation_unbiased) for divisor `n - k`, or [`ljung_box`](#ljung_box) to test many lags at once.

**Inputs:**

- `data`: the series in X; finite, not constant.
- `max_lag`: the largest lag; below the length of `data`.
- `out`: output slice of at least `max_lag + 1` elements (unit-free values).

**Result:** `out[k]` holds the value at lag `k`, for `k` from 0 to `max_lag`.

**It fails when:** `data` is empty, not finite or constant. `max_lag` is not below the length. `out` is too short.

**Method:** `r_k = c_k / c_0` with divisor `n`.

**Example:**

```rust
use ricemath_descriptive_stats::autocorr::autocorrelation_biased;
let mut out = [0.0_f64; 2];
autocorrelation_biased(&[1.0_f64, 2.0, 3.0, 4.0], 1, &mut out).unwrap();
assert_eq!(out, [1.0, 0.25]);
```

### autocorrelation_unbiased

**In plain words:** How strongly a series follows its own past, with divisor `n - k`. Use this when the lag is a large share of the length.

**More detail:** It is the unbiased autocovariance at lag `k` divided by the one at lag 0 ([autocorrelation](https://en.wikipedia.org/wiki/Autocorrelation)). The value at lag 0 is 1, and values can pass 1 at large lags. It has no unit.

**How it fits:** Choose it for small lags on short series. Choose [`autocorrelation_biased`](#autocorrelation_biased) for the usual form.

**Inputs:**

- `data`: the series in X; finite, not constant.
- `max_lag`: the largest lag; below the length of `data`.
- `out`: output slice of at least `max_lag + 1` elements (unit-free values).

**Result:** `out[k]` holds the value at lag `k`, for `k` from 0 to `max_lag`.

**It fails when:** `data` is empty, not finite or constant. `max_lag` is not below the length. `out` is too short.

**Method:** `r_k = c_k / c_0` with divisor `n - k`.

**Example:**

```rust
use ricemath_descriptive_stats::autocorr::autocorrelation_unbiased;
let mut out = [0.0_f64; 2];
autocorrelation_unbiased(&[1.0_f64, 2.0, 3.0, 4.0], 1, &mut out).unwrap();
assert!((out[1] - 1.0 / 3.0).abs() < 1e-15);
```

### ljung_box

**In plain words:** Test whether a series has autocorrelation at any of the first lags. Use this to check that residuals look like noise.

**More detail:** The statistic adds the squared autocorrelations of lags 1 to `max_lag`, each divided by `n - k` and scaled by `n (n + 2)` ([Ljung-Box test](https://en.wikipedia.org/wiki/Ljung%E2%80%93Box_test)). A large value means autocorrelation. Under no autocorrelation it follows a chi-square distribution with `max_lag` degrees of freedom; the p-value is not computed here.

**How it fits:** Use it after [`autocorrelation_biased`](#autocorrelation_biased) shows a pattern, or on the residuals of a fit.

**Inputs:**

- `data`: the series in X; finite, not constant.
- `max_lag`: the number of lags; at least 1 and below the length of `data`.

**Result:** The statistic `Q`; it has no unit.

**It fails when:** `data` is empty, not finite or constant. `max_lag` is 0 or not below the length.

**Method:** `Q = n (n + 2) sum_k r_k^2 / (n - k)` with the biased `r_k`.

**Example:**

```rust
use ricemath_descriptive_stats::autocorr::ljung_box;
let q = ljung_box(&[1.0_f64, 2.0, 3.0, 4.0], 1).unwrap();
assert!((q - 0.5).abs() < 1e-15);
```

## Data with limits

These functions work on values of which some are only limits. Each takes a flag slice `detected`: `true` is a measured value, `false` is a limit. `Censoring::Right` means that each limit is a lower limit (the true value is larger); `Censoring::Left` means that each limit is an upper limit. All of them assume that the limit does not depend on the true value.

### kaplan_meier

**In plain words:** Estimate how the values of a set with limits are spread, when some values are only known to be above or below a limit. Use this for survival times, detection limits and similar data.

**More detail:** The result lists each distinct measured value with the estimated share of the population at or below it and the variance of that share. The product-limit estimate and the variance of Greenwood are used; [Kaplan-Meier estimator](https://en.wikipedia.org/wiki/Kaplan%E2%80%93Meier_estimator) explains them. All functions of this group assume that the limit does not depend on the true value.

**How it fits:** Pass the outputs to [`kaplan_meier_at`](#kaplan_meier_at) or [`kaplan_meier_quantile`](#kaplan_meier_quantile). For the mean use [`kaplan_meier_mean`](#kaplan_meier_mean).

**Inputs:**

- `values`: nonempty finite values; each limit is given by its value (unit U).
- `detected`: `true` for a measured value, `false` for a limit; same length as `values` (unit-free).
- `censoring`: `Right`: each limit is a lower limit; `Left`: each limit is an upper limit (unit-free).
- `order`: work space; at least as long as `values` (unit-free).
- `out_values`: receives the distinct measured values in increasing order; room for each of them (unit U).
- `out_cdf`: receives the estimate of P(X <= y) at each of them, in [0, 1] (unit-free).
- `out_variance`: receives the variance of that estimate (unit-free).

**Result:** A `KaplanMeier`: `steps` (the count of distinct measured values), `below_first` (the estimate of P(X < first value): 0 for `Right`) and its variance. `values` and `detected` stay unchanged.

**It fails when:** A common data rule is broken, `detected` has another length than `values`, `order` or an output is too short, or no value is measured.

**Method:** Take the risk set at each measured value, then the product of 1 - d/n and the sum of d/(n (n - d)). `Left` is the reflection of the `Right` case.

**Example:**

```rust
use ricemath_descriptive_stats::{Censoring, kaplan_meier};

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let values = [1.0_f64, 2.0, 2.0, 3.0, 4.0];
    let detected = [true, true, false, true, false];
    let (mut order, mut ys, mut cdf, mut var) = ([0_usize; 5], [0.0; 5], [0.0; 5], [0.0; 5]);
    let r = kaplan_meier(&values, &detected, Censoring::Right, &mut order, &mut ys, &mut cdf, &mut var)?;
    assert_eq!(r.steps, 3);
    assert!((cdf[1] - 0.4).abs() < 1e-12);
    Ok(())
}
```

### kaplan_meier_at

**In plain words:** Read the estimated share of the population at or below a point from the result of `kaplan_meier`.

**More detail:** The estimate is a step function. Below the first measured value it is the stored `below_first`; elsewhere it is the value of the last step at or before the point. The estimator is the [Kaplan-Meier estimator](https://en.wikipedia.org/wiki/Kaplan%E2%80%93Meier_estimator).

**How it fits:** It reads the outputs of [`kaplan_meier`](#kaplan_meier). The inverse is [`kaplan_meier_quantile`](#kaplan_meier_quantile).

**Inputs:**

- `t`: a finite point (unit U).
- `steps_values`: the increasing measured values from `kaplan_meier`, at least one (unit U).
- `steps_cdf`: the estimates at them; same length (unit-free).
- `below_first`: the estimate below the first value; finite (unit-free).

**Result:** The estimate at `t`, a unit-free number in [0, 1].

**It fails when:** `t` is not finite, a slice is empty or not finite, the two slices differ in length, or `below_first` is not finite.

**Method:** Find the last step at or below `t` by a binary search.

**Example:**

```rust
use ricemath_descriptive_stats::kaplan_meier_at;

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let f = kaplan_meier_at(2.5_f64, &[1.0, 2.0, 3.0], &[0.2, 0.4, 0.7], 0.0)?;
    assert_eq!(f, 0.4);
    Ok(())
}
```

### kaplan_meier_quantile

**In plain words:** Find the smallest measured value below which a chosen share of the population lies, from the result of `kaplan_meier`. Use 0.5 for the median.

**More detail:** The quantile is the smallest step with an estimate of at least `p`. It has no value when `p` is at or below the estimate before the first step, or when the estimate never reaches `p`. See [Quantile](https://en.wikipedia.org/wiki/Quantile) for the idea.

**How it fits:** It reads the outputs of [`kaplan_meier`](#kaplan_meier). The read-out at a point is [`kaplan_meier_at`](#kaplan_meier_at).

**Inputs:**

- `p`: above 0 and below 1 (unit-free).
- `steps_values`: as for `kaplan_meier_at` (unit U).
- `steps_cdf`: as for `kaplan_meier_at` (unit-free).
- `below_first`: as for `kaplan_meier_at` (unit-free).

**Result:** A value of the data in unit U.

**It fails when:** `p` is outside (0, 1), an input is not valid, `p` is at or below `below_first`, or no estimate reaches `p`.

**Method:** Take the first step whose estimate is at least `p`.

**Example:**

```rust
use ricemath_descriptive_stats::kaplan_meier_quantile;

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let median = kaplan_meier_quantile(0.5_f64, &[1.0, 2.0, 3.0], &[0.2, 0.4, 0.7], 0.0)?;
    assert_eq!(median, 3.0);
    Ok(())
}
```

### kaplan_meier_mean

**In plain words:** Estimate the mean of a set of values with limits, with its variance. The mean is a bound when the largest values are limits.

**More detail:** The mean is the area under the estimated survival curve above the first measured value. When the estimate does not reach 0 at the last step, the remaining share is placed at the largest value (for `Left` at the smallest), so the result is a bound and `restricted` is `true`. See the [Kaplan-Meier estimator](https://en.wikipedia.org/wiki/Kaplan%E2%80%93Meier_estimator).

**How it fits:** It uses the same estimate as [`kaplan_meier`](#kaplan_meier). For data without limits it equals [`mean`](#mean).

**Inputs:**

- `values`: as for `kaplan_meier` (unit U).
- `detected`: as for `kaplan_meier` (unit-free).
- `censoring`: as for `kaplan_meier` (unit-free).
- `order`: work space; at least as long as `values` (unit-free).

**Result:** A `KaplanMeierMean`: `mean` in unit U, `variance` in unit U squared and `restricted`.

**It fails when:** A common data rule is broken, `detected` has another length, `order` is too short, no value is measured, or a result is not finite.

**Method:** Sum the survival estimate times the width of each step from the first measured value to the largest value, and the squared tail sums times the Greenwood terms for the variance.

**Example:**

```rust
use ricemath_descriptive_stats::{Censoring, kaplan_meier_mean};

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let r = kaplan_meier_mean(&[1.0_f64, 2.0, 3.0], &[true; 3], Censoring::Right, &mut [0; 3])?;
    assert!((r.mean - 2.0).abs() < 1e-12 && !r.restricted);
    Ok(())
}
```

### kaplan_meier_interval

**In plain words:** Give a confidence interval for the estimated share at one point that always stays between 0 and 1.

**More detail:** The interval is the normal interval of the log of minus the log of the survival estimate, changed back to the share. It is never outside 0 and 1, and it is narrower for a lower level. See the [confidence interval](https://en.wikipedia.org/wiki/Confidence_interval) for the idea.

**How it fits:** It takes one estimate and its variance from [`kaplan_meier`](#kaplan_meier). The estimate itself is read with [`kaplan_meier_at`](#kaplan_meier_at).

**Inputs:**

- `cdf`: one estimate, in [0, 1] (unit-free).
- `variance`: its variance, finite and not negative (unit-free).
- `censoring`: the kind of limits of the data (unit-free).
- `level`: above 0 and below 1; no default (unit-free).

**Result:** A `CensoredInterval` with `low` and `high`, unit-free numbers with 0 < low < cdf < high < 1 when the variance is positive.

**It fails when:** `cdf` is outside [0, 1], `variance` is negative or not finite, `level` is outside (0, 1), or the product estimate is 0 or 1.

**Method:** Compute u = z sqrt(variance) / (P |ln P|) and the ends P^exp(u) and P^exp(-u).

**Example:**

```rust
use ricemath_descriptive_stats::{Censoring, kaplan_meier_interval};

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let i = kaplan_meier_interval(0.4_f64, 0.02, Censoring::Right, 0.95)?;
    assert!(0.0 < i.low && i.low < 0.4 && 0.4 < i.high && i.high < 1.0);
    Ok(())
}
```

### logrank_test

**In plain words:** Check whether two groups with limits differ in how their values are spread. Use this to compare survival times or measurements with detection limits.

**More detail:** The test adds up, at each measured value, the difference between the measured count in the first group and the count expected when both groups are alike. The log-rank weight is 1 and the Gehan weight is the size of the risk set; the variance is the hypergeometric variance for both. See the [log-rank test](https://en.wikipedia.org/wiki/Logrank_test).

**How it fits:** Without limits the Gehan score is related to [`mann_whitney`](#mann_whitney). The groups are described by [`kaplan_meier`](#kaplan_meier).

**Inputs:**

- `x`: nonempty finite first sample (unit U).
- `x_detected`: flags of `x`; same length (unit-free).
- `y`: nonempty finite second sample (unit U).
- `y_detected`: flags of `y`; same length (unit-free).
- `censoring`: the kind of limits of both samples (unit-free).
- `weight`: `Logrank` or `Gehan` (unit-free).
- `alternative`: `TwoSided`, `Less` or `Greater` (unit-free).
- `order`: work space; at least the two lengths together (unit-free).

**Result:** A `LogrankResult`: `score`, `variance`, `statistic` (positive when the first sample has larger values) and `p_value` in [0, 1].

**It fails when:** A common data rule is broken, a flag slice has another length, `order` is too short, no value is measured, or the variance is zero.

**Method:** Sum the weighted differences and the hypergeometric variances over the measured values of the pooled data, then use the normal tail.

**Example:**

```rust
use ricemath_descriptive_stats::{Alternative, CensoredWeight, Censoring, logrank_test};

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let x = [1.0_f64, 2.0, 3.0];
    let y = [4.0_f64, 5.0, 6.0];
    let r = logrank_test(&x, &[true; 3], &y, &[true; 3], Censoring::Right,
        CensoredWeight::Logrank, Alternative::TwoSided, &mut [0; 6])?;
    assert!(r.statistic < 0.0 && r.p_value < 0.1);
    Ok(())
}
```

### generalized_kendall

**In plain words:** Measure how two paired variables move together when some values are limits. Use this when one or both variables have detection limits.

**More detail:** Two values are compared only when their order is certain; a limit is certain only in one direction. The score adds up the products of the two orders over all pairs, and the variance is exact over all ways to pair the values. See [Kendall rank correlation](https://en.wikipedia.org/wiki/Kendall_rank_correlation_coefficient). Without limits the coefficient equals tau-b.

**How it fits:** Without limits it equals [`kendall_tau_b`](#kendall_tau_b). The test form for data without limits is [`pearson_test`](#pearson_test).

**Inputs:**

- `x`: at least three finite values (unit U).
- `x_detected`: flags of `x`; same length (unit-free).
- `x_censoring`: the kind of limits of `x` (unit-free).
- `y`: as many finite values as `x` (unit V).
- `y_detected`: flags of `y` (unit-free).
- `y_censoring`: the kind of limits of `y` (unit-free).
- `alternative`: `TwoSided`, `Less` or `Greater` (unit-free).

**Result:** A `CensoredKendall`: `tau` in [-1, 1], `score`, `variance`, `statistic` and `p_value` in [0, 1].

**It fails when:** A common data rule is broken, the lengths differ, fewer than three pairs are given, no order is known in one variable, or the variance is zero.

**Method:** Sum the products of the pair orders over all ordered pairs, with the exact variance over all pairings and the normal tail. Time N squared, no work memory.

**Example:**

```rust
use ricemath_descriptive_stats::{Alternative, Censoring, generalized_kendall};

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let x = [1.0_f64, 2.0, 3.0, 4.0];
    let y = [1.0_f64, 3.0, 2.0, 4.0];
    let r = generalized_kendall(&x, &[true; 4], Censoring::Right, &y, &[true; 4],
        Censoring::Right, Alternative::TwoSided)?;
    assert!((r.tau - 2.0 / 3.0).abs() < 1e-12);
    Ok(())
}
```

## Tests of equal variances

These tests compare the spread of groups, for example before a pooled t test or an ANOVA. Units: the data are in any unit U; every statistic and p-value has no unit. There is no uncertainty form (`_u`): a variance test has no useful first-order rule. The F test of two variances is a definition, not read from a source.

### f_test_variances

**In plain words:** Compare the spread of two samples with the F test. Use it when you want to know whether two groups have the same variance; it is sensitive to data that are not bell-shaped.

**More detail:** The statistic is the ratio of the two sample variances, read against the F distribution with the sample sizes less one. The test assumes bell-shaped data and reacts strongly when they are not. For background, see the [F-test of equality of variances](https://en.wikipedia.org/wiki/F-test_of_equality_of_variances).

**How it fits:** It needs no work memory. [`levene`](#levene) is the safer choice for data that are not bell-shaped.

**Call:**

```rust
pub fn f_test_variances<T: Float>(x: &[T], y: &[T]) -> Result<FTestResult<T>, Error>
```

**Inputs:**

- `x`: type `&[T]`; unit U; at least 2 finite values.
- `y`: type `&[T]`; unit U; at least 2 finite values, not all equal.

**Result:** `FTestResult` with `statistic` F = s1^2/s2^2 (no unit), `df1`, `df2`, `p_less` (lower tail), `p_greater` (upper tail) and `p_two_sided = min(1, 2 min(p_less, p_greater))`. The test is a definition, not read from a source.

**It fails when:** a sample has fewer than 2 values, a value is not finite, or the variance of `y` is 0.

**Method:** Divide the two sample variances and read both tails of the F distribution with `n1 - 1` and `n2 - 1` degrees of freedom.

**Example:**

```rust
let r = ricemath_descriptive_stats::f_test_variances(&[1.0_f64, 2.0, 4.0, 8.0], &[1.0, 2.0, 3.0, 4.0]).unwrap();
assert!(r.statistic > 1.0);
```

**In other languages:** Go has `FTestVariances` (see the Go page).

### levene

**In plain words:** Check whether several groups have the same spread. Choose the centre of each group: the mean, the median or a trimmed mean.

**More detail:** Each value is replaced by its distance from the centre of its group, and a one-way analysis of variance on these distances gives W. The mean centre is the original test; the median and the trimmed mean resist heavy tails. For background, see [Levene's test](https://en.wikipedia.org/wiki/Levene%27s_test).

**How it fits:** It uses a caller work slice for the distances. [`brown_forsythe`](#brown_forsythe) is the median form and [`bartlett`](#bartlett) is the test for bell-shaped data.

**Call:**

```rust
pub fn levene<T: Float>(groups: &[&[T]], centre: Centre<T>, work: &mut [T]) -> Result<LeveneResult<T>, Error>
```

**Inputs:**

- `groups`: type `&[&[T]]`; unit U; at least 2 groups of at least 2 finite values.
- `centre`: type `Centre<T>`; `Mean`, `Median` or `Trimmed(fraction)` with fraction in [0, 1/2).
- `work`: type `&mut [T]`; at least N elements, N the total number of values.

**Result:** `LeveneResult` with `statistic` W, `df1 = k - 1`, `df2 = N - k` and `p`, the upper tail of F. No unit. Source: NIST/SEMATECH e-Handbook, section 1.3.5.10.

**It fails when:** there are fewer than 2 groups, a group has fewer than 2 values, a value is not finite, `work` is too short, the trim fraction is invalid, or all Z values are equal.

**Method:** Replace each value by its distance from the centre of its group, then run a one-way analysis of variance on these distances and read the upper tail of F.

**Example:**

```rust
use ricemath_descriptive_stats::variance_tests::{Centre, levene};
let (a, b) = ([1.0_f64, 2.0, 3.0, 4.0], [1.0, 5.0, 9.0, 13.0]);
let r = levene(&[&a, &b], Centre::Median, &mut [0.0; 8]).unwrap();
assert_eq!(r.df1, 1.0);
```

**In other languages:** Go has `Levene` (see the Go page).

### brown_forsythe

**In plain words:** Check whether several groups have the same spread, with the median as the centre of each group. It is the Levene test with the median.

**More detail:** This is the Levene test with the median as the centre of each group. It keeps its level well for skewed data. For background, see the [Brown–Forsythe test](https://en.wikipedia.org/wiki/Brown%E2%80%93Forsythe_test).

**How it fits:** It calls [`levene`](#levene) with the median centre.

**Call:**

```rust
pub fn brown_forsythe<T: Float>(groups: &[&[T]], work: &mut [T]) -> Result<LeveneResult<T>, Error>
```

**Inputs:**

- `groups`: type `&[&[T]]`; unit U; at least 2 groups of at least 2 finite values.
- `work`: type `&mut [T]`; at least N elements, N the total number of values.

**Result:** The same `LeveneResult` as `levene` with the median centre. No unit.

**It fails when:** the inputs of `levene` are invalid.

**Method:** Run `levene` with the median as the centre.

**Example:**

```rust
use ricemath_descriptive_stats::variance_tests::brown_forsythe;
let (a, b) = ([1.0_f64, 2.0, 3.0, 4.0], [1.0, 5.0, 9.0, 13.0]);
let r = brown_forsythe(&[&a, &b], &mut [0.0; 8]).unwrap();
assert!(r.statistic > 0.0);
```

**In other languages:** Go has `BrownForsythe` (see the Go page).

### bartlett

**In plain words:** Check whether several groups have the same variance with Bartlett's test. It is sensitive to data that are not bell-shaped.

**More detail:** The statistic compares the pooled log variance with the log variance of each group. It is exact for bell-shaped data and reacts strongly when they are not. For background, see [Bartlett's test](https://en.wikipedia.org/wiki/Bartlett%27s_test).

**How it fits:** [`bartlett_from_summary`](#bartlett_from_summary) gives the same test from sizes and variances. [`levene`](#levene) is the safer choice for data that are not bell-shaped.

**Call:**

```rust
pub fn bartlett<T: Float>(groups: &[&[T]]) -> Result<BartlettResult<T>, Error>
```

**Inputs:**

- `groups`: type `&[&[T]]`; unit U; at least 2 groups of at least 2 finite values, none constant.

**Result:** `BartlettResult` with `statistic` T, `df = k - 1` and `p`, the upper tail of chi-square. No unit. Source: NIST/SEMATECH e-Handbook, section 1.3.5.7.

**It fails when:** there are fewer than 2 groups, a group has fewer than 2 values, a value is not finite, or a group has zero variance.

**Method:** Compare the pooled log variance with the log variances of the groups, divide by the correction term, and read the upper tail of chi-square with `k - 1` degrees of freedom.

**Example:**

```rust
let (a, b) = ([1.0_f64, 2.0, 3.0, 4.0], [1.0, 5.0, 9.0, 13.0]);
let r = ricemath_descriptive_stats::bartlett(&[&a, &b]).unwrap();
assert_eq!(r.df, 1.0);
```

**In other languages:** Go has `Bartlett` (see the Go page).

### bartlett_from_summary

**In plain words:** Run Bartlett's test when you have only the size and the variance of each group.

**More detail:** It gives the same statistic as `bartlett` when only the size and variance of each group are known. The variances must have the divisor n - 1. For background, see [Bartlett's test](https://en.wikipedia.org/wiki/Bartlett%27s_test).

**How it fits:** It is the summary form of [`bartlett`](#bartlett).

**Call:**

```rust
pub fn bartlett_from_summary<T: Float>(n: &[usize], variance: &[T]) -> Result<BartlettResult<T>, Error>
```

**Inputs:**

- `n`: type `&[usize]`; the size of each group, at least 2.
- `variance`: type `&[T]`; unit U squared; the sample variance of each group (divisor n - 1), finite and above 0.

**Result:** The same `BartlettResult` as `bartlett`. No unit.

**It fails when:** there are fewer than 2 groups, `n` and `variance` differ in length, a size is below 2, or a variance is not finite and above 0.

**Method:** The same as `bartlett`, from the sizes and variances.

**Example:**

```rust
let r = ricemath_descriptive_stats::bartlett_from_summary(&[5, 5], &[1.0_f64, 1.0]).unwrap();
assert_eq!(r.p, 1.0);
```

## Choose a quantile rule

**In other languages:** Go has `BartlettFromSummary` (see the Go page).

### from_number

**In plain words:** Choose a quantile rule from its number. Use this when a setting or user input gives the rule as a number.

**More detail:** The function turns a number from 1 to 9 into the named [quantile](https://en.wikipedia.org/wiki/Quantile) rule. Other numbers give no rule. The numbering follows the nine rules of Hyndman and Fan.

**How it fits:** Use it to pick the rule for [`quantile`](#quantile), [`quantile_sorted`](#quantile_sorted) or [`iqr`](#iqr). [`number`](#number) goes the other way.

**Inputs:**

- `n`: unit-free u32 rule number; 1 through 9 select a rule.

**Result:** Some(QuantileType) for 1 through 9; None for all other u32 values.

**It fails when:** It does not return an error; an unknown number gives None.

**Method:** Match the number to its named quantile rule.

### number

**In plain words:** Read the number of a quantile rule. Use this to display or save the choice made by a user.

**More detail:** The function gives the number, 1 to 9, of a named [quantile](https://en.wikipedia.org/wiki/Quantile) rule. Every rule has exactly one number. The numbers follow the nine rules of Hyndman and Fan.

**How it fits:** It reverses [`from_number`](#from_number). Use it to print or store a chosen rule.

**Inputs:**

- `self`: any QuantileType value; no unit.

**Result:** A unit-free u32 number from 1 through 9.

**It fails when:** It cannot fail.

**Method:** Match the named rule to its number.

## Python and Perl forms of the histogram, autocorrelation and regression functions

The Python package `pyrmathstats` and the Perl module `Math::RiceMath::Stats` have the 25 functions below, each with an `_f32` twin. Both call the C library. A result with several values is a frozen dataclass in Python and a hash reference in Perl. A broken input raises `InvalidInputError` in Python and throws `Math::RiceMath::Stats::Error::InvalidInput` in Perl; an undefined result raises `NoValueError` or throws `Math::RiceMath::Stats::Error::NoValue`. The sections for each language show one example with its real output: [Python](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/python/README.md) and [Perl](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/perl.md). The pyo3 module of the Python package does not yet have native forms of these functions; the package then calls the C library for them.

| Function | Arguments | Result | Unit of the result |
|---|---|---|---|
| `autocovariance_biased` | `data, max_lag` | `list[float]` | U squared |
| `autocovariance_unbiased` | `data, max_lag` | `list[float]` | U squared |
| `autocorrelation_biased` | `data, max_lag` | `list[float]` | none |
| `autocorrelation_unbiased` | `data, max_lag` | `list[float]` | none |
| `ljung_box` | `data, max_lag` | `float` | none |
| `bin_width_sturges` | `data` | `float` | U |
| `bin_width_scott` | `data` | `float` | U |
| `bin_width_freedman_diaconis` | `data` | `float` | U |
| `bandwidth_scott` | `data` | `float` | U |
| `bandwidth_silverman` | `data` | `float` | U |
| `kde_gaussian` | `data, bandwidth, at` | `float` | 1 per U |
| `kde_gaussian_cdf` | `data, bandwidth, at` | `float` | none |
| `histogram_counts` | `data, edges` | `HistogramCounts` | none |
| `histogram_density` | `data, edges` | `HistogramDensity` | 1 per U |
| `histogram_equal_counts` | `data, lo, hi, bins` | `HistogramCounts` | none |
| `histogram_equal_density` | `data, lo, hi, bins` | `HistogramDensity` | 1 per U |
| `histogram_weighted` | `data, weights, edges` | `WeightedHistogram` | weight |
| `histogram_weighted_density` | `data, weights, edges` | `list[float]` | 1 per U |
| `linear_fit` | `x, y` | `LineFit` | Y per X |
| `linear_fit_origin` | `x, y` | `OriginFit` | Y per X |
| `linear_fit_weighted` | `x, y, weights` | `LineFit` | Y per X |
| `linear_band` | `x, y, at, level` | `Band` | Y |
| `poly_fit` | `x, y, degree, center` | `PolyFit` | Y |
| `multi_fit` | `design, y` | `PolyFit` | Y |
| `theil_sen` | `x, y, level` | `TheilSen` | Y per X |

## Fortran and COBOL forms of the histogram, autocorrelation and regression functions

The [Fortran page](../../fortran/README.md) and the [COBOL page](../../cobol/README.md) now have the autocorrelation, autocovariance and Ljung-Box functions, the histogram, bin width, bandwidth and kernel functions, and the line, polynomial, multiple and Theil-Sen fits. A result with several values is a record in Fortran: for example `rm_linear_fit(x, y, fit, status)` fills `fit%slope`, `fit%intercept` and the other fields. A call with a bad input does not stop the program. It returns a status: `histogram_counts` with edges that do not rise gives kind `invalid_input`, field `edges`, reason "must increase strictly". Units are as on the function sections above. The Fortran package has a function for each C function except the Rust-only helpers named on its page, and the COBOL page shows how to call the same C functions.

## Float methods

These methods belong to `Float`, which only `f32` and `f64` implement.
They do not return `Result` or check statistical input rules.
They follow floating-point rules, so an invalid mathematical operation can give NaN or infinity.

### from_f64

**In plain words:** Convert a stored f64 number to the chosen number type. Use this when you need f32 input from an f64 value.

**More detail:** The function converts an f64 value to the chosen [floating-point](https://en.wikipedia.org/wiki/Floating-point_arithmetic) type with the built-in cast. For f64 the value stays the same. For f32 it can round or overflow.

**How it fits:** Use it with [`to_f64`](#to_f64), which converts back. Statistics functions such as [`mean`](#mean) use these conversions inside.

**Inputs:**

- `v`: any f64 value in U, including NaN and infinity.

**Result:** The nearest value in U; conversion to f32 can round or overflow.

**It fails when:** It does not return an error; the result can contain the special values described above.

**Method:** Use the built-in numeric conversion.

### to_f64

**In plain words:** Convert a stored number to f64. Use this when another calculation needs that type.

**More detail:** The function widens the value to f64. The conversion is exact for finite inputs, as a [double-precision](https://en.wikipedia.org/wiki/Double-precision_floating-point_format) value holds every f32 value.

**How it fits:** It reverses [`from_f64`](#from_f64) for f64 and loses nothing for f32 input.

**Inputs:**

- `self`: any f32 or f64 value in U.

**Result:** The same value as f64, exactly for finite inputs.

**It fails when:** It does not return an error; the result can contain the special values described above.

**Method:** Use an exact widening conversion.

### abs

**In plain words:** Find the size of a number without its sign. Use this to describe a distance from zero.

**More detail:** The result is the [absolute value](https://en.wikipedia.org/wiki/Absolute_value) of the input. The method clears the sign bit, so negative zero becomes positive zero and NaN stays NaN.

**How it fits:** It helps in distance work such as [`mad`](#mad). Compare [`min`](#min) and [`max`](#max).

**Inputs:**

- `self`: any float in U.

**Result:** The absolute value in U; NaN stays NaN.

**It fails when:** It does not return an error; the result can contain the special values described above.

**Method:** Clear the sign bit.

### min

**In plain words:** Choose the smaller of two numbers. Use this to keep the lower of two limits.

**More detail:** The result is the smaller of two values. The comparison is a plain [less-than test](https://en.wikipedia.org/wiki/Floating-point_arithmetic), so if it is false, including with NaN, the function returns the other value.

**How it fits:** Pair it with [`max`](#max). For a total order that handles NaN, use [`total_cmp`](#total_cmp).

**Inputs:**

- `self`, `other`: any floats in the same unit U.

**Result:** The smaller value in U; it returns other when comparison is false, including NaN comparisons.

**It fails when:** It does not return an error; the result can contain the special values described above.

**Method:** Compare the values and select one.

### max

**In plain words:** Choose the larger of two numbers. Use this to keep the higher of two limits.

**More detail:** The result is the larger of two values. The comparison is a plain [greater-than test](https://en.wikipedia.org/wiki/Floating-point_arithmetic), so if it is false, including with NaN, the function returns the other value.

**How it fits:** Pair it with [`min`](#min). For a total order that handles NaN, use [`total_cmp`](#total_cmp).

**Inputs:**

- `self`, `other`: any floats in the same unit U.

**Result:** The larger value in U; it returns other when comparison is false, including NaN comparisons.

**It fails when:** It does not return an error; the result can contain the special values described above.

**Method:** Compare the values and select one.

### floor

**In plain words:** Round a number down to a whole number. Use this when a fractional count must not be rounded up.

**More detail:** The result is the largest whole number not above the input, the [floor function](https://en.wikipedia.org/wiki/Floor_and_ceiling_functions). Infinity and NaN pass through unchanged.

**How it fits:** It helps with index work, as in [`quantile`](#quantile). Compare [`abs`](#abs) for sign handling.

**Inputs:**

- `self`: any float in U.

**Result:** The largest integer not above the input, in U; infinity and NaN propagate.

**It fails when:** It does not return an error; the result can contain the special values described above.

**Method:** Call the libm floor operation.

### mul_add

**In plain words:** Multiply two numbers and add a third with one rounding. Use this when separate operations would lose useful detail.

**More detail:** The result is a times b plus c with one rounding, the [fused multiply-add](https://en.wikipedia.org/wiki/Multiply%E2%80%93accumulate_operation#Fused_multiply%E2%80%93add) operation. One rounding keeps more accuracy than a separate multiply and add.

**How it fits:** It supports accurate sums such as those in [`mean`](#mean) and [`variance`](#variance).

**Inputs:**

- `self`, `a`: any floats; their units multiply.
- `b`: any float with the unit of self times a.

**Result:** The product plus b, in the product unit; special values follow floating-point rules.

**It fails when:** It does not return an error; the result can contain the special values described above.

**Method:** Call the libm fused multiply-add operation.

### sqrt

**In plain words:** Find the square root of a number. Use this to turn variance into a standard deviation.

**More detail:** The result is the [square root](https://en.wikipedia.org/wiki/Square_root) of the input. A negative input gives NaN.

**How it fits:** Use it to turn [`variance`](#variance) into a standard deviation. See [`exp`](#exp) and [`ln`](#ln) for other basic maths.

**Inputs:**

- `self`: a float in U squared; nonnegative values have a real root.

**Result:** The square root in U; a negative input gives NaN.

**It fails when:** It does not return an error; the result can contain the special values described above.

**Method:** Call the libm square root operation.

### exp

**In plain words:** Raise the natural base e to a chosen power. Use this to undo a natural logarithm.

**More detail:** The result is e raised to the input, the [exponential function](https://en.wikipedia.org/wiki/Exponential_function). It can underflow to zero for very negative input or overflow to infinity for large input.

**How it fits:** It reverses [`ln`](#ln). See [`sqrt`](#sqrt) for roots.

**Inputs:**

- `self`: any unit-free float.

**Result:** A unit-free exponential; it can underflow to zero or overflow to infinity.

**It fails when:** It does not return an error; the result can contain the special values described above.

**Method:** Call the libm exponential operation.

### ln

**In plain words:** Find a natural logarithm. Use this to work with ratios that span a wide range.

**More detail:** The result is the [natural logarithm](https://en.wikipedia.org/wiki/Natural_logarithm) of the input. Zero gives negative infinity and a negative input gives NaN.

**How it fits:** It reverses [`exp`](#exp). [`ln_gamma`](#ln_gamma) is a related function for factorial-like values.

**Inputs:**

- `self`: a unit-free float; positive values have a finite logarithm.

**Result:** A unit-free logarithm; zero gives negative infinity and negative inputs give NaN.

**It fails when:** It does not return an error; the result can contain the special values described above.

**Method:** Call the libm natural logarithm operation.

### ln_gamma

**In plain words:** Find the logarithm of the size of the gamma function. Use this for probability calculations with very large intermediate values.

**More detail:** The result is the logarithm of the absolute value of the [gamma function](https://en.wikipedia.org/wiki/Gamma_function). Working with the logarithm avoids overflow for large inputs. Poles give infinity.

**How it fits:** It helps in exact tests such as [`fisher_exact`](#fisher_exact). See [`ln`](#ln) and [`exp`](#exp).

**Inputs:**

- `self`: any unit-free float; positive inputs avoid gamma poles.

**Result:** The unit-free logarithm of the absolute gamma value; poles give infinity and NaN propagates.

**It fails when:** It does not return an error; the result can contain the special values described above.

**Method:** Call the libm log-gamma operation and discard its sign result.

### erfc

**In plain words:** Find a complementary error-function value. Use this when you calculate probabilities in a normal tail.

**More detail:** The result is the [complementary error function](https://en.wikipedia.org/wiki/Error_function#Complementary_error_function), one minus the error function. It lies from 0 to 2 and keeps accuracy in the tail where one minus a value near one would lose digits.

**How it fits:** It supports normal-approximation p-values such as those of [`mann_whitney`](#mann_whitney) and [`wilcoxon`](#wilcoxon).

**Inputs:**

- `self`: any unit-free float.

**Result:** A unit-free value from 0 to 2 for real inputs; NaN propagates.

**It fails when:** It does not return an error; the result can contain the special values described above.

**Method:** Call the libm complementary error function.

### total_cmp

**In plain words:** Compare any two stored numbers in a fixed order. Use this when a sort must also handle signed zeros and NaN values.

**More detail:** The function orders two values by the [IEEE 754 total order](https://en.wikipedia.org/wiki/IEEE_754#Total-ordering_predicate). Unlike a plain comparison, it gives every value a place, with negative zero before positive zero and NaN values at the ends.

**How it fits:** [`sort_values`](#sort_values) uses this order. For a plain smaller or larger value, see [`min`](#min) and [`max`](#max).

**Inputs:**

- `self`, `other`: references to any floats in the same unit U.

**Result:** Unit-free Less, Equal or Greater; negative zero precedes positive zero and NaN values have ordered positions.

**It fails when:** It does not return an error; the result can contain the special values described above.

**Method:** Use the IEEE 754 total order.

### is_nan

**In plain words:** Check whether a number marks an undefined result. Use this before you accept a value from another calculation.

**More detail:** The function returns true only for [NaN](https://en.wikipedia.org/wiki/NaN), the marker for an undefined number. It does so by checking the class of the stored value.

**How it fits:** Use it with [`is_finite`](#is_finite) to check data before you call a statistics function.

**Inputs:**

- `self`: any float in any unit.

**Result:** A unit-free boolean, true only for NaN.

**It fails when:** It does not return an error; the result can contain the special values described above.

**Method:** Inspect the floating-point value class.

### is_finite

**In plain words:** Check whether a number is finite. Use this to reject infinity and undefined results.

**More detail:** The function returns false for infinity and [NaN](https://en.wikipedia.org/wiki/NaN), and true for every other value. It checks the class of the stored value.

**How it fits:** It is the wider check next to [`is_nan`](#is_nan). Statistics functions use it to apply the common input rules.

**Inputs:**

- `self`: any float in any unit.

**Result:** A unit-free boolean, false for infinity and NaN.

**It fails when:** It does not return an error; the result can contain the special values described above.

**Method:** Inspect the floating-point value class.

## Tests of distribution functions

### kolmogorov_sf

**In plain words:** Find the tail probability of the Kolmogorov limit law.

**More detail:** The result is P(K > x) from a convergent series; it is the p-value of a Kolmogorov-Smirnov statistic scaled by the square root of the sample size. For background, see the [Kolmogorov–Smirnov test](https://en.wikipedia.org/wiki/Kolmogorov%E2%80%93Smirnov_test).

**How it fits:** It feeds [`ks_one_sample`](#ks_one_sample) and [`ks_two_sample`](#ks_two_sample). [`kuiper_sf`](#kuiper_sf) is the circular version.

**Inputs:**

- `x`: a unit-free finite number, 0 or more.

**Result:** A unit-free probability in [0, 1]; accuracy near the type epsilon.

**It fails when:** `x` is negative, NaN or infinite.

**Method:** Sum an alternating series for x of 1 or more and the equal complementary series below 1.

### kuiper_sf

**In plain words:** Find the tail probability of the Kuiper limit law.

**More detail:** The result is P(V > x) for the Kuiper statistic scaled by the square root of the sample size. For background, see the [Kuiper's test](https://en.wikipedia.org/wiki/Kuiper%27s_test).

**How it fits:** It feeds [`kuiper_one_sample`](#kuiper_one_sample) and [`kuiper_two_sample`](#kuiper_two_sample).

**Inputs:**

- `x`: a unit-free finite number, 0 or more.

**Result:** A unit-free probability in [0, 1]; accuracy near the type epsilon.

**It fails when:** `x` is negative, NaN or infinite.

**Method:** Sum two equal series, one for x of 1 or more and one below 1.

### kolmogorov_exact_sf

**In plain words:** Find the exact tail probability of the one-sample Kolmogorov-Smirnov statistic for n values.

**More detail:** The result is P(D_n >= d) from a matrix power. It has a small absolute error, not a small relative error. A model fitted to the same data makes the value too large. For background, see the [Kolmogorov–Smirnov test](https://en.wikipedia.org/wiki/Kolmogorov%E2%80%93Smirnov_test).

**How it fits:** It is the exact method of [`ks_one_sample`](#ks_one_sample).

**Inputs:**

- `n`: the number of values, 1 or more.
- `d`: a unit-free statistic from 0 up; 1 or more gives 0.
- `scratch`: writable work space; 3 (2k - 1)^2 elements with k = floor(n d) + 1, at most `ks_one_sample_work_len(n)`.

**Result:** A unit-free probability in [0, 1].

**It fails when:** `n` is 0, `d` is not finite or is negative, or scratch is too short.

**Method:** Raise a matrix of size 2k - 1 to the power n by repeated squaring with power-of-2 rescaling.

### ks_one_sample_work_len

**In plain words:** Find the scratch length that the exact one-sample Kolmogorov-Smirnov test needs for every statistic.

**More detail:** The result is 3 (2n - 1)^2. A shorter slice works when the actual statistic needs less. For background, see the [Kolmogorov–Smirnov test](https://en.wikipedia.org/wiki/Kolmogorov%E2%80%93Smirnov_test).

**How it fits:** Use it to size the scratch of [`ks_one_sample`](#ks_one_sample).

**Inputs:**

- `n`: the number of values.

**Result:** A count of elements (saturating, no unit).

**It fails when:** It does not fail.

**Method:** Square the size of the largest matrix and multiply by three.

### ks_one_sample

**In plain words:** Test one sample against a fixed model with the Kolmogorov-Smirnov test.

**More detail:** The input holds the model distribution function at each data value. D is the largest gap between the empirical and model functions. Fitting the model to the same data makes the p-values too large. For background, see the [Kolmogorov–Smirnov test](https://en.wikipedia.org/wiki/Kolmogorov%E2%80%93Smirnov_test).

**How it fits:** [`ks_two_sample`](#ks_two_sample) compares two samples; [`kuiper_one_sample`](#kuiper_one_sample) is the circular version.

**Inputs:**

- `cdf_values`: model distribution function values from 0 to 1 (unit-free), any order; sorted in place.
- `method`: `Exact` or `Asymptotic`.
- `scratch`: writable work space, used by `Exact` only; see `ks_one_sample_work_len`.

**Result:** A `TestResult`: unit-free D and a p-value in [0, 1].

**It fails when:** A value is outside 0 to 1 or not finite, the slice is empty, or scratch is too short. The exact p-value has a small absolute error.

**Method:** Find D+ and D-, then use the limit law or the exact matrix power.

### ks_two_sample

**In plain words:** Test whether two independent samples come from the same distribution with the Kolmogorov-Smirnov test.

**More detail:** D is the largest gap between the two empirical distribution functions, taken after all equal values are counted. The statistic is computed in exact whole numbers. For background, see the [Kolmogorov–Smirnov test](https://en.wikipedia.org/wiki/Kolmogorov%E2%80%93Smirnov_test).

**How it fits:** [`mann_whitney`](#mann_whitney) tests a shift of ranks; [`kuiper_two_sample`](#kuiper_two_sample) is the circular version.

**Inputs:**

- `x`, `y`: nonempty finite samples in the same unit.
- `method`: `Exact` or `Asymptotic`.
- `scratch`: m + n elements; `Exact` also n + 1.

**Result:** A `TestResult`: unit-free D and a p-value in [0, 1]. Inputs stay unchanged.

**It fails when:** A data rule is broken or scratch is too short. `Exact` rejects pooled ties and C(m + n, m) above 2^(precision bits - 2).

**Method:** Walk the pooled order and compare counts; the exact method counts the paths that stay inside the band.

### kuiper_one_sample

**In plain words:** Test one sample against a fixed model with the Kuiper test.

**More detail:** V is the sum of the largest gap above and below the model. The test does not change when the data are shifted around a circle. Fitting the model to the same data makes the p-value too large. For background, see the [Kuiper's test](https://en.wikipedia.org/wiki/Kuiper%27s_test).

**How it fits:** [`ks_one_sample`](#ks_one_sample) uses only the largest gap.

**Inputs:**

- `cdf_values`: model distribution function values from 0 to 1 (unit-free); sorted in place.

**Result:** A `TestResult`: unit-free V and a p-value in [0, 1].

**It fails when:** The slice is empty or has a value outside 0 to 1.

**Method:** Find D+ and D-, add them and use the Kuiper limit law.

### kuiper_two_sample

**In plain words:** Test whether two independent samples come from the same distribution with the Kuiper test.

**More detail:** V is the largest gap of one empirical function above the other plus the largest gap of the other above the first. For background, see the [Kuiper's test](https://en.wikipedia.org/wiki/Kuiper%27s_test).

**How it fits:** [`ks_two_sample`](#ks_two_sample) uses only the largest absolute gap.

**Inputs:**

- `x`, `y`: nonempty finite samples in the same unit.
- `scratch`: m + n elements.

**Result:** A `TestResult`: unit-free V and a p-value in [0, 1]. Inputs stay unchanged.

**It fails when:** A data rule is broken or scratch is too short.

**Method:** Walk the pooled order in exact whole numbers and use the Kuiper limit law.

### anderson_darling_sf

**In plain words:** Find the tail probability of the limit law of the Anderson-Darling statistic.

**More detail:** The law is the sum of independent chi-square variables, each divided by j (j + 1). The value is found by inverting its transform on a vertical line with the trapezoidal rule. For background, see the [Anderson–Darling test](https://en.wikipedia.org/wiki/Anderson%E2%80%93Darling_test).

**How it fits:** It feeds [`anderson_darling_one_sample`](#anderson_darling_one_sample) (copies = 1) and [`anderson_darling_k_sample`](#anderson_darling_k_sample).

**Inputs:**

- `x`: a unit-free finite number; 0 or less gives 1, above 700 gives 0.
- `copies`: a whole number from 1 to 1000.

**Result:** A unit-free probability in [0, 1]; the checks in `tests/ecdf_tests.rs` agree with an independent mpmath integral to 1e-8.

**It fails when:** `x` is NaN or infinite, or `copies` is outside 1 to 1000.

**Method:** Integrate Re[exp(-s x) M(s)/s] along s = c + i y with a continuous phase for odd copies.

### anderson_darling_sf_at

**In plain words:** Find the Anderson-Darling tail probability with a chosen contour position.

**More detail:** The same integral as [`anderson_darling_sf`](#anderson_darling_sf) with the line at c; two values of c must agree. For background, see the [Anderson–Darling test](https://en.wikipedia.org/wiki/Anderson%E2%80%93Darling_test).

**How it fits:** Use it to check [`anderson_darling_sf`](#anderson_darling_sf).

**Inputs:**

- `x`: above 0 and at most 700.
- `copies`: from 1 to 1000.
- `c`: above 0 and below 1.

**Result:** A unit-free number near a probability (not clamped).

**It fails when:** An argument is outside its range.

**Method:** Same as `anderson_darling_sf`.

### anderson_darling_one_sample

**In plain words:** Test one sample against a fixed model with the Anderson-Darling test.

**More detail:** The statistic weighs the tails of the distribution more than the Kolmogorov-Smirnov test. Fitting the model to the same data makes the p-value too large. For background, see the [Anderson–Darling test](https://en.wikipedia.org/wiki/Anderson%E2%80%93Darling_test).

**How it fits:** [`ks_one_sample`](#ks_one_sample) is the simpler gap test.

**Inputs:**

- `cdf_values`: model distribution function values above 0 and below 1 (unit-free); sorted in place.

**Result:** A `TestResult`: unit-free A2 and a limit-law p-value in [0, 1].

**It fails when:** The slice is empty or has a value that is not above 0 and below 1.

**Method:** Sum logarithms of the sorted values and use the limit law with copies = 1.

### anderson_darling_k_sample

**In plain words:** Test whether k samples come from the same distribution with the Anderson-Darling test.

**More detail:** The result holds the statistic, its mean and variance without ties, and an approximate p-value that matches the mean and the variance of the limit law. With ties, the mean, the variance and the p-value are approximations. For background, see the [Anderson–Darling test](https://en.wikipedia.org/wiki/Anderson%E2%80%93Darling_test).

**How it fits:** [`anderson_darling_one_sample`](#anderson_darling_one_sample) tests one sample against a model.

**Inputs:**

- `data`: the samples one after the other, finite, in the same unit.
- `sizes`: the length of each sample, k of 2 or more, each 1 or more, adding up to the length of `data`, at least 4.
- `scratch`: 2 N elements.

**Result:** An `AdKSampleResult` with unit-free `statistic`, `mean`, `variance` and `p_value`. Inputs stay unchanged.

**It fails when:** A data rule is broken, `sizes` is wrong or scratch is too short. `NoValue` means all values are equal.

**Method:** Compare each sample count with the pooled count at every distinct value.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
