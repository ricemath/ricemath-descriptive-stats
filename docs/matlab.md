# ricemath.stats, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/vb/README.md)

This library helps programs describe a set of numbers and compare two sets.
It finds a typical value and shows how far values differ from one another.
It can also check whether two measurements tend to rise together.
Engineers, scientists and other people who work with measured numbers can use it.
For example, a workshop can compare delivery times from two suppliers and find a typical wait.
You give the numbers to a function, which is a named operation in your program.
The function gives a result or tells you why it cannot give one.


## Install

Build from this checkout. There is no package-registry release.
The tested host is Linux with Octave 8 or newer. A MEX file is a native extension loaded by MATLAB or Octave.
MATLAB and Octave use the same function calls. They need different host builds of the extension.

### Octave

Run from the repository root with Rust, Python 3, Octave 8 or newer and its `mkoctfile` development tools installed. Build the library and gateway:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-descriptive-stats-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_descriptive_stats_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_descriptive_stats_mex.mex
```

In Octave, still from the repository root:

```octave
addpath(fullfile(pwd, 'matlab/src'), fullfile(pwd, 'matlab/generated'), ...
        fullfile(pwd, 'target/matlab'));
run('matlab/examples/example.m');
addpath('matlab/pkg');
archive = build_pkg(tempname(), which('ricemath_descriptive_stats_mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-descriptive-stats');
```

`build_pkg` returns the absolute path of `ricemath-descriptive-stats-0.1.2.tar.gz`.
Building the archive needs Python 3. Using the installed package does not.
In later Octave sessions, run `pkg load ricemath-descriptive-stats`.
Remove it with `pkg uninstall ricemath-descriptive-stats`.

### MATLAB

Build the same Rust static library first. On a Linux host with a configured MATLAB C compiler, run this at the MATLAB prompt from the
repository root:

```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_descriptive_stats_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_descriptive_stats_mex');
addpath(fullfile(pwd, 'matlab/src'), fullfile(pwd, 'matlab/generated'), ...
        fullfile(pwd, 'target/matlab'));
```

These linker options are for Linux. Other platforms need their own library names and linker options.
The MATLAB build uses the R2018a MEX API and needs a configured C compiler.
MATLAB builds have not been tested here.
The package archive and its installer need Octave. Rebuild the MEX file for each host architecture and Octave ABI.

## Quick start

Run this program after installation. It prints typical values, a percentile,
a correlation and a group comparison. The last call shows an invalid option.
The [complete script](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/matlab/examples/example.m) is also in the checkout.

```matlab
% Typical calls of several modules on small samples; the numbers are for demonstration only.
% Copyright (c) 2026 Kevin J. Rice
x = [2.5 3.1 4.7 5.0 6.2 7.8 9.4];
y = [1.9 3.5 4.1 6.6 6.9 8.8 9.0];
fprintf('mean: %.12g\n', ricemath.stats.mean(x));
fprintf('median: %.12g\n', ricemath.stats.median(x));
fprintf('quantile: %.12g\n', ricemath.stats.quantile(x, 0.9, 6));
fprintf('pearson single: %.12g\n', ricemath.stats.pearson(single(x), single(y)));
r = ricemath.stats.mann_whitney(x, y, 0, 0, 0);
fprintf('mann-whitney: %.12g %.12g\n', r.statistic, r.p_value);
[value, err] = ricemath.stats.quantile(x, 0.5, 9);
fprintf('error: %s (%s), empty=%d\n', err.kind_name, err.field, isempty(value));
```

<!-- expected output of matlab/examples/example.m -->
```text
mean: 5.52857142857
median: 5
quantile: 8.44
pearson single: 0.949458003044
mann-whitney: 23 0.901515151515
error: invalid_input (kind), empty=1
```

This complete program catches an invalid probability:

<!-- checked-example -->
```matlab
try
    ricemath.stats.quantile([12 14 15 19], 2, 6);
catch err
    disp(err.identifier);
end
```

```text
ricemath:stats:invalid_input
```

## Functions

Calls use the prefix `ricemath.stats.`. Data arguments are real numeric vectors (rows or columns); they are copied, so the caller's
vectors never change even where the C function sorts or reorders its buffer. A 2 by 2 table is a numeric matrix of non-negative
integer counts. The gateway supplies work space; you do not pass storage arrays.

Real arguments use `double` precision by default. Any `single` argument selects single precision for the whole call. Option arguments (such as
`alternative` or `p`) may be arrays: they broadcast to a common shape and the result keeps that shape. Options use the numeric codes below:

| Argument | Codes |
|---|---|
| `alternative` | 0 two-sided, 1 less, 2 greater |
| `bias` | 0 biased, 1 corrected |
| test `method` | 0 exact, 1 asymptotic |
| rank `method` | 0 average, 1 min, 2 max, 3 dense, 4 ordinal |
| quantile `kind` | 0 through 8 for Hyndman-Fan types 1 through 9 |
| `continuity` | 0 false, 1 true |
| Wilcoxon `zero` | 0 Wilcox, 1 Pratt, 2 Zsplit |

U is the data unit, such as days. A finite value is neither infinity nor NaN (undefined).
An option array can replace a scalar option. All nonscalar options must have the same size; scalar options repeat to that size.
Inputs stay unchanged. Use fewer than 2^24 values with single or 2^53 with double.

<details>
<summary>Words used in this guide</summary>

- **Sample:** a set of measured or observed values.
- **Unit:** the measure attached to a value, such as seconds or metres.
- **Slice:** a view of a sequence of values stored by your program.
- **Finite:** a number that is neither infinity nor NaN, the marker for an undefined number.
- **Float:** a number stored with limited precision, using Rust's `f32` or `f64` type.
- **Precision:** the amount of detail a stored number can keep.
- **Mean:** the sum of values divided by their count.
- **Median:** the middle sorted value, or the average of the two middle values.
- **Rank:** a value's position when the sample is put in increasing order.
- **Tie:** two or more equal values, including negative and positive zero.
- **Quantile:** a value at a chosen fraction of the sorted sample.
- **Percentile:** a quantile whose fraction is written as a percentage.
- **Quartile:** a quantile at one quarter, one half or three quarters of the sample.
- **Interpolation:** choosing a value between two known values.
- **Weight:** a number that sets how much an observation contributes.
- **Variance:** a measure of spread in the square of the data unit.
- **Standard deviation:** the square root of variance, in the data unit.
- **Bias correction:** an adjustment for estimating a population from a sample.
- **Moment:** a summary based on powers of distances from the mean.
- **Skewness:** a measure of how uneven the two sides of a distribution are.
- **Excess kurtosis:** a measure of tail weight relative to a normal distribution.
- **Distribution:** a description of how values or probabilities are spread.
- **Normal distribution:** the symmetric bell-shaped distribution used by some methods.
- **Outlier:** a value far from most of the other values.
- **Robust:** less sensitive to a few outliers.
- **Location:** a typical value of a sample.
- **Scale:** a measure of how far values spread.
- **Correlation:** a measure of how two measurements vary together.
- **Coefficient:** the number that describes the strength and direction of a relation.
- **Statistic:** a number calculated from observations for a test.
- **Null assumption:** the no-change or no-association assumption used by a test.
- **P-value:** the probability, under the null assumption, of results at least as extreme as those observed.
- **Alternative:** the direction of difference or association that a test checks.
- **Exact test:** a test that counts possible results under the null assumption.
- **Approximation:** a calculation that replaces a more detailed probability model.
- **Continuity correction:** a half-step adjustment when a smooth model represents discrete ranks.
- **Odds:** the chance of an event divided by the chance of its absence.
- **Odds ratio:** the odds in one group divided by the odds in another group.
- **Margin:** a row or column total of a table.
- **Conditional:** calculated with the table margins held fixed.
- **Confidence interval:** bounds made by a method that covers the true value at the stated rate in repeated use.
- **Scratch:** caller-owned space that a function can overwrite while it works.
- **Overflow:** a number or storage size that is too large for its type.
- **Population:** the larger set of values that a sample is used to describe.
- **Student-t distribution:** a symmetric probability model used here to test correlation coefficients.
- **Degrees of freedom:** the independent information count used to choose a test distribution.
- **Gamma function:** an extension of factorials to noninteger inputs.
- **Complementary error function:** a function used to calculate normal tail probabilities.
- **Logarithm:** the power needed to obtain a number from a given base.

</details>

The functions that take groups as one flat array plus an array of group sizes (analysis of variance, Kruskal-Wallis, Levene, Brown-Forsythe and Bartlett) are not in this language, because the MEX gateway cannot pass an integer size array.

`describe_sample` is not exposed: its C call requires a caller-owned `work` buffer, which this gateway does not bind. It gives a record of several results; the single functions that it joins are in this language. Use the moment, quantile and one-sample t-test functions for the individual results.

Not in this language: abs, exp, max, is_finite, to_f64, erfc, ln, mul_add, floor, ln_gamma, from_f64, sqrt, total_cmp, from_number, number, is_nan, min, kaplan_meier, kaplan_meier_at, kaplan_meier_quantile, kaplan_meier_mean, kaplan_meier_interval, logrank_test, generalized_kendall, p_adjust, reject, levene, brown_forsythe, bartlett, bartlett_from_summary, chi_square_independence, expected_counts, chi_square_gof, chi_square_gof_uniform, g_test_gof, g_test_independence, cramers_v, phi_coefficient, mcnemar, anova_one_way, anova_one_way_from_summary, kruskal_wallis

- [`cohen_d`](#cohen_d)
- [`f_test_variances`](#f_test_variances)
- [`hedges_g`](#hedges_g)
- [`t_test_one_sample`](#t_test_one_sample)
- [`t_test_one_sample_from_summary`](#t_test_one_sample_from_summary)
- [`t_test_paired`](#t_test_paired)
- [`t_test_two_sample`](#t_test_two_sample)
- [`t_test_two_sample_from_summary`](#t_test_two_sample_from_summary)
- [`fisher_conditional_odds_ratio`](#fisher_conditional_odds_ratio)
- [`fisher_exact`](#fisher_exact)
- [`fisher_odds_ratio_interval`](#fisher_odds_ratio_interval)
- [`hodges_lehmann`](#hodges_lehmann)
- [`hodges_lehmann_shift`](#hodges_lehmann_shift)
- [`iqr`](#iqr)
- [`kendall_tau_b`](#kendall_tau_b)
- [`kendall_tau_b_merge`](#kendall_tau_b_merge)
- [`kurtosis`](#kurtosis)
- [`mad`](#mad)
- [`mad_normal`](#mad_normal)
- [`mann_whitney`](#mann_whitney)
- [`mean`](#mean)
- [`median`](#median)
- [`pearson`](#pearson)
- [`pearson_test`](#pearson_test)
- [`qn`](#qn)
- [`quantile`](#quantile)
- [`quantile_sorted`](#quantile_sorted)
- [`rank`](#rank)
- [`ratio_of_means`](#ratio_of_means)
- [`ratio_of_means_from_summary`](#ratio_of_means_from_summary)
- [`ratio_of_means_paired`](#ratio_of_means_paired)
- [`skewness`](#skewness)
- [`sn`](#sn)
- [`sort_values`](#sort_values)
- [`spearman`](#spearman)
- [`spearman_test`](#spearman_test)
- [`trimmed_mean`](#trimmed_mean)
- [`variance`](#variance)
- [`weighted_mean`](#weighted_mean)
- [`weighted_median`](#weighted_median)
- [`weighted_quantile`](#weighted_quantile)
- [`weighted_quantile_sorted`](#weighted_quantile_sorted)
- [`weighted_variance`](#weighted_variance)
- [`weighted_variance_frequency`](#weighted_variance_frequency)
- [`weighted_variance_reliability`](#weighted_variance_reliability)
- [`wilcoxon`](#wilcoxon)
- [`winsorized_mean`](#winsorized_mean)
- [`anova_one_way`](#anova_one_way)
- [`anova_one_way_from_summary`](#anova_one_way_from_summary)
- [`bartlett`](#bartlett)
- [`bartlett_from_summary`](#bartlett_from_summary)
- [`brown_forsythe`](#brown_forsythe)
- [`chi_square_gof`](#chi_square_gof)
- [`chi_square_gof_uniform`](#chi_square_gof_uniform)
- [`chi_square_independence`](#chi_square_independence)
- [`cramers_v`](#cramers_v)
- [`describe_sample`](#describe_sample)
- [`expected_counts`](#expected_counts)
- [`g_test_gof`](#g_test_gof)
- [`g_test_independence`](#g_test_independence)
- [`kruskal_wallis`](#kruskal_wallis)
- [`levene`](#levene)
- [`mcnemar`](#mcnemar)
- [`p_adjust`](#p_adjust)
- [`phi_coefficient`](#phi_coefficient)
- [`reject`](#reject)
- [`version`](#version)

### anova_one_way

**In plain words:** Check whether three or more groups share the same average. Use this after a two-group comparison when you have more groups.

**Call:** `ricemath.stats.anova_one_way(values, sizes)`

**Inputs:** `values` holds the groups end to end. `sizes` holds their lengths, whose sum must equal the number of values.

**Result:** A struct with fields `ss_between`, `ss_within`, `ss_total`, `df_between`, `df_within`, `ms_between`, `ms_within`, `f`, `p_value`, `eta_squared`, `omega_squared`. Real results use single precision when an input is single.

**Errors:** Invalid counts, shapes or options throw `ricemath:stats:invalid_input`.
Request `[value, err]` to inspect C errors; gateway shape errors always throw.

**Example:** `r = ricemath.stats.anova_one_way([1 2 3 4 5 6], [3 3]);`

**Method:** Calls `rm_stats_anova_one_way` through the C gateway, which allocates its work buffers.

### anova_one_way_from_summary

**In plain words:** Check whether three or more groups share the same average when you only have each group's count, average and spread. Use this when the raw measurements are not at hand.

**Call:** `ricemath.stats.anova_one_way_from_summary(n, mean, sd)`

**Inputs:** The count vector `n` and each summary vector must have the same length, one entry per group.

**Result:** A struct with fields `ss_between`, `ss_within`, `ss_total`, `df_between`, `df_within`, `ms_between`, `ms_within`, `f`, `p_value`, `eta_squared`, `omega_squared`. Real results use single precision when an input is single.

**Errors:** Invalid counts, shapes or options throw `ricemath:stats:invalid_input`.
Request `[value, err]` to inspect C errors; gateway shape errors always throw.

**Example:** `r = ricemath.stats.anova_one_way_from_summary([3 3], [2 5], [1 1]);`

**Method:** Calls `rm_stats_anova_one_way_from_summary` through the C gateway, which allocates its work buffers.

### bartlett

**In plain words:** Check whether several groups have the same variance with Bartlett's test. It is sensitive to data that are not bell-shaped.

**Call:** `ricemath.stats.bartlett(values, sizes)`

**Inputs:** `values` holds the groups end to end. `sizes` holds their lengths, whose sum must equal the number of values.

**Result:** A struct with fields `statistic`, `df`, `p`. Real results use single precision when an input is single.

**Errors:** Invalid counts, shapes or options throw `ricemath:stats:invalid_input`.
Request `[value, err]` to inspect C errors; gateway shape errors always throw.

**Example:** `r = ricemath.stats.bartlett([1 2 3 4 6 8], [3 3]);`

**Method:** Calls `rm_stats_bartlett` through the C gateway, which allocates its work buffers.

### bartlett_from_summary

**In plain words:** Run Bartlett's test when you have only the size and the variance of each group.

**Call:** `ricemath.stats.bartlett_from_summary(n, variance)`

**Inputs:** The count vector `n` and each summary vector must have the same length, one entry per group.

**Result:** A struct with fields `statistic`, `df`, `p`. Real results use single precision when an input is single.

**Errors:** Invalid counts, shapes or options throw `ricemath:stats:invalid_input`.
Request `[value, err]` to inspect C errors; gateway shape errors always throw.

**Example:** `r = ricemath.stats.bartlett_from_summary([3 3], [1 4]);`

**Method:** Calls `rm_stats_bartlett_from_summary` through the C gateway, which allocates its work buffers.

### brown_forsythe

**In plain words:** Check whether several groups have the same spread, with the median as the centre of each group. It is the Levene test with the median.

**Call:** `ricemath.stats.brown_forsythe(values, sizes)`

**Inputs:** `values` holds the groups end to end. `sizes` holds their lengths, whose sum must equal the number of values.

**Result:** A struct with fields `statistic`, `df1`, `df2`, `p`. Real results use single precision when an input is single.

**Errors:** Invalid counts, shapes or options throw `ricemath:stats:invalid_input`.
Request `[value, err]` to inspect C errors; gateway shape errors always throw.

**Example:** `r = ricemath.stats.brown_forsythe([1 2 3 4 6 8], [3 3]);`

**Method:** Calls `rm_stats_brown_forsythe` through the C gateway, which allocates its work buffers.

### chi_square_gof

**In plain words:** Check whether counts in classes match the counts that you expected. Use this to test a model for the shares of the classes.

**Call:** `ricemath.stats.chi_square_gof(observed, expected, estimated_parameters)`

**Inputs:** Inputs are real vectors and scalar options; vectors are copied and scalar options broadcast.

**Result:** A struct with fields `statistic`, `df`, `p_value`, `min_expected`. Real results use single precision when an input is single.

**Errors:** Invalid counts, shapes or options throw `ricemath:stats:invalid_input`.
Request `[value, err]` to inspect C errors; gateway shape errors always throw.

**Example:** `r = ricemath.stats.chi_square_gof(uint64([12 7 9]), [10 9 9], 0);`

**Method:** Calls `rm_stats_chi_square_gof` through the C gateway, which allocates its work buffers.

### chi_square_gof_uniform

**In plain words:** Check whether counts in classes are spread evenly. Use this to test for equal shares, for example the faces of a die.

**Call:** `ricemath.stats.chi_square_gof_uniform(observed)`

**Inputs:** Inputs are real vectors and scalar options; vectors are copied and scalar options broadcast.

**Result:** A struct with fields `statistic`, `df`, `p_value`, `min_expected`. Real results use single precision when an input is single.

**Errors:** Invalid counts, shapes or options throw `ricemath:stats:invalid_input`.
Request `[value, err]` to inspect C errors; gateway shape errors always throw.

**Example:** `r = ricemath.stats.chi_square_gof_uniform(uint64([12 7 9]));`

**Method:** Calls `rm_stats_chi_square_gof_uniform` through the C gateway, which allocates its work buffers.

### chi_square_independence

**In plain words:** Check whether the rows and the columns of a table of counts are independent. Use this to compare how a count splits across groups.

**Call:** `ricemath.stats.chi_square_independence(counts, rows, cols, yates)`

**Inputs:** `counts` is a vector in row order. Use `uint64` for exact large counts; floating counts must be non-negative integers at most 2^53.

**Result:** A struct with fields `statistic`, `df`, `p_value`, `min_expected`. Real results use single precision when an input is single.

**Errors:** Invalid counts, shapes or options throw `ricemath:stats:invalid_input`.
Request `[value, err]` to inspect C errors; gateway shape errors always throw.

**Example:** `r = ricemath.stats.chi_square_independence(uint64([10 20 30 40]), 2, 2, 0);`

**Method:** Calls `rm_stats_chi_square_independence` through the C gateway, which allocates its work buffers.

### cramers_v

**In plain words:** Measure how strongly the rows and the columns of a table of counts are associated. Use this to compare association across tables of different sizes.

**Call:** `ricemath.stats.cramers_v(counts, rows, cols)`

**Inputs:** `counts` is a vector in row order. Use `uint64` for exact large counts; floating counts must be non-negative integers at most 2^53.

**Result:** A scalar association coefficient. Real results use single precision when an input is single.

**Errors:** Invalid counts, shapes or options throw `ricemath:stats:invalid_input`.
Request `[value, err]` to inspect C errors; gateway shape errors always throw.

**Example:** `r = ricemath.stats.cramers_v(uint64([10 20 30 40]), 2, 2);`

**Method:** Calls `rm_stats_cramers_v` through the C gateway, which allocates its work buffers.

### describe_sample

**In plain words:** Describe one sample in one record: count, mean, spread, interval of the mean, quartiles and shape.

**Call:** `ricemath.stats.describe_sample(data, confidence)`

**Inputs:** Inputs are real vectors and scalar options; vectors are copied and scalar options broadcast.

**Result:** A struct with fields `count`, `mean`, `variance`, `std_dev`, `std_error`, `mean_low`, `mean_high`, `smallest`, `q1`, `median`, `q3`, `largest`, `iqr`, `skewness`, `has_skewness`, `kurtosis`, `has_kurtosis`. Real results use single precision when an input is single.

**Errors:** Invalid counts, shapes or options throw `ricemath:stats:invalid_input`.
Request `[value, err]` to inspect C errors; gateway shape errors always throw.

**Example:** `r = ricemath.stats.describe_sample([1 2 3 4 5 6], 0.95);`

**Method:** Calls `rm_stats_describe_sample` through the C gateway, which allocates its work buffers.

### expected_counts

**In plain words:** Compute the counts that a table would hold if its rows and columns were independent. Use this to see which cells differ most from independence.

**Call:** `ricemath.stats.expected_counts(counts, rows, cols)`

**Inputs:** `counts` is a vector in row order. Use `uint64` for exact large counts; floating counts must be non-negative integers at most 2^53.

**Result:** A column vector in input order. Real results use single precision when an input is single.

**Errors:** Invalid counts, shapes or options throw `ricemath:stats:invalid_input`.
Request `[value, err]` to inspect C errors; gateway shape errors always throw.

**Example:** `r = ricemath.stats.expected_counts(uint64([10 20 30 40]), 2, 2);`

**Method:** Calls `rm_stats_expected_counts` through the C gateway, which allocates its work buffers.

### g_test_gof

**In plain words:** Check whether counts in classes match the counts that you expected, with the likelihood-ratio form. Use this when you prefer G to chi-square.

**Call:** `ricemath.stats.g_test_gof(observed, expected, estimated_parameters)`

**Inputs:** Inputs are real vectors and scalar options; vectors are copied and scalar options broadcast.

**Result:** A struct with fields `statistic`, `df`, `p_value`, `min_expected`. Real results use single precision when an input is single.

**Errors:** Invalid counts, shapes or options throw `ricemath:stats:invalid_input`.
Request `[value, err]` to inspect C errors; gateway shape errors always throw.

**Example:** `r = ricemath.stats.g_test_gof(uint64([12 7 9]), [10 9 9], 0);`

**Method:** Calls `rm_stats_g_test_gof` through the C gateway, which allocates its work buffers.

### g_test_independence

**In plain words:** Check whether the rows and the columns of a table of counts are independent, with the likelihood-ratio form. Use this when you prefer G to chi-square.

**Call:** `ricemath.stats.g_test_independence(counts, rows, cols)`

**Inputs:** `counts` is a vector in row order. Use `uint64` for exact large counts; floating counts must be non-negative integers at most 2^53.

**Result:** A struct with fields `statistic`, `df`, `p_value`, `min_expected`. Real results use single precision when an input is single.

**Errors:** Invalid counts, shapes or options throw `ricemath:stats:invalid_input`.
Request `[value, err]` to inspect C errors; gateway shape errors always throw.

**Example:** `r = ricemath.stats.g_test_independence(uint64([10 20 30 40]), 2, 2);`

**Method:** Calls `rm_stats_g_test_independence` through the C gateway, which allocates its work buffers.

### kruskal_wallis

**In plain words:** Check whether three or more groups tend to have larger or smaller values than each other, using ranks. Use this when the groups are not bell-shaped or the data are ordered.

**Call:** `ricemath.stats.kruskal_wallis(values, sizes)`

**Inputs:** `values` holds the groups end to end. `sizes` holds their lengths, whose sum must equal the number of values.

**Result:** A struct with fields `h`, `df`, `p_value`, `tie_correction`. Real results use single precision when an input is single.

**Errors:** Invalid counts, shapes or options throw `ricemath:stats:invalid_input`.
Request `[value, err]` to inspect C errors; gateway shape errors always throw.

**Example:** `r = ricemath.stats.kruskal_wallis([1 2 3 4 5 6], [3 3]);`

**Method:** Calls `rm_stats_kruskal_wallis` through the C gateway, which allocates its work buffers.

### levene

**In plain words:** Check whether several groups have the same spread. Choose the centre of each group: the mean, the median or a trimmed mean.

**Call:** `ricemath.stats.levene(values, sizes, centre, trim)`

**Inputs:** `values` holds the groups end to end. `sizes` holds their lengths, whose sum must equal the number of values.

**Result:** A struct with fields `statistic`, `df1`, `df2`, `p`. Real results use single precision when an input is single.

**Errors:** Invalid counts, shapes or options throw `ricemath:stats:invalid_input`.
Request `[value, err]` to inspect C errors; gateway shape errors always throw.

**Example:** `r = ricemath.stats.levene([1 2 3 4 6 8], [3 3], 0, 0);`

**Method:** Calls `rm_stats_levene` through the C gateway, which allocates its work buffers.

### mcnemar

**In plain words:** Check whether paired yes/no results changed in one direction more than in the other. Use this for before-and-after data on the same subjects.

**Call:** `ricemath.stats.mcnemar(counts, exact)`

**Inputs:** `counts` is a vector in row order. Use `uint64` for exact large counts; floating counts must be non-negative integers at most 2^53. The two entries are `[b c]`; `exact` is 0 or 1.

**Result:** A struct with fields `statistic`, `p_value`. Real results use single precision when an input is single.

**Errors:** Invalid counts, shapes or options throw `ricemath:stats:invalid_input`.
Request `[value, err]` to inspect C errors; gateway shape errors always throw.

**Example:** `r = ricemath.stats.mcnemar(uint64([7 3]), 1);`

**Method:** Calls `rm_stats_mcnemar` through the C gateway, which allocates its work buffers.

### p_adjust

**In plain words:** Correct many p-values at once, so that false findings stay under control. Use Bonferroni, Sidak, Holm or Holm-Sidak to control the chance of any false finding; use Benjamini-Hochberg or Benjamini-Yekutieli to control the share of false findings.

**Call:** `ricemath.stats.p_adjust(p, method)`

**Inputs:** `p` is a nonempty vector of probabilities in [0, 1]. Method codes 0 to 6 mean Bonferroni, Sidak, Holm, Holm-Sidak, Hochberg, Benjamini-Hochberg, and Benjamini-Yekutieli.

**Result:** A column vector in input order. Real results use single precision when an input is single.

**Errors:** Invalid counts, shapes or options throw `ricemath:stats:invalid_input`.
Request `[value, err]` to inspect C errors; gateway shape errors always throw.

**Example:** `r = ricemath.stats.p_adjust([0.01 0.04 0.03], 2);`

**Method:** Calls `rm_stats_p_adjust` through the C gateway, which allocates its work buffers.

### phi_coefficient

**In plain words:** Measure the association of two yes/no variables, with a sign. Use this for a two-by-two table of counts.

**Call:** `ricemath.stats.phi_coefficient(counts)`

**Inputs:** `counts` is a vector in row order. Use `uint64` for exact large counts; floating counts must be non-negative integers at most 2^53. The four entries are `[a b c d]`.

**Result:** A scalar association coefficient. Real results use single precision when an input is single.

**Errors:** Invalid counts, shapes or options throw `ricemath:stats:invalid_input`.
Request `[value, err]` to inspect C errors; gateway shape errors always throw.

**Example:** `r = ricemath.stats.phi_coefficient(uint64([10 20 30 40]));`

**Method:** Calls `rm_stats_phi_coefficient` through the C gateway, which allocates its work buffers.

### reject

**In plain words:** Decide which tests stay significant after the correction, at a level you choose. It uses the same methods as `p_adjust`, applied to the p-values directly, and returns how many tests are rejected.

**Call:** `ricemath.stats.reject(p, alpha, method)`

**Inputs:** `p` is a nonempty vector of probabilities in [0, 1]. Method codes 0 to 6 mean Bonferroni, Sidak, Holm, Holm-Sidak, Hochberg, Benjamini-Hochberg, and Benjamini-Yekutieli. `alpha` is strictly between 0 and 1.

**Result:** A struct with the column vector `flags` (0 or 1) and the rejection `count`. Real results use single precision when an input is single.

**Errors:** Invalid counts, shapes or options throw `ricemath:stats:invalid_input`.
Request `[value, err]` to inspect C errors; gateway shape errors always throw.

**Example:** `r = ricemath.stats.reject([0.01 0.04 0.03], 0.05, 5);`

**Method:** Calls `rm_stats_reject` through the C gateway, which allocates its work buffers.

### t_test_one_sample

**In plain words:** Check whether the average of one group of measurements differs from a value that you expected. Use this to compare a batch against a target, and read the interval for the size of the gap.

**Call:** `ricemath.stats.t_test_one_sample(x, mu0, confidence)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real numeric vector | data units | Sample values | At least 2 finite values. |
| `mu0` | real numeric scalar | data units | Mean under the null hypothesis | Finite. |
| `confidence` | real numeric scalar | none | Confidence level of the interval | Fraction in (0, 1). |

**Result:** A struct with the `statistic`, `df`, `p_two_sided`, `p_less`, `p_greater`, `estimate`, `standard_error`, `ci_low` and `ci_high` fields. Each numeric field or value is double, or single if any input is single.

**Errors:** `ricemath:stats:invalid_input`: correct the input limits above. Use `try/catch`, or request `[value, err]` for a C error. Gateway shape errors always throw.

**Example:**

<!-- checked-example -->
```matlab
r = ricemath.stats.t_test_one_sample([5.1 4.9 5.6 5.8 6.1 5.4], 5, 0.95);
disp(mat2str([r.statistic r.df r.p_two_sided], 12));
```

```text
[2.662904879 5 0.0447276552712]
```

**Method:** Student t statistic of the sample mean against `mu0`; the three p-values are all in the result.

### t_test_two_sample

**In plain words:** Check whether the averages of two independent groups differ. Use this to compare two batches, and read the interval for the size of the difference.

**Call:** `ricemath.stats.t_test_two_sample(x, y, variances, confidence)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real numeric vector | data units | First sample | At least 2 finite values. |
| `y` | real numeric vector | data units | Second sample | At least 2 finite values. |
| `variances` | integer code | none | Variance model | 0 pooled, 1 Welch. |
| `confidence` | real numeric scalar | none | Confidence level of the interval | Fraction in (0, 1). |

**Result:** A struct with the `statistic`, `df`, `p_two_sided`, `p_less`, `p_greater`, `estimate`, `standard_error`, `ci_low` and `ci_high` fields. Each numeric field or value is double, or single if any input is single.

**Errors:** `ricemath:stats:invalid_input`: correct the input limits above. Use `try/catch`, or request `[value, err]` for a C error. Gateway shape errors always throw.

**Example:**

<!-- checked-example -->
```matlab
r = ricemath.stats.t_test_two_sample([5.1 4.9 5.6 5.8 6.1], [4.2 4.8 5.0 4.4 4.9], 1, 0.95);
disp(mat2str([r.statistic r.df r.p_two_sided], 12));
```

```text
[3.11753239991 7.12756088656 0.016516379209]
```

**Method:** Pooled or Welch t statistic for the difference of the means.

### t_test_paired

**In plain words:** Check whether paired measurements changed on average, for example before and after a treatment on the same samples. Use this when each value of one list belongs to the same item as the value of the other list.

**Call:** `ricemath.stats.t_test_paired(x, y, confidence)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real numeric vector | data units | First value of each pair | At least 2 finite values. |
| `y` | real numeric vector | data units | Second value of each pair | At least 2 finite values. |
| `confidence` | real numeric scalar | none | Confidence level of the interval | Fraction in (0, 1). |

**Result:** A struct with the `statistic`, `df`, `p_two_sided`, `p_less`, `p_greater`, `estimate`, `standard_error`, `ci_low` and `ci_high` fields. The estimate is the mean of x minus y. Each numeric field or value is double, or single if any input is single.

**Errors:** `ricemath:stats:invalid_input`: correct the input limits above. Use `try/catch`, or request `[value, err]` for a C error. Gateway shape errors always throw.

**Example:**

<!-- checked-example -->
```matlab
r = ricemath.stats.t_test_paired([5.1 4.9 5.6 5.8 6.1], [4.2 4.8 5.0 4.4 4.9], 0.95);
disp(mat2str([r.statistic r.df r.p_two_sided], 12));
```

```text
[3.66257404965 4 0.0215314261281]
```

**Method:** One-sample t test of the pair differences.

### t_test_one_sample_from_summary

**In plain words:** Run the one-sample t test when you only have the mean, the standard deviation and the count, as a paper often gives them.

**Call:** `ricemath.stats.t_test_one_sample_from_summary(mean, sd, n, mu0, confidence)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mean` | real numeric scalar | data units | Sample mean | Finite. |
| `sd` | real numeric scalar | data units | Sample standard deviation | Positive. |
| `n` | integer scalar | none | Sample count | At least 2. |
| `mu0` | real numeric scalar | data units | Mean under the null hypothesis | Finite. |
| `confidence` | real numeric scalar | none | Confidence level of the interval | Fraction in (0, 1). |

**Result:** A struct with the `statistic`, `df`, `p_two_sided`, `p_less`, `p_greater`, `estimate`, `standard_error`, `ci_low` and `ci_high` fields. Each numeric field or value is double, or single if any input is single.

**Errors:** `ricemath:stats:invalid_input`: correct the input limits above. Use `try/catch`, or request `[value, err]` for a C error. Gateway shape errors always throw.

**Example:**

<!-- checked-example -->
```matlab
r = ricemath.stats.t_test_one_sample_from_summary(5.15, 0.4, 16, 5, 0.95);
disp(mat2str([r.statistic r.df r.p_two_sided], 12));
```

```text
[1.5 15 0.154366660382]
```

**Method:** The t statistic is (mean - mu0) / (sd / sqrt(n)).

### t_test_two_sample_from_summary

**In plain words:** Run the two-sample t test when you only have the mean, the standard deviation and the count of each group, as a paper often gives them.

**Call:** `ricemath.stats.t_test_two_sample_from_summary(mean1, sd1, n1, mean2, sd2, n2, variances, confidence)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mean1`, `mean2` | real numeric scalars | data units | Sample means | Finite. |
| `sd1`, `sd2` | real numeric scalars | data units | Sample standard deviations | Positive. |
| `n1`, `n2` | integer scalars | none | Sample counts | At least 2. |
| `variances` | integer code | none | Variance model | 0 pooled, 1 Welch. |
| `confidence` | real numeric scalar | none | Confidence level of the interval | Fraction in (0, 1). |

**Result:** A struct with the `statistic`, `df`, `p_two_sided`, `p_less`, `p_greater`, `estimate`, `standard_error`, `ci_low` and `ci_high` fields. Each numeric field or value is double, or single if any input is single.

**Errors:** `ricemath:stats:invalid_input`: correct the input limits above. Use `try/catch`, or request `[value, err]` for a C error. Gateway shape errors always throw.

**Example:**

<!-- checked-example -->
```matlab
r = ricemath.stats.t_test_two_sample_from_summary(5.5, 0.5, 10, 4.9, 0.6, 12, 1, 0.95);
disp(mat2str([r.statistic r.df r.p_two_sided], 12));
```

```text
[2.55840859627 19.9983305509 0.0187355173939]
```

**Method:** Pooled or Welch t statistic for the difference of the means.

### cohen_d

**In plain words:** Measure how big the difference between two groups is, in units of their spread. Use this next to a p-value, which does not say how large an effect is.

**Call:** `ricemath.stats.cohen_d(x, y)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real numeric vector | data units | First sample | At least 2 finite values. |
| `y` | real numeric vector | data units | Second sample | At least 2 finite values. |

**Result:** A number: the unit-free effect size. Each numeric field or value is double, or single if any input is single.

**Errors:** `ricemath:stats:invalid_input`: correct the input limits above. Use `try/catch`, or request `[value, err]` for a C error. Gateway shape errors always throw.

**Example:**

<!-- checked-example -->
```matlab
r = ricemath.stats.cohen_d([5.1 4.9 5.6 5.8 6.1], [4.2 4.8 5.0 4.4 4.9]);
disp(mat2str(r, 12));
```

```text
1.97170061261
```

**Method:** Difference of the means divided by the pooled standard deviation.

### hedges_g

**In plain words:** Measure the size of the difference between two groups in units of their spread, with a small-sample correction. Use this instead of Cohen's d when the groups are small.

**Call:** `ricemath.stats.hedges_g(x, y)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real numeric vector | data units | First sample | At least 2 finite values. |
| `y` | real numeric vector | data units | Second sample | At least 2 finite values. |

**Result:** A number: the unit-free effect size. Each numeric field or value is double, or single if any input is single.

**Errors:** `ricemath:stats:invalid_input`: correct the input limits above. Use `try/catch`, or request `[value, err]` for a C error. Gateway shape errors always throw.

**Example:**

<!-- checked-example -->
```matlab
r = ricemath.stats.hedges_g([5.1 4.9 5.6 5.8 6.1], [4.2 4.8 5.0 4.4 4.9]);
disp(mat2str(r, 12));
```

```text
1.78089087591
```

**Method:** Cohen d times the small-sample correction factor.

### f_test_variances

**In plain words:** Compare the spread of two samples with the F test. Use it when you want to know whether two groups have the same variance; it is sensitive to data that are not bell-shaped.

**Call:** `ricemath.stats.f_test_variances(x, y)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real numeric vector | data units | First sample | At least 2 finite values. |
| `y` | real numeric vector | data units | Second sample | At least 2 finite values. |

**Result:** A struct with the `statistic`, `df1`, `df2`, `p_less`, `p_greater` and `p_two_sided` fields. Each numeric field or value is double, or single if any input is single.

**Errors:** `ricemath:stats:invalid_input`: correct the input limits above. Use `try/catch`, or request `[value, err]` for a C error. Gateway shape errors always throw.

**Example:**

<!-- checked-example -->
```matlab
r = ricemath.stats.f_test_variances([5.1 4.9 5.6 5.8 6.1], [4.2 4.8 5.0 4.4 4.9]);
disp(mat2str([r.statistic r.df1 r.df2], 12));
```

```text
[2.07627118644 4 4]
```

**Method:** Ratio of the sample variances against the F distribution.

### ratio_of_means

**In plain words:** Ratio of two sample means with Fieller confidence limits. A limit that does not exist is NaN and the field `kind` says why.

**Call:** `ricemath.stats.ratio_of_means(x, y, variances, confidence)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real numeric vector | unit of x | Sample values | Finite numbers. |
| `y` | real numeric vector | unit of y | Sample values | Finite numbers. |
| `variances` | integer | none | 0 pooled, 1 Welch | 0 or 1. |
| `confidence` | real scalar | none | Confidence level | Between 0 and 1. |

**Result:** A struct with ratio, df, t_quantile, lower, upper, up_to, from and kind. A call with two outputs returns the error detail instead of throwing.

**Errors:** `ricemath:stats:invalid_input`: an input is empty, has a different length, or is outside the limits above. Use `try/catch`, or request `[value, err]`.

**Example:**

```matlab
r = ricemath.stats.ratio_of_means([1 2 3 4], [2 3 4 5], 0, 0.95);
```

**Method:** Computed by the ricemath C library function `rm_stats_ratio_of_means`; the MATLAB name is `ratio_of_means`.

### ratio_of_means_from_summary

**In plain words:** Ratio of two sample means with Fieller confidence limits. A limit that does not exist is NaN and the field `kind` says why.

**Call:** `ricemath.stats.ratio_of_means_from_summary(mean1, sd1, n1, mean2, sd2, n2, variances, confidence)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mean1` | real scalar | unit of data | Sample mean | Finite. |
| `sd1` | real scalar | unit of data | Sample standard deviation | Finite, not negative. |
| `n1` | integer | count | Sample size | At least 2. |
| `mean2` | real scalar | unit of data | Sample mean | Finite. |
| `sd2` | real scalar | unit of data | Sample standard deviation | Finite, not negative. |
| `n2` | integer | count | Sample size | At least 2. |
| `variances` | integer | none | 0 pooled, 1 Welch | 0 or 1. |
| `confidence` | real scalar | none | Confidence level | Between 0 and 1. |

**Result:** A struct with ratio, df, t_quantile, lower, upper, up_to, from and kind. A call with two outputs returns the error detail instead of throwing.

**Errors:** `ricemath:stats:invalid_input`: an input is empty, has a different length, or is outside the limits above. Use `try/catch`, or request `[value, err]`.

**Example:**

```matlab
r = ricemath.stats.ratio_of_means_from_summary(12.5, 0.7, 5, 6.0, 0.3, 5, 1, 0.95);
```

**Method:** Computed by the ricemath C library function `rm_stats_ratio_of_means_from_summary`; the MATLAB name is `ratio_of_means_from_summary`.

### ratio_of_means_paired

**In plain words:** Ratio of two sample means with Fieller confidence limits. A limit that does not exist is NaN and the field `kind` says why.

**Call:** `ricemath.stats.ratio_of_means_paired(x, y, confidence)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real numeric vector | unit of x | Sample values | Finite numbers. |
| `y` | real numeric vector | unit of y | Sample values | Finite numbers. |
| `confidence` | real scalar | none | Confidence level | Between 0 and 1. |

**Result:** A struct with ratio, df, t_quantile, lower, upper, up_to, from and kind. A call with two outputs returns the error detail instead of throwing.

**Errors:** `ricemath:stats:invalid_input`: an input is empty, has a different length, or is outside the limits above. Use `try/catch`, or request `[value, err]`.

**Example:**

```matlab
r = ricemath.stats.ratio_of_means_paired([1 2 3 4], [2 3 4 6], 0.95);
```

**Method:** Computed by the ricemath C library function `rm_stats_ratio_of_means_paired`; the MATLAB name is `ratio_of_means_paired`.

### linear_fit

**In plain words:** Fit a straight line of y on x. Use it in the plain form first; add `single` to compute in single precision.

**Call:** `ricemath.stats.linear_fit(x, y)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real numeric vector | unit of x | Predictor values | Finite numbers. |
| `y` | real numeric vector | unit of y | Response values, same length as x | Finite numbers. |

**Result:** A struct with slope, intercept, slope_se, intercept_se, covariance, r_squared, residual_sd, t_slope, p_slope and df. A call with two outputs returns the error detail instead of throwing.

**Errors:** `ricemath:stats:invalid_input`: an input is empty, has a different length, or is outside the limits above. Use `try/catch`, or request `[value, err]`.

**Example:**

```matlab
x = [1 2 3 4 5];
y = [2.1 3.9 6.2 7.8 10.1];
r = ricemath.stats.linear_fit(x, y);
disp(r.slope);
```

**Method:** Computed by the ricemath C library function `rm_stats_linear_fit`; the MATLAB name is `linear_fit`.

### linear_fit_weighted

**In plain words:** Fit a straight line of y on x with a weight for each point. Use it in the plain form first; add `single` to compute in single precision.

**Call:** `ricemath.stats.linear_fit_weighted(x, y, weights)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real numeric vector | unit of x | Predictor values | Finite numbers. |
| `y` | real numeric vector | unit of y | Response values | Finite numbers. |
| `weights` | real numeric vector | none | Weights, not negative, same length as x | Finite numbers. |

**Result:** A struct with the same fields as linear_fit. A call with two outputs returns the error detail instead of throwing.

**Errors:** `ricemath:stats:invalid_input`: an input is empty, has a different length, or is outside the limits above. Use `try/catch`, or request `[value, err]`.

**Example:**

```matlab
r = ricemath.stats.linear_fit_weighted([1 2 3 4 5], [2.1 3.9 6.2 7.8 10.1], [1 1 2 2 1]);
disp(r.slope);
```

**Method:** Computed by the ricemath C library function `rm_stats_linear_fit_weighted`; the MATLAB name is `linear_fit_weighted`.

### linear_fit_origin

**In plain words:** Fit a straight line through the origin. Use it in the plain form first; add `single` to compute in single precision.

**Call:** `ricemath.stats.linear_fit_origin(x, y)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real numeric vector | unit of x | Predictor values | Finite numbers. |
| `y` | real numeric vector | unit of y | Response values | Finite numbers. |

**Result:** A struct with slope, slope_se, r_squared, residual_sd, t_slope, p_slope and df. A call with two outputs returns the error detail instead of throwing.

**Errors:** `ricemath:stats:invalid_input`: an input is empty, has a different length, or is outside the limits above. Use `try/catch`, or request `[value, err]`.

**Example:**

```matlab
r = ricemath.stats.linear_fit_origin([1 2 3 4 5], [2.1 3.9 6.2 7.8 10.1]);
disp(r.slope);
```

**Method:** Computed by the ricemath C library function `rm_stats_linear_fit_origin`; the MATLAB name is `linear_fit_origin`.

### linear_band

**In plain words:** Give the fitted value at one x with confidence and prediction limits. Use it in the plain form first; add `single` to compute in single precision.

**Call:** `ricemath.stats.linear_band(x, y, at, level)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real numeric vector | unit of x | Predictor values | Finite numbers. |
| `y` | real numeric vector | unit of y | Response values | Finite numbers. |
| `at` | real numeric scalar | unit of x | Point to evaluate | Finite numbers. |
| `level` | real numeric scalar | none | Coverage level between 0 and 1 | Finite numbers. |

**Result:** A struct with estimate, conf_lower, conf_upper, pred_lower and pred_upper, in the unit of y. A call with two outputs returns the error detail instead of throwing.

**Errors:** `ricemath:stats:invalid_input`: an input is empty, has a different length, or is outside the limits above. Use `try/catch`, or request `[value, err]`.

**Example:**

```matlab
b = ricemath.stats.linear_band([1 2 3 4 5], [2.1 3.9 6.2 7.8 10.1], 3.5, 0.95);
disp(b.estimate);
```

**Method:** Computed by the ricemath C library function `rm_stats_linear_band`; the MATLAB name is `linear_band`.

### bin_width_sturges

**In plain words:** Give the Sturges histogram bin width. Use it in the plain form first; add `single` to compute in single precision.

**Call:** `ricemath.stats.bin_width_sturges(data)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | real numeric vector | unit of data | Observed values | Finite numbers. |

**Result:** One number, in the unit of the data. A call with two outputs returns the error detail instead of throwing.

**Errors:** `ricemath:stats:invalid_input`: an input is empty, has a different length, or is outside the limits above. Use `try/catch`, or request `[value, err]`.

**Example:**

```matlab
w = ricemath.stats.bin_width_sturges([1 2 2 3 3 3 4 4 5 9]);
```

**Method:** Computed by the ricemath C library function `rm_stats_bin_width_sturges`; the MATLAB name is `bin_width_sturges`.

### bin_width_scott

**In plain words:** Give the Scott histogram bin width. Use it in the plain form first; add `single` to compute in single precision.

**Call:** `ricemath.stats.bin_width_scott(data)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | real numeric vector | unit of data | Observed values | Finite numbers. |

**Result:** One number, in the unit of the data. A call with two outputs returns the error detail instead of throwing.

**Errors:** `ricemath:stats:invalid_input`: an input is empty, has a different length, or is outside the limits above. Use `try/catch`, or request `[value, err]`.

**Example:**

```matlab
w = ricemath.stats.bin_width_scott([1 2 2 3 3 3 4 4 5 9]);
```

**Method:** Computed by the ricemath C library function `rm_stats_bin_width_scott`; the MATLAB name is `bin_width_scott`.

### bin_width_freedman_diaconis

**In plain words:** Give the Freedman-Diaconis histogram bin width. Use it in the plain form first; add `single` to compute in single precision.

**Call:** `ricemath.stats.bin_width_freedman_diaconis(data)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | real numeric vector | unit of data | Observed values | Finite numbers. |

**Result:** One number, in the unit of the data. A call with two outputs returns the error detail instead of throwing.

**Errors:** `ricemath:stats:invalid_input`: an input is empty, has a different length, or is outside the limits above. Use `try/catch`, or request `[value, err]`.

**Example:**

```matlab
w = ricemath.stats.bin_width_freedman_diaconis([1 2 2 3 3 3 4 4 5 9]);
```

**Method:** Computed by the ricemath C library function `rm_stats_bin_width_freedman_diaconis`; the MATLAB name is `bin_width_freedman_diaconis`.

### bandwidth_scott

**In plain words:** Give the Scott kernel bandwidth. Use it in the plain form first; add `single` to compute in single precision.

**Call:** `ricemath.stats.bandwidth_scott(data)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | real numeric vector | unit of data | Observed values | Finite numbers. |

**Result:** One number, in the unit of the data. A call with two outputs returns the error detail instead of throwing.

**Errors:** `ricemath:stats:invalid_input`: an input is empty, has a different length, or is outside the limits above. Use `try/catch`, or request `[value, err]`.

**Example:**

```matlab
h = ricemath.stats.bandwidth_scott([1 2 2 3 3 3 4 4 5 9]);
```

**Method:** Computed by the ricemath C library function `rm_stats_bandwidth_scott`; the MATLAB name is `bandwidth_scott`.

### bandwidth_silverman

**In plain words:** Give the Silverman kernel bandwidth. Use it in the plain form first; add `single` to compute in single precision.

**Call:** `ricemath.stats.bandwidth_silverman(data)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | real numeric vector | unit of data | Observed values | Finite numbers. |

**Result:** One number, in the unit of the data. A call with two outputs returns the error detail instead of throwing.

**Errors:** `ricemath:stats:invalid_input`: an input is empty, has a different length, or is outside the limits above. Use `try/catch`, or request `[value, err]`.

**Example:**

```matlab
h = ricemath.stats.bandwidth_silverman([1 2 2 3 3 3 4 4 5 9]);
```

**Method:** Computed by the ricemath C library function `rm_stats_bandwidth_silverman`; the MATLAB name is `bandwidth_silverman`.

### kde_gaussian

**In plain words:** Give the Gaussian kernel density at one point. Use it in the plain form first; add `single` to compute in single precision.

**Call:** `ricemath.stats.kde_gaussian(data, bandwidth, at)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | real numeric vector | unit of data | Observed values | Finite numbers. |
| `bandwidth` | real numeric scalar | unit of data | Kernel width, above zero | Finite numbers. |
| `at` | real numeric scalar | unit of data | Point to evaluate | Finite numbers. |

**Result:** One number, in 1 per unit of the data. A call with two outputs returns the error detail instead of throwing.

**Errors:** `ricemath:stats:invalid_input`: an input is empty, has a different length, or is outside the limits above. Use `try/catch`, or request `[value, err]`.

**Example:**

```matlab
f = ricemath.stats.kde_gaussian([1 2 2 3 3 3 4 4 5 9], 1.0, 3);
```

**Method:** Computed by the ricemath C library function `rm_stats_kde_gaussian`; the MATLAB name is `kde_gaussian`.

### kde_gaussian_cdf

**In plain words:** Give the Gaussian kernel cumulative distribution at one point. Use it in the plain form first; add `single` to compute in single precision.

**Call:** `ricemath.stats.kde_gaussian_cdf(data, bandwidth, at)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | real numeric vector | unit of data | Observed values | Finite numbers. |
| `bandwidth` | real numeric scalar | unit of data | Kernel width, above zero | Finite numbers. |
| `at` | real numeric scalar | unit of data | Point to evaluate | Finite numbers. |

**Result:** One number between 0 and 1, without unit. A call with two outputs returns the error detail instead of throwing.

**Errors:** `ricemath:stats:invalid_input`: an input is empty, has a different length, or is outside the limits above. Use `try/catch`, or request `[value, err]`.

**Example:**

```matlab
p = ricemath.stats.kde_gaussian_cdf([1 2 2 3 3 3 4 4 5 9], 1.0, 3);
```

**Method:** Computed by the ricemath C library function `rm_stats_kde_gaussian_cdf`; the MATLAB name is `kde_gaussian_cdf`.

### ljung_box

**In plain words:** Give the Ljung-Box statistic for lags 1 to max_lag. Use it in the plain form first; add `single` to compute in single precision.

**Call:** `ricemath.stats.ljung_box(data, max_lag)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | real numeric vector | unit of data | Time-ordered values | Finite numbers. |
| `max_lag` | real numeric scalar | none | Largest lag, a whole number | Finite numbers. |

**Result:** One number, without unit. A call with two outputs returns the error detail instead of throwing.

**Errors:** `ricemath:stats:invalid_input`: an input is empty, has a different length, or is outside the limits above. Use `try/catch`, or request `[value, err]`.

**Example:**

```matlab
q = ricemath.stats.ljung_box([1 3 2 4 3 5 4 6 5 7], 2);
```

**Method:** Computed by the ricemath C library function `rm_stats_ljung_box`; the MATLAB name is `ljung_box`.

### fisher_conditional_odds_ratio

**In plain words:** Estimate how much the odds differ between two groups while keeping the table totals fixed. Use this when you need the estimate that matches a conditional table analysis.

**Call:** `ricemath.stats.fisher_conditional_odds_ratio(table)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `table` | real numeric 2-by-2 matrix | none | Event and no-event counts for two groups | 2 by 2 nonnegative integer counts; total below 2^53. |

**Result:** A unit-free odds ratio; endpoint tables give zero or infinity, and a zero margin gives NaN. Each numeric field or value is double, or single if any input is single. Scalar options give a 1-by-1 value in each field; option arrays give that same shape.

**Errors:** `ricemath:stats:invalid_input`: correct the input limits above. The table total overflows or exceeds its permitted range. Use `try/catch`, or request `[value, err]` for a C error. Gateway shape errors always throw.

**Example:** Rows are two treatment groups. Columns count recovery and no recovery.

<!-- checked-example -->
```matlab
disp(mat2str(ricemath.stats.fisher_conditional_odds_ratio([8 2; 3 7]), 12));
```

```text
8.1538354145
```

**Method:** Search log odds until the conditional expected count equals the observed count.

### fisher_exact

**In plain words:** Check whether two categories are associated in a table of counts. Use this to compare event rates in two groups, including small groups.

**Call:** `ricemath.stats.fisher_exact(table, alternative)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `table` | real numeric 2-by-2 matrix | none | Event and no-event counts for two groups | 2 by 2 nonnegative integer counts; total below 2^53. |
| `alternative` | real numeric scalar or matching option array | none | Direction to test | Unitless code: 0 two-sided, 1 less, 2 greater. |

**Result:** A struct with `statistic` and `p_value` fields. unit-free sample odds ratio and p-value in [0, 1]. A zero margin gives p = 1; the ratio is infinity when only its denominator is zero and NaN when both products are zero. Each numeric field or value is double, or single if any input is single. Scalar options give a 1-by-1 value in each field; option arrays give that same shape.

**Errors:** `ricemath:stats:invalid_input`: correct the input limits above. The table total overflows or exceeds its permitted range. Use `try/catch`, or request `[value, err]` for a C error. Gateway shape errors always throw.

**Example:** Rows are two treatment groups. Columns count recovery and no recovery.

<!-- checked-example -->
```matlab
r = ricemath.stats.fisher_exact([8 2; 3 7], 0);
disp(mat2str([r.statistic r.p_value], 12));
```

```text
[9.33333333333 0.0697785186949]
```

**Method:** Sum fixed-margin table probabilities in the requested tail; the two-sided test includes probabilities at most the observed probability times (1 + 1e-7).

### fisher_odds_ratio_interval

**In plain words:** Find bounds for the odds ratio between two groups. Use these bounds to show uncertainty in a table-based comparison.

**Call:** `ricemath.stats.fisher_odds_ratio_interval(table, confidence, alternative)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `table` | real numeric 2-by-2 matrix | none | Event and no-event counts for two groups | 2 by 2 nonnegative integer counts; total below 2^53. |
| `confidence` | real numeric scalar or matching option array | none | Requested coverage rate | Unitless confidence, finite and strictly between zero and one. |
| `alternative` | real numeric scalar or matching option array | none | Direction to test | Unitless code: 0 two-sided, 1 less, 2 greater. |

**Result:** A struct with `lower` and `upper` fields. Lower and upper unit-free bounds; Less starts at zero, Greater ends at infinity, and a zero margin gives (0, infinity). Each numeric field or value is double, or single if any input is single. Scalar options give a 1-by-1 value in each field; option arrays give that same shape.

**Errors:** `ricemath:stats:invalid_input`: correct the input limits above. The table total overflows or exceeds its permitted range. Confidence is invalid. Use `try/catch`, or request `[value, err]` for a C error. Gateway shape errors always throw.

**Example:** Rows are two treatment groups. Columns count recovery and no recovery.

<!-- checked-example -->
```matlab
r = ricemath.stats.fisher_odds_ratio_interval([8 2; 3 7], 0.95, 0);
disp(mat2str([r.lower r.upper], 12));
```

```text
[0.882115186937 127.009025324]
```

**Method:** Invert inclusive fixed-margin probability tails by searching log odds.

### hodges_lehmann

**In plain words:** Find a typical value from the centres of pairs of observations. Use this as an alternative to the mean when extremes are a concern.

**Call:** `ricemath.stats.hodges_lehmann(data)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | real double or single, row or column vector | U | Measurements or paired differences | Nonempty finite values in the data unit. Fewer than 2^24 values for single or 2^53 for double. |

**Result:** The median of all pair midpoints in U, including each value paired with itself; data stay unchanged. Each numeric field or value is double, or single if any input is single. Scalar options give a 1-by-1 value in each field; option arrays give that same shape.

**Errors:** `ricemath:stats:invalid_input`: correct the input limits above. The sample contains a nonfinite value or has an invalid count. The pair count overflows or reaches the count limit above, or internal work space cannot fit in memory. `ricemath:stats:no_value`: rescale large values or supply data with the required spread and a positive denominator. Use `try/catch`, or request `[value, err]` for a C error. Gateway shape errors always throw.

**Example:** Delivery times are in days.

<!-- checked-example -->
```matlab
disp(mat2str(ricemath.stats.hodges_lehmann([12 14 15 19]), 12));
```

```text
14.75
```

**Method:** Build all pair midpoints in scratch and take their median.

### hodges_lehmann_shift

**In plain words:** Estimate how far one group lies above another. Use this to describe a difference in typical values with less influence from extremes.

**Call:** `ricemath.stats.hodges_lehmann_shift(x, y)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real double or single, row or column vector | U | First sample | Nonempty finite values in the data unit. Fewer than 2^24 values for single or 2^53 for double. |
| `y` | real double or single, row or column vector | U | Second sample | Nonempty finite values in the data unit. Fewer than 2^24 values for single or 2^53 for double. |

**Result:** The median difference x minus y in U; a positive value places x above y. Inputs stay unchanged. Each numeric field or value is double, or single if any input is single. Scalar options give a 1-by-1 value in each field; option arrays give that same shape.

**Errors:** `ricemath:stats:invalid_input`: correct the input limits above. The sample contains a nonfinite value or has an invalid count. The calculated result is not finite. The difference count overflows or reaches the count limit above, a difference is nonfinite, or internal work space cannot fit in memory. `ricemath:stats:no_value`: rescale large values or supply data with the required spread and a positive denominator. Use `try/catch`, or request `[value, err]` for a C error. Gateway shape errors always throw.

**Example:** Delivery times are in days.

<!-- checked-example -->
```matlab
disp(mat2str(ricemath.stats.hodges_lehmann_shift([12 14 15 19], [10 13 16 18]), 12));
```

```text
1
```

**Method:** Form all cross-sample differences and take their median.

### iqr

**In plain words:** Measure the width of the middle half of your measurements. Use this to describe spread when extreme values are a concern.

**Call:** `ricemath.stats.iqr(data, kind)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | real double or single, row or column vector | U | Measurements or paired differences | Nonempty finite values in the data unit. Fewer than 2^24 values for single or 2^53 for double. |
| `kind` | real numeric scalar or matching option array | none | Quantile rule | Unitless code 0 to 8: inverted_cdf, averaged_inverted_cdf, closest_observation, interpolated_inverted_cdf, hazen, weibull, linear, median_unbiased, normal_unbiased (types 1 to 9). |

**Result:** The interquartile range in U. Each numeric field or value is double, or single if any input is single. Scalar options give a 1-by-1 value in each field; option arrays give that same shape.

**Errors:** `ricemath:stats:invalid_input`: correct the input limits above. The sample contains a nonfinite value or has an invalid count. The calculated result is not finite. `ricemath:stats:no_value`: rescale large values or supply data with the required spread and a positive denominator. Use `try/catch`, or request `[value, err]` for a C error. Gateway shape errors always throw.

**Example:** Delivery times are in days.

<!-- checked-example -->
```matlab
disp(mat2str(ricemath.stats.iqr([12 14 15 19], 6), 12));
```

```text
2.5
```

**Method:** Subtract the lower quartile from the upper quartile using the chosen rule.

### kendall_tau_b

**In plain words:** Measure whether pairs agree about the ordering of two measurements. Use this when ties must be included in a rank comparison.

**Call:** `ricemath.stats.kendall_tau_b(x, y)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real double or single, row or column vector | U | First sample | Sample values in the data unit; at least two finite values. Fewer than 2^24 values for single or 2^53 for double. |
| `y` | real double or single, row or column vector | U | Second sample | Sample values in the data unit; finite, same length as x. Fewer than 2^24 values for single or 2^53 for double. |

**Result:** A unit-free coefficient in [-1, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged. Each numeric field or value is double, or single if any input is single. Scalar options give a 1-by-1 value in each field; option arrays give that same shape.

**Errors:** `ricemath:stats:invalid_input`: correct the input limits above. The sample contains a nonfinite value or has an invalid count. Lengths differ, an input is constant, or the result is nonfinite. The pair count n * (n - 1) / 2 is not below the count limit above. `ricemath:stats:no_value`: rescale large values or supply data with the required spread and a positive denominator. Use `try/catch`, or request `[value, err]` for a C error. Gateway shape errors always throw.

**Example:** Delivery times are in days.

<!-- checked-example -->
```matlab
disp(mat2str(ricemath.stats.kendall_tau_b([12 14 15 19], [10 13 16 18]), 12));
```

```text
1
```

**Method:** Compare every pair and adjust agreement counts for ties.

### kendall_tau_b_merge

**In plain words:** Measure agreement in the ordering of two measurements for a larger sample. Use this when comparing every pair would take too long.

**Call:** `ricemath.stats.kendall_tau_b_merge(x, y)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real double or single, row or column vector | U | First sample | Sample values in the data unit; at least two finite values. Fewer than 2^24 values for single or 2^53 for double. |
| `y` | real double or single, row or column vector | U | Second sample | Sample values in the data unit; finite, same length as x. Fewer than 2^24 values for single or 2^53 for double. |

**Result:** A unit-free coefficient in [-1, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged. Each numeric field or value is double, or single if any input is single. Scalar options give a 1-by-1 value in each field; option arrays give that same shape.

**Errors:** `ricemath:stats:invalid_input`: correct the input limits above. The sample contains a nonfinite value or has an invalid count. Lengths differ, an input is constant, or the result is nonfinite. The pair count n * (n - 1) / 2 is not below the count limit above. Internal work space cannot fit in memory. `ricemath:stats:no_value`: rescale large values or supply data with the required spread and a positive denominator. Use `try/catch`, or request `[value, err]` for a C error. Gateway shape errors always throw.

**Example:** Delivery times are in days.

<!-- checked-example -->
```matlab
disp(mat2str(ricemath.stats.kendall_tau_b_merge([12 14 15 19], [10 13 16 18]), 12));
```

```text
1
```

**Method:** Sort paired values and count reversed pairs with merge sorting.

### kurtosis

**In plain words:** Measure how strongly the tails of your measurements differ from a bell-shaped distribution. Use this to describe the influence of unusually distant values.

**Call:** `ricemath.stats.kurtosis(data, bias)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | real double or single, row or column vector | U | Measurements or paired differences | Finite values in the data unit; at least one value, corrected four. Fewer than 2^24 values for single or 2^53 for double. |
| `bias` | real numeric scalar or matching option array | none | Population adjustment choice | Unitless code: 0 biased, 1 corrected. |

**Result:** Unit-free excess kurtosis; a normal distribution has reference value zero. Inputs stay unchanged. Each numeric field or value is double, or single if any input is single. Scalar options give a 1-by-1 value in each field; option arrays give that same shape.

**Errors:** `ricemath:stats:invalid_input`: correct the input limits above. The sample contains a nonfinite value or has an invalid count. The calculated result is not finite. Zero spread prevents this result. `ricemath:stats:no_value`: rescale large values or supply data with the required spread and a positive denominator. Use `try/catch`, or request `[value, err]` for a C error. Gateway shape errors always throw.

**Example:** Delivery times are in days.

<!-- checked-example -->
```matlab
disp(mat2str(ricemath.stats.kurtosis([12 14 15 19], 1), 12));
```

```text
1.5
```

**Method:** Use scaled fourth and second moments, with the selected bias adjustment.

### mad

**In plain words:** Measure a typical distance from the middle of your observations. Use this for spread when a few extreme values could dominate variance.

**Call:** `ricemath.stats.mad(data)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | real double or single, row or column vector | U | Measurements or paired differences | Nonempty finite values in the data unit. Fewer than 2^24 values for single or 2^53 for double. |

**Result:** A nonnegative spread in U. Each numeric field or value is double, or single if any input is single. Scalar options give a 1-by-1 value in each field; option arrays give that same shape.

**Errors:** `ricemath:stats:invalid_input`: correct the input limits above. The sample contains a nonfinite value or has an invalid count. The calculated result is not finite. The scratch size overflows or internal work space cannot fit in memory. `ricemath:stats:no_value`: rescale large values or supply data with the required spread and a positive denominator. Use `try/catch`, or request `[value, err]` for a C error. Gateway shape errors always throw.

**Example:** Delivery times are in days.

<!-- checked-example -->
```matlab
disp(mat2str(ricemath.stats.mad([12 14 15 19]), 12));
```

```text
1.5
```

**Method:** Take the median of absolute distances from the sample median.

### mad_normal

**In plain words:** Measure spread with less influence from extremes, on the standard-deviation scale of bell-shaped data. Use this when you want to compare that spread with a standard deviation.

**Call:** `ricemath.stats.mad_normal(data)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | real double or single, row or column vector | U | Measurements or paired differences | Nonempty finite values in the data unit. Fewer than 2^24 values for single or 2^53 for double. |

**Result:** A nonnegative spread in U. Each numeric field or value is double, or single if any input is single. Scalar options give a 1-by-1 value in each field; option arrays give that same shape.

**Errors:** `ricemath:stats:invalid_input`: correct the input limits above. The sample contains a nonfinite value or has an invalid count. The calculated result is not finite. The scratch size overflows or internal work space cannot fit in memory. `ricemath:stats:no_value`: rescale large values or supply data with the required spread and a positive denominator. Use `try/catch`, or request `[value, err]` for a C error. Gateway shape errors always throw.

**Example:** Delivery times are in days.

<!-- checked-example -->
```matlab
disp(mat2str(ricemath.stats.mad_normal([12 14 15 19]), 12));
```

```text
2.22390332776
```

**Method:** Multiply the median absolute deviation by MAD_NORMAL.

### mann_whitney

**In plain words:** Check whether values in one independent group tend to be larger than values in another. Use this to compare two groups without assuming a bell-shaped distribution.

**Call:** `ricemath.stats.mann_whitney(x, y, alternative, method, continuity)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real double or single, row or column vector | U | First sample | Sample values in the data unit; nonempty and finite. Fewer than 2^24 values for single or 2^53 for double. |
| `y` | real double or single, row or column vector | U | Second sample | Sample values in the data unit; nonempty and finite. Fewer than 2^24 values for single or 2^53 for double. |
| `alternative` | real numeric scalar or matching option array | none | Direction to test | Unitless code: 0 two-sided, 1 less, 2 greater. |
| `method` | real numeric scalar or matching option array | none | Rank or test rule | Unitless code: 0 exact (no pooled ties, C(m+n,m) <= 2^51), 1 asymptotic. |
| `continuity` | real numeric scalar or matching option array | none | Half-step adjustment for an approximation | Unitless flag: 0 false, 1 true; ignored for exact probabilities. |

**Result:** A struct with `statistic` and `p_value` fields. unit-free U statistic of the first sample and a p-value in [0, 1]. Inputs stay unchanged. Each numeric field or value is double, or single if any input is single. Scalar options give a 1-by-1 value in each field; option arrays give that same shape.

**Errors:** `ricemath:stats:invalid_input`: correct the input limits above. The sample contains a nonfinite value or has an invalid count. The pooled count is not exact, storage sizes overflow, or internal work space cannot fit in memory. Exact rejects pooled ties and a combination count C(m + n, m) above 2^(precision bits - 2), with 24 bits for single and 53 for double. The approximation fails if rank variance is zero. `ricemath:stats:no_value`: rescale large values or supply data with the required spread and a positive denominator. Use `try/catch`, or request `[value, err]` for a C error. Gateway shape errors always throw.

**Example:** Delivery times are in days.

<!-- checked-example -->
```matlab
r = ricemath.stats.mann_whitney([12 14 15 19], [10 13 16 18], 0, 0, 0);
disp(mat2str([r.statistic r.p_value], 12));
```

```text
[9 0.885714285714]
```

**Method:** Sum pooled ranks of x, then use exact outcome counts or a tie-adjusted normal approximation.

### mean

**In plain words:** Find the average measurement. Use this to describe the overall level when all observations should count equally.

**Call:** `ricemath.stats.mean(data)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | real double or single, row or column vector | U | Measurements or paired differences | Finite values in the data unit; nonempty. Fewer than 2^24 values for single or 2^53 for double. |

**Result:** The arithmetic mean in U; data stay unchanged. Each numeric field or value is double, or single if any input is single. Scalar options give a 1-by-1 value in each field; option arrays give that same shape.

**Errors:** `ricemath:stats:invalid_input`: correct the input limits above. The sample contains a nonfinite value or has an invalid count. The calculated result is not finite. `ricemath:stats:no_value`: rescale large values or supply data with the required spread and a positive denominator. Use `try/catch`, or request `[value, err]` for a C error. Gateway shape errors always throw.

**Example:** Delivery times are in days.

<!-- checked-example -->
```matlab
disp(mat2str(ricemath.stats.mean([12 14 15 19]), 12));
```

```text
15
```

**Method:** Sum with rounding compensation and correct the mean in a second pass.

### median

**In plain words:** Find a typical middle value. Use this when a few very large or small measurements could distort an average.

**Call:** `ricemath.stats.median(data)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | real double or single, row or column vector | U | Measurements or paired differences | Nonempty finite values in the data unit. Fewer than 2^24 values for single or 2^53 for double. |

**Result:** The median in U. Each numeric field or value is double, or single if any input is single. Scalar options give a 1-by-1 value in each field; option arrays give that same shape.

**Errors:** `ricemath:stats:invalid_input`: correct the input limits above. The sample contains a nonfinite value or has an invalid count. `ricemath:stats:no_value`: rescale large values or supply data with the required spread and a positive denominator. Use `try/catch`, or request `[value, err]` for a C error. Gateway shape errors always throw.

**Example:** Delivery times are in days.

<!-- checked-example -->
```matlab
disp(mat2str(ricemath.stats.median([12 14 15 19]), 12));
```

```text
14.5
```

**Method:** Sort the data and select the middle value or the midpoint of the two middle values.

### pearson

**In plain words:** Measure how closely two measurements follow a straight-line relation. Use this for paired values such as temperature and length.

**Call:** `ricemath.stats.pearson(x, y)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real double or single, row or column vector | U | First sample | Sample values in the data unit. At least two finite values. Fewer than 2^24 values for single or 2^53 for double. |
| `y` | real double or single, row or column vector | U | Second sample | Sample values in the data unit. Equal length to x. At least two finite values. Fewer than 2^24 values for single or 2^53 for double. |

**Result:** A unit-free coefficient in [-1, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged. Each numeric field or value is double, or single if any input is single. Scalar options give a 1-by-1 value in each field; option arrays give that same shape.

**Errors:** `ricemath:stats:invalid_input`: correct the input limits above. The sample contains a nonfinite value or has an invalid count. Lengths differ, an input is constant, or the result is nonfinite. `ricemath:stats:no_value`: rescale large values or supply data with the required spread and a positive denominator. Use `try/catch`, or request `[value, err]` for a C error. Gateway shape errors always throw.

**Example:** Delivery times are in days.

<!-- checked-example -->
```matlab
disp(mat2str(ricemath.stats.pearson([12 14 15 19], [10 13 16 18]), 12));
```

```text
0.93817239972
```

**Method:** Use corrected sums of distances from the two means.

### pearson_test

**In plain words:** Check for evidence of a straight-line association between two measurements. Use this when you need a p-value as well as the strength of the relation.

**Call:** `ricemath.stats.pearson_test(x, y, alternative)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real double or single, row or column vector | U | First sample | Sample values in the data unit. At least three finite values. Fewer than 2^24 values for single or 2^53 for double. |
| `y` | real double or single, row or column vector | U | Second sample | Sample values in the data unit. Equal length to x. At least three finite values. Fewer than 2^24 values for single or 2^53 for double. |
| `alternative` | real numeric scalar or matching option array | none | Direction to test | Alternative, unitless: 0 two-sided, 1 less, 2 greater. |

**Result:** A struct with `statistic` and `p_value` fields. a unit-free coefficient in [-1, 1] and p-value in [0, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged. Each numeric field or value is double, or single if any input is single. Scalar options give a 1-by-1 value in each field; option arrays give that same shape.

**Errors:** `ricemath:stats:invalid_input`: correct the input limits above. The sample contains a nonfinite value or has an invalid count. Lengths differ, an input is constant, or the result is nonfinite. `ricemath:stats:no_value`: rescale large values or supply data with the required spread and a positive denominator. Use `try/catch`, or request `[value, err]` for a C error. Gateway shape errors always throw.

**Example:** Delivery times are in days.

<!-- checked-example -->
```matlab
r = ricemath.stats.pearson_test([12 14 15 19], [10 13 16 18], 0);
disp(mat2str([r.statistic r.p_value], 12));
```

```text
[0.93817239972 0.0618276002802]
```

**Method:** Compute Pearson correlation and a Student-t tail probability with n - 2 degrees of freedom.

### qn

**In plain words:** Measure spread from the smaller distances between pairs of observations. Use this as another spread measure that resists extreme values.

**Call:** `ricemath.stats.qn(data)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | real double or single, row or column vector | U | Measurements or paired differences | At least two finite values in the data unit. Fewer than 2^24 values for single or 2^53 for double. |

**Result:** A nonnegative spread in U. Data stay unchanged; no small-sample correction is applied. Each numeric field or value is double, or single if any input is single. Scalar options give a 1-by-1 value in each field; option arrays give that same shape.

**Errors:** `ricemath:stats:invalid_input`: correct the input limits above. The sample contains a nonfinite value or has an invalid count. The calculated result is not finite. The scratch size overflows or internal work space cannot fit in memory. `ricemath:stats:no_value`: rescale large values or supply data with the required spread and a positive denominator. Use `try/catch`, or request `[value, err]` for a C error. Gateway shape errors always throw.

**Example:** Delivery times are in days.

<!-- checked-example -->
```matlab
disp(mat2str(ricemath.stats.qn([12 14 15 19]), 12));
```

```text
6.65743339796
```

**Method:** Select pair distance number h * (h - 1) / 2, with h = floor(n / 2) + 1, and multiply by QN_NORMAL.

### quantile

**In plain words:** Find a value at a chosen point in a sorted sample. Use this for a delivery-time percentile or a lower or upper quartile.

**Call:** `ricemath.stats.quantile(data, p, kind)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | real double or single, row or column vector | U | Measurements or paired differences | Nonempty finite values in the data unit. Fewer than 2^24 values for single or 2^53 for double. |
| `p` | real numeric scalar or matching option array | none | Fraction of the sorted distribution | Unitless finite probability in [0, 1]. |
| `kind` | real numeric scalar or matching option array | none | Quantile rule | Unitless code 0 to 8: inverted_cdf, averaged_inverted_cdf, closest_observation, interpolated_inverted_cdf, hazen, weibull, linear, median_unbiased, normal_unbiased (types 1 to 9). |

**Result:** A quantile in U. Each numeric field or value is double, or single if any input is single. Scalar options give a 1-by-1 value in each field; option arrays give that same shape.

**Errors:** `ricemath:stats:invalid_input`: correct the input limits above. The sample contains a nonfinite value or has an invalid count. The probability is invalid. `ricemath:stats:no_value`: rescale large values or supply data with the required spread and a positive denominator. Use `try/catch`, or request `[value, err]` for a C error. Gateway shape errors always throw.

**Example:** Delivery times are in days.

<!-- checked-example -->
```matlab
disp(mat2str(ricemath.stats.quantile([12 14 15 19], 0.75, 6), 12));
```

```text
16
```

**Method:** Select or interpolate sorted values using the chosen Hyndman-Fan rule.

### quantile_sorted

**In plain words:** Find a percentile when your measurements are already in order. This avoids sorting them again.

**Call:** `ricemath.stats.quantile_sorted(sorted, p, kind)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sorted` | real double or single, row or column vector | U | Measurements already in ascending order | Nonempty finite values in ascending order, in the data unit. Fewer than 2^24 values for single or 2^53 for double. |
| `p` | real numeric scalar or matching option array | none | Fraction of the sorted distribution | Unitless finite probability in [0, 1]. |
| `kind` | real numeric scalar or matching option array | none | Quantile rule | Unitless code 0 to 8: inverted_cdf, averaged_inverted_cdf, closest_observation, interpolated_inverted_cdf, hazen, weibull, linear, median_unbiased, normal_unbiased (types 1 to 9). |

**Result:** A quantile in U. The input stays unchanged. Each numeric field or value is double, or single if any input is single. Scalar options give a 1-by-1 value in each field; option arrays give that same shape.

**Errors:** `ricemath:stats:invalid_input`: correct the input limits above. The sample contains a nonfinite value or has an invalid count. The probability is invalid. The input is not in increasing order. `ricemath:stats:no_value`: rescale large values or supply data with the required spread and a positive denominator. Use `try/catch`, or request `[value, err]` for a C error. Gateway shape errors always throw.

**Example:** Delivery times are in days.

<!-- checked-example -->
```matlab
disp(mat2str(ricemath.stats.quantile_sorted([12 14 15 19], 0.75, 6), 12));
```

```text
16
```

**Method:** Select or interpolate sorted values using the chosen Hyndman-Fan rule.

### rank

**In plain words:** Find where each measurement stands in a sorted list. Choose how equal values share their positions.

**Call:** `ricemath.stats.rank(data, method)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | real double or single, row or column vector | U | Measurements or paired differences | Nonempty finite values in the data unit. Fewer than 2^24 values for single or 2^53 for double. |
| `method` | real numeric scalar or matching option array | none | Rank or test rule | Unitless code: 0 average, 1 min, 2 max, 3 dense, 4 ordinal. |

**Result:** Ranks starting at 1, with no unit. Average shares the mean rank; Min and Max share end ranks. Dense uses consecutive group ranks. Ordinal breaks ties by input position. Each numeric field or value is double, or single if any input is single. The result is an n-by-1 column for scalar options.

**Errors:** `ricemath:stats:invalid_input`: correct the input limits above. The sample contains a nonfinite value or has an invalid count. Either output buffer is too short. `ricemath:stats:no_value`: rescale large values or supply data with the required spread and a positive denominator. Use `try/catch`, or request `[value, err]` for a C error. Gateway shape errors always throw.

**Example:** Delivery times are in days.

<!-- checked-example -->
```matlab
disp(mat2str(ricemath.stats.rank([12 14 15 19], 0), 12));
```

```text
[1;2;3;4]
```

**Method:** Sort input positions and assign ranks to each group of equal values.

### skewness

**In plain words:** Check whether one side of your measurements stretches farther than the other. Use this to describe an uneven distribution.

**Call:** `ricemath.stats.skewness(data, bias)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | real double or single, row or column vector | U | Measurements or paired differences | Finite values in the data unit; at least one value, corrected three. Fewer than 2^24 values for single or 2^53 for double. |
| `bias` | real numeric scalar or matching option array | none | Population adjustment choice | Unitless code: 0 biased, 1 corrected. |

**Result:** Unit-free skewness; positive values indicate a longer upper side. Inputs stay unchanged. Each numeric field or value is double, or single if any input is single. Scalar options give a 1-by-1 value in each field; option arrays give that same shape.

**Errors:** `ricemath:stats:invalid_input`: correct the input limits above. The sample contains a nonfinite value or has an invalid count. The calculated result is not finite. Zero spread prevents this result. `ricemath:stats:no_value`: rescale large values or supply data with the required spread and a positive denominator. Use `try/catch`, or request `[value, err]` for a C error. Gateway shape errors always throw.

**Example:** Delivery times are in days.

<!-- checked-example -->
```matlab
disp(mat2str(ricemath.stats.skewness([12 14 15 19], 1), 12));
```

```text
0.940660920674
```

**Method:** Use scaled third and second moments, with the selected bias adjustment.

### sn

**In plain words:** Measure spread from typical distances between observations. Use this when extreme values and an uneven distribution make distance from one centre less useful.

**Call:** `ricemath.stats.sn(data)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | real double or single, row or column vector | U | Measurements or paired differences | At least two finite values in the data unit. Fewer than 2^24 values for single or 2^53 for double. |

**Result:** A nonnegative spread in U. Data stay unchanged; no small-sample correction is applied. Each numeric field or value is double, or single if any input is single. Scalar options give a 1-by-1 value in each field; option arrays give that same shape.

**Errors:** `ricemath:stats:invalid_input`: correct the input limits above. The sample contains a nonfinite value or has an invalid count. The calculated result is not finite. The scratch size overflows or internal work space cannot fit in memory. `ricemath:stats:no_value`: rescale large values or supply data with the required spread and a positive denominator. Use `try/catch`, or request `[value, err]` for a C error. Gateway shape errors always throw.

**Example:** Delivery times are in days.

<!-- checked-example -->
```matlab
disp(mat2str(ricemath.stats.sn([12 14 15 19]), 12));
```

```text
3.57779565937
```

**Method:** Take the lower median of the upper medians of pair distances and multiply by SN_NORMAL.

### sort_values

**In plain words:** Put measurements in order from smallest to largest. Use this before you inspect a list or call a function that needs sorted values.

**Call:** `ricemath.stats.sort_values(data)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | real double or single, row or column vector | U | Measurements or paired differences | Zero or more finite values. Fewer than 2^24 values for single or 2^53 for double. |

**Result:** Sorted values in U; negative zero precedes positive zero. Inputs stay unchanged. Each numeric field or value is double, or single if any input is single. The result is an n-by-1 column for scalar options.

**Errors:** `ricemath:stats:invalid_input`: correct the input limits above. The sample contains a nonfinite value or has an invalid count. `ricemath:stats:no_value`: rescale large values or supply data with the required spread and a positive denominator. Use `try/catch`, or request `[value, err]` for a C error. Gateway shape errors always throw.

**Example:** Delivery times are in days.

<!-- checked-example -->
```matlab
disp(mat2str(ricemath.stats.sort_values([12 14 15 19]), 12));
```

```text
[12;14;15;19]
```

**Method:** Check the input, then sort by the total order of floating-point values.

### spearman

**In plain words:** Measure whether larger values of one measurement tend to go with larger values of another. Use this when the relation can bend but keeps the same direction.

**Call:** `ricemath.stats.spearman(x, y)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real double or single, row or column vector | U | First sample | Sample values in the data unit. At least two finite values. Fewer than 2^24 values for single or 2^53 for double. |
| `y` | real double or single, row or column vector | U | Second sample | Sample values in the data unit. Equal length to x. At least two finite values. Fewer than 2^24 values for single or 2^53 for double. |

**Result:** A unit-free coefficient in [-1, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged. Each numeric field or value is double, or single if any input is single. Scalar options give a 1-by-1 value in each field; option arrays give that same shape.

**Errors:** `ricemath:stats:invalid_input`: correct the input limits above. The sample contains a nonfinite value or has an invalid count. Lengths differ, an input is constant, or the result is nonfinite. Internal work space cannot fit in memory. `ricemath:stats:no_value`: rescale large values or supply data with the required spread and a positive denominator. Use `try/catch`, or request `[value, err]` for a C error. Gateway shape errors always throw.

**Example:** Delivery times are in days.

<!-- checked-example -->
```matlab
disp(mat2str(ricemath.stats.spearman([12 14 15 19], [10 13 16 18]), 12));
```

```text
1
```

**Method:** Compute Pearson correlation of tie-averaged ranks.

### spearman_test

**In plain words:** Check for evidence that two measurements tend to move in the same direction. Use this when you need a p-value for a rank-based relation.

**Call:** `ricemath.stats.spearman_test(x, y, alternative)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real double or single, row or column vector | U | First sample | Sample values in the data unit. At least three finite values. Fewer than 2^24 values for single or 2^53 for double. |
| `y` | real double or single, row or column vector | U | Second sample | Sample values in the data unit. Equal length to x. At least three finite values. Fewer than 2^24 values for single or 2^53 for double. |
| `alternative` | real numeric scalar or matching option array | none | Direction to test | Alternative, unitless: 0 two-sided, 1 less, 2 greater. |

**Result:** A struct with `statistic` and `p_value` fields. a unit-free coefficient in [-1, 1] and p-value in [0, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged. Each numeric field or value is double, or single if any input is single. Scalar options give a 1-by-1 value in each field; option arrays give that same shape.

**Errors:** `ricemath:stats:invalid_input`: correct the input limits above. The sample contains a nonfinite value or has an invalid count. Lengths differ, an input is constant, or the result is nonfinite. Internal work space cannot fit in memory. `ricemath:stats:no_value`: rescale large values or supply data with the required spread and a positive denominator. Use `try/catch`, or request `[value, err]` for a C error. Gateway shape errors always throw.

**Example:** Delivery times are in days.

<!-- checked-example -->
```matlab
r = ricemath.stats.spearman_test([12 14 15 19], [10 13 16 18], 0);
disp(mat2str([r.statistic r.p_value], 12));
```

```text
[1 0]
```

**Method:** Compute Spearman correlation and an approximate Student-t tail probability with n - 2 degrees of freedom.

### trimmed_mean

**In plain words:** Find an average after removing the smallest and largest observations. Use this to reduce the effect of extreme values.

**Call:** `ricemath.stats.trimmed_mean(data, proportion)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | real double or single, row or column vector | U | Measurements or paired differences | Nonempty finite values in the data unit. Fewer than 2^24 values for single or 2^53 for double. |
| `proportion` | real numeric scalar or matching option array | none | Fraction cut at each tail | Unitless finite cut proportion in [0, 0.5). |

**Result:** A mean in U. Each numeric field or value is double, or single if any input is single. Scalar options give a 1-by-1 value in each field; option arrays give that same shape.

**Errors:** `ricemath:stats:invalid_input`: correct the input limits above. The sample contains a nonfinite value or has an invalid count. The calculated result is not finite. The cut proportion is invalid. `ricemath:stats:no_value`: rescale large values or supply data with the required spread and a positive denominator. Use `try/catch`, or request `[value, err]` for a C error. Gateway shape errors always throw.

**Example:** Delivery times are in days.

<!-- checked-example -->
```matlab
disp(mat2str(ricemath.stats.trimmed_mean([12 14 15 19], 0.25), 12));
```

```text
14.5
```

**Method:** Sort and remove the chosen count at each end before averaging.

### variance

**In plain words:** Measure how widely your measurements vary around their average. Use the corrected choice to estimate spread in a larger population.

**Call:** `ricemath.stats.variance(data, bias)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | real double or single, row or column vector | U | Measurements or paired differences | Finite values in the data unit; at least one value, corrected two. Fewer than 2^24 values for single or 2^53 for double. |
| `bias` | real numeric scalar or matching option array | none | Population adjustment choice | Unitless code: 0 biased, 1 corrected. |

**Result:** The variance in U squared; constant data give zero. Inputs stay unchanged. Each numeric field or value is double, or single if any input is single. Scalar options give a 1-by-1 value in each field; option arrays give that same shape.

**Errors:** `ricemath:stats:invalid_input`: correct the input limits above. The sample contains a nonfinite value or has an invalid count. The calculated result is not finite. `ricemath:stats:no_value`: rescale large values or supply data with the required spread and a positive denominator. Use `try/catch`, or request `[value, err]` for a C error. Gateway shape errors always throw.

**Example:** Delivery times are in days.

<!-- checked-example -->
```matlab
disp(mat2str(ricemath.stats.variance([12 14 15 19], 1), 12));
```

```text
8.66666666667
```

**Method:** Use corrected two-pass squared distances from the mean.

### weighted_mean

**In plain words:** Find an average when observations have different weights. Use this when some measurements must contribute more than others.

**Call:** `ricemath.stats.weighted_mean(data, weights)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | real double or single, row or column vector | U | Measurements or paired differences | Nonempty finite values in the data unit. Fewer than 2^24 values for single or 2^53 for double. |
| `weights` | real double or single, row or column vector | none | Contribution of each matching observation | Unitless finite nonnegative weights, same length as data, positive sum; real weights allowed. |

**Result:** The weighted mean in U. Inputs stay unchanged. Each numeric field or value is double, or single if any input is single. Scalar options give a 1-by-1 value in each field; option arrays give that same shape.

**Errors:** `ricemath:stats:invalid_input`: correct the input limits above. The sample contains a nonfinite value or has an invalid count. The calculated result is not finite. Weights must match the data count, be finite and nonnegative, and have a positive finite sum. `ricemath:stats:no_value`: rescale large values or supply data with the required spread and a positive denominator. Use `try/catch`, or request `[value, err]` for a C error. Gateway shape errors always throw.

**Example:** Delivery times are in days.

<!-- checked-example -->
```matlab
disp(mat2str(ricemath.stats.weighted_mean([12 14 15 19], [1 2 1 2]), 12));
```

```text
15.5
```

**Method:** Use compensated weighted sums and a second correction pass.

### weighted_median

**In plain words:** Find a middle value when observations have different weights. Use this when some observations must count more than others.

**Call:** `ricemath.stats.weighted_median(data, weights)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | real double or single, row or column vector | U | Measurements or paired differences | Nonempty finite values in the data unit. Fewer than 2^24 values for single or 2^53 for double. |
| `weights` | real double or single, row or column vector | none | Contribution of each matching observation | Unitless finite nonnegative weights, matching data length; positive finite sum. |

**Result:** A selected data value in U; zero-weight values are never selected. Each numeric field or value is double, or single if any input is single. Scalar options give a 1-by-1 value in each field; option arrays give that same shape.

**Errors:** `ricemath:stats:invalid_input`: correct the input limits above. The sample contains a nonfinite value or has an invalid count. Weights must match the data count, be finite and nonnegative, and have a positive finite sum. `ricemath:stats:no_value`: rescale large values or supply data with the required spread and a positive denominator. Use `try/catch`, or request `[value, err]` for a C error. Gateway shape errors always throw.

**Example:** Delivery times are in days.

<!-- checked-example -->
```matlab
disp(mat2str(ricemath.stats.weighted_median([12 14 15 19], [1 2 1 2]), 12));
```

```text
14
```

**Method:** Select the first positive-weight value whose accumulated weight reaches the requested fraction of one half.

### weighted_quantile

**In plain words:** Find a percentile when observations have different weights. Use this when some observations must count more than others.

**Call:** `ricemath.stats.weighted_quantile(data, weights, p)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | real double or single, row or column vector | U | Measurements or paired differences | Nonempty finite values in the data unit. Fewer than 2^24 values for single or 2^53 for double. |
| `weights` | real double or single, row or column vector | none | Contribution of each matching observation | Unitless finite nonnegative weights, matching data length; positive finite sum. |
| `p` | real numeric scalar or matching option array | none | Fraction of the sorted distribution | Unitless finite probability in [0, 1]. |

**Result:** A selected data value in U; zero-weight values are never selected. Each numeric field or value is double, or single if any input is single. Scalar options give a 1-by-1 value in each field; option arrays give that same shape.

**Errors:** `ricemath:stats:invalid_input`: correct the input limits above. The sample contains a nonfinite value or has an invalid count. Weights must match the data count, be finite and nonnegative, and have a positive finite sum. The probability is invalid. `ricemath:stats:no_value`: rescale large values or supply data with the required spread and a positive denominator. Use `try/catch`, or request `[value, err]` for a C error. Gateway shape errors always throw.

**Example:** Delivery times are in days.

<!-- checked-example -->
```matlab
disp(mat2str(ricemath.stats.weighted_quantile([12 14 15 19], [1 2 1 2], 0.75), 12));
```

```text
19
```

**Method:** Select the first positive-weight value whose accumulated weight reaches the requested fraction.

### weighted_quantile_sorted

**In plain words:** Find a percentile when observations have different weights. Use this when some observations must count more than others.

**Call:** `ricemath.stats.weighted_quantile_sorted(sorted, weights, p)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sorted` | real double or single, row or column vector | U | Measurements already in ascending order | Nonempty finite values in ascending order, in the data unit. Fewer than 2^24 values for single or 2^53 for double. |
| `weights` | real double or single, row or column vector | none | Contribution of each matching observation | Unitless finite nonnegative weights, matching sorted length; positive finite sum. |
| `p` | real numeric scalar or matching option array | none | Fraction of the sorted distribution | Unitless finite probability in [0, 1]. |

**Result:** A selected data value in U; zero-weight values are never selected. Both inputs stay unchanged. Each numeric field or value is double, or single if any input is single. Scalar options give a 1-by-1 value in each field; option arrays give that same shape.

**Errors:** `ricemath:stats:invalid_input`: correct the input limits above. The sample contains a nonfinite value or has an invalid count. Weights must match the data count, be finite and nonnegative, and have a positive finite sum. The probability is invalid. Values are not sorted. `ricemath:stats:no_value`: rescale large values or supply data with the required spread and a positive denominator. Use `try/catch`, or request `[value, err]` for a C error. Gateway shape errors always throw.

**Example:** Delivery times are in days.

<!-- checked-example -->
```matlab
disp(mat2str(ricemath.stats.weighted_quantile_sorted([12 14 15 19], [1 2 1 2], 0.75), 12));
```

```text
19
```

**Method:** Select the first positive-weight value whose accumulated weight reaches the requested fraction.

### weighted_variance

**In plain words:** Measure spread when observations have different weights. Use this to describe the supplied weighted data without a sample correction.

**Call:** `ricemath.stats.weighted_variance(data, weights)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | real double or single, row or column vector | U | Measurements or paired differences | Nonempty finite values in the data unit. Fewer than 2^24 values for single or 2^53 for double. |
| `weights` | real double or single, row or column vector | none | Contribution of each matching observation | Unitless finite nonnegative weights, same length as data, positive sum; real weights allowed. |

**Result:** The weighted variance in U squared. Inputs stay unchanged. Each numeric field or value is double, or single if any input is single. Scalar options give a 1-by-1 value in each field; option arrays give that same shape.

**Errors:** `ricemath:stats:invalid_input`: correct the input limits above. The sample contains a nonfinite value or has an invalid count. The calculated result is not finite. Weights must match the data count, be finite and nonnegative, and have a positive finite sum. `ricemath:stats:no_value`: rescale large values or supply data with the required spread and a positive denominator. Use `try/catch`, or request `[value, err]` for a C error. Gateway shape errors always throw.

**Example:** Delivery times are in days.

<!-- checked-example -->
```matlab
disp(mat2str(ricemath.stats.weighted_variance([12 14 15 19], [1 2 1 2]), 12));
```

```text
6.91666666667
```

**Method:** Divide the weighted squared distances from the weighted mean by the total weight.

### weighted_variance_frequency

**In plain words:** Estimate spread when weights describe how often observations occur. Use this for data collected as values and counts.

**Call:** `ricemath.stats.weighted_variance_frequency(data, weights)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | real double or single, row or column vector | U | Measurements or paired differences | Nonempty finite values in the data unit. Total weight must exceed one. Fewer than 2^24 values for single or 2^53 for double. |
| `weights` | real double or single, row or column vector | none | Contribution of each matching observation | Unitless finite nonnegative weights, same length as data, positive sum; real weights allowed. |

**Result:** The weighted variance in U squared. Inputs stay unchanged. Each numeric field or value is double, or single if any input is single. Scalar options give a 1-by-1 value in each field; option arrays give that same shape.

**Errors:** `ricemath:stats:invalid_input`: correct the input limits above. The sample contains a nonfinite value or has an invalid count. The calculated result is not finite. Weights must match the data count, be finite and nonnegative, and have a positive finite sum. The total weight is at most one. `ricemath:stats:no_value`: rescale large values or supply data with the required spread and a positive denominator. Use `try/catch`, or request `[value, err]` for a C error. Gateway shape errors always throw.

**Example:** Delivery times are in days.

<!-- checked-example -->
```matlab
disp(mat2str(ricemath.stats.weighted_variance_frequency([12 14 15 19], [1 2 1 2]), 12));
```

```text
8.3
```

**Method:** Divide weighted squared distances by the total weight minus one.

### weighted_variance_reliability

**In plain words:** Estimate spread when weights describe the relative reliability of measurements. Use this when more reliable measurements have more influence.

**Call:** `ricemath.stats.weighted_variance_reliability(data, weights)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | real double or single, row or column vector | U | Measurements or paired differences | Nonempty finite values in the data unit. The corrected denominator must be positive and finite. Fewer than 2^24 values for single or 2^53 for double. |
| `weights` | real double or single, row or column vector | none | Contribution of each matching observation | Unitless finite nonnegative weights, same length as data, positive sum; real weights allowed. |

**Result:** The weighted variance in U squared. Inputs stay unchanged. Each numeric field or value is double, or single if any input is single. Scalar options give a 1-by-1 value in each field; option arrays give that same shape.

**Errors:** `ricemath:stats:invalid_input`: correct the input limits above. The sample contains a nonfinite value or has an invalid count. The calculated result is not finite. Weights must match the data count, be finite and nonnegative, and have a positive finite sum. The corrected denominator is nonpositive or nonfinite, including when only one weight is nonzero. `ricemath:stats:no_value`: rescale large values or supply data with the required spread and a positive denominator. Use `try/catch`, or request `[value, err]` for a C error. Gateway shape errors always throw.

**Example:** Delivery times are in days.

<!-- checked-example -->
```matlab
disp(mat2str(ricemath.stats.weighted_variance_reliability([12 14 15 19], [1 2 1 2]), 12));
```

```text
9.57692307692
```

**Method:** Adjust the weighted variance denominator using the sum of squared weights.

### wilcoxon

**In plain words:** Check whether paired measurements tend to increase or decrease. Use this for before-and-after differences from the same subjects.

**Call:** `ricemath.stats.wilcoxon(data, zero, alternative, method, continuity)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | real double or single, row or column vector | U | Measurements or paired differences | Nonempty finite paired differences in the data unit. Fewer than 2^24 values for single or 2^53 for double. |
| `zero` | real numeric scalar or matching option array | none | Treatment of zero differences | Unitless code: 0 wilcox, 1 pratt, 2 zsplit. |
| `alternative` | real numeric scalar or matching option array | none | Direction to test | Unitless code: 0 two-sided, 1 less, 2 greater. |
| `method` | real numeric scalar or matching option array | none | Rank or test rule | Unitless code: 0 exact (no ranked zeros or tied magnitudes; r below 24 for single or 53 for double), 1 asymptotic. |
| `continuity` | real numeric scalar or matching option array | none | Half-step adjustment for an approximation | Unitless code: 0 false, 1 true; applies to the approximation. |

**Result:** A struct with `statistic` and `p_value` fields. The unit-free sum T+ of positive ranks for every alternative, and a p-value in [0, 1]. Inputs stay unchanged. Each numeric field or value is double, or single if any input is single. Scalar options give a 1-by-1 value in each field; option arrays give that same shape.

**Errors:** `ricemath:stats:invalid_input`: correct the input limits above. The sample contains a nonfinite value or has an invalid count. Internal work space cannot fit in memory. Exact rejects ranked zeros, equal absolute differences, or r at least 24 for single or 53 for double. Wilcox fails if all differences are zero; the approximation fails if its variance is zero. `ricemath:stats:no_value`: rescale large values or supply data with the required spread and a positive denominator. Use `try/catch`, or request `[value, err]` for a C error. Gateway shape errors always throw.

**Example:** Paired differences in delivery times are in days.

<!-- checked-example -->
```matlab
r = ricemath.stats.wilcoxon([12 14 15 19], 0, 0, 0, 0);
disp(mat2str([r.statistic r.p_value], 12));
```

```text
[10 0.125]
```

**Method:** Rank absolute differences, add positive ranks, and use exact sign counts or a tie-adjusted normal approximation.

### winsorized_mean

**In plain words:** Find an average after limiting the effect of the smallest and largest observations. Use this when you want to keep the observation count.

**Call:** `ricemath.stats.winsorized_mean(data, proportion)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | real double or single, row or column vector | U | Measurements or paired differences | Nonempty finite values in the data unit. Fewer than 2^24 values for single or 2^53 for double. |
| `proportion` | real numeric scalar or matching option array | none | Fraction cut at each tail | Unitless finite cut proportion in [0, 0.5). |

**Result:** A mean in U. Each numeric field or value is double, or single if any input is single. Scalar options give a 1-by-1 value in each field; option arrays give that same shape.

**Errors:** `ricemath:stats:invalid_input`: correct the input limits above. The sample contains a nonfinite value or has an invalid count. The calculated result is not finite. The cut proportion is invalid. `ricemath:stats:no_value`: rescale large values or supply data with the required spread and a positive denominator. Use `try/catch`, or request `[value, err]` for a C error. Gateway shape errors always throw.

**Example:** Delivery times are in days.

<!-- checked-example -->
```matlab
disp(mat2str(ricemath.stats.winsorized_mean([12 14 15 19], 0.25), 12));
```

```text
14.5
```

**Method:** Sort and replace each tail value by the nearest retained value before averaging.

### version

**In plain words:** Read the version of the loaded library.

**Call:** `ricemath.stats.version()`

**Inputs:** None.

**Result:** A character vector, with no unit.

**Errors:** No statistical error; the MEX extension must be on the search path.

**Example:**

<!-- checked-example -->
```matlab
disp(ricemath.stats.version());
```

```text
0.1.2
```

**Method:** Read the version from the loaded library.

### histogram_counts

**In plain words:** Count the values in each bin of a list of edges. Use it in the plain form first; add `single` to compute in single precision.

**Call:** `ricemath.stats.histogram_counts(data, edges)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | real numeric vector | unit of data | Values | Finite numbers. |
| `edges` | real numeric vector | unit of data | Increasing bin edges | At least 2 finite numbers in increasing order. A bin holds its lower edge; the last bin holds both edges. |

**Result:** A struct with `counts` (a column vector, one count per bin) and `inside` (the number of values inside the edges). A call with two outputs returns the error detail instead of throwing.

**Errors:** `ricemath:stats:invalid_input`: an input is empty, has a different length, or is outside the limits above. `ricemath:stats:no_value`: a constant `y` or a rank deficient design gives no fit. Use `try/catch`, or request `[value, err]`.

**Example:**

```matlab
h = ricemath.stats.histogram_counts([0.5 1.5 1.5 2.5 3.5 4.5 2 3], [0 1 2 3 5]);
disp(h.counts.');
disp(h.inside);
```

Output:

```text
   1   2   2   3
8
```

**Method:** Computed by the ricemath C library function `rm_stats_histogram_counts`; the MATLAB name is `histogram_counts`. The gateway allocates the buffers of the C call and returns the values in the fields named above.

### histogram_density

**In plain words:** Give the histogram density for a list of edges, in 1 per unit of the data. Use it in the plain form first; add `single` to compute in single precision.

**Call:** `ricemath.stats.histogram_density(data, edges)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | real numeric vector | unit of data | Values | Finite numbers. |
| `edges` | real numeric vector | unit of data | Increasing bin edges | At least 2 finite numbers in increasing order. A bin holds its lower edge; the last bin holds both edges. |

**Result:** A column vector with one density per bin, in 1 per unit of the data. A call with two outputs returns the error detail instead of throwing.

**Errors:** `ricemath:stats:invalid_input`: an input is empty, has a different length, or is outside the limits above. `ricemath:stats:no_value`: a constant `y` or a rank deficient design gives no fit. Use `try/catch`, or request `[value, err]`.

**Example:**

```matlab
d = ricemath.stats.histogram_density([0.5 1.5 1.5 2.5 3.5 4.5 2 3], [0 1 2 3 5]);
disp(d.');
```

Output:

```text
   0.1250   0.2500   0.2500   0.1875
```

**Method:** Computed by the ricemath C library function `rm_stats_histogram_density`; the MATLAB name is `histogram_density`. The gateway allocates the buffers of the C call and returns the values in the fields named above.

### histogram_equal_counts

**In plain words:** Count the values in equal bins from lo to hi. Use it in the plain form first; add `single` to compute in single precision.

**Call:** `ricemath.stats.histogram_equal_counts(data, lo, hi, bins)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | real numeric vector | unit of data | Values | Finite numbers. |
| `lo` | real numeric scalar | unit of data | Lower edge | Finite, below hi. |
| `hi` | real numeric scalar | unit of data | Upper edge | Finite, above lo. |
| `bins` | real numeric scalar | none | Number of bins | A whole number above 0. |

**Result:** A struct with `counts` (a column vector, one count per bin) and `inside`. A call with two outputs returns the error detail instead of throwing.

**Errors:** `ricemath:stats:invalid_input`: an input is empty, has a different length, or is outside the limits above. `ricemath:stats:no_value`: a constant `y` or a rank deficient design gives no fit. Use `try/catch`, or request `[value, err]`.

**Example:**

```matlab
h = ricemath.stats.histogram_equal_counts([0.5 1.5 1.5 2.5 3.5 4.5 2 3], 0, 5, 5);
disp(h.counts.');
disp(h.inside);
```

Output:

```text
   1   2   2   2   1
8
```

**Method:** Computed by the ricemath C library function `rm_stats_histogram_equal_counts`; the MATLAB name is `histogram_equal_counts`. The gateway allocates the buffers of the C call and returns the values in the fields named above.

### histogram_equal_density

**In plain words:** Give the density in equal bins from lo to hi, in 1 per unit of the data. Use it in the plain form first; add `single` to compute in single precision.

**Call:** `ricemath.stats.histogram_equal_density(data, lo, hi, bins)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | real numeric vector | unit of data | Values | Finite numbers. |
| `lo` | real numeric scalar | unit of data | Lower edge | Finite, below hi. |
| `hi` | real numeric scalar | unit of data | Upper edge | Finite, above lo. |
| `bins` | real numeric scalar | none | Number of bins | A whole number above 0. |

**Result:** A column vector with one density per bin. A call with two outputs returns the error detail instead of throwing.

**Errors:** `ricemath:stats:invalid_input`: an input is empty, has a different length, or is outside the limits above. `ricemath:stats:no_value`: a constant `y` or a rank deficient design gives no fit. Use `try/catch`, or request `[value, err]`.

**Example:**

```matlab
d = ricemath.stats.histogram_equal_density([0.5 1.5 1.5 2.5 3.5 4.5 2 3], 0, 5, 5);
disp(d.');
```

Output:

```text
   0.1250   0.2500   0.2500   0.2500   0.1250
```

**Method:** Computed by the ricemath C library function `rm_stats_histogram_equal_density`; the MATLAB name is `histogram_equal_density`. The gateway allocates the buffers of the C call and returns the values in the fields named above.

### histogram_weighted

**In plain words:** Add up the weights of the values in each bin of a list of edges. Use it in the plain form first; add `single` to compute in single precision.

**Call:** `ricemath.stats.histogram_weighted(data, weights, edges)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | real numeric vector | unit of data | Values | Finite numbers. |
| `weights` | real numeric vector | unit of the weights | One weight per value | Finite and not negative; same length as `data`. |
| `edges` | real numeric vector | unit of data | Increasing bin edges | At least 2 finite numbers in increasing order. A bin holds its lower edge; the last bin holds both edges. |

**Result:** A struct with `sums` (a column vector, one sum per bin) and `total` (the weight inside the edges). A call with two outputs returns the error detail instead of throwing.

**Errors:** `ricemath:stats:invalid_input`: an input is empty, has a different length, or is outside the limits above. `ricemath:stats:no_value`: a constant `y` or a rank deficient design gives no fit. Use `try/catch`, or request `[value, err]`.

**Example:**

```matlab
h = ricemath.stats.histogram_weighted([0.5 1.5 1.5 2.5 3.5 4.5 2 3], [1 2 1 2 1 2 1 2], [0 1 2 3 5]);
disp(h.sums.');
disp(h.total);
```

Output:

```text
   1   3   3   5
12
```

**Method:** Computed by the ricemath C library function `rm_stats_histogram_weighted`; the MATLAB name is `histogram_weighted`. The gateway allocates the buffers of the C call and returns the values in the fields named above.

### histogram_weighted_density

**In plain words:** Give the weighted histogram density for a list of edges, in 1 per unit of the data. Use it in the plain form first; add `single` to compute in single precision.

**Call:** `ricemath.stats.histogram_weighted_density(data, weights, edges)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | real numeric vector | unit of data | Values | Finite numbers. |
| `weights` | real numeric vector | unit of the weights | One weight per value | Finite and not negative; same length as `data`. |
| `edges` | real numeric vector | unit of data | Increasing bin edges | At least 2 finite numbers in increasing order. A bin holds its lower edge; the last bin holds both edges. |

**Result:** A column vector with one density per bin. A call with two outputs returns the error detail instead of throwing.

**Errors:** `ricemath:stats:invalid_input`: an input is empty, has a different length, or is outside the limits above. `ricemath:stats:no_value`: a constant `y` or a rank deficient design gives no fit. Use `try/catch`, or request `[value, err]`.

**Example:**

```matlab
d = ricemath.stats.histogram_weighted_density([0.5 1.5 1.5 2.5 3.5 4.5 2 3], [1 2 1 2 1 2 1 2], [0 1 2 3 5]);
disp(d.');
```

Output:

```text
   0.083333   0.250000   0.250000   0.208333
```

**Method:** Computed by the ricemath C library function `rm_stats_histogram_weighted_density`; the MATLAB name is `histogram_weighted_density`. The gateway allocates the buffers of the C call and returns the values in the fields named above.

### autocovariance_biased

**In plain words:** Give the autocovariance for lags 0 to max_lag with the divisor n. Use it in the plain form first; add `single` to compute in single precision.

**Call:** `ricemath.stats.autocovariance_biased(data, max_lag)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | real numeric vector | unit of data | Time-ordered values | Finite numbers. |
| `max_lag` | real numeric scalar | none | Largest lag, a whole number | Below the number of values. |

**Result:** A column vector of max_lag + 1 values, in the squared unit of the data. A call with two outputs returns the error detail instead of throwing.

**Errors:** `ricemath:stats:invalid_input`: an input is empty, has a different length, or is outside the limits above. `ricemath:stats:no_value`: a constant `y` or a rank deficient design gives no fit. Use `try/catch`, or request `[value, err]`.

**Example:**

```matlab
c = ricemath.stats.autocovariance_biased([2 4 4 4 5 5 7 9], 3);
disp(c.');
```

Output:

```text
   4.0000   1.6250   0.5000   0.1250
```

**Method:** Computed by the ricemath C library function `rm_stats_autocovariance_biased`; the MATLAB name is `autocovariance_biased`. The gateway allocates the buffers of the C call and returns the values in the fields named above.

### autocovariance_unbiased

**In plain words:** Give the autocovariance for lags 0 to max_lag with the divisor n minus the lag. Use it in the plain form first; add `single` to compute in single precision.

**Call:** `ricemath.stats.autocovariance_unbiased(data, max_lag)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | real numeric vector | unit of data | Time-ordered values | Finite numbers. |
| `max_lag` | real numeric scalar | none | Largest lag, a whole number | Below the number of values. |

**Result:** A column vector of max_lag + 1 values, in the squared unit of the data. A call with two outputs returns the error detail instead of throwing.

**Errors:** `ricemath:stats:invalid_input`: an input is empty, has a different length, or is outside the limits above. `ricemath:stats:no_value`: a constant `y` or a rank deficient design gives no fit. Use `try/catch`, or request `[value, err]`.

**Example:**

```matlab
c = ricemath.stats.autocovariance_unbiased([2 4 4 4 5 5 7 9], 3);
disp(c.');
```

Output:

```text
   4.0000   1.8571   0.6667   0.2000
```

**Method:** Computed by the ricemath C library function `rm_stats_autocovariance_unbiased`; the MATLAB name is `autocovariance_unbiased`. The gateway allocates the buffers of the C call and returns the values in the fields named above.

### autocorrelation_biased

**In plain words:** Give the autocorrelation for lags 0 to max_lag from the biased autocovariance. Lag 0 is 1. Use it in the plain form first; add `single` to compute in single precision.

**Call:** `ricemath.stats.autocorrelation_biased(data, max_lag)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | real numeric vector | unit of data | Time-ordered values | Finite numbers. |
| `max_lag` | real numeric scalar | none | Largest lag, a whole number | Below the number of values. |

**Result:** A column vector of max_lag + 1 values, without unit. A call with two outputs returns the error detail instead of throwing.

**Errors:** `ricemath:stats:invalid_input`: an input is empty, has a different length, or is outside the limits above. `ricemath:stats:no_value`: a constant `y` or a rank deficient design gives no fit. Use `try/catch`, or request `[value, err]`.

**Example:**

```matlab
r = ricemath.stats.autocorrelation_biased([2 4 4 4 5 5 7 9], 3);
disp(r.');
```

Output:

```text
   1.000000   0.406250   0.125000   0.031250
```

**Method:** Computed by the ricemath C library function `rm_stats_autocorrelation_biased`; the MATLAB name is `autocorrelation_biased`. The gateway allocates the buffers of the C call and returns the values in the fields named above.

### autocorrelation_unbiased

**In plain words:** Give the autocorrelation for lags 0 to max_lag from the unbiased autocovariance. Lag 0 is 1. Use it in the plain form first; add `single` to compute in single precision.

**Call:** `ricemath.stats.autocorrelation_unbiased(data, max_lag)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | real numeric vector | unit of data | Time-ordered values | Finite numbers. |
| `max_lag` | real numeric scalar | none | Largest lag, a whole number | Below the number of values. |

**Result:** A column vector of max_lag + 1 values, without unit. A call with two outputs returns the error detail instead of throwing.

**Errors:** `ricemath:stats:invalid_input`: an input is empty, has a different length, or is outside the limits above. `ricemath:stats:no_value`: a constant `y` or a rank deficient design gives no fit. Use `try/catch`, or request `[value, err]`.

**Example:**

```matlab
r = ricemath.stats.autocorrelation_unbiased([2 4 4 4 5 5 7 9], 3);
disp(r.');
```

Output:

```text
   1.000000   0.464286   0.166667   0.050000
```

**Method:** Computed by the ricemath C library function `rm_stats_autocorrelation_unbiased`; the MATLAB name is `autocorrelation_unbiased`. The gateway allocates the buffers of the C call and returns the values in the fields named above.

### poly_fit

**In plain words:** Fit a polynomial in powers of x minus the center. Use it in the plain form first; add `single` to compute in single precision.

**Call:** `ricemath.stats.poly_fit(x, y, degree, center)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real numeric vector | unit of x | Predictor values | Finite numbers; same length as `y`. |
| `y` | real numeric vector | unit of y | Response values | Finite numbers; not constant. |
| `degree` | real numeric scalar | none | Degree of the polynomial | A whole number from 0; fewer than the number of points minus 1. |
| `center` | real numeric scalar | unit of x | Centre of the powers | Finite number. |

**Result:** A struct with `coef` and `se` (column vectors of degree + 1 values, lowest power first; coefficient k is in the unit of y per unit of x to the power k), `r_squared`, `residual_sd` (unit of y) and `df`. A call with two outputs returns the error detail instead of throwing.

**Errors:** `ricemath:stats:invalid_input`: an input is empty, has a different length, or is outside the limits above. `ricemath:stats:no_value`: a constant `y` or a rank deficient design gives no fit. Use `try/catch`, or request `[value, err]`.

**Example:**

```matlab
f = ricemath.stats.poly_fit([1 2 3 4 5 6], [2.5 4.5 6.5 8 10.5 12], 2, 3.5);
disp(f.coef.');
disp(f.df);
```

Output:

```text
   7.3594e+00   1.9143e+00  -8.9286e-03
3
```

**Method:** Computed by the ricemath C library function `rm_stats_poly_fit`; the MATLAB name is `poly_fit`. The gateway allocates the buffers of the C call and returns the values in the fields named above.

### multi_fit

**In plain words:** Fit a linear model to a design matrix that is given row by row. Use it in the plain form first; add `single` to compute in single precision.

**Call:** `ricemath.stats.multi_fit(design, y, columns)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `design` | real numeric vector | unit of the columns | Design matrix in row-major order: n rows of `columns` values. Use `reshape(A.', 1, [])` for a matrix A. | Finite numbers; n times columns values. |
| `y` | real numeric vector | unit of y | Response values | Finite numbers; n values with n above columns. |
| `columns` | real numeric scalar | none | Number of columns of the design | A whole number above 0. |

**Result:** A struct with `coef` and `se` (column vectors of `columns` values), `r_squared`, `residual_sd` (unit of y) and `df`. A call with two outputs returns the error detail instead of throwing.

**Errors:** `ricemath:stats:invalid_input`: an input is empty, has a different length, or is outside the limits above. `ricemath:stats:no_value`: a constant `y` or a rank deficient design gives no fit. Use `try/catch`, or request `[value, err]`.

**Example:**

```matlab
A = [ones(6, 1), (1:6).'];
f = ricemath.stats.multi_fit(reshape(A.', 1, []), [2.5 4.5 6.5 8 10.5 12], 2);
disp(f.coef.');
disp(f.df);
```

Output:

```text
   0.6333   1.9143
4
```

**Method:** Computed by the ricemath C library function `rm_stats_multi_fit`; the MATLAB name is `multi_fit`. The gateway allocates the buffers of the C call and returns the values in the fields named above.

### theil_sen

**In plain words:** Fit the Theil-Sen line, with a range for the slope at a confidence level. Use it in the plain form first; add `single` to compute in single precision.

**Call:** `ricemath.stats.theil_sen(x, y, level)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real numeric vector | unit of x | Predictor values | Finite numbers; same length as `y`. |
| `y` | real numeric vector | unit of y | Response values | Finite numbers; not constant. |
| `level` | real numeric scalar | none | Confidence level | Above 0 and below 1. |

**Result:** A struct with `slope`, `slope_lower` and `slope_upper` (unit of y per unit of x) and `intercept` (unit of y). A call with two outputs returns the error detail instead of throwing.

**Errors:** `ricemath:stats:invalid_input`: an input is empty, has a different length, or is outside the limits above. `ricemath:stats:no_value`: a constant `y` or a rank deficient design gives no fit. Use `try/catch`, or request `[value, err]`.

**Example:**

```matlab
t = ricemath.stats.theil_sen([1 2 3 4 5 6], [2.5 4.5 6.5 8 10.5 12], 0.9);
disp([t.slope t.intercept t.slope_lower t.slope_upper]);
```

Output:

```text
   2.0000   0.5000   1.8333   2.0000
```

**Method:** Computed by the ricemath C library function `rm_stats_theil_sen`; the MATLAB name is `theil_sen`. The gateway allocates the buffers of the C call and returns the values in the fields named above.

## Sample tests and data with upper limits

The functions below test samples against one law and estimate a distribution from data with upper limits. Vector inputs come first, then the options. A flag vector holds 1 for a measured value and 0 for a limit. Results with several values are structs. `kaplan_meier` returns vectors padded with zeros after the first `steps` entries.

### kolmogorov_sf

**In plain words:** Find the tail probability of the Kolmogorov limit law. Use the plain form first; add `single` data to compute in single precision.

**Call:** `ricemath.stats.kolmogorov_sf(x)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real scalar | none | Scaled statistic | 0 or more, finite. |

**Result:** A real value in [0, 1]. A call with two outputs returns the error detail instead of throwing.

**Errors:** `ricemath:stats:invalid_input`: an input is outside the limits above, or a flag is not 0 or 1 (the error names the input). `ricemath:stats:no_value`: the result is not defined, for example no value was measured. Use `try/catch`, or request `[value, err]`.

**Example:**

<!-- checked-example -->
```matlab
printf('%.6g\n', ricemath.stats.kolmogorov_sf(1));
```

```text
0.27
```

**Method:** Computed by the ricemath C library function `rm_stats_kolmogorov_sf`; the MATLAB name is `kolmogorov_sf`. The gateway allocates the work buffers of the C call. Flag and size vectors are checked before the call.

### kuiper_sf

**In plain words:** Find the tail probability of the Kuiper limit law. Use the plain form first; add `single` data to compute in single precision.

**Call:** `ricemath.stats.kuiper_sf(x)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real scalar | none | Scaled statistic | 0 or more, finite. |

**Result:** A real value in [0, 1]. A call with two outputs returns the error detail instead of throwing.

**Errors:** `ricemath:stats:invalid_input`: an input is outside the limits above, or a flag is not 0 or 1 (the error names the input). `ricemath:stats:no_value`: the result is not defined, for example no value was measured. Use `try/catch`, or request `[value, err]`.

**Example:**

<!-- checked-example -->
```matlab
printf('%.6g\n', ricemath.stats.kuiper_sf(1));
```

```text
0.822077
```

**Method:** Computed by the ricemath C library function `rm_stats_kuiper_sf`; the MATLAB name is `kuiper_sf`. The gateway allocates the work buffers of the C call. Flag and size vectors are checked before the call.

### kolmogorov_exact_sf

**In plain words:** Find the exact tail probability of the Kolmogorov statistic `d` for `n` values. Use the plain form first; add `single` data to compute in single precision.

**Call:** `ricemath.stats.kolmogorov_exact_sf(n, d)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | integer scalar | count | Number of values | 1 or more. |
| `d` | real scalar | none | Kolmogorov statistic | 0 to 1. |

**Result:** A real value in [0, 1]. A call with two outputs returns the error detail instead of throwing.

**Errors:** `ricemath:stats:invalid_input`: an input is outside the limits above, or a flag is not 0 or 1 (the error names the input). `ricemath:stats:no_value`: the result is not defined, for example no value was measured. Use `try/catch`, or request `[value, err]`.

**Example:**

<!-- checked-example -->
```matlab
printf('%.6g\n', ricemath.stats.kolmogorov_exact_sf(10, 0.3));
```

```text
0.270536
```

**Method:** Computed by the ricemath C library function `rm_stats_kolmogorov_exact_sf`; the MATLAB name is `kolmogorov_exact_sf`. The gateway allocates the work buffers of the C call. Flag and size vectors are checked before the call.

### anderson_darling_sf

**In plain words:** Find the tail probability of the Anderson-Darling limit law. Use the plain form first; add `single` data to compute in single precision.

**Call:** `ricemath.stats.anderson_darling_sf(x, copies)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real scalar | none | Statistic | 0 or more. |
| `copies` | integer scalar | count | Number of copies of the law (the sample count less one) | 1 or more. |

**Result:** A real value in [0, 1]. A call with two outputs returns the error detail instead of throwing.

**Errors:** `ricemath:stats:invalid_input`: an input is outside the limits above, or a flag is not 0 or 1 (the error names the input). `ricemath:stats:no_value`: the result is not defined, for example no value was measured. Use `try/catch`, or request `[value, err]`.

**Example:**

<!-- checked-example -->
```matlab
printf('%.6g\n', ricemath.stats.anderson_darling_sf(1.5, 1));
```

```text
0.176475
```

**Method:** Computed by the ricemath C library function `rm_stats_anderson_darling_sf`; the MATLAB name is `anderson_darling_sf`. The gateway allocates the work buffers of the C call. Flag and size vectors are checked before the call.

### anderson_darling_sf_at

**In plain words:** Find the Anderson-Darling tail probability on a chosen contour position `c`. Use the plain form first; add `single` data to compute in single precision.

**Call:** `ricemath.stats.anderson_darling_sf_at(x, copies, c)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real scalar | none | Statistic | 0 or more. |
| `copies` | integer scalar | count | Number of copies of the law | 1 or more. |
| `c` | real scalar | none | Contour position | Above 0. |

**Result:** A real value in [0, 1]. A call with two outputs returns the error detail instead of throwing.

**Errors:** `ricemath:stats:invalid_input`: an input is outside the limits above, or a flag is not 0 or 1 (the error names the input). `ricemath:stats:no_value`: the result is not defined, for example no value was measured. Use `try/catch`, or request `[value, err]`.

**Example:**

<!-- checked-example -->
```matlab
printf('%.6g\n', ricemath.stats.anderson_darling_sf_at(1.5, 1, 0.5));
```

```text
0.176475
```

**Method:** Computed by the ricemath C library function `rm_stats_anderson_darling_sf_at`; the MATLAB name is `anderson_darling_sf_at`. The gateway allocates the work buffers of the C call. Flag and size vectors are checked before the call.

### ks_one_sample

**In plain words:** Test CDF values of one sample against the uniform law (Kolmogorov-Smirnov). Use the plain form first; add `single` data to compute in single precision.

**Call:** `ricemath.stats.ks_one_sample(cdf_values, method)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `cdf_values` | real numeric vector | none | CDF value of each observation | Each in [0, 1]; copied, so the input keeps its order. |
| `method` | integer scalar | code | 0 exact, 1 asymptotic | 0 or 1. |

**Result:** A struct with `statistic` and `p_value`. A call with two outputs returns the error detail instead of throwing.

**Errors:** `ricemath:stats:invalid_input`: an input is outside the limits above, or a flag is not 0 or 1 (the error names the input). `ricemath:stats:no_value`: the result is not defined, for example no value was measured. Use `try/catch`, or request `[value, err]`.

**Example:**

<!-- checked-example -->
```matlab
r = ricemath.stats.ks_one_sample([0.1 0.4 0.8 0.95], 0);
printf('%.6g %.6g\n', r.statistic, r.p_value);
```

```text
0.3 0.7708
```

**Method:** Computed by the ricemath C library function `rm_stats_ks_one_sample`; the MATLAB name is `ks_one_sample`. The gateway allocates the work buffers of the C call. Flag and size vectors are checked before the call.

### kuiper_one_sample

**In plain words:** Test CDF values of one sample with the Kuiper test. Use the plain form first; add `single` data to compute in single precision.

**Call:** `ricemath.stats.kuiper_one_sample(cdf_values)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `cdf_values` | real numeric vector | none | CDF value of each observation | Each in [0, 1]; copied. |

**Result:** A struct with `statistic` and `p_value`. A call with two outputs returns the error detail instead of throwing.

**Errors:** `ricemath:stats:invalid_input`: an input is outside the limits above, or a flag is not 0 or 1 (the error names the input). `ricemath:stats:no_value`: the result is not defined, for example no value was measured. Use `try/catch`, or request `[value, err]`.

**Example:**

<!-- checked-example -->
```matlab
r = ricemath.stats.kuiper_one_sample([0.1 0.4 0.8 0.95]);
printf('%.6g %.6g\n', r.statistic, r.p_value);
```

```text
0.45 0.923301
```

**Method:** Computed by the ricemath C library function `rm_stats_kuiper_one_sample`; the MATLAB name is `kuiper_one_sample`. The gateway allocates the work buffers of the C call. Flag and size vectors are checked before the call.

### anderson_darling_one_sample

**In plain words:** Test CDF values of one sample with the Anderson-Darling test. Use the plain form first; add `single` data to compute in single precision.

**Call:** `ricemath.stats.anderson_darling_one_sample(cdf_values)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `cdf_values` | real numeric vector | none | CDF value of each observation | Each strictly between 0 and 1; copied. |

**Result:** A struct with `statistic` and `p_value`. A call with two outputs returns the error detail instead of throwing.

**Errors:** `ricemath:stats:invalid_input`: an input is outside the limits above, or a flag is not 0 or 1 (the error names the input). `ricemath:stats:no_value`: the result is not defined, for example no value was measured. Use `try/catch`, or request `[value, err]`.

**Example:**

<!-- checked-example -->
```matlab
r = ricemath.stats.anderson_darling_one_sample([0.1 0.4 0.8 0.95]);
printf('%.6g %.6g\n', r.statistic, r.p_value);
```

```text
0.410481 0.838273
```

**Method:** Computed by the ricemath C library function `rm_stats_anderson_darling_one_sample`; the MATLAB name is `anderson_darling_one_sample`. The gateway allocates the work buffers of the C call. Flag and size vectors are checked before the call.

### ks_two_sample

**In plain words:** Test whether two samples come from one law (Kolmogorov-Smirnov). Use the plain form first; add `single` data to compute in single precision.

**Call:** `ricemath.stats.ks_two_sample(x, y, method)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real numeric vector | unit of x | First sample | Finite; not empty. |
| `y` | real numeric vector | unit of x | Second sample | Finite; not empty. |
| `method` | integer scalar | code | 0 exact, 1 asymptotic | 0 or 1. |

**Result:** A struct with `statistic` and `p_value`. A call with two outputs returns the error detail instead of throwing.

**Errors:** `ricemath:stats:invalid_input`: an input is outside the limits above, or a flag is not 0 or 1 (the error names the input). `ricemath:stats:no_value`: the result is not defined, for example no value was measured. Use `try/catch`, or request `[value, err]`.

**Example:**

<!-- checked-example -->
```matlab
r = ricemath.stats.ks_two_sample([1 2 3 4], [2.5 3.5 5 6 7], 0);
printf('%.6g %.6g\n', r.statistic, r.p_value);
```

```text
0.6 0.285714
```

**Method:** Computed by the ricemath C library function `rm_stats_ks_two_sample`; the MATLAB name is `ks_two_sample`. The gateway allocates the work buffers of the C call. Flag and size vectors are checked before the call.

### kuiper_two_sample

**In plain words:** Test whether two samples come from one law (Kuiper). Use the plain form first; add `single` data to compute in single precision.

**Call:** `ricemath.stats.kuiper_two_sample(x, y)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real numeric vector | unit of x | First sample | Finite; not empty. |
| `y` | real numeric vector | unit of x | Second sample | Finite; not empty. |

**Result:** A struct with `statistic` and `p_value`. A call with two outputs returns the error detail instead of throwing.

**Errors:** `ricemath:stats:invalid_input`: an input is outside the limits above, or a flag is not 0 or 1 (the error names the input). `ricemath:stats:no_value`: the result is not defined, for example no value was measured. Use `try/catch`, or request `[value, err]`.

**Example:**

<!-- checked-example -->
```matlab
r = ricemath.stats.kuiper_two_sample([1 2 3 4], [2.5 3.5 5 6 7]);
printf('%.6g %.6g\n', r.statistic, r.p_value);
```

```text
0.6 0.927588
```

**Method:** Computed by the ricemath C library function `rm_stats_kuiper_two_sample`; the MATLAB name is `kuiper_two_sample`. The gateway allocates the work buffers of the C call. Flag and size vectors are checked before the call.

### anderson_darling_k_sample

**In plain words:** Test whether k samples come from one law (Anderson-Darling); the samples are pooled in `data`. Use the plain form first; add `single` data to compute in single precision.

**Call:** `ricemath.stats.anderson_darling_k_sample(data, sizes)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | real numeric vector | unit of data | All samples one after the other | Finite; no ties across all values is not required. |
| `sizes` | integer vector | count | Length of each sample | Two or more sizes that add up to the length of `data`. |

**Result:** A struct with `statistic`, `mean`, `variance` and `p_value`. A call with two outputs returns the error detail instead of throwing.

**Errors:** `ricemath:stats:invalid_input`: an input is outside the limits above, or a flag is not 0 or 1 (the error names the input). `ricemath:stats:no_value`: the result is not defined, for example no value was measured. Use `try/catch`, or request `[value, err]`.

**Example:**

<!-- checked-example -->
```matlab
r = ricemath.stats.anderson_darling_k_sample([1 2 3.5 4 5 0.2 6], [3 4]);
printf('%.6g %.6g %.6g %.6g\n', r.statistic, r.mean, r.variance, r.p_value);
```

```text
1.29444 1 0.347508 0.207826
```

**Method:** Computed by the ricemath C library function `rm_stats_anderson_darling_k_sample`; the MATLAB name is `anderson_darling_k_sample`. The gateway allocates the work buffers of the C call. Flag and size vectors are checked before the call.

### kaplan_meier

**In plain words:** Estimate how the values of a set with limits are spread, when some values are only known to be above or below a limit. Use this for survival times, detection limits and similar data.

**Call:** `ricemath.stats.kaplan_meier(values, detected, censoring)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | real numeric vector | unit of data | Measured values and limits | Finite; not empty. |
| `detected` | vector of 0 and 1 | flag | 1 for a measured value, 0 for a limit | Same length as `values`; another value is an invalid input. |
| `censoring` | integer scalar | code | 0 right-hand limits, 1 left-hand limits | 0 or 1. |

**Result:** A struct with the vectors `values`, `cdf` and `variance` (padded with zeros after the first `steps` entries), `steps`, `below_first` and `below_first_variance`. A call with two outputs returns the error detail instead of throwing.

**Errors:** `ricemath:stats:invalid_input`: an input is outside the limits above, or a flag is not 0 or 1 (the error names the input). `ricemath:stats:no_value`: the result is not defined, for example no value was measured. Use `try/catch`, or request `[value, err]`.

**Example:**

<!-- checked-example -->
```matlab
r = ricemath.stats.kaplan_meier([1 2 3 4], [1 0 1 1], 0);
printf('%d %.6g %.6g\n', r.steps, r.cdf(1), r.below_first);
```

```text
3 0.25 0
```

**Method:** Computed by the ricemath C library function `rm_stats_kaplan_meier`; the MATLAB name is `kaplan_meier`. The gateway allocates the work buffers of the C call. Flag and size vectors are checked before the call.

### kaplan_meier_at

**In plain words:** Read the estimated share of the population at or below a point from the result of `kaplan_meier`.

**Call:** `ricemath.stats.kaplan_meier_at(steps_values, steps_cdf, t, below_first)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `steps_values` | real numeric vector | unit of data | Step positions | Increasing; same length as `steps_cdf`. |
| `steps_cdf` | real numeric vector | none | Estimate at each step | Same length as `steps_values`. |
| `t` | real scalar | unit of data | Point | Finite. |
| `below_first` | real scalar | none | Estimate below the first step | 0 to 1. |

**Result:** A real value in [0, 1]. A call with two outputs returns the error detail instead of throwing.

**Errors:** `ricemath:stats:invalid_input`: an input is outside the limits above, or a flag is not 0 or 1 (the error names the input). `ricemath:stats:no_value`: the result is not defined, for example no value was measured. Use `try/catch`, or request `[value, err]`.

**Example:**

<!-- checked-example -->
```matlab
printf('%.6g\n', ricemath.stats.kaplan_meier_at([1 2], [0.2 0.5], 1.5, 0));
```

```text
0.2
```

**Method:** Computed by the ricemath C library function `rm_stats_kaplan_meier_at`; the MATLAB name is `kaplan_meier_at`. The gateway allocates the work buffers of the C call. Flag and size vectors are checked before the call.

### kaplan_meier_quantile

**In plain words:** Find the smallest measured value below which a chosen share of the population lies, from the result of `kaplan_meier`. Use 0.5 for the median.

**Call:** `ricemath.stats.kaplan_meier_quantile(steps_values, steps_cdf, p, below_first)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `steps_values` | real numeric vector | unit of data | Step positions | Increasing; same length as `steps_cdf`. |
| `steps_cdf` | real numeric vector | none | Estimate at each step | Same length as `steps_values`. |
| `p` | real scalar | none | Probability | 0 to 1. |
| `below_first` | real scalar | none | Estimate below the first step | 0 to 1. |

**Result:** A real value in the unit of the data. A call with two outputs returns the error detail instead of throwing.

**Errors:** `ricemath:stats:invalid_input`: an input is outside the limits above, or a flag is not 0 or 1 (the error names the input). `ricemath:stats:no_value`: the result is not defined, for example no value was measured. Use `try/catch`, or request `[value, err]`.

**Example:**

<!-- checked-example -->
```matlab
printf('%.6g\n', ricemath.stats.kaplan_meier_quantile([1 2], [0.2 0.5], 0.3, 0));
```

```text
2
```

**Method:** Computed by the ricemath C library function `rm_stats_kaplan_meier_quantile`; the MATLAB name is `kaplan_meier_quantile`. The gateway allocates the work buffers of the C call. Flag and size vectors are checked before the call.

### kaplan_meier_mean

**In plain words:** Estimate the mean of a set of values with limits, with its variance. The mean is a bound when the largest values are limits.

**Call:** `ricemath.stats.kaplan_meier_mean(values, detected, censoring)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | real numeric vector | unit of data | Measured values and limits | Finite; not empty. |
| `detected` | vector of 0 and 1 | flag | 1 for a measured value, 0 for a limit | Same length as `values`. |
| `censoring` | integer scalar | code | 0 right-hand limits, 1 left-hand limits | 0 or 1. |

**Result:** A struct with `mean`, `variance` and `restricted` (1 when the mean is restricted to the largest value). A call with two outputs returns the error detail instead of throwing.

**Errors:** `ricemath:stats:invalid_input`: an input is outside the limits above, or a flag is not 0 or 1 (the error names the input). `ricemath:stats:no_value`: the result is not defined, for example no value was measured. Use `try/catch`, or request `[value, err]`.

**Example:**

<!-- checked-example -->
```matlab
r = ricemath.stats.kaplan_meier_mean([1 2 3 4], [1 0 1 1], 0);
printf('%.6g %.6g %d\n', r.mean, r.variance, r.restricted);
```

```text
2.875 0.363281 0
```

**Method:** Computed by the ricemath C library function `rm_stats_kaplan_meier_mean`; the MATLAB name is `kaplan_meier_mean`. The gateway allocates the work buffers of the C call. Flag and size vectors are checked before the call.

### kaplan_meier_interval

**In plain words:** Give a confidence interval for the estimated share at one point that always stays between 0 and 1.

**Call:** `ricemath.stats.kaplan_meier_interval(cdf, variance, censoring, level)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `cdf` | real scalar | none | Estimate | 0 to 1. |
| `variance` | real scalar | none | Variance of the estimate | 0 or more. |
| `censoring` | integer scalar | code | 0 right-hand limits, 1 left-hand limits | 0 or 1. |
| `level` | real scalar | none | Confidence level | Above 0 and below 1. |

**Result:** A struct with `lower` and `upper`. A call with two outputs returns the error detail instead of throwing.

**Errors:** `ricemath:stats:invalid_input`: an input is outside the limits above, or a flag is not 0 or 1 (the error names the input). `ricemath:stats:no_value`: the result is not defined, for example no value was measured. Use `try/catch`, or request `[value, err]`.

**Example:**

<!-- checked-example -->
```matlab
r = ricemath.stats.kaplan_meier_interval(0.4, 0.02, 0, 0.95);
printf('%.6g %.6g\n', r.lower, r.upper);
```

```text
0.186804 0.716888
```

**Method:** Computed by the ricemath C library function `rm_stats_kaplan_meier_interval`; the MATLAB name is `kaplan_meier_interval`. The gateway allocates the work buffers of the C call. Flag and size vectors are checked before the call.

### logrank_test

**In plain words:** Check whether two groups with limits differ in how their values are spread. Use this to compare survival times or measurements with detection limits.

**Call:** `ricemath.stats.logrank_test(x, x_detected, y, y_detected, censoring, weight, alternative)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real numeric vector | unit of data | First sample | Finite; not empty. |
| `x_detected` | vector of 0 and 1 | flag | 1 for a measured value, 0 for a limit | Same length as `x`. |
| `y` | real numeric vector | unit of data | Second sample | Finite; not empty. |
| `y_detected` | vector of 0 and 1 | flag | 1 for a measured value, 0 for a limit | Same length as `y`. |
| `censoring` | integer scalar | code | 0 right-hand limits, 1 left-hand limits | 0 or 1. |
| `weight` | integer scalar | code | 0 log-rank, 1 Gehan | 0 or 1. |
| `alternative` | integer scalar | code | Side of the test | A valid code of the C library. |

**Result:** A struct with `score`, `variance`, `statistic` and `p_value`. A call with two outputs returns the error detail instead of throwing.

**Errors:** `ricemath:stats:invalid_input`: an input is outside the limits above, or a flag is not 0 or 1 (the error names the input). `ricemath:stats:no_value`: the result is not defined, for example no value was measured. Use `try/catch`, or request `[value, err]`.

**Example:**

<!-- checked-example -->
```matlab
r = ricemath.stats.logrank_test([1 3 5 8], [1 1 0 1], [2 4 6 9], [1 0 1 1], 0, 0, 0);
printf('%.6g %.6g\n', r.statistic, r.p_value);
```

```text
-0.66903 0.503476
```

**Method:** Computed by the ricemath C library function `rm_stats_logrank_test`; the MATLAB name is `logrank_test`. The gateway allocates the work buffers of the C call. Flag and size vectors are checked before the call.

### generalized_kendall

**In plain words:** Measure how two paired variables move together when some values are limits. Use this when one or both variables have detection limits.

**Call:** `ricemath.stats.generalized_kendall(x, x_detected, y, y_detected, x_censoring, y_censoring, alternative)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real numeric vector | unit of x | First sample | Finite; not empty. |
| `x_detected` | vector of 0 and 1 | flag | 1 for a measured value, 0 for a limit | Same length as `x`. |
| `y` | real numeric vector | unit of y | Second sample | Same length as `x`. |
| `y_detected` | vector of 0 and 1 | flag | 1 for a measured value, 0 for a limit | Same length as `y`. |
| `x_censoring` | integer scalar | code | 0 right-hand limits, 1 left-hand limits | 0 or 1. |
| `y_censoring` | integer scalar | code | 0 right-hand limits, 1 left-hand limits | 0 or 1. |
| `alternative` | integer scalar | code | Side of the test | A valid code of the C library. |

**Result:** A struct with `tau`, `score`, `variance`, `statistic` and `p_value`. A call with two outputs returns the error detail instead of throwing.

**Errors:** `ricemath:stats:invalid_input`: an input is outside the limits above, or a flag is not 0 or 1 (the error names the input). `ricemath:stats:no_value`: the result is not defined, for example no value was measured. Use `try/catch`, or request `[value, err]`.

**Example:**

<!-- checked-example -->
```matlab
r = ricemath.stats.generalized_kendall([1 2 3 4 5], [1 1 0 1 1], [2 1 4 3 6], [1 1 1 0 1], 0, 0, 0);
printf('%.6g %.6g\n', r.tau, r.p_value);
```

```text
0.625 0.145515
```

**Method:** Computed by the ricemath C library function `rm_stats_generalized_kendall`; the MATLAB name is `generalized_kendall`. The gateway allocates the work buffers of the C call. Flag and size vectors are checked before the call.

### compare_two_groups

**In plain words:** `compare_two_groups` describes the difference between two independent groups in one record.

**Call:** `r = ricemath.stats.compare_two_groups(x, y, confidence)`.

**Inputs:** `x` and `y` are finite real vectors with at least two values each. `confidence` is a fraction strictly between zero and one. A `single` input selects single precision.

**Result:** A struct with `count_x`, `count_y`, `mean_x`, `mean_y`, `difference` (mean of x minus mean of y), `t`, `df`, `p_two_sided`, `difference_low`, `difference_high`, `cohen_d`, `hedges_g`, `g_low` and `g_high`. The difference and its bounds have the data unit; the other real fields are unitless except the two means. The record contains the interval computed from the standard error; there is no separate measured-input form.

**Errors:** Invalid vectors or confidence return the argument name. Two constant groups cannot give the complete record. Use `[r, err]` to receive the error detail instead of throwing.

**Example:**

<!-- checked-example -->
```matlab
r = ricemath.stats.compare_two_groups([10 12 14], [11 13 15 17], 0.90);
printf('%g %g %g\n', r.count_x, r.count_y, r.difference);
```

```text
3 4 -2
```

**Method:** Calls `rm_stats_compare_two_groups`, joining the Welch test with Cohen's d, Hedges' g and confidence intervals. The gateway calls the same Rust core through the C library.

### compare_paired

**In plain words:** `compare_paired` describes the change in measurements of the same items in one record.

**Call:** `r = ricemath.stats.compare_paired(before, after, confidence)`.

**Inputs:** `before` and `after` are finite real vectors of equal length, with at least two pairs. `confidence` is a fraction strictly between zero and one. A `single` input selects single precision.

**Result:** A struct with `count`, `mean_difference` (after minus before), `sd_difference`, `t`, `df`, `p_two_sided`, `difference_low`, `difference_high`, `effect_dz`, `dz_low` and `dz_high`. The mean difference, its standard deviation and its bounds have the data unit; the remaining real fields are unitless. The record contains the interval computed from the standard error; there is no separate measured-input form.

**Errors:** Unequal lengths, nonfinite observations or invalid confidence return the argument name. Constant differences cannot give the complete record. Use `[r, err]` to receive the error detail instead of throwing.

**Example:**

<!-- checked-example -->
```matlab
r = ricemath.stats.compare_paired([1 2 3 4], [2 2 5 7], 0.90);
printf('%g %g\n', r.count, r.mean_difference);
```

```text
4 1.5
```

**Method:** Calls `rm_stats_compare_paired`, joining the paired t test with the standardized paired effect and confidence intervals. The gateway calls the same Rust core through the C library.

## Errors

`out = ricemath.stats.quantile(data, p, kind)` throws on a C failure. `[out, err] = ricemath.stats.quantile(data, p, kind)` returns
`out = []` and an error struct instead; on success `err` is `[]`. `version()` has no error output.

C error identifiers share the prefix `ricemath:stats:`: `invalid_input`, `no_value`, `null_pointer`, `panic`, `unknown_error`.
Gateway checks (a non-numeric argument, a table that is not 2 by 2, sizes that do not broadcast) throw
`ricemath:stats:invalid_input` even when `err` is requested.

| Error field | Meaning |
|---|---|
| `status` | Complete C status code |
| `kind_name` | C kind name, such as `invalid_input` |
| `code` | The same C status code as a number |
| `set` | Mask of the numeric details present |
| `field` | Core parameter name, possibly empty |
| `reason` | Text copied from the C detail |
| `message` | Text built from kind, field and reason (set by the helper) |
| `expected`, `found`, `index` | `uint64` fields, present only when their mask bits are set |
| `expected_value`, `found_value` | `double` fields, present only when their mask bits are set |

Each call owns its buffers and its detail; no error state is kept between calls.

## Number types

Real results use double (binary64) unless any numeric input is single (binary32).
Single keeps about 7 decimal digits; double keeps about 16.
Use `single(...)` to select single precision in any function section above.
Table counts are nonnegative whole numbers. Their total must be below 2^24 for single or 2^53 for double.

## Accuracy

The core results were compared with exact rational calculations, 60-digit mpmath
calculations and a second independent method. NumPy and SciPy double-precision
results were also compared where their definitions agree.
The [accuracy report](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/validation-report.json) covers each function that has reference rows; `tests/validation_report_coverage.rs` lists the functions that it leaves out, each with a reason.
Its largest error is 1.12 times epsilon times the problem scale, for double-precision kurtosis.
Epsilon is the spacing of stored numbers near one; scale uses the size and sensitivity of the inputs.
The largest single-precision error in that report is 0.844 on this scale.
The report is a measured comparison, not a bound for every possible input.
The binding replay compares results with the core at the same precision, bit for bit.

The same input precision, argument bits and data give the same result bits as the Rust core: the MEX file calls the C library, and
transcendental math goes through `libm`. A `single` input selects the binary32 path, which can differ from the binary64 result. See
[the C API](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/c-api.md) for the bit contract.

## Running percentiles and histograms

`ricemath.stats.running_histogram(edges)` and `ricemath.stats.quantile_sketch(relative_error, min_abs, length)` call the C library with one call for a whole array. They work in double precision. Methods: `push_array(x)`, `push_array_skipping(x)` (returns the number of skipped values), `merge(other)`, `counts()` and `quantile_bins(q)` for the histogram, and `[value, holds] = quantile(q)` for the sketch. A bad argument raises `ricemath:stats:<kind name>`.

```matlab
h = ricemath.stats.running_histogram([0 1 2]);
h.push_array([0.5 1.5 1.7]);
```

The file `ricemath_quantiles_mex.c` holds the buffers that the C state points to; the object frees them. The test `matlab/tests/test_running_quantiles.m` covers these calls.

## Release notes

### Checkout version 0.1.2

Build this integration from a checkout. It has no package-registry release.
All 36 statistics functions are available. They include weighted percentiles,
corrected weighted variances, correlation tests and odds-ratio bounds.

See the [full release notes](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/CHANGELOG.md).

## Help

Report a problem on the [issues page](https://github.com/ricemath/ricemath-descriptive-stats/issues).

## Technical notes

### Package archive

`build_pkg(out_dir, mex_file)` returns `ricemath-descriptive-stats-0.1.2.tar.gz` as an absolute path outside the checkout. It checks that the
package version equals the Cargo version and stages the helper, the `+ricemath` namespace, the MEX file, `DESCRIPTION`, an `INDEX`
written from `tools/matlab/gen_mex.py --list`, and both licence files. The staging folder is removed on return or failure; the archive
stays in `out_dir`, and nothing is written into the checkout. Building needs Python 3; using the package does not. In later sessions
run `pkg load ricemath-descriptive-stats`; remove it with `pkg uninstall ricemath-descriptive-stats`.

### Checks

Run `nice -n 10 tools/gate.sh` from the repository root. Its MATLAB steps are:

- Generated wrappers: `python3 -I tools/matlab/gen_mex.py --check`.
- `mh_style`, `mh_lint` and `mh_metric --ci` over `matlab/`.
- The gateway C lint: GCC warnings and analyzer, clang-tidy and cppcheck over `matlab/src/mex_core.c`.
- The MEX build and every `matlab/tests/test_*.m` through `run_tests()`.
- The replay of the fixture rows (bits, codes and details) from `RICEMATH_STATS_RESULTS`.
- `test_docs.m`: the script, its output, rejection of a changed output line, and every name of `--list`.
- `test_pkg.m`: build, install, load, call and uninstall in a fresh Octave process with a temporary package prefix.

Lint exceptions use `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`; both need a reason.
The Octave tests finish in under one minute.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
