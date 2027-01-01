# ricemath-descriptive-stats

**Languages:** [Rust](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/vb/README.md)

This library helps programs describe a set of numbers and compare two sets.
It finds a typical value and shows how far values differ from one another.
It can also check whether two measurements tend to rise together.
Engineers, scientists and other people who work with measured numbers can use it.
For example, a workshop can compare delivery times from two suppliers and find a typical wait.
You give the numbers to a function, which is a named operation in your program.
The function gives a result or tells you why it cannot give one.

- `no_std`: the crate works without the standard library when you disable the `std` feature.
- No allocation: you give the scratch buffers. A scratch buffer is work space that a function can overwrite.
- No unsafe code with the default features (`#![forbid(unsafe_code)]`).
- `f32` and `f64`: each function accepts the two float types.
- Same bits on every platform: all transcendental math (logarithm, exponential and similar) goes through `libm`.
- One dependency: `libm`.

## Install

For Perl, install with `cpanm Math::RiceMath::Stats@0.1.2`. If the registry does not have this version, build it from the source: see [docs/perl.md](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/perl.md) for the C library setup.

Run this command in your project:

```sh
cargo add ricemath-descriptive-stats
```

Or add this line to the `[dependencies]` section of your `Cargo.toml`:

```toml
ricemath-descriptive-stats = "0.1"
```

For `no_std`, use `ricemath-descriptive-stats = { version = "0.1", default-features = false }`.

Supported versions and platforms:

- The crate needs Rust 1.85 or newer. It uses the 2024 edition.
- The crate gives the same bits on every platform that Rust supports.
- The crate also builds for targets that have no standard library (`no_std`).

Add this line to your Rust file to use the functions. The import name is `ricemath_descriptive_stats`:

```rust
use ricemath_descriptive_stats::{mean, median};
```

### Optional SIMD batches

The `simd` feature is off by default. Enable it in your dependency:

```toml
ricemath-descriptive-stats = { version = "0.1", features = ["simd"] }
```

It can speed up `batch::mean_batch`, `batch::weighted_mean_batch`, and
`batch::pearson_batch` for `f32` and `f64` rows. It uses AVX2 on x86-64 with
`std` and a processor that supports AVX2. It uses NEON on ARM64, also without `std`.
Other targets use the scalar kernel. Each result has the same bits as the scalar functions.
The SIMD kernels contain unsafe code. They keep each row's order of operations.
Gains depend on the function and input size. See the
[measured batch benchmarks](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/benchmarks.md).

## Quick start

The first program gets a result. It calculates a mean, a sample variance, a median and an upper quartile.
It returns `Result<(), ricemath_descriptive_stats::Error>`, and the `?` operator passes input errors to the caller.
`median` and `quantile` sort the slice of the caller in place.

```rust
use ricemath_descriptive_stats::{
    Bias,
    QuantileType,
    mean,
    median,
    quantile,
    variance,
};

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let mut data = [4.0_f64, 1.0, 3.0, 2.0];
    let average = mean(&data)?;
    let sample_variance = variance(&data, Bias::Corrected)?;
    let center = median(&mut data)?;
    let upper_quartile = quantile(
        &mut data,
        0.75,
        QuantileType::Type7,
    )?;
    println!("mean = {average}");
    println!("variance = {sample_variance}");
    println!("median = {center}");
    println!("upper quartile = {upper_quartile}");
    Ok(())
}
```

Printed result:

```text
mean = 2.5
variance = 1.6666666666666667
median = 2.5
upper quartile = 3.25
```

The second program shows an error. The data hold a NaN (not a number), so `mean` returns an `Error`.

```rust
use ricemath_descriptive_stats::mean;

fn main() {
    let data = [1.0_f64, f64::NAN, 3.0];
    match mean(&data) {
        Ok(value) => println!("mean = {value}"),
        Err(error) => println!("error: {error}"),
    }
}
```

Printed result:

```text
error: invalid input data: every value must be finite (no NaN, no infinity)
```

## Functions

Each function has its own section below. Click a name in the index to jump to it.

### Words to know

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

### Common input rules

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

**Number types.** Each function `name` takes `f64`. Where its list row says `native`, the same name also takes `f32`.
Where its row says `rounded`, the `name_ratio` form takes integers and exact ratios, and rounds one time to `f64` at the end.
The ratio result is exact when the true answer is a number that `f64` holds, for example `1.5`.
A 64-bit integer that `f64` cannot hold is an error, not a silent rounding.
The file `docs/number-forms.tsv` has the list of all forms.

Examples, with their outputs:

- `moments::mean(&[1.0_f64, 3.0])` gives `Ok(2.0)`.
- `moments::mean_ratio(&[1_i64, 2], &mut [0.0; 2])` gives `Ok(1.5)`, exact.
- `moments::mean_ratio(&[9_007_199_254_740_993_i64, 1], &mut [0.0; 2])` is an error, because `f64` cannot hold `9007199254740993`.

Option choices:

- `kind`: `QuantileType::Type1` through `Type9` choose the nine Hyndman-Fan quantile rules.
- `bias`: `Bias::Biased` describes the supplied sample; `Bias::Corrected` adjusts for estimating a population.
- `alternative`: `TwoSided` checks either direction, `Less` checks a lower first sample or negative association, and `Greater` checks a higher first sample or positive association.
- `method`: `Method::Exact` counts possible rank outcomes; `Method::Asymptotic` uses a normal approximation with tie adjustment.
- `continuity`: `true` applies the half-step correction to an approximation; `false` omits it, and exact tests ignore it.

### Guides

These guides show which function answers which question:

- [Sort samples, find medians and rank ties](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/guide/sort-median-and-rank-ties.md).
- [Calculate percentiles and interquartile ranges with Hyndman-Fan quantiles](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/guide/hyndman-fan-quantiles.md).
- [Calculate means, variances, skewness and excess kurtosis](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/guide/mean-variance-and-moments.md), also weighted means and variances.
- [Estimate robust location with trimmed means, winsorized means and Hodges-Lehmann](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/guide/robust-location-estimators.md).
- [Estimate robust scale with MAD and Rousseeuw-Croux Sn and Qn](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/guide/median-absolute-deviation-sn-qn.md).
- [Compare samples with Mann-Whitney U and Wilcoxon signed-rank tests](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/guide/mann-whitney-and-wilcoxon-tests.md).
- [Test contingency tables with Fisher's exact test](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/guide/fisher-exact-test.md).
- [Calculate Pearson, Spearman and Kendall tau-b correlations](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/guide/pearson-spearman-kendall-correlations.md).
- [Numbers with an uncertainty](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/guide/numbers-with-an-uncertainty.md)

The [guide index](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/guide/index.md) shows the page for each question. For details of every function, see the [specifications](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/spec/).

### Function index

Uncertainty forms (independent input standard deviations): `location::trimmed_mean_u` and `location::winsorized_mean_u` return a mean and standard deviation in the observation unit. `ecdf_tests::kolmogorov_sf_u`, `kuiper_sf_u`, `anderson_darling_sf_u`, `anderson_darling_sf_at_u`, and `kolmogorov_exact_sf_u` return a dimensionless tail probability and its standard deviation. See [numbers with an uncertainty](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/guide/numbers-with-an-uncertainty.md).

The crate root re-exports all the functions below.
The crate has no units: `U` is the physical unit of your data, for example seconds, and `U²` is its square.
Ranks, probabilities, proportions, weights and correlations have no dimension. `n` is the sample length.
All functions return `Result<_, Error>`. `()` means that the function returns no quantity.

- [`sort_values`](#sort_values): returns `()`; sorted data (U); inputs mutable data (U). IEEE total order; empty input is allowed.
- [`median`](#median): returns Median (U); inputs mutable data (U). Sorts in place; midpoint for an even length.
- [`rank`](#rank): returns `()`; writes ranks (dimensionless); inputs data (U), tie rule, index buffer, rank buffer. Average, min, max, dense or ordinal ties; each buffer needs n elements.
- [`quantile`](#quantile): returns Sample quantile (U); inputs mutable data (U), p (dimensionless), type. Hyndman-Fan types 1–9; sorts in place.
- [`quantile_sorted`](#quantile_sorted): returns Sample quantile (U); inputs ascending data (U), p (dimensionless), type. Checks the sorted input; does not sort.
- [`iqr`](#iqr): returns Interquartile range (U); inputs mutable data (U), quantile type. Q(3/4) − Q(1/4); sorts in place.
- [`mean`](#mean): returns Arithmetic mean (U); inputs data (U). Corrected two-pass mean with compensated sums.
- [`variance`](#variance): returns Variance (U²); inputs data (U), bias rule. Denominator n for Biased, n − 1 for Corrected.
- [`skewness`](#skewness): returns Skewness (dimensionless); inputs data (U), bias rule. Biased g1 or corrected G1; zero spread gives NoValue.
- [`kurtosis`](#kurtosis): returns Excess kurtosis (dimensionless); inputs data (U), bias rule. Biased g2 or corrected G2; normal reference is zero.
- [`weighted_mean`](#weighted_mean): returns Weighted mean (U); inputs data (U), weights (dimensionless). Nonnegative weights with positive sum.
- [`weighted_variance`](#weighted_variance): returns Weighted variance (U²); inputs data (U), weights (dimensionless). Biased form, divided by the sum of weights.
- [`trimmed_mean`](#trimmed_mean): returns Trimmed mean (U); inputs mutable data (U), cut proportion (dimensionless). Removes floor(n × proportion) values per tail; sorts in place.
- [`winsorized_mean`](#winsorized_mean): returns Winsorized mean (U); inputs mutable data (U), cut proportion (dimensionless). Replaces tail values for the calculation; sorts input in place.
- [`hodges_lehmann`](#hodges_lehmann): returns Hodges-Lehmann location (U); inputs data (U), scratch (U). Median of Walsh averages; scratch needs n(n + 1)/2 elements.
- [`mad`](#mad): returns Raw median absolute deviation (U); inputs mutable data (U), scratch (U). Sorts data; scratch needs n elements.
- [`mad_normal`](#mad_normal): returns Normal-consistent MAD (U); inputs mutable data (U), scratch (U). MAD × MAD_NORMAL; sorts data; scratch needs n elements.
- [`sn`](#sn): returns Rousseeuw-Croux Sn scale (U); inputs data (U), scratch (U). Asymptotic normal constant; scratch needs 2n elements.
- [`qn`](#qn): returns Rousseeuw-Croux Qn scale (U); inputs data (U), scratch (U). Asymptotic normal constant; scratch needs n(n − 1)/2 elements.
- [`mann_whitney`](#mann_whitney): returns TestResult: U of first sample, p-value (both dimensionless); inputs x, y (same U), alternative, method, continuity, scratch (U). Independent samples; exact or tie-corrected normal approximation.
- [`wilcoxon`](#wilcoxon): returns TestResult: T+, p-value (both dimensionless); inputs differences (U), zero rule, alternative, method, continuity, scratch (U). Paired differences; Wilcox, Pratt or Zsplit zeros; T+ for every alternative.
- [`t_test_one_sample`](#t_test_one_sample): returns TTestResult; inputs x, mu0, confidence. Student t tests with confidence intervals.
- [`t_test_paired`](#t_test_paired): returns TTestResult; inputs x, y, confidence. Student t tests with confidence intervals.
- [`t_test_two_sample`](#t_test_two_sample): returns TTestResult; inputs x, y, variances, confidence. Student t tests with confidence intervals.
- [`t_test_one_sample_from_summary`](#t_test_one_sample_from_summary): returns TTestResult; inputs mean, sd, n, mu0, confidence. Student t tests with confidence intervals.
- [`t_test_two_sample_from_summary`](#t_test_two_sample_from_summary): returns TTestResult; inputs mean1, sd1, n1, mean2, sd2, n2, variances, confidence. Student t tests with confidence intervals.
- [`ratio_of_means`](#ratio_of_means): returns RatioResult; inputs x, y, variances, confidence. Honest limits for the ratio of two means (Fieller).
- [`ratio_of_means_from_summary`](#ratio_of_means_from_summary): returns RatioResult; inputs mean1, sd1, n1, mean2, sd2, n2, variances, confidence. Honest limits for the ratio of two means (Fieller).
- [`ratio_of_means_paired`](#ratio_of_means_paired): returns RatioResult; inputs x, y, confidence. Honest limits for the ratio of two means (Fieller).
- [`cohen_d`](#cohen_d): returns a unit-free effect size; inputs x, y. Student t tests with confidence intervals.
- [`hedges_g`](#hedges_g): returns a unit-free effect size; inputs x, y. Student t tests with confidence intervals.
- [`anova_one_way`](#anova_one_way): returns AnovaResult: sums of squares (U squared), degrees of freedom, mean squares, F, p-value, effect sizes; inputs groups (same U). One-way analysis of variance; infinite F with zero within variance and different means.
- [`anova_one_way_from_summary`](#anova_one_way_from_summary): returns AnovaResult as for `anova_one_way`; inputs counts, means, standard deviations (U). The same test from a table of summaries.
- [`kruskal_wallis`](#kruskal_wallis): returns KruskalWallisResult: H, degrees of freedom, p-value, tie correction (all dimensionless); inputs groups (same U), scratch (U), order. Rank test of k groups; scratch needs 2N elements, order N.
- [`fisher_exact`](#fisher_exact): returns TestResult: sample odds ratio, p-value (both dimensionless); inputs 2×2 u64 counts (dimensionless), alternative. Fixed margins; zero cells can give an infinite or NaN odds ratio.
- [`chi_square_independence`](#chi_square_independence): returns CategoricalTest: statistic, df, p-value, min_expected (dimensionless); inputs row-major u64 counts, rows, cols, yates. Pearson test; Yates for 2 x 2 only.
- [`expected_counts`](#expected_counts): returns nothing; writes the expected counts into out; inputs row-major u64 counts, rows, cols, out (T).
- [`chi_square_gof`](#chi_square_gof): returns CategoricalTest: statistic, df, p-value, min_expected (dimensionless); inputs u64 observed counts, expected counts (T), estimated_parameters.
- [`chi_square_gof_uniform`](#chi_square_gof_uniform): returns CategoricalTest: statistic, df, p-value, min_expected (dimensionless); inputs u64 observed counts. Expected counts N / k.
- [`g_test_gof`](#g_test_gof): returns CategoricalTest: G, df, p-value, min_expected (dimensionless); inputs u64 observed counts, expected counts (T), estimated_parameters.
- [`g_test_independence`](#g_test_independence): returns CategoricalTest: G, df, p-value, min_expected (dimensionless); inputs row-major u64 counts, rows, cols.
- [`cramers_v`](#cramers_v): returns Cramer's V (dimensionless, 0 to 1); inputs row-major u64 counts, rows, cols.
- [`phi_coefficient`](#phi_coefficient): returns phi (dimensionless, -1 to 1); inputs four u64 counts a, b, c, d of [[a, b], [c, d]].
- [`mcnemar`](#mcnemar): returns TestResult: statistic, p-value (both dimensionless); inputs discordant counts b, c, exact. Chi-square or exact binomial form.
- [`pearson`](#pearson): returns Pearson r (dimensionless); inputs paired x, y (each in its own U). Coefficient only; see `pearson_test` for a p-value.
- [`spearman`](#spearman): returns Spearman rho (dimensionless); inputs paired x, y (each in its own U), scratch. Pearson of tie-averaged ranks; scratch needs 3n elements.
- [`kendall_tau_b`](#kendall_tau_b): returns Kendall tau-b (dimensionless); inputs paired x, y (each in its own U). Tie-adjusted coefficient; quadratic pair counting; no scratch.
- [`kendall_tau_b_merge`](#kendall_tau_b_merge): returns Kendall tau-b (dimensionless); inputs paired x, y (each in its own U), scratch. Same coefficient in O(n log n); scratch needs 3n elements.
- [`pearson_test`](#pearson_test): returns TestResult: Pearson r, p-value (both dimensionless); inputs paired x, y (each in its own U), alternative. Student-t p-value with n − 2 degrees of freedom; n ≥ 3.
- [`spearman_test`](#spearman_test): returns TestResult: Spearman rho, p-value (both dimensionless); inputs paired x, y (each in its own U), alternative, scratch. Asymptotic Student-t p-value; scratch needs 3n elements.
- [`kaplan_meier`](#kaplan_meier): returns KaplanMeier: count of steps, estimate below the first value and its variance (dimensionless); inputs values (U), detected flags, censoring, order, three output slices. Writes the steps in the outputs; no value measured is NoValue.
- [`kaplan_meier_at`](#kaplan_meier_at): returns the estimate at a point (dimensionless); inputs t (U), the step values (U), the step estimates, the estimate below the first value.
- [`kaplan_meier_quantile`](#kaplan_meier_quantile): returns a quantile (U); inputs p in (0, 1), the step values (U), the step estimates, the estimate below the first value. NoValue among the limits.
- [`kaplan_meier_mean`](#kaplan_meier_mean): returns KaplanMeierMean: mean (U), variance (U²), restricted flag; inputs values (U), detected flags, censoring, order. The mean is a bound when restricted.
- [`kaplan_meier_interval`](#kaplan_meier_interval): returns CensoredInterval: low and high (dimensionless); inputs estimate, variance, censoring, level. The interval stays inside 0 and 1.
- [`logrank_test`](#logrank_test): returns LogrankResult: score, variance, statistic, p-value (dimensionless); inputs two samples (U) with flags, censoring, weight, alternative, order. Normal tail; zero variance is NoValue.
- [`generalized_kendall`](#generalized_kendall): returns CensoredKendall: tau, score, variance, statistic, p-value (dimensionless); inputs paired x, y (each in its own U) with flags and censoring, alternative. Time n², no work memory.
- [`fisher_conditional_odds_ratio`](#fisher_conditional_odds_ratio): returns Conditional maximum-likelihood odds ratio (dimensionless); inputs 2×2 u64 counts (dimensionless). Zero or infinity at the support ends; NaN for a zero margin.
- [`fisher_odds_ratio_interval`](#fisher_odds_ratio_interval): returns (lower, upper) odds-ratio bounds (dimensionless); inputs 2×2 u64 counts, confidence (dimensionless), alternative. Exact conditional interval; one-sided bounds for Less or Greater.
- [`p_adjust`](#p_adjust): returns adjusted p-values (unit-free, each in [0, 1]); inputs p, method, output and work slices. Seven methods; Hochberg needs independent tests or positive dependence.
- [`reject`](#reject): returns count of rejected tests (integer); inputs p, alpha in (0, 1), method, output flags and work slice. Applies the step rule of the method directly.
- [`hodges_lehmann_shift`](#hodges_lehmann_shift): returns Two-sample Hodges-Lehmann shift (U); inputs x, y (same U), scratch (U). Median of all x[i] − y[j]; scratch needs mn elements.
- [`weighted_variance_frequency`](#weighted_variance_frequency): returns Weighted variance (U²); inputs data (U), frequency weights (dimensionless). Divides by the sum of weights minus one.
- [`weighted_variance_reliability`](#weighted_variance_reliability): returns Weighted variance (U²); inputs data (U), reliability weights (dimensionless). Divides by W − Σw²/W.
- [`weighted_quantile`](#weighted_quantile): returns Weighted quantile (U); inputs mutable data (U), mutable weights, p (dimensionless). Inverted weighted CDF; sorts both slices in place.
- [`weighted_quantile_sorted`](#weighted_quantile_sorted): returns Weighted quantile (U); inputs ascending data (U), weights, p (dimensionless). Checks the sorted input; does not sort.
- [`weighted_median`](#weighted_median): returns Weighted median (U); inputs mutable data (U), mutable weights. Weighted quantile at p = 1/2; sorts both slices in place.

Two more groups have sections below:

- Choose a quantile rule by number: [`from_number`](#from_number) and [`number`](#number).
- Methods of the `Float` trait: [`from_f64`](#from_f64), [`to_f64`](#to_f64), [`abs`](#abs), [`min`](#min), [`max`](#max), [`floor`](#floor), [`mul_add`](#mul_add), [`sqrt`](#sqrt), [`exp`](#exp), [`ln`](#ln), [`ln_gamma`](#ln_gamma), [`erfc`](#erfc), [`total_cmp`](#total_cmp), [`is_nan`](#is_nan), [`is_finite`](#is_finite).

#### Order and ranks
- [`f_test_variances`](#f_test_variances): returns F statistic, degrees of freedom and three p-values (unit-free); inputs two samples x, y (each in its own U). Tests equal variances; sensitive to data that are not bell-shaped.
- [`levene`](#levene): returns W, degrees of freedom and p (unit-free); inputs groups (U), centre, work. Tests equal variances with a mean, median or trimmed-mean centre.
- [`brown_forsythe`](#brown_forsythe): returns W, degrees of freedom and p (unit-free); inputs groups (U), work. The Levene test with the median.
- [`bartlett`](#bartlett): returns T, degrees of freedom and p (unit-free); inputs groups (U). Tests equal variances; sensitive to data that are not bell-shaped.
- [`bartlett_from_summary`](#bartlett_from_summary): returns T, degrees of freedom and p (unit-free); inputs sizes n and variances (U squared). Bartlett's test from summaries.

### `sort_values`

**In plain words:** Put measurements in order from smallest to largest. Use this before you inspect a list or call a function that needs sorted values.

**Call:**

```rust
pub fn sort_values<T: Float>(data: &mut [T]) -> Result<(), Error>
```

**Inputs:**

- `data`: type `&mut [T]`; unit U; meaning: values in U; limits: zero or more finite values, subject to the common count limit.

**Result:** type `Result<(), Error>`. No value; it sorts `data` in place, with negative zero before positive zero.

**Errors:**

- A common data rule is broken (see [Common input rules](#common-input-rules)).
- The error message names the cause. Correct the input that it names, then call the function again.

**Types:** `Error` has two variants. `Error::InvalidInput { name, reason }` names the bad argument (`name`) and says what is wrong (`reason`). `Error::NoValue { reason }` says that the inputs are valid but the result has no finite value. `Error` is `#[non_exhaustive]`, implements `Display` and `core::error::Error`, and is `Copy`.

**Example:**

```rust
use ricemath_descriptive_stats::sort_values;

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let mut data = [3.0_f64, 1.0, 2.0];
    sort_values(&mut data)?;
    println!("{data:?}");
    Ok(())
}
```

Printed result:

```text
[1.0, 2.0, 3.0]
```

**Method:** Check the input, then sort by the total order of floating-point values.

### `median`

**In plain words:** Find a typical middle value. Use this when a few very large or small measurements could distort an average.

**Call:**

```rust
pub fn median<T: Float>(data: &mut [T]) -> Result<T, Error>
```

**Inputs:**

- `data`: type `&mut [T]`; unit U; meaning: values in U; limits: at least one finite value, subject to the common count limit.

**Result:** type `Result<T, Error>`. The median in U; it sorts `data` in place.

**Errors:**

- A common data rule is broken (see [Common input rules](#common-input-rules)).
- The error message names the cause. Correct the input that it names, then call the function again.

**Example:**

```rust
use ricemath_descriptive_stats::median;

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let mut data = [4.0_f64, 1.0, 3.0, 2.0];
    println!("{}", median(&mut data)?);
    Ok(())
}
```

Printed result:

```text
2.5
```

**Method:** Sort the data and select the middle value or the midpoint of the two middle values.

### `rank`

**In plain words:** Find where each measurement stands in a sorted list. Choose how equal values share their positions.

**Call:**

```rust
pub fn rank<T: Float>(
    data: &[T],
    method: TieMethod,
    order: &mut [usize],
    out: &mut [T],
) -> Result<(), Error>
```

**Inputs:**

- `data`: type `&[T]`; unit U; meaning: values in U; limits: at least one finite value, subject to the common count limit.
- `method`: type `TieMethod`; unit none; meaning: unit-free `TieMethod::Average`, `Min`, `Max`, `Dense` or `Ordinal`; limits: none beyond the common input rules.
- `order`: type `&mut [usize]`; unit none; meaning: writable index storage, at least n elements; limits: no unit.
- `out`: type `&mut [T]`; unit none; meaning: writable rank storage, at least n elements; limits: no unit.

**Result:** type `Result<(), Error>`. No return value; `out[..n]` holds unit-free ranks starting at 1, and `order[..n]` holds sorted input positions. Data stay unchanged. Average shares the mean rank; Min and Max share the end ranks; Dense uses consecutive group ranks; Ordinal breaks ties by input position.

**Errors:**

- A common data rule is broken (see [Common input rules](#common-input-rules)).
- Either output buffer is too short.
- The error message names the cause. Correct the input that it names, then call the function again.

**Types:** `TieMethod` chooses the rank of equal values: `Average` (mean of the tie group), `Min` (lowest rank), `Max` (highest rank), `Dense` (consecutive ranks for distinct values) or `Ordinal` (distinct ranks in input order).

**Example:**

```rust
use ricemath_descriptive_stats::{TieMethod, rank};

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let data = [10.0_f64, 20.0, 10.0, 30.0];
    let mut order = [0_usize; 4];
    let mut out = [0.0_f64; 4];
    rank(&data, TieMethod::Average, &mut order, &mut out)?;
    println!("{out:?}");
    Ok(())
}
```

Printed result:

```text
[1.5, 3.0, 1.5, 4.0]
```

**Method:** Sort input positions and assign ranks to each group of equal values.

#### Quantiles and middle spread

### `quantile`

**In plain words:** Find a value at a chosen point in a sorted sample. Use this for a delivery-time percentile or a lower or upper quartile.

**Call:**

```rust
pub fn quantile<T: Float>(
    data: &mut [T],
    p: T,
    kind: QuantileType,
) -> Result<T, Error>
```

**Inputs:**

- `data`: type `&mut [T]`; unit U; meaning: values in U; limits: at least one finite value, subject to the common count limit.
- `p`: type `T`; unit none; meaning: a unit-free fraction; limits: finite and in [0, 1].
- `kind`: type `QuantileType`; unit none; meaning: a unit-free quantile rule, `Type1` through `Type9`; limits: none beyond the common input rules.

**Result:** type `Result<T, Error>`. A quantile in U. It sorts `data` in place.

**Errors:**

- A common data rule is broken (see [Common input rules](#common-input-rules)).
- The probability is invalid.
- The error message names the cause. Correct the input that it names, then call the function again.

**Types:** `QuantileType` has nine variants, `Type1` to `Type9`, the sample quantile rules of Hyndman and Fan. `Type7` is the default of numpy and of many spreadsheets. `QuantileType::from_number` and `QuantileType::number` change between a variant and its number.

**Example:**

```rust
use ricemath_descriptive_stats::{QuantileType, quantile};

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let mut data = [4.0_f64, 1.0, 3.0, 2.0];
    println!("{}", quantile(&mut data, 0.75, QuantileType::Type7)?);
    Ok(())
}
```

Printed result:

```text
3.25
```

**Method:** Select or interpolate sorted values using the chosen Hyndman-Fan rule.

### `quantile_sorted`

**In plain words:** Find a percentile when your measurements are already in order. This avoids sorting them again.

**Call:**

```rust
pub fn quantile_sorted<T: Float>(
    sorted: &[T],
    p: T,
    kind: QuantileType,
) -> Result<T, Error>
```

**Inputs:**

- `sorted`: type `&[T]`; unit U; meaning: values in U; limits: at least one finite value, subject to the common count limit. Values must be in increasing order.
- `p`: type `T`; unit none; meaning: a unit-free fraction; limits: finite and in [0, 1].
- `kind`: type `QuantileType`; unit none; meaning: a unit-free quantile rule, `Type1` through `Type9`; limits: none beyond the common input rules.

**Result:** type `Result<T, Error>`. A quantile in U. The input stays unchanged.

**Errors:**

- A common data rule is broken (see [Common input rules](#common-input-rules)).
- The probability is invalid.
- The input is not in increasing order.
- The error message names the cause. Correct the input that it names, then call the function again.

**Example:**

```rust
use ricemath_descriptive_stats::{QuantileType, quantile_sorted};

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let sorted = [1.0_f64, 2.0, 3.0, 4.0];
    println!(
        "{}",
        quantile_sorted(&sorted, 0.25, QuantileType::Type7)?
    );
    Ok(())
}
```

Printed result:

```text
1.75
```

**Method:** Select or interpolate sorted values using the chosen Hyndman-Fan rule.

### `iqr`

**In plain words:** Measure the width of the middle half of your measurements. Use this to describe spread when extreme values are a concern.

**Call:**

```rust
pub fn iqr<T: Float>(
    data: &mut [T],
    kind: QuantileType,
) -> Result<T, Error>
```

**Inputs:**

- `data`: type `&mut [T]`; unit U; meaning: values in U; limits: at least one finite value, subject to the common count limit.
- `kind`: type `QuantileType`; unit none; meaning: a unit-free quantile rule, `Type1` through `Type9`; limits: none beyond the common input rules.

**Result:** type `Result<T, Error>`. The interquartile range in U; it sorts `data` in place.

**Errors:**

- A common data rule is broken (see [Common input rules](#common-input-rules)).
- The calculated result is not finite.
- The error message names the cause. Correct the input that it names, then call the function again.

**Example:**

```rust
use ricemath_descriptive_stats::{QuantileType, iqr};

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let mut data = [4.0_f64, 1.0, 3.0, 2.0];
    println!("{}", iqr(&mut data, QuantileType::Type7)?);
    Ok(())
}
```

Printed result:

```text
1.5
```

**Method:** Subtract the lower quartile from the upper quartile using the chosen rule.

### `weighted_quantile`

**In plain words:** Find a percentile when observations have different weights. Use this when some observations must count more than others.

**Call:**

```rust
pub fn weighted_quantile<T: Float>(
    data: &mut [T],
    weights: &mut [T],
    p: T,
) -> Result<T, Error>
```

**Inputs:**

- `data`: type `&mut [T]`; unit U; meaning: values in U; limits: at least one finite value, subject to the common count limit.
- `weights`: type `&mut [T]`; unit none; meaning: unit-free contributions, one per data value; limits: finite and nonnegative, with a positive finite sum.
- `p`: type `T`; unit none; meaning: a unit-free fraction; limits: finite and in [0, 1].

**Result:** type `Result<T, Error>`. A selected data value in U; zero-weight values are never selected. It sorts data and matching weights in place.

**Errors:**

- A common data rule is broken (see [Common input rules](#common-input-rules)).
- A weight rule is broken.
- The probability is invalid.
- The error message names the cause. Correct the input that it names, then call the function again.

**Example:**

```rust
use ricemath_descriptive_stats::weighted_quantile;

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let mut data = [1.0_f64, 2.0, 3.0, 4.0];
    let mut weights = [1.0_f64, 1.0, 1.0, 5.0];
    println!("{}", weighted_quantile(&mut data, &mut weights, 0.5)?);
    Ok(())
}
```

Printed result:

```text
4
```

**Method:** Select the first positive-weight value whose accumulated weight reaches the requested fraction.

### `weighted_quantile_sorted`

**In plain words:** Find a percentile when observations have different weights. Use this when some observations must count more than others.

**Call:**

```rust
pub fn weighted_quantile_sorted<T: Float>(
    sorted: &[T],
    weights: &[T],
    p: T,
) -> Result<T, Error>
```

**Inputs:**

- `sorted`: type `&[T]`; unit U; meaning: values in U; limits: at least one finite value, subject to the common count limit. Values must be in increasing order.
- `weights`: type `&[T]`; unit none; meaning: unit-free contributions, one per data value; limits: finite and nonnegative, with a positive finite sum.
- `p`: type `T`; unit none; meaning: a unit-free fraction; limits: finite and in [0, 1].

**Result:** type `Result<T, Error>`. A selected data value in U; zero-weight values are never selected. Both inputs stay unchanged.

**Errors:**

- A common data rule is broken (see [Common input rules](#common-input-rules)).
- A weight rule is broken.
- The probability is invalid.
- Values are not sorted.
- The error message names the cause. Correct the input that it names, then call the function again.

**Example:**

```rust
use ricemath_descriptive_stats::weighted_quantile_sorted;

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let sorted = [1.0_f64, 2.0, 3.0, 4.0];
    let weights = [1.0_f64, 1.0, 1.0, 5.0];
    println!("{}", weighted_quantile_sorted(&sorted, &weights, 0.5)?);
    Ok(())
}
```

Printed result:

```text
4
```

**Method:** Select the first positive-weight value whose accumulated weight reaches the requested fraction.

### `weighted_median`

**In plain words:** Find a middle value when observations have different weights. Use this when some observations must count more than others.

**Call:**

```rust
pub fn weighted_median<T: Float>(
    data: &mut [T],
    weights: &mut [T],
) -> Result<T, Error>
```

**Inputs:**

- `data`: type `&mut [T]`; unit U; meaning: values in U; limits: at least one finite value, subject to the common count limit.
- `weights`: type `&mut [T]`; unit none; meaning: unit-free contributions, one per data value; limits: finite and nonnegative, with a positive finite sum.

**Result:** type `Result<T, Error>`. A selected data value in U; zero-weight values are never selected. It sorts data and matching weights in place.

**Errors:**

- A common data rule is broken (see [Common input rules](#common-input-rules)).
- A weight rule is broken.
- The error message names the cause. Correct the input that it names, then call the function again.

**Example:**

```rust
use ricemath_descriptive_stats::weighted_median;

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let mut data = [1.0_f64, 2.0, 3.0, 4.0];
    let mut weights = [1.0_f64, 1.0, 1.0, 5.0];
    println!("{}", weighted_median(&mut data, &mut weights)?);
    Ok(())
}
```

Printed result:

```text
4
```

**Method:** Select the first positive-weight value whose accumulated weight reaches the requested fraction of one half.

#### Means and moments

### `mean`

**In plain words:** Find the average measurement. Use this to describe the overall level when all observations should count equally.

**Call:**

```rust
pub fn mean<T: Float>(data: &[T]) -> Result<T, Error>
```

**Inputs:**

- `data`: type `&[T]`; unit U; meaning: values in U; limits: at least one finite value, subject to the common count limit.

**Result:** type `Result<T, Error>`. The arithmetic mean in U; data stay unchanged.

**Errors:**

- A common data rule is broken (see [Common input rules](#common-input-rules)).
- The calculated result is not finite.
- The error message names the cause. Correct the input that it names, then call the function again.

**Example:**

```rust
use ricemath_descriptive_stats::mean;

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let data = [4.0_f64, 1.0, 3.0, 2.0];
    println!("{}", mean(&data)?);
    Ok(())
}
```

Printed result:

```text
2.5
```

**Method:** Sum with rounding compensation and correct the mean in a second pass.

### `variance`

**In plain words:** Measure how widely your measurements vary around their average. Use the corrected choice to estimate spread in a larger population.

**Call:**

```rust
pub fn variance<T: Float>(data: &[T], bias: Bias) -> Result<T, Error>
```

**Inputs:**

- `data`: type `&[T]`; unit U; meaning: values in U; limits: at least one finite value, subject to the common count limit. With `Corrected`, at least 2 values are required.
- `bias`: type `Bias`; unit none; meaning: the unit-free choice `Biased` or `Corrected`; limits: none beyond the common input rules.

**Result:** type `Result<T, Error>`. The variance in U squared; constant data give zero. Data stay unchanged.

**Errors:**

- A common data rule is broken (see [Common input rules](#common-input-rules)).
- The calculated result is not finite.
- The error message names the cause. Correct the input that it names, then call the function again.

**Types:** `Bias` has two variants. `Biased` divides by `n`. `Corrected` uses the bias-corrected estimator: variance divided by `n - 1`, and the adjusted skewness and excess kurtosis.

**Example:**

```rust
use ricemath_descriptive_stats::{Bias, variance};

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let data = [4.0_f64, 1.0, 3.0, 2.0];
    println!("{}", variance(&data, Bias::Corrected)?);
    Ok(())
}
```

Printed result:

```text
1.6666666666666667
```

**Method:** Use corrected two-pass squared distances from the mean.

### `skewness`

**In plain words:** Check whether one side of your measurements stretches farther than the other. Use this to describe an uneven distribution.

**Call:**

```rust
pub fn skewness<T: Float>(data: &[T], bias: Bias) -> Result<T, Error>
```

**Inputs:**

- `data`: type `&[T]`; unit U; meaning: values in U; limits: at least one finite value, subject to the common count limit. With `Corrected`, at least 3 values are required.
- `bias`: type `Bias`; unit none; meaning: the unit-free choice `Biased` or `Corrected`; limits: none beyond the common input rules.

**Result:** type `Result<T, Error>`. Unit-free skewness; positive values indicate a longer upper side. Data stay unchanged.

**Errors:**

- A common data rule is broken (see [Common input rules](#common-input-rules)).
- The calculated result is not finite.
- Zero spread prevents this result.
- The error message names the cause. Correct the input that it names, then call the function again.

**Example:**

```rust
use ricemath_descriptive_stats::{Bias, skewness};

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let data = [1.0_f64, 2.0, 3.0, 10.0];
    println!("{}", skewness(&data, Bias::Biased)?);
    Ok(())
}
```

Printed result:

```text
1.0182337649086286
```

**Method:** Use scaled third and second moments, with the selected bias adjustment.

### `kurtosis`

**In plain words:** Measure how strongly the tails of your measurements differ from a bell-shaped distribution. Use this to describe the influence of unusually distant values.

**Call:**

```rust
pub fn kurtosis<T: Float>(data: &[T], bias: Bias) -> Result<T, Error>
```

**Inputs:**

- `data`: type `&[T]`; unit U; meaning: values in U; limits: at least one finite value, subject to the common count limit. With `Corrected`, at least 4 values are required.
- `bias`: type `Bias`; unit none; meaning: the unit-free choice `Biased` or `Corrected`; limits: none beyond the common input rules.

**Result:** type `Result<T, Error>`. Unit-free excess kurtosis; a normal distribution has reference value zero. Data stay unchanged.

**Errors:**

- A common data rule is broken (see [Common input rules](#common-input-rules)).
- The calculated result is not finite.
- Zero spread prevents this result.
- The error message names the cause. Correct the input that it names, then call the function again.

**Example:**

```rust
use ricemath_descriptive_stats::{Bias, kurtosis};

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let data = [1.0_f64, 2.0, 3.0, 4.0, 10.0];
    println!("{}", kurtosis(&data, Bias::Biased)?);
    Ok(())
}
```

Printed result:

```text
-0.2120000000000002
```

**Method:** Use scaled fourth and second moments, with the selected bias adjustment.

### `weighted_mean`

**In plain words:** Find an average when observations have different weights. Use this when some measurements must contribute more than others.

**Call:**

```rust
pub fn weighted_mean<T: Float>(
    data: &[T],
    weights: &[T],
) -> Result<T, Error>
```

**Inputs:**

- `data`: type `&[T]`; unit U; meaning: values in U; limits: at least one finite value, subject to the common count limit.
- `weights`: type `&[T]`; unit none; meaning: unit-free contributions, one per data value; limits: finite and nonnegative, with a positive finite sum.

**Result:** type `Result<T, Error>`. The weighted mean in U. Data stay unchanged.

**Errors:**

- A common data rule is broken (see [Common input rules](#common-input-rules)).
- The calculated result is not finite.
- A weight rule is broken.
- The error message names the cause. Correct the input that it names, then call the function again.

**Example:**

```rust
use ricemath_descriptive_stats::weighted_mean;

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let data = [4.0_f64, 1.0, 3.0, 2.0];
    let weights = [1.0_f64, 1.0, 1.0, 5.0];
    println!("{}", weighted_mean(&data, &weights)?);
    Ok(())
}
```

Printed result:

```text
2.25
```

**Method:** Use compensated weighted sums and a second correction pass.

### `weighted_variance`

**In plain words:** Measure spread when observations have different weights. Use this to describe the supplied weighted data without a sample correction.

**Call:**

```rust
pub fn weighted_variance<T: Float>(
    data: &[T],
    weights: &[T],
) -> Result<T, Error>
```

**Inputs:**

- `data`: type `&[T]`; unit U; meaning: values in U; limits: at least one finite value, subject to the common count limit.
- `weights`: type `&[T]`; unit none; meaning: unit-free contributions, one per data value; limits: finite and nonnegative, with a positive finite sum.

**Result:** type `Result<T, Error>`. The weighted variance in U squared. Data stay unchanged.

**Errors:**

- A common data rule is broken (see [Common input rules](#common-input-rules)).
- The calculated result is not finite.
- A weight rule is broken.
- The error message names the cause. Correct the input that it names, then call the function again.

**Example:**

```rust
use ricemath_descriptive_stats::weighted_variance;

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let data = [4.0_f64, 1.0, 3.0, 2.0];
    let weights = [1.0_f64, 1.0, 1.0, 5.0];
    println!("{}", weighted_variance(&data, &weights)?);
    Ok(())
}
```

Printed result:

```text
0.6875
```

**Method:** Divide the weighted squared distances from the weighted mean by the total weight.

### `weighted_variance_frequency`

**In plain words:** Estimate spread when weights describe how often observations occur. Use this for data collected as values and counts.

**Call:**

```rust
pub fn weighted_variance_frequency<T: Float>(
    data: &[T],
    weights: &[T],
) -> Result<T, Error>
```

**Inputs:**

- `data`: type `&[T]`; unit U; meaning: values in U; limits: at least one finite value, subject to the common count limit.
- `weights`: type `&[T]`; unit none; meaning: unit-free contributions, one per data value; limits: finite and nonnegative, with a positive finite sum. Real, noninteger weights are also accepted.

**Result:** type `Result<T, Error>`. The weighted variance in U squared. Data stay unchanged.

**Errors:**

- A common data rule is broken (see [Common input rules](#common-input-rules)).
- The calculated result is not finite.
- A weight rule is broken.
- The total weight is at most one.
- The error message names the cause. Correct the input that it names, then call the function again.

**Example:**

```rust
use ricemath_descriptive_stats::weighted_variance_frequency;

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let data = [4.0_f64, 1.0, 3.0, 2.0];
    let weights = [1.0_f64, 2.0, 2.0, 3.0];
    println!("{}", weighted_variance_frequency(&data, &weights)?);
    Ok(())
}
```

Printed result:

```text
1.0714285714285714
```

**Method:** Divide weighted squared distances by the total weight minus one.

### `weighted_variance_reliability`

**In plain words:** Estimate spread when weights describe the relative reliability of measurements. Use this when more reliable measurements have more influence.

**Call:**

```rust
pub fn weighted_variance_reliability<T: Float>(
    data: &[T],
    weights: &[T],
) -> Result<T, Error>
```

**Inputs:**

- `data`: type `&[T]`; unit U; meaning: values in U; limits: at least one finite value, subject to the common count limit.
- `weights`: type `&[T]`; unit none; meaning: unit-free contributions, one per data value; limits: finite and nonnegative, with a positive finite sum.

**Result:** type `Result<T, Error>`. The weighted variance in U squared. Data stay unchanged.

**Errors:**

- A common data rule is broken (see [Common input rules](#common-input-rules)).
- The calculated result is not finite.
- A weight rule is broken.
- The corrected denominator is nonpositive or nonfinite, including when only one weight is nonzero.
- The error message names the cause. Correct the input that it names, then call the function again.

**Example:**

```rust
use ricemath_descriptive_stats::weighted_variance_reliability;

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let data = [4.0_f64, 1.0, 3.0, 2.0];
    let weights = [1.0_f64, 2.0, 2.0, 3.0];
    println!("{}", weighted_variance_reliability(&data, &weights)?);
    Ok(())
}
```

Printed result:

```text
1.3043478260869565
```

**Method:** Adjust the weighted variance denominator using the sum of squared weights.

#### Typical values with less influence from extremes

### `trimmed_mean`

**In plain words:** Find an average after removing the smallest and largest observations. Use this to reduce the effect of extreme values.

**Call:**

```rust
pub fn trimmed_mean<T: Float>(
    data: &mut [T],
    proportion: T,
) -> Result<T, Error>
```

**Inputs:**

- `data`: type `&mut [T]`; unit U; meaning: values in U; limits: at least one finite value, subject to the common count limit.
- `proportion`: type `T`; unit none; meaning: unit-free fraction to cut from each end; limits: finite, at least 0 and below 0.5.

**Result:** type `Result<T, Error>`. A mean in U; it sorts `data` in place.

**Errors:**

- A common data rule is broken (see [Common input rules](#common-input-rules)).
- The calculated result is not finite.
- The cut proportion is invalid.
- The error message names the cause. Correct the input that it names, then call the function again.

**Example:**

```rust
use ricemath_descriptive_stats::trimmed_mean;

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let mut data = [1.0_f64, 2.0, 3.0, 4.0, 100.0];
    println!("{}", trimmed_mean(&mut data, 0.2)?);
    Ok(())
}
```

Printed result:

```text
3
```

**Method:** Sort and remove the chosen count at each end before averaging.

### `winsorized_mean`

**In plain words:** Find an average after limiting the effect of the smallest and largest observations. Use this when you want to keep the observation count.

**Call:**

```rust
pub fn winsorized_mean<T: Float>(
    data: &mut [T],
    proportion: T,
) -> Result<T, Error>
```

**Inputs:**

- `data`: type `&mut [T]`; unit U; meaning: values in U; limits: at least one finite value, subject to the common count limit.
- `proportion`: type `T`; unit none; meaning: unit-free fraction to cut from each end; limits: finite, at least 0 and below 0.5.

**Result:** type `Result<T, Error>`. A mean in U; it sorts `data` in place.

**Errors:**

- A common data rule is broken (see [Common input rules](#common-input-rules)).
- The calculated result is not finite.
- The cut proportion is invalid.
- The error message names the cause. Correct the input that it names, then call the function again.

**Example:**

```rust
use ricemath_descriptive_stats::winsorized_mean;

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let mut data = [1.0_f64, 2.0, 3.0, 4.0, 100.0];
    println!("{}", winsorized_mean(&mut data, 0.2)?);
    Ok(())
}
```

Printed result:

```text
3
```

**Method:** Sort and replace each tail value by the nearest retained value before averaging.

### `hodges_lehmann`

**In plain words:** Find a typical value from the centres of pairs of observations. Use this as an alternative to the mean when extremes are a concern.

**Call:**

```rust
pub fn hodges_lehmann<T: Float>(
    data: &[T],
    scratch: &mut [T],
) -> Result<T, Error>
```

**Inputs:**

- `data`: type `&[T]`; unit U; meaning: values in U; limits: at least one finite value, subject to the common count limit.
- `scratch`: type `&mut [T]`; unit U; meaning: writable storage in U; limits: at least n * (n + 1) / 2 elements.

**Result:** type `Result<T, Error>`. The median of all pair midpoints in U, including each value paired with itself; data stay unchanged.

**Errors:**

- A common data rule is broken (see [Common input rules](#common-input-rules)).
- The pair count overflows or reaches the common count limit, or scratch is too short.
- The error message names the cause. Correct the input that it names, then call the function again.

**Example:**

```rust
use ricemath_descriptive_stats::hodges_lehmann;

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let data = [4.0_f64, 1.0, 3.0, 2.0];
    let mut scratch = [0.0_f64; 10];
    println!("{}", hodges_lehmann(&data, &mut scratch)?);
    Ok(())
}
```

Printed result:

```text
2.5
```

**Method:** Build all pair midpoints in scratch and take their median.

### `hodges_lehmann_shift`

**In plain words:** Estimate how far one group lies above another. Use this to describe a difference in typical values with less influence from extremes.

**Call:**

```rust
pub fn hodges_lehmann_shift<T: Float>(
    x: &[T],
    y: &[T],
    scratch: &mut [T],
) -> Result<T, Error>
```

**Inputs:**

- `x`: type `&[T]`; unit U; meaning: nonempty finite samples in the same unit U, under the common count limit; limits: none beyond the common input rules.
- `y`: type `&[T]`; unit U; meaning: nonempty finite samples in the same unit U, under the common count limit; limits: none beyond the common input rules.
- `scratch`: type `&mut [T]`; unit U; meaning: writable storage in U; limits: at least x.len() * y.len() elements.

**Result:** type `Result<T, Error>`. The median difference x minus y in U; a positive value places x above y. Inputs stay unchanged.

**Errors:**

- A common data rule is broken (see [Common input rules](#common-input-rules)).
- The calculated result is not finite.
- The difference count overflows or reaches the common count limit, a difference is nonfinite, or scratch is too short.
- The error message names the cause. Correct the input that it names, then call the function again.

**Example:**

```rust
use ricemath_descriptive_stats::hodges_lehmann_shift;

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let x = [5.0_f64, 6.0, 7.0];
    let y = [1.0_f64, 2.0, 4.0];
    let mut scratch = [0.0_f64; 9];
    println!("{}", hodges_lehmann_shift(&x, &y, &mut scratch)?);
    Ok(())
}
```

Printed result:

```text
4
```

**Method:** Form all cross-sample differences and take their median.

#### Spread with less influence from extremes

### `mad`

**In plain words:** Measure a typical distance from the middle of your observations. Use this for spread when a few extreme values could dominate variance.

**Call:**

```rust
pub fn mad<T: Float>(
    data: &mut [T],
    scratch: &mut [T],
) -> Result<T, Error>
```

**Inputs:**

- `data`: type `&mut [T]`; unit U; meaning: values in U; limits: at least one finite value, subject to the common count limit.
- `scratch`: type `&mut [T]`; unit U; meaning: writable storage in U; limits: at least n elements.

**Result:** type `Result<T, Error>`. A nonnegative spread in U. It sorts `data` in place.

**Errors:**

- A common data rule is broken (see [Common input rules](#common-input-rules)).
- The calculated result is not finite.
- The scratch size overflows or scratch is too short.
- The error message names the cause. Correct the input that it names, then call the function again.

**Example:**

```rust
use ricemath_descriptive_stats::mad;

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let mut data = [1.0_f64, 2.0, 3.0, 4.0, 100.0];
    let mut scratch = [0.0_f64; 5];
    println!("{}", mad(&mut data, &mut scratch)?);
    Ok(())
}
```

Printed result:

```text
1
```

**Method:** Take the median of absolute distances from the sample median.

### `mad_normal`

**In plain words:** Measure spread with less influence from extremes, on the standard-deviation scale of bell-shaped data. Use this when you want to compare that spread with a standard deviation.

**Call:**

```rust
pub fn mad_normal<T: Float>(
    data: &mut [T],
    scratch: &mut [T],
) -> Result<T, Error>
```

**Inputs:**

- `data`: type `&mut [T]`; unit U; meaning: values in U; limits: at least one finite value, subject to the common count limit.
- `scratch`: type `&mut [T]`; unit U; meaning: writable storage in U; limits: at least n elements.

**Result:** type `Result<T, Error>`. A nonnegative spread in U. It sorts `data` in place.

**Errors:**

- A common data rule is broken (see [Common input rules](#common-input-rules)).
- The calculated result is not finite.
- The scratch size overflows or scratch is too short.
- The error message names the cause. Correct the input that it names, then call the function again.

**Example:**

```rust
use ricemath_descriptive_stats::mad_normal;

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let mut data = [1.0_f64, 2.0, 3.0, 4.0, 100.0];
    let mut scratch = [0.0_f64; 5];
    println!("{}", mad_normal(&mut data, &mut scratch)?);
    Ok(())
}
```

Printed result:

```text
1.4826022185056018
```

**Method:** Multiply the median absolute deviation by MAD_NORMAL.

### `sn`

**In plain words:** Measure spread from typical distances between observations. Use this when extreme values and an uneven distribution make distance from one centre less useful.

**Call:**

```rust
pub fn sn<T: Float>(data: &[T], scratch: &mut [T]) -> Result<T, Error>
```

**Inputs:**

- `data`: type `&[T]`; unit U; meaning: values in U; limits: at least two finite value, subject to the common count limit.
- `scratch`: type `&mut [T]`; unit U; meaning: writable storage in U; limits: at least 2 * n elements.

**Result:** type `Result<T, Error>`. A nonnegative spread in U. Data stay unchanged; no small-sample correction is applied.

**Errors:**

- A common data rule is broken (see [Common input rules](#common-input-rules)).
- The calculated result is not finite.
- The scratch size overflows or scratch is too short.
- The error message names the cause. Correct the input that it names, then call the function again.

**Example:**

```rust
use ricemath_descriptive_stats::sn;

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let data = [1.0_f64, 2.0, 3.0, 4.0, 100.0];
    let mut scratch = [0.0_f64; 10];
    println!("{}", sn(&data, &mut scratch)?);
    Ok(())
}
```

Printed result:

```text
2.385197106246417
```

**Method:** Take the lower median of the upper medians of pair distances and multiply by SN_NORMAL.

### `qn`

**In plain words:** Measure spread from the smaller distances between pairs of observations. Use this as another spread measure that resists extreme values.

**Call:**

```rust
pub fn qn<T: Float>(data: &[T], scratch: &mut [T]) -> Result<T, Error>
```

**Inputs:**

- `data`: type `&[T]`; unit U; meaning: values in U; limits: at least two finite value, subject to the common count limit.
- `scratch`: type `&mut [T]`; unit U; meaning: writable storage in U; limits: at least n * (n - 1) / 2 elements.

**Result:** type `Result<T, Error>`. A nonnegative spread in U. Data stay unchanged; no small-sample correction is applied.

**Errors:**

- A common data rule is broken (see [Common input rules](#common-input-rules)).
- The calculated result is not finite.
- The scratch size overflows or scratch is too short.
- The error message names the cause. Correct the input that it names, then call the function again.

**Example:**

```rust
use ricemath_descriptive_stats::qn;

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let data = [1.0_f64, 2.0, 3.0, 4.0, 100.0];
    let mut scratch = [0.0_f64; 10];
    println!("{}", qn(&data, &mut scratch)?);
    Ok(())
}
```

Printed result:

```text
2.219144465985076
```

**Method:** Select pair distance number h * (h - 1) / 2, with h = floor(n / 2) + 1, and multiply by QN_NORMAL.

#### Compare groups and paired changes

### `mann_whitney`

**In plain words:** Check whether values in one independent group tend to be larger than values in another. Use this to compare two groups without assuming a bell-shaped distribution.

**Call:**

```rust
pub fn mann_whitney<T: Float>(
    x: &[T],
    y: &[T],
    alternative: Alternative,
    method: Method,
    continuity: bool,
    scratch: &mut [T],
) -> Result<TestResult<T>, Error>
```

**Inputs:**

- `x`: type `&[T]`; unit U; meaning: nonempty finite independent samples in the same unit U, under the common count limit; limits: none beyond the common input rules.
- `y`: type `&[T]`; unit U; meaning: nonempty finite independent samples in the same unit U, under the common count limit; limits: none beyond the common input rules.
- `alternative`: type `Alternative`; unit none; meaning: a unit-free choice, `TwoSided`, `Less` or `Greater`; limits: none beyond the common input rules.
- `method`: type `Method`; unit none; meaning: the unit-free choice `Exact` or `Asymptotic`; limits: none beyond the common input rules.
- `continuity`: type `bool`; unit none; meaning: a unit-free boolean, `true` or `false`, for the half-step correction; limits: none beyond the common input rules.
- `scratch`: type `&mut [T]`; unit U and none; meaning: writable work space for pooled values in U and unit-free counts; limits: at least m + n elements, where m and n are the two sample lengths; Exact also needs floor(m * n / 2) + 1 elements.

**Result:** type `Result<TestResult<T>, Error>`. A `TestResult`: unit-free U statistic of the first sample and a p-value in [0, 1]. Inputs stay unchanged.

**Errors:**

- A common data rule is broken (see [Common input rules](#common-input-rules)).
- The pooled count is not exact, storage sizes overflow, or scratch is too short.
- Exact rejects pooled ties and a combination count C(m + n, m) above 2^(precision bits - 2), with 24 bits for f32 and 53 for f64.
- The approximation fails if rank variance is zero.
- The error message names the cause. Correct the input that it names, then call the function again.

**Types:** `Alternative` has three variants: `TwoSided` (the two samples differ), `Less` (the first sample tends to be smaller) and `Greater` (the first sample tends to be larger). `Method` has two variants: `Exact` (counts the possible outcomes, no ties allowed) and `Asymptotic` (a normal approximation with a tie correction); `Method` is `#[non_exhaustive]`. `TestResult<T>` has two public fields: `statistic: T`, the test statistic, and `p_value: T`, the p-value in [0, 1].

**Example:**

```rust
use ricemath_descriptive_stats::{Alternative, Method, mann_whitney};

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let x = [1.1_f64, 2.3, 3.2];
    let y = [4.5_f64, 5.1, 6.7, 7.2];
    let mut scratch = [0.0_f64; 12];
    let result = mann_whitney(
        &x,
        &y,
        Alternative::TwoSided,
        Method::Exact,
        false,
        &mut scratch,
    )?;
    println!("U = {}", result.statistic);
    println!("p-value = {}", result.p_value);
    Ok(())
}
```

Printed result:

```text
U = 0
p-value = 0.05714285714285714
```

**Method:** Sum pooled ranks of x, then use exact outcome counts or a tie-adjusted normal approximation.

### `wilcoxon`

**In plain words:** Check whether paired measurements tend to increase or decrease. Use this for before-and-after differences from the same subjects.

**Call:**

```rust
pub fn wilcoxon<T: Float>(
    data: &[T],
    zero: ZeroMethod,
    alternative: Alternative,
    method: Method,
    continuity: bool,
    scratch: &mut [T],
) -> Result<TestResult<T>, Error>
```

**Inputs:**

- `data`: type `&[T]`; unit U; meaning: finite paired differences in U, at least one, under the common count limit; limits: none beyond the common input rules.
- `zero`: type `ZeroMethod`; unit none; meaning: unit-free `Wilcox` drops zero differences, `Pratt` ranks then omits zeros, and `Zsplit` shares zero ranks equally between signs; limits: none beyond the common input rules.
- `alternative`: type `Alternative`; unit none; meaning: a unit-free choice, `TwoSided`, `Less` or `Greater`; limits: none beyond the common input rules.
- `method`: type `Method`; unit none; meaning: the unit-free choice `Exact` or `Asymptotic`; limits: none beyond the common input rules.
- `continuity`: type `bool`; unit none; meaning: a unit-free boolean, `true` or `false`, for the half-step correction; limits: none beyond the common input rules.
- `scratch`: type `&mut [T]`; unit U and none; meaning: writable work space for magnitudes in U and unit-free counts; limits: at least n elements; Exact also needs floor(r * (r + 1) / 4) + 1, where r excludes zeros for Wilcox only.

**Result:** type `Result<TestResult<T>, Error>`. A `TestResult`: the unit-free sum T+ of positive ranks for every alternative, and a p-value in [0, 1]. Data stay unchanged.

**Errors:**

- A common data rule is broken (see [Common input rules](#common-input-rules)).
- Scratch is too short or its size overflows.
- Exact rejects ranked zeros, equal absolute differences, or r at least 24 for f32 or 53 for f64.
- Wilcox fails if all differences are zero; the approximation fails if its variance is zero.
- The error message names the cause. Correct the input that it names, then call the function again.

**Types:** `ZeroMethod` chooses how zero differences are treated: `Wilcox` drops the zeros before ranking, `Pratt` ranks with the zeros and then drops their ranks, and `Zsplit` ranks with the zeros and gives half of each zero rank to each sign.

**Example:**

```rust
use ricemath_descriptive_stats::{
    Alternative,
    Method,
    ZeroMethod,
    wilcoxon,
};

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let differences = [1.5_f64, -0.5, 2.5, 3.0, -1.0, 4.0];
    let mut scratch = [0.0_f64; 16];
    let result = wilcoxon(
        &differences,
        ZeroMethod::Wilcox,
        Alternative::TwoSided,
        Method::Exact,
        false,
        &mut scratch,
    )?;
    println!("T+ = {}", result.statistic);
    println!("p-value = {}", result.p_value);
    Ok(())
}
```

Printed result:

```text
T+ = 18
p-value = 0.15625
```

**Method:** Rank absolute differences, add positive ranks, and use exact sign counts or a tie-adjusted normal approximation.

### `t_test_one_sample`

**In plain words:** Check whether the average of one group of measurements differs from a value that you expected. Use this to compare a batch against a target, and read the interval for the size of the gap.

**Call:**

```rust
pub fn t_test_one_sample<T: Float>(
    x: &[T],
    mu0: T,
    confidence: T,
) -> Result<TTestResult<T>, Error>
```

**Inputs:**

- `x`: type `&[T]`; unit U; meaning: finite measurements, at least 2, under the common count limit; limits: none beyond the common input rules.
- `mu0`: type `T`; unit U; meaning: the mean that the null hypothesis states; finite; limits: none beyond the common input rules.
- `confidence`: type ``T``; unit none; meaning: the level of the interval: finite, above 0 and below 1; limits: none beyond the common input rules.

**Result:** type `Result<TTestResult<T>, Error>`. A `TTestResult`: unit-free `statistic`, `df` and the three p-values (each in [0, 1]) `p_two_sided`, `p_less`, `p_greater`; `estimate`, `standard_error`, `ci_low` and `ci_high` in the unit U of the data. The estimate is the mean.

**Errors:**

- `x` has fewer than 2 values or a value that is not finite (name `x`).
- `mu0` is not finite (name `mu0`).
- `confidence` is outside (0, 1) or not finite (`InvalidInput`, name `confidence`).
- All values of `x` are equal, so the statistic is not defined (`NoValue`).
- The error message names the cause. Correct the input that it names, then call the function again.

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

### `t_test_paired`

**In plain words:** Check whether paired measurements changed on average, for example before and after a treatment on the same samples. Use this when each value of one list belongs to the same item as the value of the other list.

**Call:**

```rust
pub fn t_test_paired<T: Float>(
    x: &[T],
    y: &[T],
    confidence: T,
) -> Result<TTestResult<T>, Error>
```

**Inputs:**

- `x`: type `&[T]`; unit U; meaning: finite values, at least 2; limits: none beyond the common input rules.
- `y`: type `&[T]`; unit U; meaning: finite values with the length of `x`; limits: none beyond the common input rules.
- `confidence`: type ``T``; unit none; meaning: the level of the interval: finite, above 0 and below 1; limits: none beyond the common input rules.

**Result:** type `Result<TTestResult<T>, Error>`. A `TTestResult`: unit-free `statistic`, `df` and the three p-values (each in [0, 1]) `p_two_sided`, `p_less`, `p_greater`; `estimate`, `standard_error`, `ci_low` and `ci_high` in the unit U of the data. The estimate is the mean of x_i - y_i.

**Errors:**

- `x` or `y` has fewer than 2 values or a value that is not finite (names `x`, `y`).
- `y` has another length than `x` (name `y`).
- `confidence` is outside (0, 1) or not finite (`InvalidInput`, name `confidence`).
- All differences are equal (`NoValue`).
- The error message names the cause. Correct the input that it names, then call the function again.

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

### `t_test_two_sample`

**In plain words:** Check whether the averages of two independent groups differ. Use this to compare two batches, and read the interval for the size of the difference.

**Call:**

```rust
pub fn t_test_two_sample<T: Float>(
    x: &[T],
    y: &[T],
    variances: Variances,
    confidence: T,
) -> Result<TTestResult<T>, Error>
```

**Inputs:**

- `x`: type `&[T]`; unit U; meaning: finite values of the first group, at least 2; limits: none beyond the common input rules.
- `y`: type `&[T]`; unit U; meaning: finite values of the second group, at least 2; limits: none beyond the common input rules.
- `variances`: type `Variances`; unit none; meaning: `Pooled` for equal variances, `Welch` for unequal variances; limits: none beyond the common input rules.
- `confidence`: type ``T``; unit none; meaning: the level of the interval: finite, above 0 and below 1; limits: none beyond the common input rules.

**Result:** type `Result<TTestResult<T>, Error>`. A `TTestResult`: unit-free `statistic`, `df` and the three p-values (each in [0, 1]) `p_two_sided`, `p_less`, `p_greater`; `estimate`, `standard_error`, `ci_low` and `ci_high` in the unit U of the data. The estimate is mean(x) - mean(y). `df` is a float; the Welch value is not a whole number in general.

**Errors:**

- `x` or `y` has fewer than 2 values or a value that is not finite (names `x`, `y`).
- `confidence` is outside (0, 1) or not finite (`InvalidInput`, name `confidence`).
- Both groups have zero variance, so the statistic is not defined (`NoValue`).
- The error message names the cause. Correct the input that it names, then call the function again.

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

### `t_test_one_sample_from_summary`

**In plain words:** Run the one-sample t test when you only have the mean, the standard deviation and the count, as a paper often gives them.

**Call:**

```rust
pub fn t_test_one_sample_from_summary<T: Float>(
    mean: T,
    sd: T,
    n: usize,
    mu0: T,
    confidence: T,
) -> Result<TTestResult<T>, Error>
```

**Inputs:**

- `mean`: type `T`; unit U; meaning: the sample mean; finite; limits: none beyond the common input rules.
- `sd`: type `T`; unit U; meaning: the sample standard deviation with divisor n - 1; finite, not negative; limits: none beyond the common input rules.
- `n`: type `usize`; unit none; meaning: the count, at least 2; limits: none beyond the common input rules.
- `mu0`: type `T`; unit U; meaning: the mean that the null hypothesis states; finite; limits: none beyond the common input rules.
- `confidence`: type ``T``; unit none; meaning: the level of the interval: finite, above 0 and below 1; limits: none beyond the common input rules.

**Result:** type `Result<TTestResult<T>, Error>`. A `TTestResult`: unit-free `statistic`, `df` and the three p-values (each in [0, 1]) `p_two_sided`, `p_less`, `p_greater`; `estimate`, `standard_error`, `ci_low` and `ci_high` in the unit U of the data.

**Errors:**

- `mean`, `sd` or `mu0` is not finite, or `sd` is negative (names `mean`, `sd`, `mu0`).
- `n` is below 2 (name `n`).
- `confidence` is outside (0, 1) or not finite (`InvalidInput`, name `confidence`).
- `sd` is 0 (`NoValue`).
- The error message names the cause. Correct the input that it names, then call the function again.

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

### `t_test_two_sample_from_summary`

**In plain words:** Run the two-sample t test when you only have the mean, the standard deviation and the count of each group, as a paper often gives them.

**Call:**

```rust
pub fn t_test_two_sample_from_summary<T: Float>(
    mean1: T,
    sd1: T,
    n1: usize,
    mean2: T,
    sd2: T,
    n2: usize,
    variances: Variances,
    confidence: T,
) -> Result<TTestResult<T>, Error>
```

**Inputs:**

- `mean1`: type `T`; unit U; meaning: mean of the first group; finite; limits: none beyond the common input rules.
- `sd1`: type `T`; unit U; meaning: standard deviation (divisor n - 1) of the first group; finite, not negative; limits: none beyond the common input rules.
- `n1`: type `usize`; unit none; meaning: count of the first group, at least 2; limits: none beyond the common input rules.
- `mean2`: type `T`; unit U; meaning: mean of the second group; finite; limits: none beyond the common input rules.
- `sd2`: type `T`; unit U; meaning: standard deviation of the second group; finite, not negative; limits: none beyond the common input rules.
- `n2`: type `usize`; unit none; meaning: count of the second group, at least 2; limits: none beyond the common input rules.
- `variances`: type `Variances`; unit none; meaning: `Pooled` or `Welch`; limits: none beyond the common input rules.
- `confidence`: type ``T``; unit none; meaning: the level of the interval: finite, above 0 and below 1; limits: none beyond the common input rules.

**Result:** type `Result<TTestResult<T>, Error>`. A `TTestResult`: unit-free `statistic`, `df` and the three p-values (each in [0, 1]) `p_two_sided`, `p_less`, `p_greater`; `estimate`, `standard_error`, `ci_low` and `ci_high` in the unit U of the data.

**Errors:**

- A mean or a standard deviation is not finite, or a standard deviation is negative (names `mean1`, `sd1`, `mean2`, `sd2`).
- A count is below 2 (names `n1`, `n2`).
- `confidence` is outside (0, 1) or not finite (`InvalidInput`, name `confidence`).
- Both standard deviations are 0 (`NoValue`).
- The error message names the cause. Correct the input that it names, then call the function again.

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

### `ratio_of_means`

**In plain words:** Give honest limits for the ratio of the means of two independent groups, for example a treated and a control group. Use it when the usual `ratio +/- error` could mislead because the mean of the second group is uncertain.

**Call:**

```rust
pub fn ratio_of_means<T: Float>(
    x: &[T],
    y: &[T],
    variances: Variances,
    confidence: T,
) -> Result<RatioResult<T>, Error>
```

**Inputs:**

- `x`: the first group (the numerator); finite values, at least 2.
- `y`: the second group (the mean below the line); finite values, at least 2.
- `variances`: `Pooled` or `Welch`.
- `confidence`: the level of the limits: finite, above 0 and below 1.

**Result:** type `Result<RatioResult<T>, Error>`. A `RatioResult`: `ratio` (mean of x divided by mean of y), `df`, `t_quantile` (all unit-free) and `kind`, the shape of the limits: `Bounded { lower, upper }`, `Outside { up_to, from }` (two half-lines), `AtMost(v)`, `AtLeast(v)` or `Unlimited`. Read the limits only through `kind`; `kind.contains(r)` tells whether a ratio is inside.

**Errors:**

- `x` or `y` has fewer than 2 values or a value that is not finite (names `x`, `y`). `confidence` is outside (0, 1) or not finite (`InvalidInput`, name `confidence`). The mean of `y` is 0 (`NoValue`).
- The error message names the cause. Correct the input that it names, then call the function again.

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

**Method:** The roots of (my^2 - t^2 vy) r^2 - 2 (mx my - t^2 c) r + (mx^2 - t^2 vx) = 0, with the discriminant written so that the large terms cancel by algebra.

**Sources:** Fieller, E. C. (1954), Some Problems in Interval Estimation, Journal of the Royal Statistical Society Series B 16(2), 175-185, doi:10.1111/j.2517-6161.1954.tb00159.x (the method of the interval) and Welch, B. L. (1947), The generalization of 'Student's' problem when several different population variances are involved, Biometrika 34(1-2), 28-35, doi:10.1093/biomet/34.1-2.28 (the degrees of freedom of the `Welch` form). The derivation of the quadratic and of its discriminant is in `docs/expansion/ratio-of-means-rs.md`. These works were not read for this function (locator missing, `read: none`); see `spec/ratio.yaml`.

### `ratio_of_means_from_summary`

**In plain words:** Give honest limits for the ratio of two means when you only have the mean, the standard deviation and the count of each group, as a paper often gives them.

**Call:**

```rust
pub fn ratio_of_means_from_summary<T: Float>(
    mean1: T,
    sd1: T,
    n1: usize,
    mean2: T,
    sd2: T,
    n2: usize,
    variances: Variances,
    confidence: T,
) -> Result<RatioResult<T>, Error>
```

**Inputs:**

- `mean1`, `sd1`, `n1`: mean, standard deviation (divisor n - 1) and count of the first group; finite, not negative, at least 2.
- `mean2`, `sd2`, `n2`: the same for the second group (the mean below the line).
- `variances`: `Pooled` or `Welch`.
- `confidence`: finite, above 0 and below 1.

**Result:** type `Result<RatioResult<T>, Error>`. A `RatioResult`: `ratio` (mean of x divided by mean of y), `df`, `t_quantile` (all unit-free) and `kind`, the shape of the limits: `Bounded { lower, upper }`, `Outside { up_to, from }` (two half-lines), `AtMost(v)`, `AtLeast(v)` or `Unlimited`. Read the limits only through `kind`; `kind.contains(r)` tells whether a ratio is inside.

**Errors:**

- A mean or a standard deviation is not finite, or a standard deviation is negative (names `mean1`, `sd1`, `mean2`, `sd2`). A count is below 2 (names `n1`, `n2`). `confidence` is outside (0, 1) (`InvalidInput`). `mean2` is 0 (`NoValue`).
- The error message names the cause. Correct the input that it names, then call the function again.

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

**Method:** The roots of (my^2 - t^2 vy) r^2 - 2 (mx my - t^2 c) r + (mx^2 - t^2 vx) = 0, with the discriminant written so that the large terms cancel by algebra.

**Sources:** Fieller, E. C. (1954), Some Problems in Interval Estimation, Journal of the Royal Statistical Society Series B 16(2), 175-185, doi:10.1111/j.2517-6161.1954.tb00159.x (the method of the interval) and Welch, B. L. (1947), The generalization of 'Student's' problem when several different population variances are involved, Biometrika 34(1-2), 28-35, doi:10.1093/biomet/34.1-2.28 (the degrees of freedom of the `Welch` form). The derivation of the quadratic and of its discriminant is in `docs/expansion/ratio-of-means-rs.md`. These works were not read for this function (locator missing, `read: none`); see `spec/ratio.yaml`.

### `ratio_of_means_paired`

**In plain words:** Give honest limits for the ratio of the means of paired measurements, for example the same items before and after a treatment.

**Call:**

```rust
pub fn ratio_of_means_paired<T: Float>(
    x: &[T],
    y: &[T],
    confidence: T,
) -> Result<RatioResult<T>, Error>
```

**Inputs:**

- `x`: finite values, at least 2 (the numerator).
- `y`: finite values with the length of `x` (the mean below the line).
- `confidence`: finite, above 0 and below 1.

**Result:** type `Result<RatioResult<T>, Error>`. A `RatioResult`: `ratio` (mean of x divided by mean of y), `df`, `t_quantile` (all unit-free) and `kind`, the shape of the limits: `Bounded { lower, upper }`, `Outside { up_to, from }` (two half-lines), `AtMost(v)`, `AtLeast(v)` or `Unlimited`. Read the limits only through `kind`; `kind.contains(r)` tells whether a ratio is inside.

**Errors:**

- `x` or `y` has fewer than 2 values or a value that is not finite (names `x`, `y`). `y` has another length than `x` (name `y`). `confidence` is outside (0, 1) (`InvalidInput`). The mean of `y` is 0 (`NoValue`).
- The error message names the cause. Correct the input that it names, then call the function again.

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

**Method:** The roots of (my^2 - t^2 vy) r^2 - 2 (mx my - t^2 c) r + (mx^2 - t^2 vx) = 0, with the discriminant written so that the large terms cancel by algebra.

**Sources:** Fieller, E. C. (1954), Some Problems in Interval Estimation, Journal of the Royal Statistical Society Series B 16(2), 175-185, doi:10.1111/j.2517-6161.1954.tb00159.x (the method of the interval). The derivation of the quadratic and of its discriminant is in `docs/expansion/ratio-of-means-rs.md`. These works were not read for this function (locator missing, `read: none`); see `spec/ratio.yaml`.

### `cohen_d`

**In plain words:** Measure how big the difference between two groups is, in units of their spread. Use this next to a p-value, which does not say how large an effect is.

**Call:**

```rust
pub fn cohen_d<T: Float>(
    x: &[T],
    y: &[T],
) -> Result<T, Error>
```

**Inputs:**

- `x`: type `&[T]`; unit U; meaning: finite values of the first group, at least 2; limits: none beyond the common input rules.
- `y`: type `&[T]`; unit U; meaning: finite values of the second group, at least 2; limits: none beyond the common input rules.

**Result:** type `Result<T, Error>`. Cohen's d, unit-free: (mean(x) - mean(y)) / sp with the pooled standard deviation sp. This is a definition in common use; it was not read from a source.

**Errors:**

- `x` or `y` has fewer than 2 values or a value that is not finite (names `x`, `y`).
- Both groups have zero variance (`NoValue`).
- The error message names the cause. Correct the input that it names, then call the function again.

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

### `hedges_g`

**In plain words:** Measure the size of the difference between two groups in units of their spread, with a small-sample correction. Use this instead of Cohen's d when the groups are small.

**Call:**

```rust
pub fn hedges_g<T: Float>(
    x: &[T],
    y: &[T],
) -> Result<T, Error>
```

**Inputs:**

- `x`: type `&[T]`; unit U; meaning: finite values of the first group, at least 2; limits: none beyond the common input rules.
- `y`: type `&[T]`; unit U; meaning: finite values of the second group, at least 2; limits: none beyond the common input rules.

**Result:** type `Result<T, Error>`. Hedges' g, unit-free: `cohen_d` times (1 - 3 / (4 (n1 + n2) - 9)). This is a definition in common use; it was not read from a source.

**Errors:**

- `x` or `y` has fewer than 2 values or a value that is not finite (names `x`, `y`).
- Both groups have zero variance (`NoValue`).
- The error message names the cause. Correct the input that it names, then call the function again.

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

### `anova_one_way`

**In plain words:** Check whether three or more groups share the same average. Use this after a two-group comparison when you have more groups.

**Call:**

```rust
pub fn anova_one_way<T: Float>(groups: &[&[T]]) -> Result<AnovaResult<T>, Error>
```

**Inputs:**

- `groups`: type `&[&[T]]`; unit U; meaning: k groups of values; limits: k at least 2, each group at least one finite value, total count N above k.

**Result:** type `Result<AnovaResult<T>, Error>`. `ss_between`, `ss_within` and `ss_total` in U squared; `df_between` = k - 1, `df_within` = N - k; `ms_between`, `ms_within`, `f`, `p_value` in [0, 1], `eta_squared` and `omega_squared` (two definitions in common use, not read from a source). With zero within variance and different means, `f` is infinity and `p_value` is 0.

**Errors:**

- Fewer than 2 groups, an empty group, a value that is not finite, or N not above k: an input error named `groups`.
- All values equal: a no-value error.
- The error message names the cause. Correct the input that it names, then call the function again.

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

**Method:** Shift the data by one of their values, sum the mean-centred squares in two passes, and take the upper F tail.

### `anova_one_way_from_summary`

**In plain words:** Check whether three or more groups share the same average when you only have each group's count, average and spread. Use this when the raw measurements are not at hand.

**Call:**

```rust
pub fn anova_one_way_from_summary<T: Float>(
    n: &[usize],
    mean: &[T],
    sd: &[T],
) -> Result<AnovaResult<T>, Error>
```

**Inputs:**

- `n`: type `&[usize]`; unit none; meaning: group counts; limits: at least 2 groups, each at least 1, total above k.
- `mean`: type `&[T]`; unit U; meaning: group averages; limits: finite, one for each group.
- `sd`: type `&[T]`; unit U; meaning: group sample standard deviations; limits: finite, at least 0, one for each group.

**Result:** type `Result<AnovaResult<T>, Error>`, as for `anova_one_way`.

**Errors:**

- `n` has fewer than 2 groups, a zero count, or a total not above k; `mean` or `sd` differ in length from `n`, are not finite, or `sd` is negative.
- All values equal: a no-value error.
- The error message names the cause. Correct the input that it names, then call the function again.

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

**Method:** Combine the weighted averages for the grand mean, then sum the between and within squares from the summaries.

### `kruskal_wallis`

**In plain words:** Check whether three or more groups tend to have larger or smaller values than each other, using ranks. Use this when the groups are not bell-shaped or the data are ordered.

**Call:**

```rust
pub fn kruskal_wallis<T: Float>(
    groups: &[&[T]],
    scratch: &mut [T],
    order: &mut [usize],
) -> Result<KruskalWallisResult<T>, Error>
```

**Inputs:**

- `groups`: type `&[&[T]]`; unit U; meaning: k groups of values; limits: k at least 2, each group at least one finite value.
- `scratch`: type `&mut [T]`; unit U; meaning: writable work space; limits: at least 2 N elements, N the total count.
- `order`: type `&mut [usize]`; unit none; meaning: writable index storage; limits: at least N elements.

**Result:** type `Result<KruskalWallisResult<T>, Error>`. Unit-free `h`, `df` = k - 1, `p_value` in [0, 1] (chi-square approximation, poor for groups of fewer than 5 values) and `tie_correction` (1 without ties).

**Errors:**

- Fewer than 2 groups, an empty group, or a value that is not finite: an input error named `groups`; a short `scratch` or `order`: an input error with that name.
- All values equal: a no-value error.
- The error message names the cause. Correct the input that it names, then call the function again.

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

**Method:** Rank all values with mid-ranks, compare each group's mean rank with (N + 1) / 2, divide by the rank spread, and take the upper chi-square tail.

#### Tables of counts and odds

### `fisher_exact`

**In plain words:** Check whether two categories are associated in a table of counts. Use this to compare event rates in two groups, including small groups.

**Call:**

```rust
pub fn fisher_exact<T: Float>(
    table: [[u64; 2]; 2],
    alternative: Alternative,
) -> Result<TestResult<T>, Error>
```

**Inputs:**

- `table`: type `[[u64; 2]; 2]`; unit none; meaning: [[a, b], [c, d]], four nonnegative u64 counts; limits: total strictly below 2^24 for f32 or 2^53 for f64, with no u64 overflow.
- `alternative`: type `Alternative`; unit none; meaning: a unit-free choice, `TwoSided`, `Less` or `Greater`; limits: none beyond the common input rules.

**Result:** type `Result<TestResult<T>, Error>`. A TestResult with unit-free sample odds ratio and p-value in [0, 1]. A zero margin gives p = 1; the ratio is infinity when only its denominator is zero and NaN when both products are zero.

**Errors:**

- The table total overflows or exceeds its permitted range.
- The error message names the cause. Correct the input that it names, then call the function again.

**Example:**

```rust
use ricemath_descriptive_stats::{Alternative, fisher_exact};

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let table = [[3_u64, 1], [1, 3]];
    let result = fisher_exact::<f64>(table, Alternative::TwoSided)?;
    println!("odds ratio = {}", result.statistic);
    println!("p-value = {}", result.p_value);
    Ok(())
}
```

Printed result:

```text
odds ratio = 9
p-value = 0.4857142857142857
```

**Method:** Sum fixed-margin table probabilities in the requested tail; the two-sided test includes probabilities at most the observed probability times (1 + 1e-7).

### `fisher_conditional_odds_ratio`

**In plain words:** Estimate how much the odds differ between two groups while keeping the table totals fixed. Use this when you need the estimate that matches a conditional table analysis.

**Call:**

```rust
pub fn fisher_conditional_odds_ratio<T: Float>(
    table: [[u64; 2]; 2],
) -> Result<T, Error>
```

**Inputs:**

- `table`: type `[[u64; 2]; 2]`; unit none; meaning: [[a, b], [c, d]], four nonnegative u64 counts; limits: total strictly below 2^24 for f32 or 2^53 for f64, with no u64 overflow.

**Result:** type `Result<T, Error>`. A unit-free odds ratio; endpoint tables give zero or infinity, and a zero margin gives NaN.

**Errors:**

- The table total overflows or exceeds its permitted range.
- The error message names the cause. Correct the input that it names, then call the function again.

**Example:**

```rust
use ricemath_descriptive_stats::fisher_conditional_odds_ratio;

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let table = [[3_u64, 1], [1, 3]];
    println!("{}", fisher_conditional_odds_ratio::<f64>(table)?);
    Ok(())
}
```

Printed result:

```text
6.408319658199673
```

**Method:** Search log odds until the conditional expected count equals the observed count.

### `fisher_odds_ratio_interval`

**In plain words:** Find bounds for the odds ratio between two groups. Use these bounds to show uncertainty in a table-based comparison.

**Call:**

```rust
pub fn fisher_odds_ratio_interval<T: Float>(
    table: [[u64; 2]; 2],
    confidence: T,
    alternative: Alternative,
) -> Result<(T, T), Error>
```

**Inputs:**

- `table`: type `[[u64; 2]; 2]`; unit none; meaning: [[a, b], [c, d]], four nonnegative u64 counts; limits: total strictly below 2^24 for f32 or 2^53 for f64, with no u64 overflow.
- `confidence`: type `T`; unit none; meaning: unit-free confidence level; limits: finite and strictly between 0 and 1.
- `alternative`: type `Alternative`; unit none; meaning: a unit-free choice, `TwoSided`, `Less` or `Greater`; limits: none beyond the common input rules.

**Result:** type `Result<(T, T), Error>`. Lower and upper unit-free bounds; Less starts at zero, Greater ends at infinity, and a zero margin gives (0, infinity).

**Errors:**

- The table total overflows or exceeds its permitted range.
- Confidence is invalid.
- The error message names the cause. Correct the input that it names, then call the function again.

**Example:**

```rust
use ricemath_descriptive_stats::{
    Alternative,
    fisher_odds_ratio_interval,
};

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let table = [[3_u64, 1], [1, 3]];
    let (lower, upper) = fisher_odds_ratio_interval::<f64>(
        table,
        0.95,
        Alternative::TwoSided,
    )?;
    println!("lower = {lower}");
    println!("upper = {upper}");
    Ok(())
}
```

Printed result:

```text
lower = 0.21173559544657863
upper = 626.2435305888133
```

**Method:** Invert inclusive fixed-margin probability tails by searching log odds.

#### Tests of counts in classes and tables

### `chi_square_independence`

**In plain words:** Check whether the rows and the columns of a table of counts are independent. Use this to compare how a count splits across groups.

**Call:**

```rust
pub fn chi_square_independence<T: Float>(
    table: &[u64],
    rows: usize,
    cols: usize,
    yates: bool,
) -> Result<CategoricalTest<T>, Error>
```

**Inputs:**

- `table`: counts, row by row, `rows * cols` values of type u64; each row and each column sum above 0; total below 2^24 for f32 or 2^53 for f64.
- `rows`, `cols`: unit-free sizes, each at least 2.
- `yates`: true applies the continuity correction; allowed for 2 x 2 only.

**Result:** A `CategoricalTest` with the unit-free statistic, the degrees of freedom (rows - 1)(cols - 1), the upper-tail p-value in [0, 1] and the smallest expected count. An independent table gives 0 and 1.

**Errors:**

- The table has the wrong length, a zero row or column sum, a zero total or a count the type cannot hold; rows or cols is below 2; yates is set for a table that is not 2 x 2.
- The error message names the cause. Correct the input that it names, then call the function again.

**Example:**

```rust
use ricemath_descriptive_stats::{chi_square_independence};

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let table = [10_u64, 20, 30, 40];
    let r = chi_square_independence::<f64>(&table, 2, 2, false)?;
    println!("chi-square = {}", r.statistic);
    println!("df = {}", r.df);
    println!("p-value = {}", r.p_value);
    println!("smallest expected count = {}", r.min_expected);
    Ok(())
}
```

Printed result:

```text
chi-square = 0.7936507936507936
df = 1
p-value = 0.37299848361348714
smallest expected count = 12
```

**Method:** Form each expected count from the integer margins and each difference from exact integers, sum the terms, and take the upper tail of the chi-square distribution with the incomplete gamma function.

### `expected_counts`

**In plain words:** Compute the counts that a table would hold if its rows and columns were independent. Use this to see which cells differ most from independence.

**Call:**

```rust
pub fn expected_counts<T: Float>(
    table: &[u64],
    rows: usize,
    cols: usize,
    out: &mut [T],
) -> Result<(), Error>
```

**Inputs:**

- `table`: counts, row by row, `rows * cols` values of type u64; no zero row or column sum.
- `rows`, `cols`: unit-free sizes, each at least 1.
- `out`: output slice of at least `rows * cols` values of type T.

**Result:** Nothing; the first `rows * cols` values of `out` hold the expected counts, row by row.

**Errors:**

- The table has the wrong length, a zero row or column sum or a zero total; out is shorter than rows * cols.
- The error message names the cause. Correct the input that it names, then call the function again.

**Example:**

```rust
use ricemath_descriptive_stats::{expected_counts};

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let table = [10_u64, 20, 30, 40];
    let mut out = [0.0_f64; 4];
    expected_counts(&table, 2, 2, &mut out)?;
    println!("expected = {out:?}");
    Ok(())
}
```

Printed result:

```text
expected = [12.0, 18.0, 28.0, 42.0]
```

**Method:** Divide the product of the integer margins by the total in the type T.

### `chi_square_gof`

**In plain words:** Check whether counts in classes match the counts that you expected. Use this to test a model for the shares of the classes.

**Call:**

```rust
pub fn chi_square_gof<T: Float>(
    observed: &[u64],
    expected: &[T],
    estimated_parameters: usize,
) -> Result<CategoricalTest<T>, Error>
```

**Inputs:**

- `observed`: counts per class, u64 values; total below 2^24 for f32 or 2^53 for f64.
- `expected`: expected counts, finite values above 0, the length of `observed`, with the same sum within 1e-8 relative.
- `estimated_parameters`: unit-free count of parameters estimated from the data.

**Result:** A `CategoricalTest` with the statistic, the degrees of freedom k - 1 - estimated_parameters, the upper-tail p-value in [0, 1] and the smallest expected count.

**Errors:**

- An expected value is not above 0 or not finite; the lengths differ; the sums differ by more than 1e-8 relative; the degrees of freedom are below 1.
- The error message names the cause. Correct the input that it names, then call the function again.

**Example:**

```rust
use ricemath_descriptive_stats::{chi_square_gof};

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let observed = [6_u64, 4];
    let r = chi_square_gof::<f64>(&observed, &[5.0, 5.0], 0)?;
    println!("chi-square = {}", r.statistic);
    println!("df = {}", r.df);
    println!("p-value = {}", r.p_value);
    Ok(())
}
```

Printed result:

```text
chi-square = 0.4
df = 1
p-value = 0.5270892568655381
```

**Method:** Sum the terms with compensation and take the upper tail of the chi-square distribution.

### `chi_square_gof_uniform`

**In plain words:** Check whether counts in classes are spread evenly. Use this to test for equal shares, for example the faces of a die.

**Call:**

```rust
pub fn chi_square_gof_uniform<T: Float>(
    observed: &[u64],
) -> Result<CategoricalTest<T>, Error>
```

**Inputs:**

- `observed`: counts per class, at least 2 u64 values with a total above 0; total below 2^24 for f32 or 2^53 for f64.

**Result:** A `CategoricalTest` with the statistic, k - 1 degrees of freedom, the upper-tail p-value in [0, 1] and the expected count N / k.

**Errors:**

- There are fewer than 2 classes, the total is 0, or the total overflows or is too large for the type.
- The error message names the cause. Correct the input that it names, then call the function again.

**Example:**

```rust
use ricemath_descriptive_stats::{chi_square_gof_uniform};

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let observed = [12_u64, 8, 9, 11];
    let r = chi_square_gof_uniform::<f64>(&observed)?;
    println!("chi-square = {}", r.statistic);
    println!("df = {}", r.df);
    println!("p-value = {}", r.p_value);
    Ok(())
}
```

Printed result:

```text
chi-square = 1
df = 3
p-value = 0.8012519569012008
```

**Method:** Set E = N / k for every class, sum (O - E)^2 / E and take the chi-square tail.

### `g_test_gof`

**In plain words:** Check whether counts in classes match the counts that you expected, with the likelihood-ratio form. Use this when you prefer G to chi-square.

**Call:**

```rust
pub fn g_test_gof<T: Float>(
    observed: &[u64],
    expected: &[T],
    estimated_parameters: usize,
) -> Result<CategoricalTest<T>, Error>
```

**Inputs:**

- `observed`: counts per class, u64 values.
- `expected`: expected counts, finite values above 0, with the same sum as `observed` within 1e-8 relative.
- `estimated_parameters`: unit-free count of parameters estimated from the data.

**Result:** A `CategoricalTest` with G, the degrees of freedom k - 1 - estimated_parameters, the upper-tail p-value in [0, 1] and the smallest expected count.

**Errors:**

- The same inputs as `chi_square_gof` are rejected.
- The error message names the cause. Correct the input that it names, then call the function again.

**Example:**

```rust
use ricemath_descriptive_stats::{g_test_gof};

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let observed = [6_u64, 4];
    let r = g_test_gof::<f64>(&observed, &[5.0, 5.0], 0)?;
    println!("G = {}", r.statistic);
    println!("df = {}", r.df);
    println!("p-value = {}", r.p_value);
    Ok(())
}
```

Printed result:

```text
G = 0.40271027101377754
df = 1
p-value = 0.5256928691118512
```

**Method:** Sum each term as O (ln(1 + x) - x) + (O - E)^2 / E with x = (O - E) / E, which is equal and does not cancel, add back the sum of O - E, and take the chi-square tail.

### `g_test_independence`

**In plain words:** Check whether the rows and the columns of a table of counts are independent, with the likelihood-ratio form. Use this when you prefer G to chi-square.

**Call:**

```rust
pub fn g_test_independence<T: Float>(
    table: &[u64],
    rows: usize,
    cols: usize,
) -> Result<CategoricalTest<T>, Error>
```

**Inputs:**

- `table`: counts, row by row, `rows * cols` values of type u64; no zero row or column sum; total below 2^24 for f32 or 2^53 for f64.
- `rows`, `cols`: unit-free sizes, each at least 2.

**Result:** A `CategoricalTest` with G, the degrees of freedom (rows - 1)(cols - 1), the upper-tail p-value in [0, 1] and the smallest expected count.

**Errors:**

- The table is rejected for the reasons of `chi_square_independence`.
- The error message names the cause. Correct the input that it names, then call the function again.

**Example:**

```rust
use ricemath_descriptive_stats::{g_test_independence};

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let table = [10_u64, 20, 30, 40];
    let r = g_test_independence::<f64>(&table, 2, 2)?;
    println!("G = {}", r.statistic);
    println!("df = {}", r.df);
    println!("p-value = {}", r.p_value);
    Ok(())
}
```

Printed result:

```text
G = 0.8043486460964864
df = 1
p-value = 0.36979636792989545
```

**Method:** Sum each cell as O ln(O / E) - (O - E), which has the same total because the sums of O and E are equal, double it and take the chi-square tail.

### `cramers_v`

**In plain words:** Measure how strongly the rows and the columns of a table of counts are associated. Use this to compare association across tables of different sizes.

**Call:**

```rust
pub fn cramers_v<T: Float>(table: &[u64], rows: usize, cols: usize) -> Result<T, Error>
```

**Inputs:**

- `table`: counts, row by row, `rows * cols` values of type u64; no zero row or column sum.
- `rows`, `cols`: unit-free sizes, each at least 2.

**Result:** A unit-free value in [0, 1].

**Errors:**

- The table is rejected for the reasons of `chi_square_independence`.
- The error message names the cause. Correct the input that it names, then call the function again.

**Example:**

```rust
use ricemath_descriptive_stats::{cramers_v};

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let table = [10_u64, 20, 30, 40];
    let v = cramers_v::<f64>(&table, 2, 2)?;
    println!("V = {v}");
    Ok(())
}
```

Printed result:

```text
V = 0.0890870806374748
```

**Method:** Divide the chi-square statistic by N times min(rows - 1, cols - 1) and take the square root.

### `phi_coefficient`

**In plain words:** Measure the association of two yes/no variables, with a sign. Use this for a two-by-two table of counts.

**Call:**

```rust
pub fn phi_coefficient<T: Float>(a: u64, b: u64, c: u64, d: u64) -> Result<T, Error>
```

**Inputs:**

- `a`, `b`, `c`, `d`: the four cells of [[a, b], [c, d]], u64 counts; no margin is 0.

**Result:** A unit-free value in [-1, 1].

**Errors:**

- A margin of the table is 0 (no value), or a product of counts is too large.
- The error message names the cause. Correct the input that it names, then call the function again.

**Example:**

```rust
use ricemath_descriptive_stats::{phi_coefficient};

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let phi = phi_coefficient::<f64>(10, 20, 30, 40)?;
    println!("phi = {phi}");
    Ok(())
}
```

Printed result:

```text
phi = -0.08908708063747481
```

**Method:** Form a d - b c from exact integers and divide by the root of the product of the margins.

### `mcnemar`

**In plain words:** Check whether paired yes/no results changed in one direction more than in the other. Use this for before-and-after data on the same subjects.

**Call:**

```rust
pub fn mcnemar<T: Float>(b: u64, c: u64, exact: bool) -> Result<TestResult<T>, Error>
```

**Inputs:**

- `b`, `c`: the two discordant counts, u64; b + c above 0 and below 2^24 for f32 or 2^53 for f64.
- `exact`: true for the exact binomial p-value, false for the chi-square form.

**Result:** A TestResult with the unit-free statistic ((b - c)^2 / (b + c), or min(b, c) when exact) and the p-value in [0, 1].

**Errors:**

- b + c is 0, or it overflows or is too large for the type.
- The error message names the cause. Correct the input that it names, then call the function again.

**Example:**

```rust
use ricemath_descriptive_stats::{mcnemar};

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let r = mcnemar::<f64>(2, 10, true)?;
    println!("statistic = {}", r.statistic);
    println!("p-value = {}", r.p_value);
    Ok(())
}
```

Printed result:

```text
statistic = 2
p-value = 0.03857421875
```

**Method:** Exact: p = min(1, 2 P(X <= min(b, c))) with X binomial(b + c, 1/2); beyond 1000 use the regularised incomplete beta function.

#### Association between paired measurements

### `pearson`

**In plain words:** Measure how closely two measurements follow a straight-line relation. Use this for paired values such as temperature and length.

**Call:**

```rust
pub fn pearson<T: Float>(x: &[T], y: &[T]) -> Result<T, Error>
```

**Inputs:**

- `x`: type `&[T]`; unit none; meaning: paired finite values, each in its own unit; limits: equal lengths, at least two values each, under the common count limit.
- `y`: type `&[T]`; unit none; meaning: paired finite values, each in its own unit; limits: equal lengths, at least two values each, under the common count limit.

**Result:** type `Result<T, Error>`. A unit-free coefficient in [-1, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.

**Errors:**

- A common data rule is broken (see [Common input rules](#common-input-rules)).
- Lengths differ, an input is constant, or the result is nonfinite.
- The error message names the cause. Correct the input that it names, then call the function again.

**Example:**

```rust
use ricemath_descriptive_stats::pearson;

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let x = [1.0_f64, 2.0, 3.0, 4.0, 5.0];
    let y = [2.0_f64, 1.0, 4.0, 3.0, 7.0];
    println!("{}", pearson(&x, &y)?);
    Ok(())
}
```

Printed result:

```text
0.8241633836921342
```

**Method:** Use corrected sums of distances from the two means.

### `spearman`

**In plain words:** Measure whether larger values of one measurement tend to go with larger values of another. Use this when the relation can bend but keeps the same direction.

**Call:**

```rust
pub fn spearman<T: Float>(
    x: &[T],
    y: &[T],
    scratch: &mut [T],
) -> Result<T, Error>
```

**Inputs:**

- `x`: type `&[T]`; unit none; meaning: paired finite values, each in its own unit; limits: equal lengths, at least two values each, under the common count limit.
- `y`: type `&[T]`; unit none; meaning: paired finite values, each in its own unit; limits: equal lengths, at least two values each, under the common count limit.
- `scratch`: type `&mut [T]`; unit none; meaning: writable work space, at least 3 * n elements; limits: it holds copies in the input units and unit-free ranks or counts.

**Result:** type `Result<T, Error>`. A unit-free coefficient in [-1, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.

**Errors:**

- A common data rule is broken (see [Common input rules](#common-input-rules)).
- Lengths differ, an input is constant, or the result is nonfinite.
- Scratch is too short or its size overflows.
- The error message names the cause. Correct the input that it names, then call the function again.

**Example:**

```rust
use ricemath_descriptive_stats::spearman;

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let x = [1.0_f64, 2.0, 3.0, 4.0, 5.0];
    let y = [2.0_f64, 1.0, 4.0, 3.0, 7.0];
    let mut scratch = [0.0_f64; 15];
    println!("{}", spearman(&x, &y, &mut scratch)?);
    Ok(())
}
```

Printed result:

```text
0.8
```

**Method:** Compute Pearson correlation of tie-averaged ranks.

### `kendall_tau_b`

**In plain words:** Measure whether pairs agree about the ordering of two measurements. Use this when ties must be included in a rank comparison.

**Call:**

```rust
pub fn kendall_tau_b<T: Float>(x: &[T], y: &[T]) -> Result<T, Error>
```

**Inputs:**

- `x`: type `&[T]`; unit none; meaning: paired finite values, each in its own unit; limits: equal lengths, at least two values each, under the common count limit.
- `y`: type `&[T]`; unit none; meaning: paired finite values, each in its own unit; limits: equal lengths, at least two values each, under the common count limit.

**Result:** type `Result<T, Error>`. A unit-free coefficient in [-1, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.

**Errors:**

- A common data rule is broken (see [Common input rules](#common-input-rules)).
- Lengths differ, an input is constant, or the result is nonfinite.
- The pair count n * (n - 1) / 2 is not below the common count limit.
- The error message names the cause. Correct the input that it names, then call the function again.

**Example:**

```rust
use ricemath_descriptive_stats::kendall_tau_b;

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let x = [1.0_f64, 2.0, 3.0, 4.0, 5.0];
    let y = [2.0_f64, 1.0, 4.0, 3.0, 7.0];
    println!("{}", kendall_tau_b(&x, &y)?);
    Ok(())
}
```

Printed result:

```text
0.6
```

**Method:** Compare every pair and adjust agreement counts for ties.

### `kendall_tau_b_merge`

**In plain words:** Measure agreement in the ordering of two measurements for a larger sample. Use this when comparing every pair would take too long.

**Call:**

```rust
pub fn kendall_tau_b_merge<T: Float>(
    x: &[T],
    y: &[T],
    scratch: &mut [T],
) -> Result<T, Error>
```

**Inputs:**

- `x`: type `&[T]`; unit none; meaning: paired finite values, each in its own unit; limits: equal lengths, at least two values each, under the common count limit.
- `y`: type `&[T]`; unit none; meaning: paired finite values, each in its own unit; limits: equal lengths, at least two values each, under the common count limit.
- `scratch`: type `&mut [T]`; unit none; meaning: writable work space, at least 3 * n elements; limits: it holds copies in the input units and unit-free ranks or counts.

**Result:** type `Result<T, Error>`. A unit-free coefficient in [-1, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.

**Errors:**

- A common data rule is broken (see [Common input rules](#common-input-rules)).
- Lengths differ, an input is constant, or the result is nonfinite.
- The pair count n * (n - 1) / 2 is not below the common count limit.
- Scratch is too short or its size overflows.
- The error message names the cause. Correct the input that it names, then call the function again.

**Example:**

```rust
use ricemath_descriptive_stats::kendall_tau_b_merge;

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let x = [1.0_f64, 2.0, 3.0, 4.0, 5.0];
    let y = [2.0_f64, 1.0, 4.0, 3.0, 7.0];
    let mut scratch = [0.0_f64; 15];
    println!("{}", kendall_tau_b_merge(&x, &y, &mut scratch)?);
    Ok(())
}
```

Printed result:

```text
0.6
```

**Method:** Sort paired values and count reversed pairs with merge sorting.

### `pearson_test`

**In plain words:** Check for evidence of a straight-line association between two measurements. Use this when you need a p-value as well as the strength of the relation.

**Call:**

```rust
pub fn pearson_test<T: Float>(
    x: &[T],
    y: &[T],
    alternative: Alternative,
) -> Result<TestResult<T>, Error>
```

**Inputs:**

- `x`: type `&[T]`; unit none; meaning: paired finite values, each in its own unit; limits: equal lengths, at least three values each, under the common count limit.
- `y`: type `&[T]`; unit none; meaning: paired finite values, each in its own unit; limits: equal lengths, at least three values each, under the common count limit.
- `alternative`: type `Alternative`; unit none; meaning: a unit-free choice, `TwoSided`, `Less` or `Greater`; limits: none beyond the common input rules.

**Result:** type `Result<TestResult<T>, Error>`. A TestResult with a unit-free coefficient in [-1, 1] and p-value in [0, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.

**Errors:**

- A common data rule is broken (see [Common input rules](#common-input-rules)).
- Lengths differ, an input is constant, or the result is nonfinite.
- The error message names the cause. Correct the input that it names, then call the function again.

**Example:**

```rust
use ricemath_descriptive_stats::{Alternative, pearson_test};

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let x = [1.0_f64, 2.0, 3.0, 4.0, 5.0];
    let y = [2.0_f64, 1.0, 4.0, 3.0, 7.0];
    let result = pearson_test(&x, &y, Alternative::TwoSided)?;
    println!("r = {}", result.statistic);
    println!("p-value = {}", result.p_value);
    Ok(())
}
```

Printed result:

```text
r = 0.8241633836921342
p-value = 0.08613863131395942
```

**Method:** Compute Pearson correlation and a Student-t tail probability with n - 2 degrees of freedom.

### `spearman_test`

**In plain words:** Check for evidence that two measurements tend to move in the same direction. Use this when you need a p-value for a rank-based relation.

**Call:**

```rust
pub fn spearman_test<T: Float>(
    x: &[T],
    y: &[T],
    alternative: Alternative,
    scratch: &mut [T],
) -> Result<TestResult<T>, Error>
```

**Inputs:**

- `x`: type `&[T]`; unit none; meaning: paired finite values, each in its own unit; limits: equal lengths, at least three values each, under the common count limit.
- `y`: type `&[T]`; unit none; meaning: paired finite values, each in its own unit; limits: equal lengths, at least three values each, under the common count limit.
- `alternative`: type `Alternative`; unit none; meaning: a unit-free choice, `TwoSided`, `Less` or `Greater`; limits: none beyond the common input rules.
- `scratch`: type `&mut [T]`; unit none; meaning: writable work space, at least 3 * n elements; limits: it holds copies in the input units and unit-free ranks or counts.

**Result:** type `Result<TestResult<T>, Error>`. A TestResult with a unit-free coefficient in [-1, 1] and p-value in [0, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.

**Errors:**

- A common data rule is broken (see [Common input rules](#common-input-rules)).
- Lengths differ, an input is constant, or the result is nonfinite.
- Scratch is too short or its size overflows.
- The error message names the cause. Correct the input that it names, then call the function again.

**Example:**

```rust
use ricemath_descriptive_stats::{Alternative, spearman_test};

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let x = [1.0_f64, 2.0, 3.0, 4.0, 5.0];
    let y = [2.0_f64, 1.0, 4.0, 3.0, 7.0];
    let mut scratch = [0.0_f64; 15];
    let result = spearman_test(
        &x,
        &y,
        Alternative::TwoSided,
        &mut scratch,
    )?;
    println!("rho = {}", result.statistic);
    println!("p-value = {}", result.p_value);
    Ok(())
}
```

Printed result:

```text
rho = 0.8
p-value = 0.10408803866182781
```

**Method:** Compute Spearman correlation and an approximate Student-t tail probability with n - 2 degrees of freedom.

#### Data with limits

### `kaplan_meier`

**In plain words:** Estimate how the values of a set with limits are spread, when some values are only known to be above or below a limit. Use this for survival times, detection limits and similar data.

**Call:**

```rust
pub fn kaplan_meier<T: Float>(
    values: &[T],
    detected: &[bool],
    censoring: Censoring,
    order: &mut [usize],
    out_values: &mut [T],
    out_cdf: &mut [T],
    out_variance: &mut [T],
) -> Result<KaplanMeier<T>, Error>
```

**Inputs:**

- `values`: type `&[T]`; unit U; meaning: nonempty finite values; each limit is given by its value; limits: none beyond the common input rules.
- `detected`: type `&[bool]`; unit none; meaning: `true` for a measured value, `false` for a limit; same length as `values`; limits: none beyond the common input rules.
- `censoring`: type `Censoring`; unit none; meaning: `Right`: each limit is a lower limit; `Left`: each limit is an upper limit; limits: none beyond the common input rules.
- `order`: type `&mut [usize]`; unit none; meaning: work space; at least as long as `values`; limits: none beyond the common input rules.
- `out_values`: type `&mut [T]`; unit U; meaning: receives the distinct measured values in increasing order; room for each of them; limits: none beyond the common input rules.
- `out_cdf`: type `&mut [T]`; unit none; meaning: receives the estimate of P(X <= y) at each of them, in [0, 1]; limits: none beyond the common input rules.
- `out_variance`: type `&mut [T]`; unit none; meaning: receives the variance of that estimate; limits: none beyond the common input rules.

**Result:** type `Result<_, Error>`. A `KaplanMeier`: `steps` (the count of distinct measured values), `below_first` (the estimate of P(X < first value): 0 for `Right`) and its variance. `values` and `detected` stay unchanged.

**Errors:**

- A common data rule is broken (see [Common input rules](#common-input-rules)), `detected` has another length, or an output or `order` is too short.
- No value is measured (`NoValue`).
- The error message names the cause. Correct the input that it names, then call the function again.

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

**Method:** Take the risk set at each measured value, then the product of 1 - d/n and the sum of d/(n (n - d)). `Left` is the reflection of the `Right` case.

### `kaplan_meier_at`

**In plain words:** Read the estimated share of the population at or below a point from the result of `kaplan_meier`.

**Call:**

```rust
pub fn kaplan_meier_at<T: Float>(
    t: T,
    steps_values: &[T],
    steps_cdf: &[T],
    below_first: T,
) -> Result<T, Error>
```

**Inputs:**

- `t`: type `T`; unit U; meaning: a finite point; limits: none beyond the common input rules.
- `steps_values`: type `&[T]`; unit U; meaning: the increasing measured values from `kaplan_meier`, at least one; limits: none beyond the common input rules.
- `steps_cdf`: type `&[T]`; unit none; meaning: the estimates at them; same length; limits: none beyond the common input rules.
- `below_first`: type `T`; unit none; meaning: the estimate below the first value; finite; limits: none beyond the common input rules.

**Result:** type `Result<_, Error>`. The estimate at `t`, a unit-free number in [0, 1].

**Errors:**

- `t`, an input slice or `below_first` is empty, not finite or of another length.
- The error message names the cause. Correct the input that it names, then call the function again.

**Example:**

```rust
use ricemath_descriptive_stats::kaplan_meier_at;

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let f = kaplan_meier_at(2.5_f64, &[1.0, 2.0, 3.0], &[0.2, 0.4, 0.7], 0.0)?;
    assert_eq!(f, 0.4);
    Ok(())
}
```

**Method:** Find the last step at or below `t` by a binary search.

### `kaplan_meier_quantile`

**In plain words:** Find the smallest measured value below which a chosen share of the population lies, from the result of `kaplan_meier`. Use 0.5 for the median.

**Call:**

```rust
pub fn kaplan_meier_quantile<T: Float>(
    p: T,
    steps_values: &[T],
    steps_cdf: &[T],
    below_first: T,
) -> Result<T, Error>
```

**Inputs:**

- `p`: type `T`; unit none; meaning: above 0 and below 1; limits: none beyond the common input rules.
- `steps_values`: type `&[T]`; unit U; meaning: as for `kaplan_meier_at`; limits: none beyond the common input rules.
- `steps_cdf`: type `&[T]`; unit none; meaning: as for `kaplan_meier_at`; limits: none beyond the common input rules.
- `below_first`: type `T`; unit none; meaning: as for `kaplan_meier_at`; limits: none beyond the common input rules.

**Result:** type `Result<_, Error>`. A value of the data in unit U.

**Errors:**

- `p` is not above 0 and below 1, or a slice or `below_first` is not valid.
- `p` is at or below `below_first`, or no estimate reaches `p` (`NoValue`).
- The error message names the cause. Correct the input that it names, then call the function again.

**Example:**

```rust
use ricemath_descriptive_stats::kaplan_meier_quantile;

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let median = kaplan_meier_quantile(0.5_f64, &[1.0, 2.0, 3.0], &[0.2, 0.4, 0.7], 0.0)?;
    assert_eq!(median, 3.0);
    Ok(())
}
```

**Method:** Take the first step whose estimate is at least `p`.

### `kaplan_meier_mean`

**In plain words:** Estimate the mean of a set of values with limits, with its variance. The mean is a bound when the largest values are limits.

**Call:**

```rust
pub fn kaplan_meier_mean<T: Float>(
    values: &[T],
    detected: &[bool],
    censoring: Censoring,
    order: &mut [usize],
) -> Result<KaplanMeierMean<T>, Error>
```

**Inputs:**

- `values`: type `&[T]`; unit U; meaning: as for `kaplan_meier`; limits: none beyond the common input rules.
- `detected`: type `&[bool]`; unit none; meaning: as for `kaplan_meier`; limits: none beyond the common input rules.
- `censoring`: type `Censoring`; unit none; meaning: as for `kaplan_meier`; limits: none beyond the common input rules.
- `order`: type `&mut [usize]`; unit none; meaning: work space; at least as long as `values`; limits: none beyond the common input rules.

**Result:** type `Result<_, Error>`. A `KaplanMeierMean`: `mean` in unit U, `variance` in unit U squared and `restricted`.

**Errors:**

- A common data rule is broken, `detected` has another length, or `order` is too short.
- No value is measured, or the result is not finite (`NoValue`).
- The error message names the cause. Correct the input that it names, then call the function again.

**Example:**

```rust
use ricemath_descriptive_stats::{Censoring, kaplan_meier_mean};

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let r = kaplan_meier_mean(&[1.0_f64, 2.0, 3.0], &[true; 3], Censoring::Right, &mut [0; 3])?;
    assert!((r.mean - 2.0).abs() < 1e-12 && !r.restricted);
    Ok(())
}
```

**Method:** Sum the survival estimate times the width of each step from the first measured value to the largest value, and the squared tail sums times the Greenwood terms for the variance.

### `kaplan_meier_interval`

**In plain words:** Give a confidence interval for the estimated share at one point that always stays between 0 and 1.

**Call:**

```rust
pub fn kaplan_meier_interval<T: Float>(
    cdf: T,
    variance: T,
    censoring: Censoring,
    level: T,
) -> Result<CensoredInterval<T>, Error>
```

**Inputs:**

- `cdf`: type `T`; unit none; meaning: one estimate, in [0, 1]; limits: none beyond the common input rules.
- `variance`: type `T`; unit none; meaning: its variance, finite and not negative; limits: none beyond the common input rules.
- `censoring`: type `Censoring`; unit none; meaning: the kind of limits of the data; limits: none beyond the common input rules.
- `level`: type `T`; unit none; meaning: above 0 and below 1; no default; limits: none beyond the common input rules.

**Result:** type `Result<_, Error>`. A `CensoredInterval` with `low` and `high`, unit-free numbers with 0 < low < cdf < high < 1 when the variance is positive.

**Errors:**

- `cdf`, `variance` or `level` is out of range.
- The estimate is 0 or 1 for the product (`NoValue`).
- The error message names the cause. Correct the input that it names, then call the function again.

**Example:**

```rust
use ricemath_descriptive_stats::{Censoring, kaplan_meier_interval};

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let i = kaplan_meier_interval(0.4_f64, 0.02, Censoring::Right, 0.95)?;
    assert!(0.0 < i.low && i.low < 0.4 && 0.4 < i.high && i.high < 1.0);
    Ok(())
}
```

**Method:** Compute u = z sqrt(variance) / (P |ln P|) and the ends P^exp(u) and P^exp(-u).

### `logrank_test`

**In plain words:** Check whether two groups with limits differ in how their values are spread. Use this to compare survival times or measurements with detection limits.

**Call:**

```rust
pub fn logrank_test<T: Float>(
    x: &[T],
    x_detected: &[bool],
    y: &[T],
    y_detected: &[bool],
    censoring: Censoring,
    weight: CensoredWeight,
    alternative: Alternative,
    order: &mut [usize],
) -> Result<LogrankResult<T>, Error>
```

**Inputs:**

- `x`: type `&[T]`; unit U; meaning: nonempty finite first sample; limits: none beyond the common input rules.
- `x_detected`: type `&[bool]`; unit none; meaning: flags of `x`; same length; limits: none beyond the common input rules.
- `y`: type `&[T]`; unit U; meaning: nonempty finite second sample; limits: none beyond the common input rules.
- `y_detected`: type `&[bool]`; unit none; meaning: flags of `y`; same length; limits: none beyond the common input rules.
- `censoring`: type `Censoring`; unit none; meaning: the kind of limits of both samples; limits: none beyond the common input rules.
- `weight`: type `CensoredWeight`; unit none; meaning: `Logrank` or `Gehan`; limits: none beyond the common input rules.
- `alternative`: type `Alternative`; unit none; meaning: `TwoSided`, `Less` or `Greater`; limits: none beyond the common input rules.
- `order`: type `&mut [usize]`; unit none; meaning: work space; at least the two lengths together; limits: none beyond the common input rules.

**Result:** type `Result<_, Error>`. A `LogrankResult`: `score`, `variance`, `statistic` (positive when the first sample has larger values) and `p_value` in [0, 1].

**Errors:**

- A common data rule is broken, a flag slice has another length, or `order` is too short.
- No value is measured, or the variance is 0 (`NoValue`).
- The error message names the cause. Correct the input that it names, then call the function again.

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

**Method:** Sum the weighted differences and the hypergeometric variances over the measured values of the pooled data, then use the normal tail.

### `generalized_kendall`

**In plain words:** Measure how two paired variables move together when some values are limits. Use this when one or both variables have detection limits.

**Call:**

```rust
pub fn generalized_kendall<T: Float>(
    x: &[T],
    x_detected: &[bool],
    x_censoring: Censoring,
    y: &[T],
    y_detected: &[bool],
    y_censoring: Censoring,
    alternative: Alternative,
) -> Result<CensoredKendall<T>, Error>
```

**Inputs:**

- `x`: type `&[T]`; unit U; meaning: at least three finite values; limits: none beyond the common input rules.
- `x_detected`: type `&[bool]`; unit none; meaning: flags of `x`; same length; limits: none beyond the common input rules.
- `x_censoring`: type `Censoring`; unit none; meaning: the kind of limits of `x`; limits: none beyond the common input rules.
- `y`: type `&[T]`; unit V; meaning: as many finite values as `x`; limits: none beyond the common input rules.
- `y_detected`: type `&[bool]`; unit none; meaning: flags of `y`; limits: none beyond the common input rules.
- `y_censoring`: type `Censoring`; unit none; meaning: the kind of limits of `y`; limits: none beyond the common input rules.
- `alternative`: type `Alternative`; unit none; meaning: `TwoSided`, `Less` or `Greater`; limits: none beyond the common input rules.

**Result:** type `Result<_, Error>`. A `CensoredKendall`: `tau` in [-1, 1], `score`, `variance`, `statistic` and `p_value` in [0, 1].

**Errors:**

- A common data rule is broken, a length differs, or fewer than three pairs are given.
- No pair has a known order in `x` or in `y`, or the variance is 0 (`NoValue`).
- The error message names the cause. Correct the input that it names, then call the function again.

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

**Method:** Sum the products of the pair orders over all ordered pairs, with the exact variance over all pairings and the normal tail. Time N squared, no work memory.

### `f_test_variances`

**In plain words:** Compare the spread of two samples with the F test. Use it when you want to know whether two groups have the same variance; it is sensitive to data that are not bell-shaped.

**Call:**

```rust
pub fn f_test_variances<T: Float>(x: &[T], y: &[T]) -> Result<FTestResult<T>, Error>
```

**Inputs:**

- `x`: type `&[T]`; unit U; at least 2 finite values.
- `y`: type `&[T]`; unit U; at least 2 finite values, not all equal.

**Result:** `FTestResult` with `statistic` F = s1^2/s2^2 (no unit), `df1`, `df2`, `p_less` (lower tail), `p_greater` (upper tail) and `p_two_sided = min(1, 2 min(p_less, p_greater))`. The test is a definition, not read from a source.

**Errors:** a sample has fewer than 2 values, a value is not finite, or the variance of `y` is 0.

**Method:** Divide the two sample variances and read both tails of the F distribution with `n1 - 1` and `n2 - 1` degrees of freedom.

**Example:**

```rust
let r = ricemath_descriptive_stats::f_test_variances(&[1.0_f64, 2.0, 4.0, 8.0], &[1.0, 2.0, 3.0, 4.0]).unwrap();
assert!(r.statistic > 1.0);
```

### `levene`

**In plain words:** Check whether several groups have the same spread. Choose the centre of each group: the mean, the median or a trimmed mean.

**Call:**

```rust
pub fn levene<T: Float>(groups: &[&[T]], centre: Centre<T>, work: &mut [T]) -> Result<LeveneResult<T>, Error>
```

**Inputs:**

- `groups`: type `&[&[T]]`; unit U; at least 2 groups of at least 2 finite values.
- `centre`: type `Centre<T>`; `Mean`, `Median` or `Trimmed(fraction)` with fraction in [0, 1/2).
- `work`: type `&mut [T]`; at least N elements, N the total number of values.

**Result:** `LeveneResult` with `statistic` W, `df1 = k - 1`, `df2 = N - k` and `p`, the upper tail of F. No unit. Source: NIST/SEMATECH e-Handbook, section 1.3.5.10.

**Errors:** there are fewer than 2 groups, a group has fewer than 2 values, a value is not finite, `work` is too short, the trim fraction is invalid, or all Z values are equal.

**Method:** Replace each value by its distance from the centre of its group, then run a one-way analysis of variance on these distances and read the upper tail of F.

**Example:**

```rust
use ricemath_descriptive_stats::variance_tests::{Centre, levene};
let (a, b) = ([1.0_f64, 2.0, 3.0, 4.0], [1.0, 5.0, 9.0, 13.0]);
let r = levene(&[&a, &b], Centre::Median, &mut [0.0; 8]).unwrap();
assert_eq!(r.df1, 1.0);
```

### `brown_forsythe`

**In plain words:** Check whether several groups have the same spread, with the median as the centre of each group. It is the Levene test with the median.

**Call:**

```rust
pub fn brown_forsythe<T: Float>(groups: &[&[T]], work: &mut [T]) -> Result<LeveneResult<T>, Error>
```

**Inputs:**

- `groups`: type `&[&[T]]`; unit U; at least 2 groups of at least 2 finite values.
- `work`: type `&mut [T]`; at least N elements, N the total number of values.

**Result:** The same `LeveneResult` as `levene` with the median centre. No unit.

**Errors:** the inputs of `levene` are invalid.

**Method:** Run `levene` with the median as the centre.

**Example:**

```rust
use ricemath_descriptive_stats::variance_tests::brown_forsythe;
let (a, b) = ([1.0_f64, 2.0, 3.0, 4.0], [1.0, 5.0, 9.0, 13.0]);
let r = brown_forsythe(&[&a, &b], &mut [0.0; 8]).unwrap();
assert!(r.statistic > 0.0);
```

### `bartlett`

**In plain words:** Check whether several groups have the same variance with Bartlett's test. It is sensitive to data that are not bell-shaped.

**Call:**

```rust
pub fn bartlett<T: Float>(groups: &[&[T]]) -> Result<BartlettResult<T>, Error>
```

**Inputs:**

- `groups`: type `&[&[T]]`; unit U; at least 2 groups of at least 2 finite values, none constant.

**Result:** `BartlettResult` with `statistic` T, `df = k - 1` and `p`, the upper tail of chi-square. No unit. Source: NIST/SEMATECH e-Handbook, section 1.3.5.7.

**Errors:** there are fewer than 2 groups, a group has fewer than 2 values, a value is not finite, or a group has zero variance.

**Method:** Compare the pooled log variance with the log variances of the groups, divide by the correction term, and read the upper tail of chi-square with `k - 1` degrees of freedom.

**Example:**

```rust
let (a, b) = ([1.0_f64, 2.0, 3.0, 4.0], [1.0, 5.0, 9.0, 13.0]);
let r = ricemath_descriptive_stats::bartlett(&[&a, &b]).unwrap();
assert_eq!(r.df, 1.0);
```

### `bartlett_from_summary`

**In plain words:** Run Bartlett's test when you have only the size and the variance of each group.

**Call:**

```rust
pub fn bartlett_from_summary<T: Float>(n: &[usize], variance: &[T]) -> Result<BartlettResult<T>, Error>
```

**Inputs:**

- `n`: type `&[usize]`; the size of each group, at least 2.
- `variance`: type `&[T]`; unit U squared; the sample variance of each group (divisor n - 1), finite and above 0.

**Result:** The same `BartlettResult` as `bartlett`. No unit.

**Errors:** there are fewer than 2 groups, `n` and `variance` differ in length, a size is below 2, or a variance is not finite and above 0.

**Method:** The same as `bartlett`, from the sizes and variances.

**Example:**

```rust
let r = ricemath_descriptive_stats::bartlett_from_summary(&[5, 5], &[1.0_f64, 1.0]).unwrap();
assert_eq!(r.p, 1.0);
```

#### Choose a quantile rule

### `from_number`

**In plain words:** Choose a quantile rule from its number. Use this when a setting or user input gives the rule as a number.

**Call:**

```rust
// A method of `QuantileType`.
pub const fn from_number(n: u32) -> Option<Self>
```

**Inputs:**

- `n`: type `u32`; unit none; meaning: unit-free u32 rule number; limits: 1 through 9 select a rule.

**Result:** type `Option<Self>`. Some(QuantileType) for 1 through 9; None for all other u32 values.

**Errors:**

None. It does not return an error; an unknown number gives None.

**Example:**

```rust
use ricemath_descriptive_stats::QuantileType;

fn main() {
    println!("{:?}", QuantileType::from_number(7));
    println!("{:?}", QuantileType::from_number(10));
}
```

Printed result:

```text
Some(Type7)
None
```

**Method:** Match the number to its named quantile rule.

### `number`

**In plain words:** Read the number of a quantile rule. Use this to display or save the choice made by a user.

**Call:**

```rust
// A method of `QuantileType`.
pub const fn number(self) -> u32
```

**Inputs:**

- `self`: type `Self`; unit none; meaning: any QuantileType value; limits: no unit.

**Result:** type `u32`. A unit-free u32 number from 1 through 9.

**Errors:**

None. It cannot fail.

**Example:**

```rust
use ricemath_descriptive_stats::QuantileType;

fn main() {
    println!("{}", QuantileType::Type7.number());
}
```

Printed result:

```text
7
```

**Method:** Match the named rule to its number.

#### Float methods

### `from_f64`

**In plain words:** Convert a stored f64 number to the chosen number type. Use this when you need f32 input from an f64 value.

**Call:**

```rust
// A method of the trait `Float`; `f32` and `f64` implement it.
fn from_f64(v: f64) -> Self
```

**Inputs:**

- `v`: type `f64`; unit U; meaning: any f64 value in U, including NaN and infinity; limits: none beyond the common input rules.

**Result:** type `Self`. The nearest value in U; conversion to f32 can round or overflow.

**Errors:**

None. It does not return an error; the result can contain the special values described above.

**Example:**

```rust
use ricemath_descriptive_stats::Float;

fn main() {
    println!("{}", <f32 as Float>::from_f64(0.1));
}
```

Printed result:

```text
0.1
```

**Method:** Use the built-in numeric conversion.

### `to_f64`

**In plain words:** Convert a stored number to f64. Use this when another calculation needs that type.

**Call:**

```rust
// A method of the trait `Float`; `f32` and `f64` implement it.
fn to_f64(self) -> f64
```

**Inputs:**

- `self`: type `Self` (`f32` or `f64`); unit U; meaning: any f32 or f64 value in U; limits: none beyond the common input rules.

**Result:** type `f64`. The same value as f64, exactly for finite inputs.

**Errors:**

None. It does not return an error; the result can contain the special values described above.

**Example:**

```rust
use ricemath_descriptive_stats::Float;

fn main() {
    println!("{}", Float::to_f64(0.5_f32));
}
```

Printed result:

```text
0.5
```

**Method:** Use an exact widening conversion.

### `abs`

**In plain words:** Find the size of a number without its sign. Use this to describe a distance from zero.

**Call:**

```rust
// A method of the trait `Float`; `f32` and `f64` implement it.
fn abs(self) -> Self
```

**Inputs:**

- `self`: type `Self` (`f32` or `f64`); unit U; meaning: any float in U; limits: none beyond the common input rules.

**Result:** type `Self`. The absolute value in U; NaN stays NaN.

**Errors:**

None. It does not return an error; the result can contain the special values described above.

**Example:**

```rust
use ricemath_descriptive_stats::Float;

fn main() {
    println!("{}", Float::abs(-2.5_f64));
}
```

Printed result:

```text
2.5
```

**Method:** Clear the sign bit.

### `min`

**In plain words:** Choose the smaller of two numbers. Use this to keep the lower of two limits.

**Call:**

```rust
// A method of the trait `Float`; `f32` and `f64` implement it.
fn min(self, other: Self) -> Self
```

**Inputs:**

- `self`: type `Self` (`f32` or `f64`); unit U; meaning: any floats in the same unit U; limits: none beyond the common input rules.
- `other`: type `Self`; unit U; meaning: any floats in the same unit U; limits: none beyond the common input rules.

**Result:** type `Self`. The smaller value in U; it returns other when comparison is false, including NaN comparisons.

**Errors:**

None. It does not return an error; the result can contain the special values described above.

**Example:**

```rust
use ricemath_descriptive_stats::Float;

fn main() {
    println!("{}", Float::min(2.0_f64, 3.0));
}
```

Printed result:

```text
2
```

**Method:** Compare the values and select one.

### `max`

**In plain words:** Choose the larger of two numbers. Use this to keep the higher of two limits.

**Call:**

```rust
// A method of the trait `Float`; `f32` and `f64` implement it.
fn max(self, other: Self) -> Self
```

**Inputs:**

- `self`: type `Self` (`f32` or `f64`); unit U; meaning: any floats in the same unit U; limits: none beyond the common input rules.
- `other`: type `Self`; unit U; meaning: any floats in the same unit U; limits: none beyond the common input rules.

**Result:** type `Self`. The larger value in U; it returns other when comparison is false, including NaN comparisons.

**Errors:**

None. It does not return an error; the result can contain the special values described above.

**Example:**

```rust
use ricemath_descriptive_stats::Float;

fn main() {
    println!("{}", Float::max(2.0_f64, 3.0));
}
```

Printed result:

```text
3
```

**Method:** Compare the values and select one.

### `floor`

**In plain words:** Round a number down to a whole number. Use this when a fractional count must not be rounded up.

**Call:**

```rust
// A method of the trait `Float`; `f32` and `f64` implement it.
fn floor(self) -> Self
```

**Inputs:**

- `self`: type `Self` (`f32` or `f64`); unit U; meaning: any float in U; limits: none beyond the common input rules.

**Result:** type `Self`. The largest integer not above the input, in U; infinity and NaN propagate.

**Errors:**

None. It does not return an error; the result can contain the special values described above.

**Example:**

```rust
use ricemath_descriptive_stats::Float;

fn main() {
    println!("{}", Float::floor(2.7_f64));
}
```

Printed result:

```text
2
```

**Method:** Call the libm floor operation.

### `mul_add`

**In plain words:** Multiply two numbers and add a third with one rounding. Use this when separate operations would lose useful detail.

**Call:**

```rust
// A method of the trait `Float`; `f32` and `f64` implement it.
fn mul_add(self, a: Self, b: Self) -> Self
```

**Inputs:**

- `self`: type `Self` (`f32` or `f64`); unit none; meaning: any floats; limits: their units multiply.
- `a`: type `Self`; unit none; meaning: any floats; limits: their units multiply.
- `b`: type `Self`; unit none; meaning: any float with the unit of self times a; limits: none beyond the common input rules.

**Result:** type `Self`. The product plus b, in the product unit; special values follow floating-point rules.

**Errors:**

None. It does not return an error; the result can contain the special values described above.

**Example:**

```rust
use ricemath_descriptive_stats::Float;

fn main() {
    println!("{}", Float::mul_add(2.0_f64, 3.0, 4.0));
}
```

Printed result:

```text
10
```

**Method:** Call the libm fused multiply-add operation.

### `sqrt`

**In plain words:** Find the square root of a number. Use this to turn variance into a standard deviation.

**Call:**

```rust
// A method of the trait `Float`; `f32` and `f64` implement it.
fn sqrt(self) -> Self
```

**Inputs:**

- `self`: type `Self` (`f32` or `f64`); unit U; meaning: a float in U squared; limits: nonnegative values have a real root.

**Result:** type `Self`. The square root in U; a negative input gives NaN.

**Errors:**

None. It does not return an error; the result can contain the special values described above.

**Example:**

```rust
use ricemath_descriptive_stats::Float;

fn main() {
    println!("{}", Float::sqrt(9.0_f64));
}
```

Printed result:

```text
3
```

**Method:** Call the libm square root operation.

### `exp`

**In plain words:** Raise the natural base e to a chosen power. Use this to undo a natural logarithm.

**Call:**

```rust
// A method of the trait `Float`; `f32` and `f64` implement it.
fn exp(self) -> Self
```

**Inputs:**

- `self`: type `Self` (`f32` or `f64`); unit none; meaning: any unit-free float; limits: none beyond the common input rules.

**Result:** type `Self`. A unit-free exponential; it can underflow to zero or overflow to infinity.

**Errors:**

None. It does not return an error; the result can contain the special values described above.

**Example:**

```rust
use ricemath_descriptive_stats::Float;

fn main() {
    println!("{}", Float::exp(1.0_f64));
}
```

Printed result:

```text
2.7182818284590455
```

**Method:** Call the libm exponential operation.

### `ln`

**In plain words:** Find a natural logarithm. Use this to work with ratios that span a wide range.

**Call:**

```rust
// A method of the trait `Float`; `f32` and `f64` implement it.
fn ln(self) -> Self
```

**Inputs:**

- `self`: type `Self` (`f32` or `f64`); unit none; meaning: a unit-free float; limits: positive values have a finite logarithm.

**Result:** type `Self`. A unit-free logarithm; zero gives negative infinity and negative inputs give NaN.

**Errors:**

None. It does not return an error; the result can contain the special values described above.

**Example:**

```rust
use ricemath_descriptive_stats::Float;

fn main() {
    println!("{}", Float::ln(10.0_f64));
}
```

Printed result:

```text
2.302585092994046
```

**Method:** Call the libm natural logarithm operation.

### `ln_gamma`

**In plain words:** Find the logarithm of the size of the gamma function. Use this for probability calculations with very large intermediate values.

**Call:**

```rust
// A method of the trait `Float`; `f32` and `f64` implement it.
fn ln_gamma(self) -> Self
```

**Inputs:**

- `self`: type `Self` (`f32` or `f64`); unit none; meaning: any unit-free float; limits: positive inputs avoid gamma poles.

**Result:** type `Self`. The unit-free logarithm of the absolute gamma value; poles give infinity and NaN propagates.

**Errors:**

None. It does not return an error; the result can contain the special values described above.

**Example:**

```rust
use ricemath_descriptive_stats::Float;

fn main() {
    println!("{}", Float::ln_gamma(5.0_f64));
}
```

Printed result:

```text
3.1780538303479458
```

**Method:** Call the libm log-gamma operation and discard its sign result.

### `erfc`

**In plain words:** Find a complementary error-function value. Use this when you calculate probabilities in a normal tail.

**Call:**

```rust
// A method of the trait `Float`; `f32` and `f64` implement it.
fn erfc(self) -> Self
```

**Inputs:**

- `self`: type `Self` (`f32` or `f64`); unit none; meaning: any unit-free float; limits: none beyond the common input rules.

**Result:** type `Self`. A unit-free value from 0 to 2 for real inputs; NaN propagates.

**Errors:**

None. It does not return an error; the result can contain the special values described above.

**Example:**

```rust
use ricemath_descriptive_stats::Float;

fn main() {
    println!("{}", Float::erfc(1.0_f64));
}
```

Printed result:

```text
0.15729920705028513
```

**Method:** Call the libm complementary error function.

### `total_cmp`

**In plain words:** Compare any two stored numbers in a fixed order. Use this when a sort must also handle signed zeros and NaN values.

**Call:**

```rust
// A method of the trait `Float`; `f32` and `f64` implement it.
fn total_cmp(&self, other: &Self) -> Ordering
```

**Inputs:**

- `self`: type `Self` (`f32` or `f64`); unit U; meaning: references to any floats in the same unit U; limits: none beyond the common input rules.
- `other`: type `&Self`; unit U; meaning: references to any floats in the same unit U; limits: none beyond the common input rules.

**Result:** type `Ordering`. Unit-free Less, Equal or Greater; negative zero precedes positive zero and NaN values have ordered positions.

**Errors:**

None. It does not return an error; the result can contain the special values described above.

**Example:**

```rust
use ricemath_descriptive_stats::Float;

fn main() {
    println!("{:?}", Float::total_cmp(&1.0_f64, &2.0));
}
```

Printed result:

```text
Less
```

**Method:** Use the IEEE 754 total order.

### `is_nan`

**In plain words:** Check whether a number marks an undefined result. Use this before you accept a value from another calculation.

**Call:**

```rust
// A method of the trait `Float`; `f32` and `f64` implement it.
fn is_nan(self) -> bool
```

**Inputs:**

- `self`: type `Self` (`f32` or `f64`); unit none; meaning: any float in any unit; limits: none beyond the common input rules.

**Result:** type `bool`. A unit-free boolean, true only for NaN.

**Errors:**

None. It does not return an error; the result can contain the special values described above.

**Example:**

```rust
use ricemath_descriptive_stats::Float;

fn main() {
    println!("{}", Float::is_nan(f64::NAN));
}
```

Printed result:

```text
true
```

**Method:** Inspect the floating-point value class.

### `is_finite`

**In plain words:** Check whether a number is finite. Use this to reject infinity and undefined results.

**Call:**

```rust
// A method of the trait `Float`; `f32` and `f64` implement it.
fn is_finite(self) -> bool
```

**Inputs:**

- `self`: type `Self` (`f32` or `f64`); unit none; meaning: any float in any unit; limits: none beyond the common input rules.

**Result:** type `bool`. A unit-free boolean, false for infinity and NaN.

**Errors:**

None. It does not return an error; the result can contain the special values described above.

**Example:**

```rust
use ricemath_descriptive_stats::Float;

fn main() {
    println!("{}", Float::is_finite(f64::INFINITY));
}
```

Printed result:

```text
false
```

**Method:** Inspect the floating-point value class.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

### Running statistics (module `streaming`)

These types hold a few numbers, allocate nothing and take one value at a time.

### `RunningMoments`

**In plain words:** Keep the count, mean, spread, skewness and kurtosis of values that arrive one at a time. Use this when you cannot store every value, for example on a logger.

**Inputs:**

- `x`: a finite value in U, given to `push`; `push_slice` takes a slice and `merge` takes another state.
- `bias`: `Bias::Biased` or `Bias::Corrected`, for `skewness` and `kurtosis`.

**Result:** `mean`, `min`, `max`, `standard_deviation` and `standard_error` in U; `variance` and `variance_population` in U squared; `skewness` and `kurtosis` without unit; `count` as a number.

**Errors:** A pushed value is NaN or infinite, or the count passes the exact limit of the type. A result needs more values than the state holds (variance 2, corrected skewness 3, corrected kurtosis 4). The spread is zero for a skewness or a kurtosis. The result is not finite.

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

### `RunningWeighted`

**In plain words:** Keep a weighted mean and weighted variance of values that arrive one at a time with a weight each. Use this when each reading has its own positive weight.

**Inputs:**

- `x`: a finite value in U.
- `w`: a finite weight above zero, without unit.

**Result:** `mean` in U; `variance` in U squared; `sum_of_weights` without unit.

**Errors:** A value is NaN or infinite, a weight is not finite or not above zero, or the sum of weights is not finite. The state is empty when a result is read. The corrected denominator of `variance_reliability` is not above zero.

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

### `RunningCovariance`

**In plain words:** Keep the covariance, correlation and best-fit line of pairs that arrive one at a time. Use this to follow how two measurements move together without storing them.

**Inputs:**

- `x`: a finite value in the unit of x.
- `y`: a finite value in the unit of y.

**Result:** `covariance` in the unit of x times the unit of y; `correlation` without unit; `slope` in the unit of y per unit of x; `intercept` in the unit of y.

**Errors:** A value is NaN or infinite, or the count passes the exact limit of the type. Fewer than two pairs are in the state. A correlation needs x and y that both vary, and a slope needs x that varies.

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

### `ExponentialMoments`

**In plain words:** Keep a mean and a variance that give more weight to recent values. Use this to follow a signal that drifts.

**Inputs:**

- `alpha`: a finite number above 0 and at most 1, without unit, given to `new`.
- `x`: a finite value in U.

**Result:** `mean` and `standard_deviation` in U; `variance` in U squared.

**Errors:** Alpha is not finite, not above 0 or above 1. A value is NaN or infinite. The state is empty when a result is read.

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

### `p_adjust`

**In plain words:** Correct many p-values at once, so that false findings stay under control. Use Bonferroni, Sidak, Holm or Holm-Sidak to control the chance of any false finding; use Benjamini-Hochberg or Benjamini-Yekutieli to control the share of false findings.

**More detail:** Pass the p-values of one family of tests and one method. The adjusted values keep the input order, and each is cut at 1.

**Call:**

```rust
pub fn p_adjust<T: Float>(p: &[T], method: AdjustMethod, out: &mut [T], work: &mut [usize]) -> Result<(), Error>
```

**Inputs:**

- `p`: unit-free p-values, each finite and in [0, 1], at least one; `method`: one of the seven unit-free `AdjustMethod` choices.
- `alpha` (for `reject` only): unit-free level, above 0 and below 1.
- `out` (or `out_flags`) and `work`: writable slices of at least `p.len()` elements each; the crate does not allocate.

**Result:** `p_adjust` writes the adjusted p-values, in the input order, each in [0, 1]. `reject` writes the flags and returns the number of rejections.

**Errors:** `p` is empty, or holds a NaN, an infinite value or a value outside [0, 1]; `alpha` is not in (0, 1); an output or `work` slice is shorter than `p`.

**Method:** Bonferroni `min(1, m p_i)`; Sidak `1 - (1 - p_i)^m`; Holm and Holm-Sidak take running maxima over the sorted p-values; Hochberg, Benjamini-Hochberg and Benjamini-Yekutieli take running minima from the largest value. Hochberg needs independent tests or some positive dependence; Benjamini-Yekutieli works under any dependence. There is no `_u` form: the adjusted values are probabilities.

**Example:**

```rust
use ricemath_descriptive_stats::{AdjustMethod, p_adjust};
let p = [0.01_f64, 0.04, 0.03, 0.005];
let (mut out, mut work) = ([0.0_f64; 4], [0_usize; 4]);
p_adjust(&p, AdjustMethod::Holm, &mut out, &mut work).unwrap();
// out is about [0.03, 0.06, 0.06, 0.02]
```

### `reject`

**In plain words:** Decide which tests stay significant after the correction, at a level you choose. It uses the same methods as `p_adjust`, applied to the p-values directly, and returns how many tests are rejected.

**More detail:** The rule is the step rule of the method (for example `alpha / m` for Bonferroni, or the largest `k` with `p_(k) <= k alpha / m` for Benjamini-Hochberg); the flags follow the input order.

**Call:**

```rust
pub fn reject<T: Float>(p: &[T], alpha: T, method: AdjustMethod, out_flags: &mut [bool], work: &mut [usize]) -> Result<usize, Error>
```

**Inputs:**

- `p`: unit-free p-values, each finite and in [0, 1], at least one; `method`: one of the seven unit-free `AdjustMethod` choices.
- `alpha` (for `reject` only): unit-free level, above 0 and below 1.
- `out` (or `out_flags`) and `work`: writable slices of at least `p.len()` elements each; the crate does not allocate.

**Result:** `reject` writes one flag per p-value, in the input order: 1 for a rejected test, 0 otherwise; it returns the number of rejections.

**Errors:** `p` is empty, or holds a NaN, an infinite value or a value outside [0, 1]; `alpha` is not in (0, 1); an output or `work` slice is shorter than `p`.

**Method:** Bonferroni `min(1, m p_i)`; Sidak `1 - (1 - p_i)^m`; Holm and Holm-Sidak take running maxima over the sorted p-values; Hochberg, Benjamini-Hochberg and Benjamini-Yekutieli take running minima from the largest value. Hochberg needs independent tests or some positive dependence; Benjamini-Yekutieli works under any dependence. There is no `_u` form: the adjusted values are probabilities.

**Example:**

```rust
use ricemath_descriptive_stats::{AdjustMethod, reject};
let p = [0.01_f64, 0.04, 0.03, 0.005];
let (mut flags, mut work) = ([false; 4], [0_usize; 4]);
let count = reject(&p, 0.05, AdjustMethod::BenjaminiHochberg, &mut flags, &mut work).unwrap();
// count is 4
```


### Data that does not fit in memory (module `streaming`)

`RunningHistogram` counts values in fixed bins and gives a density and the bin that holds a percentile.
`QuantileSketch` gives a percentile of data that you cannot sort, with a stated largest relative error
(for example 1 %); when your memory cannot hold the range of the data, the result says that the bound
does not hold. Both use slices of counts that you own, allocate nothing, join parts with `merge`, and
give equal results for equal data in any order. `push_slice_skipping` on each running type adds the
finite values of a slice, skips the others and returns how many it skipped.
Python, R, Java, C#, Fortran and MATLAB have both types over the C library (`RunningHistogram`, `QuantileSketch`; in R `rm_running_histogram` and `rm_quantile_sketch`; in Fortran `rm_histogram` and `rm_sketch`; in MATLAB `ricemath.stats.running_histogram` and `ricemath.stats.quantile_sketch`); one call adds a whole array.

Go (`NewRunningHistogram`, `NewQuantileSketch`) and JavaScript (`RunningHistogram`, `QuantileSketch`) have the running percentiles and histograms too, with the same skip forms and merge. The other languages do not have them yet.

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

The page [functions](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/pages/functions.md) has a chunk loop in "Data that does not fit in memory".

## Errors

`Error` is a non-exhaustive enum. It implements `Display` and `core::error::Error`.
`InvalidInput { name, reason }` names the bad argument. `NoValue { reason }` means that valid inputs have no finite result.
The functions check the inputs in the order of the signature. Add a wildcard match arm for new enum variants.

- Each data value must be finite. NaN and infinity give InvalidInput named data, x, y or weights. Lengths must be exactly countable in the float type. Most functions need nonempty data; sort_values accepts empty input.
- Corrected variance, skewness and kurtosis need at least 2, 3 and 4 values. Sn, Qn and correlations need at least 2. Correlation pairs and data/weights must have the same lengths.
- Quantile p must be finite in [0, 1]. Cut proportions must be finite in [0, 1/2). Quantile_sorted needs ascending input. Weights must be finite and nonnegative, with a positive sum.
- A short scratch, order or out slice gives InvalidInput with the name of that buffer. No function allocates. Exact Mann-Whitney needs max(m + n, floor(mn/2) + 1) scratch elements. Exact Wilcoxon needs max(n, floor(r(r + 1)/4) + 1); r excludes zeros only for Wilcox. The normal approximations need m + n and n.
- Exact Mann-Whitney rejects pooled ties and counts C(m + n, m) above 2^(MANTISSA_DIGITS − 2). Exact Wilcoxon rejects ranked zeros, tied magnitudes and r >= MANTISSA_DIGITS. These errors are InvalidInput named method. The crate does not select a method automatically. Fisher rejects totals that overflow or are >= 2^MANTISSA_DIGITS, named table.
- Zero spread gives NoValue for skewness, kurtosis and correlations. A zero normal-approximation variance gives NoValue. Wilcox gives NoValue when it discards all values. A result outside the finite type range gives NoValue. Exception: the Fisher odds ratio can be infinite or NaN, but its p-value is defined.

## Number types

Use `f32` or `f64` literals to select the sealed `Float` implementation. The examples above select `f64`.
In the signatures, `T` means `f32` or `f64`. The same API supports both types, with different count and precision limits.
For `no_std`, set `default-features = false` in the dependency. The crate uses `libm` for transcendental math and buffers of the caller for storage.

The root also exports `Float`, `Error`, the option enums `QuantileType`, `Bias`, `TieMethod`, `Alternative`, `Method`, `ZeroMethod`, and `TestResult<T> { statistic, p_value }`.
`QuantileType::from_number` changes a number 1–9 to an option, and `number` gives the type number.
`MAD_NORMAL`, `SN_NORMAL` and `QN_NORMAL` are generated consistency constants. `VERSION` is the package version. See [src/types.rs](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/src/types.rs).

Hyndman-Fan types 1–3 and the trimmed/winsorized cut counts use the exact product of the binary p and n. Thus results can be different from numpy/scipy at jumps.
Sn and Qn use asymptotic normal constants without small-sample corrections.

## Accuracy

The crate was compared with reference values that come from exact fractions or from the mpmath library at 60 digits.
[The validation report](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/validation-report.json) records 3,027 `f32` and 17,943 `f64` value rows. All 532 `f32` and 364 `f64` rows that expect an error matched.
A second, independent method checked the reference values.
The crate was also compared with numpy and scipy (`float64` values): 2,619 `f32` and 2,736 `f64` rows. Sn and Qn have no such reference, and the reports leave out jump cases where the rules differ.
Rust tests check properties too, for example that the result does not change when you permute the data, and that a shift or a scale changes the result as expected.
The largest error is 0.844 for `f32` and 1.12 for `f64`. The error is measured as |result − reference| / (epsilon × scale), where epsilon is the smallest step of the float type.
Scale and tolerance are specific to each comparison. Thus these numbers are measured agreements, not universal error bounds.
The checks run with default features and with `no_std` on the host.

The largest error of each function, `f64` / `f32`, in the same units:

| Function | Largest error f64 / f32 |
|---|---|
| `sort_values` | 0 / 0 |
| `median` | 0 / 0 |
| `rank` | 0 / 0 |
| `quantile` | 0.671 / 0.517 |
| `quantile_sorted` | 0.429 / 0.363 |
| `iqr` | 0.336 / 0.216 |
| `mean` | 0.0659 / 0.109 |
| `variance` | 0.283 / 0.145 |
| `skewness` | 0.295 / 0.844 |
| `kurtosis` | 1.12 / 0.563 |
| `weighted_mean` | 0 / 0.12 |
| `weighted_variance` | 0 / 0.0749 |
| `trimmed_mean` | 0.4 / 0.475 |
| `winsorized_mean` | 0.4 / 0.475 |
| `hodges_lehmann` | 0 / 0 |
| `mad` | 0.336 / 0.0812 |
| `mad_normal` | 0.336 / 0.254 |
| `sn` | 0.419 / 0.149 |
| `qn` | 0.0923 / 0.106 |
| `mann_whitney` | 0.985 / 0.609 |
| `wilcoxon` | 0.736 / 0.83 |
| `fisher_exact` | 0.00985 / 0.375 |
| `pearson` | 1 / 0.184 |
| `spearman` | 0 / 0.784 |
| `kendall_tau_b` | 0.588 / 0.206 |

## Sources

The formulas come from the mathematical definitions. Nobody read the papers below to write them.
The methods are these:

- Sample quantiles: the nine rules of Hyndman and Fan (1996).
- Robust scale: the Sn and Qn estimators of Rousseeuw and Croux (1993).
- Robust location: the estimator of Hodges and Lehmann (1963).
- Tests: Mann and Whitney (1947), Wilcoxon (1945) with the zero rules of Pratt (1959), Fisher (1922), and the tie rule of Kendall (1945).

The tools mpmath 1.4.1, numpy 2.5.5 and scipy 1.18.1 gave reference values only. Nobody read their source code.
See [PROVENANCE.md](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/PROVENANCE.md) for the citation table, with the "Read" column, and [NOTICE](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/NOTICE).

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/CHANGELOG.md).

### 0.1.2 — 2026-12-14

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- New module `batch` with `mean_batch`, `weighted_mean_batch` and `pearson_batch`. Each one runs its function on many rows of equal length in one call. Each result has the same bits as one call of the function. `batch_kernel` tells you which kernel runs.
- A new feature `simd` is reserved for faster batch kernels. Today it changes nothing.
- No change to the other functions or their results.

### 0.1.1 — 2026-12-08

- Released `ricemath-descriptive-stats` 0.1.1 on crates.io.
- This release provides 36 statistics functions at the crate root and in their modules.
- The API includes weighted percentiles and a weighted median, two corrected weighted variances,
  a two-sample Hodges-Lehmann shift, and correlation tests with p-values.
- It also includes a faster Kendall correlation, a conditional odds ratio and an exact
  confidence interval for the odds ratio.

### 0.1.0 — 2026-12-08

- Released `ricemath-descriptive-stats` 0.1.0 on crates.io.
- Sort values, find a median and assign ranks with five rules for equal values.
- Find percentiles with any of nine quantile rules and measure the middle-half spread.
- Calculate means, variances, skewness and excess kurtosis, with bias choices and weighted forms.
- Estimate typical values with trimmed and winsorized means and the Hodges-Lehmann method.
- Measure spread with median absolute deviation, Sn and Qn, which reduce the effect of extremes.
- Compare groups with Mann-Whitney U, paired changes with Wilcoxon signed-rank, and tables of
  counts with Fisher's exact test.
- Measure association with Pearson, Spearman and Kendall correlations.
- Use `f32` or `f64`, caller-owned work space and typed input errors.
- Build without the Rust standard library by disabling the default `std` feature.
- Use the library under the MIT licence or the Apache Licence 2.0.

## Help

Ask a question or report a problem on the [issues page](https://github.com/ricemath/ricemath-descriptive-stats/issues).

The [bibliography](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/pages/bibliography.md) names the source of each function.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
