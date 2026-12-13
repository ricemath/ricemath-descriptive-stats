# ricemath-descriptive-stats

**Languages:** [Rust](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/pages/under-construction.md#vb)

This library helps programs describe a set of numbers and compare two sets.
It finds a typical value and shows how far values differ from one another.
It can also check whether two measurements tend to rise together.
Engineers, scientists and other people who work with measured numbers can use it.
For example, a workshop can compare delivery times from two suppliers and find a typical wait.
You give the numbers to a function, which is a named operation in your program.
The function gives a result or tells you why it cannot give one.

This crate calculates descriptive statistics for engineers and scientists who write Rust.
It gives Hyndman-Fan sample quantiles, moments, robust location and robust scale.
It also gives Mann-Whitney U, Wilcoxon signed-rank and Fisher exact tests, and Pearson, Spearman and Kendall correlations.
The formulas come from the mathematical definitions, and exact or high-precision reference values check them.

- `no_std`: the crate works without the standard library when you disable the `std` feature.
- No allocation: you give the scratch buffers.
- No unsafe code (`#![forbid(unsafe_code)]`).
- `f32` and `f64`: each function accepts the two float types.
- Same bits on every platform: all transcendental math goes through `libm`.
- One dependency: `libm`.

## Install

Run this command in your project:

```sh
cargo add ricemath-descriptive-stats
```

Or add this line to the `[dependencies]` section of your `Cargo.toml`:

```toml
ricemath-descriptive-stats = "0.1"
```

For `no_std`, use `ricemath-descriptive-stats = { version = "0.1", default-features = false }`.

- Released versions: 0.1.0 and 0.1.1, both on crates.io since 2026-12-08.
- Rust version: 1.85 or newer. The crate uses the 2024 edition.
- Platforms: no code of the crate depends on the platform, and all transcendental math goes through `libm`. Thus it works on every platform that Rust supports, also without the standard library.
- Import name: `ricemath_descriptive_stats`.

This repository also has packages for other languages. Use the Languages line at the top of this page to find them.

- Python: `pip install pyrmathstats` (PyPI, version 0.1.1).
- JavaScript and TypeScript: `npm install @ricemath/stats` (npm, version 0.1.1).
- Go: no release yet. `go get` does not work yet. Build from a checkout, as [docs/go.md](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/go.md) shows.
- C, Perl, MATLAB and Octave, and Excel: no package-registry release. Build from a checkout. See [C](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/c-api.md), [Perl](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/perl.md), [MATLAB and Octave](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/matlab.md) and [Excel](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/excel.md).

## Quick start

Both programs below are complete. Put one in `src/main.rs` and run `cargo run`.

### Get a result

This program calculates a mean, a sample variance, a median and an upper quartile.
`median` and `quantile` sort the slice of the caller in place.
The `?` operator passes an input error to the caller.

```rust
use ricemath_descriptive_stats::{Bias, Error, QuantileType, mean, median, quantile, variance};

fn main() -> Result<(), Error> {
    let mut data = [4.0_f64, 1.0, 3.0, 2.0];
    let average = mean(&data)?;
    let sample_variance = variance(&data, Bias::Corrected)?;
    let center = median(&mut data)?;
    let upper_quartile = quantile(&mut data, 0.75, QuantileType::Type7)?;
    println!("mean = {average}");
    println!("variance = {sample_variance:.6}");
    println!("median = {center}");
    println!("upper quartile = {upper_quartile}");
    Ok(())
}
```

It prints:

```text
mean = 2.5
variance = 1.666667
median = 2.5
upper quartile = 3.25
```

### Handle an error

An empty slice has no mean. This program shows the error that `mean` gives.

```rust
use ricemath_descriptive_stats::{Error, mean};

fn main() {
    let empty: [f64; 0] = [];
    match mean(&empty) {
        Ok(value) => println!("mean = {value}"),
        Err(Error::InvalidInput { name, reason }) => println!("bad input {name}: {reason}"),
        Err(error) => println!("error: {error}"),
    }
}
```

It prints:

```text
bad input data: has too few values
```

## Functions

The crate root re-exports every function in the index below. Click a name to read its section.
Each example runs inside a function that returns `Result<(), ricemath_descriptive_stats::Error>`, and the tests of this repository run every example.
The crate has no units: `U` is the physical unit of your data, for example seconds, and `U squared` is its square.
Ranks, probabilities, proportions, weights and correlations have no dimension. `n` is the sample length.
All statistics functions return `Result<_, Error>`.
Every statistics function works with `f32` and `f64`: the type `T` in a call is one of the two.

- [Sort samples, find medians and rank ties](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/guide/sort-median-and-rank-ties.md).
- [Calculate percentiles and interquartile ranges with Hyndman-Fan quantiles](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/guide/hyndman-fan-quantiles.md).
- [Calculate means, variances, skewness and excess kurtosis](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/guide/mean-variance-and-moments.md), also weighted means and variances.
- [Estimate robust location with trimmed means, winsorized means and Hodges-Lehmann](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/guide/robust-location-estimators.md).
- [Estimate robust scale with MAD and Rousseeuw-Croux Sn and Qn](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/guide/median-absolute-deviation-sn-qn.md).
- [Compare samples with Mann-Whitney U and Wilcoxon signed-rank tests](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/guide/mann-whitney-and-wilcoxon-tests.md).
- [Test contingency tables with Fisher's exact test](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/guide/fisher-exact-test.md).
- [Calculate Pearson, Spearman and Kendall tau-b correlations](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/guide/pearson-spearman-kendall-correlations.md).

The [guide index](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/guide/index.md) shows the page for each question.

| Function | Returns (units) | Main inputs (units) | Note |
|---|---|---|---|
| [`sort_values`](#sort_values) | `()`; sorted data (U) | mutable data (U) | IEEE total order; empty input is allowed. |
| [`median`](#median) | Median (U) | mutable data (U) | Sorts in place; midpoint for an even length. |
| [`rank`](#rank) | `()`; writes ranks (dimensionless) | data (U), tie rule, index buffer, rank buffer | Average, min, max, dense or ordinal ties; each buffer needs n elements. |
| [`quantile`](#quantile) | Sample quantile (U) | mutable data (U), p (dimensionless), type | Hyndman-Fan types 1–9; sorts in place. |
| [`quantile_sorted`](#quantile_sorted) | Sample quantile (U) | ascending data (U), p (dimensionless), type | Checks the sorted input; does not sort. |
| [`iqr`](#iqr) | Interquartile range (U) | mutable data (U), quantile type | Q(3/4) − Q(1/4); sorts in place. |
| [`mean`](#mean) | Arithmetic mean (U) | data (U) | Corrected two-pass mean with compensated sums. |
| [`variance`](#variance) | Variance (U²) | data (U), bias rule | Denominator n for Biased, n − 1 for Corrected. |
| [`skewness`](#skewness) | Skewness (dimensionless) | data (U), bias rule | Biased g1 or corrected G1; zero spread gives NoValue. |
| [`kurtosis`](#kurtosis) | Excess kurtosis (dimensionless) | data (U), bias rule | Biased g2 or corrected G2; normal reference is zero. |
| [`weighted_mean`](#weighted_mean) | Weighted mean (U) | data (U), weights (dimensionless) | Nonnegative weights with positive sum. |
| [`weighted_variance`](#weighted_variance) | Weighted variance (U²) | data (U), weights (dimensionless) | Biased form, divided by the sum of weights. |
| [`trimmed_mean`](#trimmed_mean) | Trimmed mean (U) | mutable data (U), cut proportion (dimensionless) | Removes floor(n × proportion) values per tail; sorts in place. |
| [`winsorized_mean`](#winsorized_mean) | Winsorized mean (U) | mutable data (U), cut proportion (dimensionless) | Replaces tail values for the calculation; sorts input in place. |
| [`hodges_lehmann`](#hodges_lehmann) | Hodges-Lehmann location (U) | data (U), scratch (U) | Median of Walsh averages; scratch needs n(n + 1)/2 elements. |
| [`mad`](#mad) | Raw median absolute deviation (U) | mutable data (U), scratch (U) | Sorts data; scratch needs n elements. |
| [`mad_normal`](#mad_normal) | Normal-consistent MAD (U) | mutable data (U), scratch (U) | MAD × MAD_NORMAL; sorts data; scratch needs n elements. |
| [`sn`](#sn) | Rousseeuw-Croux Sn scale (U) | data (U), scratch (U) | Asymptotic normal constant; scratch needs 2n elements. |
| [`qn`](#qn) | Rousseeuw-Croux Qn scale (U) | data (U), scratch (U) | Asymptotic normal constant; scratch needs n(n − 1)/2 elements. |
| [`mann_whitney`](#mann_whitney) | TestResult: U of first sample, p-value (both dimensionless) | x, y (same U), alternative, method, continuity, scratch (U) | Independent samples; exact or tie-corrected normal approximation. |
| [`wilcoxon`](#wilcoxon) | TestResult: T+, p-value (both dimensionless) | differences (U), zero rule, alternative, method, continuity, scratch (U) | Paired differences; Wilcox, Pratt or Zsplit zeros; T+ for every alternative. |
| [`fisher_exact`](#fisher_exact) | TestResult: sample odds ratio, p-value (both dimensionless) | 2×2 u64 counts (dimensionless), alternative | Fixed margins; zero cells can give an infinite or NaN odds ratio. |
| [`pearson`](#pearson) | Pearson r (dimensionless) | paired x, y (each in its own U) | Coefficient only; see `pearson_test` for a p-value. |
| [`spearman`](#spearman) | Spearman rho (dimensionless) | paired x, y (each in its own U), scratch | Pearson of tie-averaged ranks; scratch needs 3n elements. |
| [`kendall_tau_b`](#kendall_tau_b) | Kendall tau-b (dimensionless) | paired x, y (each in its own U) | Tie-adjusted coefficient; quadratic pair counting; no scratch. |
| [`kendall_tau_b_merge`](#kendall_tau_b_merge) | Kendall tau-b (dimensionless) | paired x, y (each in its own U), scratch | Same coefficient in O(n log n); scratch needs 3n elements. |
| [`pearson_test`](#pearson_test) | TestResult: Pearson r, p-value (both dimensionless) | paired x, y (each in its own U), alternative | Student-t p-value with n − 2 degrees of freedom; n ≥ 3. |
| [`spearman_test`](#spearman_test) | TestResult: Spearman rho, p-value (both dimensionless) | paired x, y (each in its own U), alternative, scratch | Asymptotic Student-t p-value; scratch needs 3n elements. |
| [`fisher_conditional_odds_ratio`](#fisher_conditional_odds_ratio) | Conditional maximum-likelihood odds ratio (dimensionless) | 2×2 u64 counts (dimensionless) | Zero or infinity at the support ends; NaN for a zero margin. |
| [`fisher_odds_ratio_interval`](#fisher_odds_ratio_interval) | (lower, upper) odds-ratio bounds (dimensionless) | 2×2 u64 counts, confidence (dimensionless), alternative | Exact conditional interval; one-sided bounds for Less or Greater. |
| [`hodges_lehmann_shift`](#hodges_lehmann_shift) | Two-sample Hodges-Lehmann shift (U) | x, y (same U), scratch (U) | Median of all x[i] − y[j]; scratch needs mn elements. |
| [`weighted_variance_frequency`](#weighted_variance_frequency) | Weighted variance (U²) | data (U), frequency weights (dimensionless) | Divides by the sum of weights minus one. |
| [`weighted_variance_reliability`](#weighted_variance_reliability) | Weighted variance (U²) | data (U), reliability weights (dimensionless) | Divides by W − Σw²/W. |
| [`weighted_quantile`](#weighted_quantile) | Weighted quantile (U) | mutable data (U), mutable weights, p (dimensionless) | Inverted weighted CDF; sorts both slices in place. |
| [`weighted_quantile_sorted`](#weighted_quantile_sorted) | Weighted quantile (U) | ascending data (U), weights, p (dimensionless) | Checks the sorted input; does not sort. |
| [`weighted_median`](#weighted_median) | Weighted median (U) | mutable data (U), mutable weights | Weighted quantile at p = 1/2; sorts both slices in place. |

The root also exports `Float`, `Error`, the option enums `QuantileType`, `Bias`, `TieMethod`, `Alternative`, `Method`, `ZeroMethod`, and `TestResult<T> { statistic, p_value }`.
`QuantileType::from_number` changes a number 1–9 to an option, and `number` gives the type number.
`MAD_NORMAL`, `SN_NORMAL` and `QN_NORMAL` are generated consistency constants. `VERSION` is the package version. See [src/types.rs](src/types.rs).

### `sort_values`

- **In plain words:** Put measurements in order from smallest to largest. Use this before you inspect a list or call a function that needs sorted values.
- **Call:**

```rust
pub fn sort_values<T: Float>(data: &mut [T]) -> Result<(), Error>;
```

`T` is `f32` or `f64`. One call works for both types.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `&mut [T]` | U | values in U | zero or more finite values, subject to the common count limit |

- **Result:** No value; it sorts `data` in place, with negative zero before positive zero.
- **Errors:** A common data rule is broken. Each error names the cause. Correct that input and call again.
- **Example:** The code runs in a function that returns `Result<(), ricemath_descriptive_stats::Error>`.

```rust
use ricemath_descriptive_stats::sort_values;
let mut data = [3.0_f64, -1.0, 2.5];
sort_values(&mut data)?;
println!("{data:?}");
```

It prints:

```text
[-1.0, 2.5, 3.0]
```

- **Method:** Check the input, then sort by the total order of floating-point values.

### `median`

- **In plain words:** Find a typical middle value. Use this when a few very large or small measurements could distort an average.
- **Call:**

```rust
pub fn median<T: Float>(data: &mut [T]) -> Result<T, Error>;
```

`T` is `f32` or `f64`. One call works for both types.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `&mut [T]` | U | values in U | at least one finite value, subject to the common count limit |

- **Result:** The median in U; it sorts `data` in place.
- **Errors:** A common data rule is broken. Each error names the cause. Correct that input and call again.
- **Example:** The code runs in a function that returns `Result<(), ricemath_descriptive_stats::Error>`.

```rust
use ricemath_descriptive_stats::median;
let mut data = [7.0_f64, 1.0, 3.0, 5.0];
let m = median(&mut data)?;
println!("{m}");
```

It prints:

```text
4
```

- **Method:** Sort the data and select the middle value or the midpoint of the two middle values.

### `rank`

- **In plain words:** Find where each measurement stands in a sorted list. Choose how equal values share their positions.
- **Call:**

```rust
pub fn rank<T: Float>(
    data: &[T],
    method: TieMethod,
    order: &mut [usize],
    out: &mut [T],
) -> Result<(), Error>;
```

`T` is `f32` or `f64`. One call works for both types.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `&[T]` | U | values in U | at least one finite value, subject to the common count limit |
| `method` | `TieMethod` | none | unit-free `TieMethod::Average`, `Min`, `Max`, `Dense` or `Ordinal` | stated in the meaning |
| `order` | `&mut [usize]` | none | writable index storage, at least n elements | no unit |
| `out` | `&mut [T]` | none | writable rank storage, at least n elements | no unit |

- **Result:** No return value; `out[..n]` holds unit-free ranks starting at 1, and `order[..n]` holds sorted input positions. Data stay unchanged. Average shares the mean rank; Min and Max share the end ranks; Dense uses consecutive group ranks; Ordinal breaks ties by input position.

**Types:** `TieMethod` has five variants: `Average`, `Min`, `Max`, `Dense` and `Ordinal`. They choose how equal values share their ranks.

- **Errors:** A common data rule is broken. Either output buffer is too short. Each error names the cause. Correct that input and call again.
- **Example:** The code runs in a function that returns `Result<(), ricemath_descriptive_stats::Error>`.

```rust
use ricemath_descriptive_stats::{TieMethod, rank};
let data = [10.0_f64, 20.0, 10.0, 30.0];
let mut order = [0_usize; 4];
let mut out = [0.0_f64; 4];
rank(&data, TieMethod::Average, &mut order, &mut out)?;
println!("{out:?}");
```

It prints:

```text
[1.5, 3.0, 1.5, 4.0]
```

- **Method:** Sort input positions and assign ranks to each group of equal values.

### `quantile`

- **In plain words:** Find a value at a chosen point in a sorted sample. Use this for a delivery-time percentile or a lower or upper quartile.
- **Call:**

```rust
pub fn quantile<T: Float>(
    data: &mut [T],
    p: T,
    kind: QuantileType,
) -> Result<T, Error>;
```

`T` is `f32` or `f64`. One call works for both types.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `&mut [T]` | U | values in U | at least one finite value, subject to the common count limit |
| `p` | `T` | none | a unit-free fraction | finite and in [0, 1] |
| `kind` | `QuantileType` | none | a unit-free quantile rule, `Type1` through `Type9` | stated in the meaning |

- **Result:** A quantile in U. It sorts `data` in place.

**Types:** `QuantileType` has the variants `Type1` to `Type9`. They are the nine sample-quantile rules of Hyndman and Fan. `Type7` is the usual default of spreadsheets and numpy.

- **Errors:** A common data rule is broken. The probability is invalid. Each error names the cause. Correct that input and call again.
- **Example:** The code runs in a function that returns `Result<(), ricemath_descriptive_stats::Error>`.

```rust
use ricemath_descriptive_stats::{QuantileType, quantile};
let mut data = [4.0_f64, 1.0, 3.0, 2.0];
let q = quantile(&mut data, 0.9, QuantileType::Type7)?;
println!("{q}");
```

It prints:

```text
3.7
```

- **Method:** Select or interpolate sorted values using the chosen Hyndman-Fan rule.

### `quantile_sorted`

- **In plain words:** Find a percentile when your measurements are already in order. This avoids sorting them again.
- **Call:**

```rust
pub fn quantile_sorted<T: Float>(
    sorted: &[T],
    p: T,
    kind: QuantileType,
) -> Result<T, Error>;
```

`T` is `f32` or `f64`. One call works for both types.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sorted` | `&[T]` | U | values in U | at least one finite value, subject to the common count limit. Values must be in increasing order |
| `p` | `T` | none | a unit-free fraction | finite and in [0, 1] |
| `kind` | `QuantileType` | none | a unit-free quantile rule, `Type1` through `Type9` | stated in the meaning |

- **Result:** A quantile in U. The input stays unchanged.
- **Errors:** A common data rule is broken. The probability is invalid. The input is not in increasing order. Each error names the cause. Correct that input and call again.
- **Example:** The code runs in a function that returns `Result<(), ricemath_descriptive_stats::Error>`.

```rust
use ricemath_descriptive_stats::{QuantileType, quantile_sorted};
let data = [1.0_f64, 2.0, 3.0, 4.0, 10.0];
let q = quantile_sorted(&data, 0.25, QuantileType::Type7)?;
println!("{q}");
```

It prints:

```text
2
```

- **Method:** Select or interpolate sorted values using the chosen Hyndman-Fan rule.

### `iqr`

- **In plain words:** Measure the width of the middle half of your measurements. Use this to describe spread when extreme values are a concern.
- **Call:**

```rust
pub fn iqr<T: Float>(data: &mut [T], kind: QuantileType) -> Result<T, Error>;
```

`T` is `f32` or `f64`. One call works for both types.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `&mut [T]` | U | values in U | at least one finite value, subject to the common count limit |
| `kind` | `QuantileType` | none | a unit-free quantile rule, `Type1` through `Type9` | stated in the meaning |

- **Result:** The interquartile range in U; it sorts `data` in place.
- **Errors:** A common data rule is broken. The calculated result is not finite. Each error names the cause. Correct that input and call again.
- **Example:** The code runs in a function that returns `Result<(), ricemath_descriptive_stats::Error>`.

```rust
use ricemath_descriptive_stats::{QuantileType, iqr};
let mut data = [1.0_f64, 2.0, 3.0, 4.0, 10.0];
let spread = iqr(&mut data, QuantileType::Type7)?;
println!("{spread}");
```

It prints:

```text
2
```

- **Method:** Subtract the lower quartile from the upper quartile using the chosen rule.

### `weighted_quantile`

- **In plain words:** Find a percentile when observations have different weights. Use this when some observations must count more than others.
- **Call:**

```rust
pub fn weighted_quantile<T: Float>(
    data: &mut [T],
    weights: &mut [T],
    p: T,
) -> Result<T, Error>;
```

`T` is `f32` or `f64`. One call works for both types.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `&mut [T]` | U | values in U | at least one finite value, subject to the common count limit |
| `weights` | `&mut [T]` | none | unit-free contributions, one per data value | finite and nonnegative, with a positive finite sum |
| `p` | `T` | none | a unit-free fraction | finite and in [0, 1] |

- **Result:** A selected data value in U; zero-weight values are never selected. It sorts data and matching weights in place.
- **Errors:** A common data rule is broken. A weight rule is broken. The probability is invalid. Each error names the cause. Correct that input and call again.
- **Example:** The code runs in a function that returns `Result<(), ricemath_descriptive_stats::Error>`.

```rust
use ricemath_descriptive_stats::weighted_quantile;
let mut data = [3.0_f64, 1.0, 2.0];
let mut weights = [1.0_f64, 2.0, 1.0];
let q = weighted_quantile(&mut data, &mut weights, 0.5)?;
println!("{q}");
```

It prints:

```text
1
```

- **Method:** Select the first positive-weight value whose accumulated weight reaches the requested fraction.

### `weighted_quantile_sorted`

- **In plain words:** Find a percentile when observations have different weights. Use this when some observations must count more than others.
- **Call:**

```rust
pub fn weighted_quantile_sorted<T: Float>(
    sorted: &[T],
    weights: &[T],
    p: T,
) -> Result<T, Error>;
```

`T` is `f32` or `f64`. One call works for both types.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sorted` | `&[T]` | U | values in U | at least one finite value, subject to the common count limit. Values must be in increasing order |
| `weights` | `&[T]` | none | unit-free contributions, one per data value | finite and nonnegative, with a positive finite sum |
| `p` | `T` | none | a unit-free fraction | finite and in [0, 1] |

- **Result:** A selected data value in U; zero-weight values are never selected. Both inputs stay unchanged.
- **Errors:** A common data rule is broken. A weight rule is broken. The probability is invalid. Values are not sorted. Each error names the cause. Correct that input and call again.
- **Example:** The code runs in a function that returns `Result<(), ricemath_descriptive_stats::Error>`.

```rust
use ricemath_descriptive_stats::weighted_quantile_sorted;
let data = [1.0_f64, 2.0, 3.0];
let weights = [2.0_f64, 1.0, 1.0];
let q = weighted_quantile_sorted(&data, &weights, 0.75)?;
println!("{q}");
```

It prints:

```text
2
```

- **Method:** Select the first positive-weight value whose accumulated weight reaches the requested fraction.

### `weighted_median`

- **In plain words:** Find a middle value when observations have different weights. Use this when some observations must count more than others.
- **Call:**

```rust
pub fn weighted_median<T: Float>(
    data: &mut [T],
    weights: &mut [T],
) -> Result<T, Error>;
```

`T` is `f32` or `f64`. One call works for both types.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `&mut [T]` | U | values in U | at least one finite value, subject to the common count limit |
| `weights` | `&mut [T]` | none | unit-free contributions, one per data value | finite and nonnegative, with a positive finite sum |

- **Result:** A selected data value in U; zero-weight values are never selected. It sorts data and matching weights in place.
- **Errors:** A common data rule is broken. A weight rule is broken. Each error names the cause. Correct that input and call again.
- **Example:** The code runs in a function that returns `Result<(), ricemath_descriptive_stats::Error>`.

```rust
use ricemath_descriptive_stats::weighted_median;
let mut data = [3.0_f64, 1.0, 2.0];
let mut weights = [1.0_f64, 1.0, 4.0];
let m = weighted_median(&mut data, &mut weights)?;
println!("{m}");
```

It prints:

```text
2
```

- **Method:** Select the first positive-weight value whose accumulated weight reaches the requested fraction of one half.

### `mean`

- **In plain words:** Find the average measurement. Use this to describe the overall level when all observations should count equally.
- **Call:**

```rust
pub fn mean<T: Float>(data: &[T]) -> Result<T, Error>;
```

`T` is `f32` or `f64`. One call works for both types.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `&[T]` | U | values in U | at least one finite value, subject to the common count limit |

- **Result:** The arithmetic mean in U; data stay unchanged.
- **Errors:** A common data rule is broken. The calculated result is not finite. Each error names the cause. Correct that input and call again.
- **Example:** The code runs in a function that returns `Result<(), ricemath_descriptive_stats::Error>`.

```rust
use ricemath_descriptive_stats::mean;
let data = [2.0_f64, 4.0, 4.0, 5.0, 9.0];
let m = mean(&data)?;
println!("{m}");
```

It prints:

```text
4.8
```

- **Method:** Sum with rounding compensation and correct the mean in a second pass.

### `variance`

- **In plain words:** Measure how widely your measurements vary around their average. Use the corrected choice to estimate spread in a larger population.
- **Call:**

```rust
pub fn variance<T: Float>(data: &[T], bias: Bias) -> Result<T, Error>;
```

`T` is `f32` or `f64`. One call works for both types.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `&[T]` | U | values in U | at least one finite value, subject to the common count limit. With `Corrected`, at least 2 values are required |
| `bias` | `Bias` | none | the unit-free choice `Biased` or `Corrected` | stated in the meaning |

- **Result:** The variance in U squared; constant data give zero. Data stay unchanged.

**Types:** `Bias` has two variants. `Biased` divides by n and describes the sample you have. `Corrected` divides by n - 1 and estimates the spread of a larger population.

- **Errors:** A common data rule is broken. The calculated result is not finite. Each error names the cause. Correct that input and call again.
- **Example:** The code runs in a function that returns `Result<(), ricemath_descriptive_stats::Error>`.

```rust
use ricemath_descriptive_stats::{Bias, variance};
let data = [2.0_f64, 4.0, 4.0, 5.0, 9.0];
let v = variance(&data, Bias::Corrected)?;
println!("{v}");
```

It prints:

```text
6.7
```

- **Method:** Use corrected two-pass squared distances from the mean.

### `skewness`

- **In plain words:** Check whether one side of your measurements stretches farther than the other. Use this to describe an uneven distribution.
- **Call:**

```rust
pub fn skewness<T: Float>(data: &[T], bias: Bias) -> Result<T, Error>;
```

`T` is `f32` or `f64`. One call works for both types.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `&[T]` | U | values in U | at least one finite value, subject to the common count limit. With `Corrected`, at least 3 values are required |
| `bias` | `Bias` | none | the unit-free choice `Biased` or `Corrected` | stated in the meaning |

- **Result:** Unit-free skewness; positive values indicate a longer upper side. Data stay unchanged.
- **Errors:** A common data rule is broken. The calculated result is not finite. Zero spread prevents this result. Each error names the cause. Correct that input and call again.
- **Example:** The code runs in a function that returns `Result<(), ricemath_descriptive_stats::Error>`.

```rust
use ricemath_descriptive_stats::{Bias, skewness};
let data = [2.0_f64, 4.0, 4.0, 5.0, 9.0];
let g = skewness(&data, Bias::Biased)?;
println!("{g:.6}");
```

It prints:

```text
0.823898
```

- **Method:** Use scaled third and second moments, with the selected bias adjustment.

### `kurtosis`

- **In plain words:** Measure how strongly the tails of your measurements differ from a bell-shaped distribution. Use this to describe the influence of unusually distant values.
- **Call:**

```rust
pub fn kurtosis<T: Float>(data: &[T], bias: Bias) -> Result<T, Error>;
```

`T` is `f32` or `f64`. One call works for both types.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `&[T]` | U | values in U | at least one finite value, subject to the common count limit. With `Corrected`, at least 4 values are required |
| `bias` | `Bias` | none | the unit-free choice `Biased` or `Corrected` | stated in the meaning |

- **Result:** Unit-free excess kurtosis; a normal distribution has reference value zero. Data stay unchanged.
- **Errors:** A common data rule is broken. The calculated result is not finite. Zero spread prevents this result. Each error names the cause. Correct that input and call again.
- **Example:** The code runs in a function that returns `Result<(), ricemath_descriptive_stats::Error>`.

```rust
use ricemath_descriptive_stats::{Bias, kurtosis};
let data = [1.0_f64, 2.0, 2.0, 3.0, 3.0, 3.0, 4.0, 9.0];
let k = kurtosis(&data, Bias::Corrected)?;
println!("{k:.6}");
```

It prints:

```text
5.066921
```

- **Method:** Use scaled fourth and second moments, with the selected bias adjustment.

### `weighted_mean`

- **In plain words:** Find an average when observations have different weights. Use this when some measurements must contribute more than others.
- **Call:**

```rust
pub fn weighted_mean<T: Float>(data: &[T], weights: &[T]) -> Result<T, Error>;
```

`T` is `f32` or `f64`. One call works for both types.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `&[T]` | U | values in U | at least one finite value, subject to the common count limit |
| `weights` | `&[T]` | none | unit-free contributions, one per data value | finite and nonnegative, with a positive finite sum |

- **Result:** The weighted mean in U. Data stay unchanged.
- **Errors:** A common data rule is broken. The calculated result is not finite. A weight rule is broken. Each error names the cause. Correct that input and call again.
- **Example:** The code runs in a function that returns `Result<(), ricemath_descriptive_stats::Error>`.

```rust
use ricemath_descriptive_stats::weighted_mean;
let data = [1.0_f64, 2.0, 3.0];
let weights = [1.0_f64, 1.0, 2.0];
let m = weighted_mean(&data, &weights)?;
println!("{m}");
```

It prints:

```text
2.25
```

- **Method:** Use compensated weighted sums and a second correction pass.

### `weighted_variance`

- **In plain words:** Measure spread when observations have different weights. Use this to describe the supplied weighted data without a sample correction.
- **Call:**

```rust
pub fn weighted_variance<T: Float>(
    data: &[T],
    weights: &[T],
) -> Result<T, Error>;
```

`T` is `f32` or `f64`. One call works for both types.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `&[T]` | U | values in U | at least one finite value, subject to the common count limit |
| `weights` | `&[T]` | none | unit-free contributions, one per data value | finite and nonnegative, with a positive finite sum |

- **Result:** The weighted variance in U squared. Data stay unchanged.
- **Errors:** A common data rule is broken. The calculated result is not finite. A weight rule is broken. Each error names the cause. Correct that input and call again.
- **Example:** The code runs in a function that returns `Result<(), ricemath_descriptive_stats::Error>`.

```rust
use ricemath_descriptive_stats::weighted_variance;
let data = [1.0_f64, 2.0, 3.0];
let weights = [1.0_f64, 1.0, 2.0];
let v = weighted_variance(&data, &weights)?;
println!("{v}");
```

It prints:

```text
0.6875
```

- **Method:** Divide the weighted squared distances from the weighted mean by the total weight.

### `weighted_variance_frequency`

- **In plain words:** Estimate spread when weights describe how often observations occur. Use this for data collected as values and counts.
- **Call:**

```rust
pub fn weighted_variance_frequency<T: Float>(
    data: &[T],
    weights: &[T],
) -> Result<T, Error>;
```

`T` is `f32` or `f64`. One call works for both types.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `&[T]` | U | values in U | at least one finite value, subject to the common count limit |
| `weights` | `&[T]` | none | unit-free contributions, one per data value | finite and nonnegative, with a positive finite sum. Real, noninteger weights are also accepted |

- **Result:** The weighted variance in U squared. Data stay unchanged.
- **Errors:** A common data rule is broken. The calculated result is not finite. A weight rule is broken. The total weight is at most one. Each error names the cause. Correct that input and call again.
- **Example:** The code runs in a function that returns `Result<(), ricemath_descriptive_stats::Error>`.

```rust
use ricemath_descriptive_stats::weighted_variance_frequency;
let data = [1.0_f64, 2.0, 3.0];
let counts = [2.0_f64, 1.0, 1.0];
let v = weighted_variance_frequency(&data, &counts)?;
println!("{v:.6}");
```

It prints:

```text
0.916667
```

- **Method:** Divide weighted squared distances by the total weight minus one.

### `weighted_variance_reliability`

- **In plain words:** Estimate spread when weights describe the relative reliability of measurements. Use this when more reliable measurements have more influence.
- **Call:**

```rust
pub fn weighted_variance_reliability<T: Float>(
    data: &[T],
    weights: &[T],
) -> Result<T, Error>;
```

`T` is `f32` or `f64`. One call works for both types.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `&[T]` | U | values in U | at least one finite value, subject to the common count limit |
| `weights` | `&[T]` | none | unit-free contributions, one per data value | finite and nonnegative, with a positive finite sum |

- **Result:** The weighted variance in U squared. Data stay unchanged.
- **Errors:** A common data rule is broken. The calculated result is not finite. A weight rule is broken. The corrected denominator is nonpositive or nonfinite, including when only one weight is nonzero. Each error names the cause. Correct that input and call again.
- **Example:** The code runs in a function that returns `Result<(), ricemath_descriptive_stats::Error>`.

```rust
use ricemath_descriptive_stats::weighted_variance_reliability;
let data = [1.0_f64, 2.0, 3.0];
let weights = [0.5_f64, 1.0, 1.5];
let v = weighted_variance_reliability(&data, &weights)?;
println!("{v:.6}");
```

It prints:

```text
0.909091
```

- **Method:** Adjust the weighted variance denominator using the sum of squared weights.

### `trimmed_mean`

- **In plain words:** Find an average after removing the smallest and largest observations. Use this to reduce the effect of extreme values.
- **Call:**

```rust
pub fn trimmed_mean<T: Float>(
    data: &mut [T],
    proportion: T,
) -> Result<T, Error>;
```

`T` is `f32` or `f64`. One call works for both types.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `&mut [T]` | U | values in U | at least one finite value, subject to the common count limit |
| `proportion` | `T` | none | unit-free fraction to cut from each end | finite, at least 0 and below 0.5 |

- **Result:** A mean in U; it sorts `data` in place.
- **Errors:** A common data rule is broken. The calculated result is not finite. The cut proportion is invalid. Each error names the cause. Correct that input and call again.
- **Example:** The code runs in a function that returns `Result<(), ricemath_descriptive_stats::Error>`.

```rust
use ricemath_descriptive_stats::trimmed_mean;
let mut data = [1.0_f64, 2.0, 3.0, 4.0, 100.0];
let m = trimmed_mean(&mut data, 0.2)?;
println!("{m}");
```

It prints:

```text
3
```

- **Method:** Sort and remove the chosen count at each end before averaging.

### `winsorized_mean`

- **In plain words:** Find an average after limiting the effect of the smallest and largest observations. Use this when you want to keep the observation count.
- **Call:**

```rust
pub fn winsorized_mean<T: Float>(
    data: &mut [T],
    proportion: T,
) -> Result<T, Error>;
```

`T` is `f32` or `f64`. One call works for both types.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `&mut [T]` | U | values in U | at least one finite value, subject to the common count limit |
| `proportion` | `T` | none | unit-free fraction to cut from each end | finite, at least 0 and below 0.5 |

- **Result:** A mean in U; it sorts `data` in place.
- **Errors:** A common data rule is broken. The calculated result is not finite. The cut proportion is invalid. Each error names the cause. Correct that input and call again.
- **Example:** The code runs in a function that returns `Result<(), ricemath_descriptive_stats::Error>`.

```rust
use ricemath_descriptive_stats::winsorized_mean;
let mut data = [1.0_f64, 2.0, 3.0, 4.0, 100.0];
let m = winsorized_mean(&mut data, 0.2)?;
println!("{m}");
```

It prints:

```text
3
```

- **Method:** Sort and replace each tail value by the nearest retained value before averaging.

### `hodges_lehmann`

- **In plain words:** Find a typical value from the centres of pairs of observations. Use this as an alternative to the mean when extremes are a concern.
- **Call:**

```rust
pub fn hodges_lehmann<T: Float>(
    data: &[T],
    scratch: &mut [T],
) -> Result<T, Error>;
```

`T` is `f32` or `f64`. One call works for both types.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `&[T]` | U | values in U | at least one finite value, subject to the common count limit |
| `scratch` | `&mut [T]` | U | writable storage in U | at least n * (n + 1) / 2 elements |

- **Result:** The median of all pair midpoints in U, including each value paired with itself; data stay unchanged.
- **Errors:** A common data rule is broken. The pair count overflows or reaches the common count limit, or scratch is too short. Each error names the cause. Correct that input and call again.
- **Example:** The code runs in a function that returns `Result<(), ricemath_descriptive_stats::Error>`.

```rust
use ricemath_descriptive_stats::hodges_lehmann;
let data = [1.0_f64, 2.0, 3.0, 4.0, 100.0];
let mut scratch = [0.0_f64; 15];
let h = hodges_lehmann(&data, &mut scratch)?;
println!("{h}");
```

It prints:

```text
3
```

- **Method:** Build all pair midpoints in scratch and take their median.

### `hodges_lehmann_shift`

- **In plain words:** Estimate how far one group lies above another. Use this to describe a difference in typical values with less influence from extremes.
- **Call:**

```rust
pub fn hodges_lehmann_shift<T: Float>(
    x: &[T],
    y: &[T],
    scratch: &mut [T],
) -> Result<T, Error>;
```

`T` is `f32` or `f64`. One call works for both types.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `&[T]` | U | nonempty finite samples in the same unit U, under the common count limit | stated in the meaning |
| `y` | `&[T]` | U | nonempty finite samples in the same unit U, under the common count limit | stated in the meaning |
| `scratch` | `&mut [T]` | U | writable storage in U | at least x.len() * y.len() elements |

- **Result:** The median difference x minus y in U; a positive value places x above y. Inputs stay unchanged.
- **Errors:** A common data rule is broken. The calculated result is not finite. The difference count overflows or reaches the common count limit, a difference is nonfinite, or scratch is too short. Each error names the cause. Correct that input and call again.
- **Example:** The code runs in a function that returns `Result<(), ricemath_descriptive_stats::Error>`.

```rust
use ricemath_descriptive_stats::hodges_lehmann_shift;
let x = [5.0_f64, 6.0, 7.0];
let y = [1.0_f64, 2.0, 4.0];
let mut scratch = [0.0_f64; 9];
let shift = hodges_lehmann_shift(&x, &y, &mut scratch)?;
println!("{shift}");
```

It prints:

```text
4
```

- **Method:** Form all cross-sample differences and take their median.

### `mad`

- **In plain words:** Measure a typical distance from the middle of your observations. Use this for spread when a few extreme values could dominate variance.
- **Call:**

```rust
pub fn mad<T: Float>(data: &mut [T], scratch: &mut [T]) -> Result<T, Error>;
```

`T` is `f32` or `f64`. One call works for both types.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `&mut [T]` | U | values in U | at least one finite value, subject to the common count limit |
| `scratch` | `&mut [T]` | U | writable storage in U | at least n elements |

- **Result:** A nonnegative spread in U. It sorts `data` in place.
- **Errors:** A common data rule is broken. The calculated result is not finite. The scratch size overflows or scratch is too short. Each error names the cause. Correct that input and call again.
- **Example:** The code runs in a function that returns `Result<(), ricemath_descriptive_stats::Error>`.

```rust
use ricemath_descriptive_stats::mad;
let mut data = [1.0_f64, 2.0, 3.0, 4.0, 100.0];
let mut scratch = [0.0_f64; 5];
let m = mad(&mut data, &mut scratch)?;
println!("{m}");
```

It prints:

```text
1
```

- **Method:** Take the median of absolute distances from the sample median.

### `mad_normal`

- **In plain words:** Measure spread with less influence from extremes, on the standard-deviation scale of bell-shaped data. Use this when you want to compare that spread with a standard deviation.
- **Call:**

```rust
pub fn mad_normal<T: Float>(
    data: &mut [T],
    scratch: &mut [T],
) -> Result<T, Error>;
```

`T` is `f32` or `f64`. One call works for both types.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `&mut [T]` | U | values in U | at least one finite value, subject to the common count limit |
| `scratch` | `&mut [T]` | U | writable storage in U | at least n elements |

- **Result:** A nonnegative spread in U. It sorts `data` in place.
- **Errors:** A common data rule is broken. The calculated result is not finite. The scratch size overflows or scratch is too short. Each error names the cause. Correct that input and call again.
- **Example:** The code runs in a function that returns `Result<(), ricemath_descriptive_stats::Error>`.

```rust
use ricemath_descriptive_stats::mad_normal;
let mut data = [1.0_f64, 2.0, 3.0, 4.0, 100.0];
let mut scratch = [0.0_f64; 5];
let m = mad_normal(&mut data, &mut scratch)?;
println!("{m:.6}");
```

It prints:

```text
1.482602
```

- **Method:** Multiply the median absolute deviation by MAD_NORMAL.

### `sn`

- **In plain words:** Measure spread from typical distances between observations. Use this when extreme values and an uneven distribution make distance from one centre less useful.
- **Call:**

```rust
pub fn sn<T: Float>(data: &[T], scratch: &mut [T]) -> Result<T, Error>;
```

`T` is `f32` or `f64`. One call works for both types.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `&[T]` | U | values in U | at least two finite value, subject to the common count limit |
| `scratch` | `&mut [T]` | U | writable storage in U | at least 2 * n elements |

- **Result:** A nonnegative spread in U. Data stay unchanged; no small-sample correction is applied.
- **Errors:** A common data rule is broken. The calculated result is not finite. The scratch size overflows or scratch is too short. Each error names the cause. Correct that input and call again.
- **Example:** The code runs in a function that returns `Result<(), ricemath_descriptive_stats::Error>`.

```rust
use ricemath_descriptive_stats::sn;
let data = [1.0_f64, 2.0, 3.0, 4.0, 100.0];
let mut scratch = [0.0_f64; 10];
let s = sn(&data, &mut scratch)?;
println!("{s:.6}");
```

It prints:

```text
2.385197
```

- **Method:** Take the lower median of the upper medians of pair distances and multiply by SN_NORMAL.

### `qn`

- **In plain words:** Measure spread from the smaller distances between pairs of observations. Use this as another spread measure that resists extreme values.
- **Call:**

```rust
pub fn qn<T: Float>(data: &[T], scratch: &mut [T]) -> Result<T, Error>;
```

`T` is `f32` or `f64`. One call works for both types.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `&[T]` | U | values in U | at least two finite value, subject to the common count limit |
| `scratch` | `&mut [T]` | U | writable storage in U | at least n * (n - 1) / 2 elements |

- **Result:** A nonnegative spread in U. Data stay unchanged; no small-sample correction is applied.
- **Errors:** A common data rule is broken. The calculated result is not finite. The scratch size overflows or scratch is too short. Each error names the cause. Correct that input and call again.
- **Example:** The code runs in a function that returns `Result<(), ricemath_descriptive_stats::Error>`.

```rust
use ricemath_descriptive_stats::qn;
let data = [1.0_f64, 2.0, 3.0, 4.0, 100.0];
let mut scratch = [0.0_f64; 10];
let s = qn(&data, &mut scratch)?;
println!("{s:.6}");
```

It prints:

```text
2.219144
```

- **Method:** Select pair distance number h * (h - 1) / 2, with h = floor(n / 2) + 1, and multiply by QN_NORMAL.

### `mann_whitney`

- **In plain words:** Check whether values in one independent group tend to be larger than values in another. Use this to compare two groups without assuming a bell-shaped distribution.
- **Call:**

```rust
pub fn mann_whitney<T: Float>(
    x: &[T],
    y: &[T],
    alternative: Alternative,
    method: Method,
    continuity: bool,
    scratch: &mut [T],
) -> Result<TestResult<T>, Error>;
```

`T` is `f32` or `f64`. One call works for both types.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `&[T]` | U | nonempty finite independent samples in the same unit U, under the common count limit | stated in the meaning |
| `y` | `&[T]` | U | nonempty finite independent samples in the same unit U, under the common count limit | stated in the meaning |
| `alternative` | `Alternative` | none | a unit-free choice, `TwoSided`, `Less` or `Greater` | stated in the meaning |
| `method` | `Method` | none | the unit-free choice `Exact` or `Asymptotic` | stated in the meaning |
| `continuity` | `bool` | none | a unit-free boolean, `true` or `false`, for the half-step correction | stated in the meaning |
| `scratch` | `&mut [T]` | none | writable work space for pooled values in U and unit-free counts | at least m + n elements, where m and n are the two sample lengths; Exact also needs floor(m * n / 2) + 1 elements |

- **Result:** A `TestResult`: unit-free U statistic of the first sample and a p-value in [0, 1]. Inputs stay unchanged.

**Types:** `Alternative` has three variants: `TwoSided`, `Less` and `Greater`. `Method` has two variants: `Exact` and `Asymptotic`. `TestResult<T>` has two public fields: `statistic: T` (the test statistic, with no unit) and `p_value: T` (a probability in [0, 1]).

- **Errors:** A common data rule is broken. The pooled count is not exact, storage sizes overflow, or scratch is too short. Exact rejects pooled ties and a combination count C(m + n, m) above 2^(precision bits - 2), with 24 bits for f32 and 53 for f64. The approximation fails if rank variance is zero. Each error names the cause. Correct that input and call again.
- **Example:** The code runs in a function that returns `Result<(), ricemath_descriptive_stats::Error>`.

```rust
use ricemath_descriptive_stats::{Alternative, Method, mann_whitney};
let x = [1.1_f64, 2.3, 3.2, 4.8];
let y = [5.0_f64, 6.1, 7.4, 8.2, 9.9];
let mut scratch = [0.0_f64; 20];
let r = mann_whitney(&x, &y, Alternative::TwoSided, Method::Exact, false, &mut scratch)?;
println!("U = {}, p = {:.6}", r.statistic, r.p_value);
```

It prints:

```text
U = 0, p = 0.015873
```

- **Method:** Sum pooled ranks of x, then use exact outcome counts or a tie-adjusted normal approximation.

### `wilcoxon`

- **In plain words:** Check whether paired measurements tend to increase or decrease. Use this for before-and-after differences from the same subjects.
- **Call:**

```rust
pub fn wilcoxon<T: Float>(
    data: &[T],
    zero: ZeroMethod,
    alternative: Alternative,
    method: Method,
    continuity: bool,
    scratch: &mut [T],
) -> Result<TestResult<T>, Error>;
```

`T` is `f32` or `f64`. One call works for both types.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `&[T]` | U | finite paired differences in U, at least one, under the common count limit | stated in the meaning |
| `zero` | `ZeroMethod` | none | unit-free `Wilcox` drops zero differences, `Pratt` ranks then omits zeros, and `Zsplit` shares zero ranks equally between signs | stated in the meaning |
| `alternative` | `Alternative` | none | a unit-free choice, `TwoSided`, `Less` or `Greater` | stated in the meaning |
| `method` | `Method` | none | the unit-free choice `Exact` or `Asymptotic` | stated in the meaning |
| `continuity` | `bool` | none | a unit-free boolean, `true` or `false`, for the half-step correction | stated in the meaning |
| `scratch` | `&mut [T]` | none | writable work space for magnitudes in U and unit-free counts | at least n elements; Exact also needs floor(r * (r + 1) / 4) + 1, where r excludes zeros for Wilcox only |

- **Result:** A `TestResult`: the unit-free sum T+ of positive ranks for every alternative, and a p-value in [0, 1]. Data stay unchanged.

**Types:** `ZeroMethod` has three variants: `Wilcox`, `Pratt` and `Zsplit`. They choose what the test does with zero differences.

- **Errors:** A common data rule is broken. Scratch is too short or its size overflows. Exact rejects ranked zeros, equal absolute differences, or r at least 24 for f32 or 53 for f64. Wilcox fails if all differences are zero; the approximation fails if its variance is zero. Each error names the cause. Correct that input and call again.
- **Example:** The code runs in a function that returns `Result<(), ricemath_descriptive_stats::Error>`.

```rust
use ricemath_descriptive_stats::{Alternative, Method, ZeroMethod, wilcoxon};
let diffs = [1.5_f64, -0.5, 2.0, 3.5, -1.0, 4.0];
let mut scratch = [0.0_f64; 20];
let r = wilcoxon(&diffs, ZeroMethod::Wilcox, Alternative::TwoSided, Method::Exact, false, &mut scratch)?;
println!("T+ = {}, p = {:.6}", r.statistic, r.p_value);
```

It prints:

```text
T+ = 18, p = 0.156250
```

- **Method:** Rank absolute differences, add positive ranks, and use exact sign counts or a tie-adjusted normal approximation.

### `fisher_exact`

- **In plain words:** Check whether two categories are associated in a table of counts. Use this to compare event rates in two groups, including small groups.
- **Call:**

```rust
pub fn fisher_exact<T: Float>(
    table: [[u64; 2]; 2],
    alternative: Alternative,
) -> Result<TestResult<T>, Error>;
```

`T` is `f32` or `f64`. One call works for both types.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `table` | `[[u64; 2]; 2]` | none | [[a, b], [c, d]], four nonnegative u64 counts | total strictly below 2^24 for f32 or 2^53 for f64, with no u64 overflow |
| `alternative` | `Alternative` | none | a unit-free choice, `TwoSided`, `Less` or `Greater` | stated in the meaning |

- **Result:** A TestResult with unit-free sample odds ratio and p-value in [0, 1]. A zero margin gives p = 1; the ratio is infinity when only its denominator is zero and NaN when both products are zero.
- **Errors:** The table total overflows or exceeds its permitted range. Each error names the cause. Correct that input and call again.
- **Example:** The code runs in a function that returns `Result<(), ricemath_descriptive_stats::Error>`.

```rust
use ricemath_descriptive_stats::{Alternative, fisher_exact};
let r = fisher_exact::<f64>([[8, 2], [1, 5]], Alternative::TwoSided)?;
println!("odds ratio = {}, p = {:.6}", r.statistic, r.p_value);
```

It prints:

```text
odds ratio = 20, p = 0.034965
```

- **Method:** Sum fixed-margin table probabilities in the requested tail; the two-sided test includes probabilities at most the observed probability times (1 + 1e-7).

### `fisher_conditional_odds_ratio`

- **In plain words:** Estimate how much the odds differ between two groups while keeping the table totals fixed. Use this when you need the estimate that matches a conditional table analysis.
- **Call:**

```rust
pub fn fisher_conditional_odds_ratio<T: Float>(
    table: [[u64; 2]; 2],
) -> Result<T, Error>;
```

`T` is `f32` or `f64`. One call works for both types.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `table` | `[[u64; 2]; 2]` | none | [[a, b], [c, d]], four nonnegative u64 counts | total strictly below 2^24 for f32 or 2^53 for f64, with no u64 overflow |

- **Result:** A unit-free odds ratio; endpoint tables give zero or infinity, and a zero margin gives NaN.
- **Errors:** The table total overflows or exceeds its permitted range. Each error names the cause. Correct that input and call again.
- **Example:** The code runs in a function that returns `Result<(), ricemath_descriptive_stats::Error>`.

```rust
use ricemath_descriptive_stats::fisher_conditional_odds_ratio;
let odds = fisher_conditional_odds_ratio::<f64>([[8, 2], [1, 5]])?;
println!("{odds:.6}");
```

It prints:

```text
15.465820
```

- **Method:** Search log odds until the conditional expected count equals the observed count.

### `fisher_odds_ratio_interval`

- **In plain words:** Find bounds for the odds ratio between two groups. Use these bounds to show uncertainty in a table-based comparison.
- **Call:**

```rust
pub fn fisher_odds_ratio_interval<T: Float>(
    table: [[u64; 2]; 2],
    confidence: T,
    alternative: Alternative,
) -> Result<(T, T), Error>;
```

`T` is `f32` or `f64`. One call works for both types.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `table` | `[[u64; 2]; 2]` | none | [[a, b], [c, d]], four nonnegative u64 counts | total strictly below 2^24 for f32 or 2^53 for f64, with no u64 overflow |
| `confidence` | `T` | none | unit-free confidence level | finite and strictly between 0 and 1 |
| `alternative` | `Alternative` | none | a unit-free choice, `TwoSided`, `Less` or `Greater` | stated in the meaning |

- **Result:** Lower and upper unit-free bounds; Less starts at zero, Greater ends at infinity, and a zero margin gives (0, infinity).
- **Errors:** The table total overflows or exceeds its permitted range. Confidence is invalid. Each error names the cause. Correct that input and call again.
- **Example:** The code runs in a function that returns `Result<(), ricemath_descriptive_stats::Error>`.

```rust
use ricemath_descriptive_stats::{Alternative, fisher_odds_ratio_interval};
let (low, high) = fisher_odds_ratio_interval::<f64>([[8, 2], [1, 5]], 0.95, Alternative::TwoSided)?;
println!("{low:.6} to {high:.6}");
```

It prints:

```text
1.008849 to 1059.639495
```

- **Method:** Invert inclusive fixed-margin probability tails by searching log odds.

### `pearson`

- **In plain words:** Measure how closely two measurements follow a straight-line relation. Use this for paired values such as temperature and length.
- **Call:**

```rust
pub fn pearson<T: Float>(x: &[T], y: &[T]) -> Result<T, Error>;
```

`T` is `f32` or `f64`. One call works for both types.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `&[T]` | none | paired finite values, each in its own unit | equal lengths, at least two values each, under the common count limit |
| `y` | `&[T]` | none | paired finite values, each in its own unit | equal lengths, at least two values each, under the common count limit |

- **Result:** A unit-free coefficient in [-1, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.
- **Errors:** A common data rule is broken. Lengths differ, an input is constant, or the result is nonfinite. Each error names the cause. Correct that input and call again.
- **Example:** The code runs in a function that returns `Result<(), ricemath_descriptive_stats::Error>`.

```rust
use ricemath_descriptive_stats::pearson;
let x = [1.0_f64, 2.0, 3.0, 4.0, 5.0];
let y = [2.0_f64, 4.1, 5.9, 8.2, 9.8];
let r = pearson(&x, &y)?;
println!("{r:.6}");
```

It prints:

```text
0.998830
```

- **Method:** Use corrected sums of distances from the two means.

### `spearman`

- **In plain words:** Measure whether larger values of one measurement tend to go with larger values of another. Use this when the relation can bend but keeps the same direction.
- **Call:**

```rust
pub fn spearman<T: Float>(
    x: &[T],
    y: &[T],
    scratch: &mut [T],
) -> Result<T, Error>;
```

`T` is `f32` or `f64`. One call works for both types.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `&[T]` | none | paired finite values, each in its own unit | equal lengths, at least two values each, under the common count limit |
| `y` | `&[T]` | none | paired finite values, each in its own unit | equal lengths, at least two values each, under the common count limit |
| `scratch` | `&mut [T]` | none | writable work space, at least 3 * n elements | it holds copies in the input units and unit-free ranks or counts |

- **Result:** A unit-free coefficient in [-1, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.
- **Errors:** A common data rule is broken. Lengths differ, an input is constant, or the result is nonfinite. Scratch is too short or its size overflows. Each error names the cause. Correct that input and call again.
- **Example:** The code runs in a function that returns `Result<(), ricemath_descriptive_stats::Error>`.

```rust
use ricemath_descriptive_stats::spearman;
let x = [1.0_f64, 2.0, 3.0, 4.0, 5.0];
let y = [5.0_f64, 6.0, 7.0, 8.0, 7.5];
let mut scratch = [0.0_f64; 15];
let rho = spearman(&x, &y, &mut scratch)?;
println!("{rho}");
```

It prints:

```text
0.9
```

- **Method:** Compute Pearson correlation of tie-averaged ranks.

### `kendall_tau_b`

- **In plain words:** Measure whether pairs agree about the ordering of two measurements. Use this when ties must be included in a rank comparison.
- **Call:**

```rust
pub fn kendall_tau_b<T: Float>(x: &[T], y: &[T]) -> Result<T, Error>;
```

`T` is `f32` or `f64`. One call works for both types.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `&[T]` | none | paired finite values, each in its own unit | equal lengths, at least two values each, under the common count limit |
| `y` | `&[T]` | none | paired finite values, each in its own unit | equal lengths, at least two values each, under the common count limit |

- **Result:** A unit-free coefficient in [-1, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.
- **Errors:** A common data rule is broken. Lengths differ, an input is constant, or the result is nonfinite. The pair count n * (n - 1) / 2 is not below the common count limit. Each error names the cause. Correct that input and call again.
- **Example:** The code runs in a function that returns `Result<(), ricemath_descriptive_stats::Error>`.

```rust
use ricemath_descriptive_stats::kendall_tau_b;
let x = [1.0_f64, 2.0, 3.0, 4.0, 5.0];
let y = [5.0_f64, 6.0, 7.0, 8.0, 7.5];
let tau = kendall_tau_b(&x, &y)?;
println!("{tau}");
```

It prints:

```text
0.8
```

- **Method:** Compare every pair and adjust agreement counts for ties.

### `kendall_tau_b_merge`

- **In plain words:** Measure agreement in the ordering of two measurements for a larger sample. Use this when comparing every pair would take too long.
- **Call:**

```rust
pub fn kendall_tau_b_merge<T: Float>(
    x: &[T],
    y: &[T],
    scratch: &mut [T],
) -> Result<T, Error>;
```

`T` is `f32` or `f64`. One call works for both types.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `&[T]` | none | paired finite values, each in its own unit | equal lengths, at least two values each, under the common count limit |
| `y` | `&[T]` | none | paired finite values, each in its own unit | equal lengths, at least two values each, under the common count limit |
| `scratch` | `&mut [T]` | none | writable work space, at least 3 * n elements | it holds copies in the input units and unit-free ranks or counts |

- **Result:** A unit-free coefficient in [-1, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.
- **Errors:** A common data rule is broken. Lengths differ, an input is constant, or the result is nonfinite. The pair count n * (n - 1) / 2 is not below the common count limit. Scratch is too short or its size overflows. Each error names the cause. Correct that input and call again.
- **Example:** The code runs in a function that returns `Result<(), ricemath_descriptive_stats::Error>`.

```rust
use ricemath_descriptive_stats::kendall_tau_b_merge;
let x = [1.0_f64, 2.0, 3.0, 4.0, 5.0];
let y = [5.0_f64, 6.0, 7.0, 8.0, 7.5];
let mut scratch = [0.0_f64; 15];
let tau = kendall_tau_b_merge(&x, &y, &mut scratch)?;
println!("{tau}");
```

It prints:

```text
0.8
```

- **Method:** Sort paired values and count reversed pairs with merge sorting.

### `pearson_test`

- **In plain words:** Check for evidence of a straight-line association between two measurements. Use this when you need a p-value as well as the strength of the relation.
- **Call:**

```rust
pub fn pearson_test<T: Float>(
    x: &[T],
    y: &[T],
    alternative: Alternative,
) -> Result<TestResult<T>, Error>;
```

`T` is `f32` or `f64`. One call works for both types.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `&[T]` | none | paired finite values, each in its own unit | equal lengths, at least three values each, under the common count limit |
| `y` | `&[T]` | none | paired finite values, each in its own unit | equal lengths, at least three values each, under the common count limit |
| `alternative` | `Alternative` | none | a unit-free choice, `TwoSided`, `Less` or `Greater` | stated in the meaning |

- **Result:** A TestResult with a unit-free coefficient in [-1, 1] and p-value in [0, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.
- **Errors:** A common data rule is broken. Lengths differ, an input is constant, or the result is nonfinite. Each error names the cause. Correct that input and call again.
- **Example:** The code runs in a function that returns `Result<(), ricemath_descriptive_stats::Error>`.

```rust
use ricemath_descriptive_stats::{Alternative, pearson_test};
let x = [1.0_f64, 2.0, 3.0, 4.0, 5.0];
let y = [2.0_f64, 4.1, 5.9, 8.2, 9.8];
let r = pearson_test(&x, &y, Alternative::TwoSided)?;
println!("r = {:.6}, p = {:.6e}", r.statistic, r.p_value);
```

It prints:

```text
r = 0.998830, p = 4.805423e-5
```

- **Method:** Compute Pearson correlation and a Student-t tail probability with n - 2 degrees of freedom.

### `spearman_test`

- **In plain words:** Check for evidence that two measurements tend to move in the same direction. Use this when you need a p-value for a rank-based relation.
- **Call:**

```rust
pub fn spearman_test<T: Float>(
    x: &[T],
    y: &[T],
    alternative: Alternative,
    scratch: &mut [T],
) -> Result<TestResult<T>, Error>;
```

`T` is `f32` or `f64`. One call works for both types.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `&[T]` | none | paired finite values, each in its own unit | equal lengths, at least three values each, under the common count limit |
| `y` | `&[T]` | none | paired finite values, each in its own unit | equal lengths, at least three values each, under the common count limit |
| `alternative` | `Alternative` | none | a unit-free choice, `TwoSided`, `Less` or `Greater` | stated in the meaning |
| `scratch` | `&mut [T]` | none | writable work space, at least 3 * n elements | it holds copies in the input units and unit-free ranks or counts |

- **Result:** A TestResult with a unit-free coefficient in [-1, 1] and p-value in [0, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.
- **Errors:** A common data rule is broken. Lengths differ, an input is constant, or the result is nonfinite. Scratch is too short or its size overflows. Each error names the cause. Correct that input and call again.
- **Example:** The code runs in a function that returns `Result<(), ricemath_descriptive_stats::Error>`.

```rust
use ricemath_descriptive_stats::{Alternative, spearman_test};
let x = [1.0_f64, 2.0, 3.0, 4.0, 5.0];
let y = [5.0_f64, 6.0, 7.0, 8.0, 7.5];
let mut scratch = [0.0_f64; 15];
let r = spearman_test(&x, &y, Alternative::TwoSided, &mut scratch)?;
println!("rho = {:.6}, p = {:.6}", r.statistic, r.p_value);
```

It prints:

```text
rho = 0.900000, p = 0.037386
```

- **Method:** Compute Spearman correlation and an approximate Student-t tail probability with n - 2 degrees of freedom.

### `from_number`

- **In plain words:** Choose a quantile rule from its number. Use this when a setting or user input gives the rule as a number.
- **Call:**

```rust
pub const fn from_number(n: u32) -> Option<Self>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `u32` | none | unit-free u32 rule number | 1 through 9 select a rule |

- **Result:** Some(QuantileType) for 1 through 9; None for all other u32 values.
- **Errors:** This function gives no error. The result can be NaN or infinity when the input is.
- **Example:** The code runs in a function that returns `Result<(), ricemath_descriptive_stats::Error>`.

```rust
use ricemath_descriptive_stats::QuantileType;
println!("{:?}", QuantileType::from_number(7));
println!("{:?}", QuantileType::from_number(10));
```

It prints:

```text
Some(Type7)
None
```

- **Method:** Match the number to its named quantile rule.

### `number`

- **In plain words:** Read the number of a quantile rule. Use this to display or save the choice made by a user.
- **Call:**

```rust
pub const fn number(self) -> u32;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Self` | none | any QuantileType value | no unit |

- **Result:** A unit-free u32 number from 1 through 9.
- **Errors:** It cannot fail. Each error names the cause. Correct that input and call again.
- **Example:** The code runs in a function that returns `Result<(), ricemath_descriptive_stats::Error>`.

```rust
use ricemath_descriptive_stats::QuantileType;
println!("{}", QuantileType::Type7.number());
```

It prints:

```text
7
```

- **Method:** Match the named rule to its number.

### `from_f64`

- **In plain words:** Convert a stored f64 number to the chosen number type. Use this when you need f32 input from an f64 value.
- **Call:**

```rust
fn from_f64(v: f64) -> Self;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `v` | `f64` | U | any f64 value in U, including NaN and infinity | stated in the meaning |

- **Result:** The nearest value in U; conversion to f32 can round or overflow.
- **Errors:** This function gives no error. The result can be NaN or infinity when the input is.
- **Example:** The code runs in a function that returns `Result<(), ricemath_descriptive_stats::Error>`.

```rust
use ricemath_descriptive_stats::Float;
let x = <f32 as Float>::from_f64(0.1);
println!("{x}");
```

It prints:

```text
0.1
```

- **Method:** Use the built-in numeric conversion.

### `to_f64`

- **In plain words:** Convert a stored number to f64. Use this when another calculation needs that type.
- **Call:**

```rust
fn to_f64(self) -> f64;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Self` | U | any f32 or f64 value in U | stated in the meaning |

- **Result:** The same value as f64, exactly for finite inputs.
- **Errors:** This function gives no error. The result can be NaN or infinity when the input is.
- **Example:** The code runs in a function that returns `Result<(), ricemath_descriptive_stats::Error>`.

```rust
use ricemath_descriptive_stats::Float;
let x = Float::to_f64(0.5_f32);
println!("{x}");
```

It prints:

```text
0.5
```

- **Method:** Use an exact widening conversion.

### `abs`

- **In plain words:** Find the size of a number without its sign. Use this to describe a distance from zero.
- **Call:**

```rust
fn abs(self) -> Self;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Self` | U | any float in U | stated in the meaning |

- **Result:** The absolute value in U; NaN stays NaN.
- **Errors:** This function gives no error. The result can be NaN or infinity when the input is.
- **Example:** The code runs in a function that returns `Result<(), ricemath_descriptive_stats::Error>`.

```rust
use ricemath_descriptive_stats::Float;
println!("{}", Float::abs(-2.5_f64));
```

It prints:

```text
2.5
```

- **Method:** Clear the sign bit.

### `min`

- **In plain words:** Choose the smaller of two numbers. Use this to keep the lower of two limits.
- **Call:**

```rust
fn min(self, other: Self) -> Self;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Self` | U | any floats in the same unit U | stated in the meaning |
| `other` | `Self` | U | any floats in the same unit U | stated in the meaning |

- **Result:** The smaller value in U; it returns other when comparison is false, including NaN comparisons.
- **Errors:** This function gives no error. The result can be NaN or infinity when the input is.
- **Example:** The code runs in a function that returns `Result<(), ricemath_descriptive_stats::Error>`.

```rust
use ricemath_descriptive_stats::Float;
println!("{}", Float::min(2.0_f64, 3.0));
```

It prints:

```text
2
```

- **Method:** Compare the values and select one.

### `max`

- **In plain words:** Choose the larger of two numbers. Use this to keep the higher of two limits.
- **Call:**

```rust
fn max(self, other: Self) -> Self;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Self` | U | any floats in the same unit U | stated in the meaning |
| `other` | `Self` | U | any floats in the same unit U | stated in the meaning |

- **Result:** The larger value in U; it returns other when comparison is false, including NaN comparisons.
- **Errors:** This function gives no error. The result can be NaN or infinity when the input is.
- **Example:** The code runs in a function that returns `Result<(), ricemath_descriptive_stats::Error>`.

```rust
use ricemath_descriptive_stats::Float;
println!("{}", Float::max(2.0_f64, 3.0));
```

It prints:

```text
3
```

- **Method:** Compare the values and select one.

### `floor`

- **In plain words:** Round a number down to a whole number. Use this when a fractional count must not be rounded up.
- **Call:**

```rust
fn floor(self) -> Self;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Self` | U | any float in U | stated in the meaning |

- **Result:** The largest integer not above the input, in U; infinity and NaN propagate.
- **Errors:** This function gives no error. The result can be NaN or infinity when the input is.
- **Example:** The code runs in a function that returns `Result<(), ricemath_descriptive_stats::Error>`.

```rust
use ricemath_descriptive_stats::Float;
println!("{}", Float::floor(2.7_f64));
```

It prints:

```text
2
```

- **Method:** Call the libm floor operation.

### `mul_add`

- **In plain words:** Multiply two numbers and add a third with one rounding. Use this when separate operations would lose useful detail.
- **Call:**

```rust
fn mul_add(self, a: Self, b: Self) -> Self;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Self` | none | any floats | their units multiply |
| `a` | `Self` | none | any floats | their units multiply |
| `b` | `Self` | none | any float with the unit of self times a | stated in the meaning |

- **Result:** The product plus b, in the product unit; special values follow floating-point rules.
- **Errors:** This function gives no error. The result can be NaN or infinity when the input is.
- **Example:** The code runs in a function that returns `Result<(), ricemath_descriptive_stats::Error>`.

```rust
use ricemath_descriptive_stats::Float;
println!("{}", Float::mul_add(2.0_f64, 3.0, 1.0));
```

It prints:

```text
7
```

- **Method:** Call the libm fused multiply-add operation.

### `sqrt`

- **In plain words:** Find the square root of a number. Use this to turn variance into a standard deviation.
- **Call:**

```rust
fn sqrt(self) -> Self;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Self` | U squared | a float in U squared | nonnegative values have a real root |

- **Result:** The square root in U; a negative input gives NaN.
- **Errors:** This function gives no error. The result can be NaN or infinity when the input is.
- **Example:** The code runs in a function that returns `Result<(), ricemath_descriptive_stats::Error>`.

```rust
use ricemath_descriptive_stats::Float;
println!("{:.6}", Float::sqrt(2.0_f64));
```

It prints:

```text
1.414214
```

- **Method:** Call the libm square root operation.

### `exp`

- **In plain words:** Raise the natural base e to a chosen power. Use this to undo a natural logarithm.
- **Call:**

```rust
fn exp(self) -> Self;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Self` | none | any unit-free float | stated in the meaning |

- **Result:** A unit-free exponential; it can underflow to zero or overflow to infinity.
- **Errors:** This function gives no error. The result can be NaN or infinity when the input is.
- **Example:** The code runs in a function that returns `Result<(), ricemath_descriptive_stats::Error>`.

```rust
use ricemath_descriptive_stats::Float;
println!("{:.6}", Float::exp(1.0_f64));
```

It prints:

```text
2.718282
```

- **Method:** Call the libm exponential operation.

### `ln`

- **In plain words:** Find a natural logarithm. Use this to work with ratios that span a wide range.
- **Call:**

```rust
fn ln(self) -> Self;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Self` | none | a unit-free float | positive values have a finite logarithm |

- **Result:** A unit-free logarithm; zero gives negative infinity and negative inputs give NaN.
- **Errors:** This function gives no error. The result can be NaN or infinity when the input is.
- **Example:** The code runs in a function that returns `Result<(), ricemath_descriptive_stats::Error>`.

```rust
use ricemath_descriptive_stats::Float;
println!("{:.6}", Float::ln(10.0_f64));
```

It prints:

```text
2.302585
```

- **Method:** Call the libm natural logarithm operation.

### `ln_gamma`

- **In plain words:** Find the logarithm of the size of the gamma function. Use this for probability calculations with very large intermediate values.
- **Call:**

```rust
fn ln_gamma(self) -> Self;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Self` | none | any unit-free float | positive inputs avoid gamma poles |

- **Result:** The unit-free logarithm of the absolute gamma value; poles give infinity and NaN propagates.
- **Errors:** This function gives no error. The result can be NaN or infinity when the input is.
- **Example:** The code runs in a function that returns `Result<(), ricemath_descriptive_stats::Error>`.

```rust
use ricemath_descriptive_stats::Float;
println!("{:.6}", Float::ln_gamma(5.0_f64));
```

It prints:

```text
3.178054
```

- **Method:** Call the libm log-gamma operation and discard its sign result.

### `erfc`

- **In plain words:** Find a complementary error-function value. Use this when you calculate probabilities in a normal tail.
- **Call:**

```rust
fn erfc(self) -> Self;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Self` | none | any unit-free float | stated in the meaning |

- **Result:** A unit-free value from 0 to 2 for real inputs; NaN propagates.
- **Errors:** This function gives no error. The result can be NaN or infinity when the input is.
- **Example:** The code runs in a function that returns `Result<(), ricemath_descriptive_stats::Error>`.

```rust
use ricemath_descriptive_stats::Float;
println!("{:.6}", Float::erfc(0.5_f64));
```

It prints:

```text
0.479500
```

- **Method:** Call the libm complementary error function.

### `total_cmp`

- **In plain words:** Compare any two stored numbers in a fixed order. Use this when a sort must also handle signed zeros and NaN values.
- **Call:**

```rust
fn total_cmp(&self, other: &Self) -> Ordering;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Self` | U | references to any floats in the same unit U | stated in the meaning |
| `other` | `&Self` | U | references to any floats in the same unit U | stated in the meaning |

- **Result:** Unit-free Less, Equal or Greater; negative zero precedes positive zero and NaN values have ordered positions.
- **Errors:** This function gives no error. The result can be NaN or infinity when the input is.
- **Example:** The code runs in a function that returns `Result<(), ricemath_descriptive_stats::Error>`.

```rust
use ricemath_descriptive_stats::Float;
println!("{:?}", Float::total_cmp(&1.0_f64, &2.0));
```

It prints:

```text
Less
```

- **Method:** Use the IEEE 754 total order.

### `is_nan`

- **In plain words:** Check whether a number marks an undefined result. Use this before you accept a value from another calculation.
- **Call:**

```rust
fn is_nan(self) -> bool;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Self` | none | any float in any unit | stated in the meaning |

- **Result:** A unit-free boolean, true only for NaN.
- **Errors:** This function gives no error. The result can be NaN or infinity when the input is.
- **Example:** The code runs in a function that returns `Result<(), ricemath_descriptive_stats::Error>`.

```rust
use ricemath_descriptive_stats::Float;
println!("{}", Float::is_nan(f64::NAN));
```

It prints:

```text
true
```

- **Method:** Inspect the floating-point value class.

### `is_finite`

- **In plain words:** Check whether a number is finite. Use this to reject infinity and undefined results.
- **Call:**

```rust
fn is_finite(self) -> bool;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `Self` | none | any float in any unit | stated in the meaning |

- **Result:** A unit-free boolean, false for infinity and NaN.
- **Errors:** This function gives no error. The result can be NaN or infinity when the input is.
- **Example:** The code runs in a function that returns `Result<(), ricemath_descriptive_stats::Error>`.

```rust
use ricemath_descriptive_stats::Float;
println!("{}", Float::is_finite(f64::INFINITY));
```

It prints:

```text
false
```

- **Method:** Inspect the floating-point value class. --- **[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library. Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/LICENSE-APACHE), at your option. <!-- user-page -->

## Errors

`Error` is a non-exhaustive enum. It implements `Display` and `core::error::Error`.
Add a wildcard match arm for new variants.

- `InvalidInput { name, reason }` names the bad argument. Correct that argument.
- `NoValue { reason }` means that the inputs are valid but the result has no finite value.

The functions check the inputs in signature order. These rules apply to all functions:

- Each data value must be finite. NaN and infinity give `InvalidInput` named data, x, y or weights. Lengths must be exactly countable in the float type. Most functions need nonempty data; `sort_values` accepts empty input.
- Corrected variance, skewness and kurtosis need at least 2, 3 and 4 values. Sn, Qn and correlations need at least 2. Correlation pairs and data and weights must have the same lengths.
- Quantile p must be finite in [0, 1]. Cut proportions must be finite in [0, 1/2). `quantile_sorted` needs ascending input. Weights must be finite and nonnegative, with a positive sum.
- A short scratch, order or out slice gives `InvalidInput` with the name of that buffer. No function allocates. Exact Mann-Whitney needs max(m + n, floor(mn/2) + 1) scratch elements. Exact Wilcoxon needs max(n, floor(r(r + 1)/4) + 1); r excludes zeros only for Wilcox. The normal approximations need m + n and n.
- Exact Mann-Whitney rejects pooled ties and counts C(m + n, m) above 2^(MANTISSA_DIGITS - 2). Exact Wilcoxon rejects ranked zeros, tied magnitudes and r >= MANTISSA_DIGITS. These errors are `InvalidInput` named method. The crate does not select a method automatically. Fisher rejects totals that overflow or are >= 2^MANTISSA_DIGITS, named table.
- Zero spread gives `NoValue` for skewness, kurtosis and correlations. A zero normal-approximation variance gives `NoValue`. Wilcox gives `NoValue` when it discards all values. A result outside the finite type range gives `NoValue`. Exception: the Fisher odds ratio can be infinite or NaN, but its p-value is defined.

## Number types

Use `f32` or `f64` values to select the number type. The sealed trait `Float` is implemented for these two types only.
The same API supports both types, with different count and precision limits: a slice must have fewer than 2^24 values for `f32` or 2^53 values for `f64`.
For `no_std`, set `default-features = false` in the dependency. The crate uses `libm` for transcendental math and buffers of the caller for storage.
Results are the same bits on every platform.

Hyndman-Fan types 1 to 3 and the trimmed and winsorized cut counts use the exact product of the binary p and n. Thus results can be different from numpy and scipy at jumps.
Sn and Qn use asymptotic normal constants without small-sample corrections.

## Accuracy

The crate was compared with reference values from exact arithmetic and from independent software.
[docs/validation-report.json](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/validation-report.json) records 2,670 `f32` and 2,849 `f64` value rows. All 396 `f32` and 228 `f64` expected-error rows matched.
The largest recorded difference between a result and its reference value, in units of epsilon times a scale chosen for each case, is 0.844 for `f32` and 1.12 for `f64`.
These numbers are measured agreements on the cases that were tested. They are not bounds for all inputs.
The table gives the largest error of each function, in units of `eps * scale`, as `f64` / `f32`.

The largest error is in units of `eps * scale` (`docs/validation-report.json`), f64 / f32.

| Function | Gives | Stated range | Largest error f64 / f32 |
|---|---|---|---|
| `sort_values` | sorts the slice in place in IEEE total order | finite values; NaN or infinity: InvalidInput | 0 / 0 |
| `median` | median (sorts in place) | 1 or more finite values | 0 / 0 |
| `rank` | ranks with 5 tie rules (average, min, max, dense, ordinal) | finite values; order and out at least n long | 0 / 0 |
| `quantile` | sample quantile, Hyndman-Fan types 1 to 9, on unsorted data | 1 or more finite values; p in [0, 1] | 0.671 / 0.517 |
| `quantile_sorted` | the same quantile on sorted data | sorted ascending; p in [0, 1] | 0.429 / 0.363 |
| `iqr` | interquartile range of any type | 1 or more finite values | 0.336 / 0.216 |
| `mean` | corrected two-pass mean | 1 or more finite values | 0.0659 / 0.109 |
| `variance` | variance, biased or corrected | 2 or more values when corrected; result in type range | 0.283 / 0.145 |
| `skewness` | skewness, biased or corrected | 3 or more values when corrected; constant data: NoValue | 0.295 / 0.844 |
| `kurtosis` | excess kurtosis, biased or corrected | 4 or more values when corrected; constant data: NoValue | 1.12 / 0.563 |
| `weighted_mean` | weighted mean | same length weights, finite, >= 0, positive sum | 0 / 0.12 |
| `weighted_variance` | weighted variance (biased form) | same length weights, finite, >= 0, positive sum | 0 / 0.0749 |
| `trimmed_mean` | trimmed mean | 1 or more values; proportion in [0, 1/2); scratch n (n + 1) / 2 | 0.4 / 0.475 |
| `winsorized_mean` | winsorized mean | 1 or more values; proportion in [0, 1/2); scratch n (n + 1) / 2 | 0.4 / 0.475 |
| `hodges_lehmann` | Hodges-Lehmann location estimator | 1 or more values; scratch n (n + 1) / 2 | 0 / 0 |
| `mad` | median absolute deviation (raw) | 1 or more values; scratch n | 0.336 / 0.0812 |
| `mad_normal` | MAD scaled to the normal standard deviation | 1 or more values; scratch n | 0.336 / 0.254 |
| `sn` | Sn robust scale (asymptotic constant, no small-sample factor) | 2 or more values; scratch 2 n | 0.419 / 0.149 |
| `qn` | Qn robust scale (asymptotic constant, no small-sample factor) | 2 or more values; scratch n (n - 1) / 2 | 0.0923 / 0.106 |
| `mann_whitney` | Mann-Whitney U and p-value, exact or normal approximation | 1 or more values per sample; exact: no ties, C(N, m) <= 2^(digits - 2) | 0.985 / 0.609 |
| `wilcoxon` | Wilcoxon signed-rank T+ and p-value, exact or normal; zero rules | 1 or more values; exact: no ties or ranked zeros, r < digits | 0.736 / 0.83 |
| `fisher_exact` | Fisher exact test of a 2x2 table: odds ratio and p-value | u64 counts, total below 2^digits | 0.00985 / 0.375 |
| `pearson` | Pearson correlation | 2 or more pairs; constant input: NoValue; in [-1, 1] | 1 / 0.184 |
| `spearman` | Spearman correlation | 2 or more pairs; scratch 3 n; in [-1, 1] | 0 / 0.784 |
| `kendall_tau_b` | Kendall tau-b | 2 or more pairs; pair count exact in the type; in [-1, 1] | 0.588 / 0.206 |

Details of the method are in the Technical notes at the end of this page.

## Sources

- The formulas come from the mathematical definitions: Hyndman and Fan (1996) for the nine quantile types, Rousseeuw and Croux (1993) for Sn and Qn, Hodges and Lehmann (1963) for the location estimators, Mann and Whitney (1947), Wilcoxon (1945) and Pratt (1959) for the rank tests, Fisher (1922) for the exact test of a table, and Kendall (1945) for tau-b.
- Nobody read the text of these papers to write the code. The code comes from the definitions.
- mpmath, numpy and scipy gave reference values only. Nobody read their source code.
- No code of another library was copied or ported.

See [PROVENANCE.md](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/PROVENANCE.md) for the list of sources and the table of citations, and [NOTICE](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/NOTICE) for notices.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/CHANGELOG.md).

### Next release

- Added a page that explains every Rust function in plain words, with input limits, results and failure causes.

### Rust 0.1.1 (2026-12-08)

- Released `ricemath-descriptive-stats` 0.1.1 on crates.io.
- This release provides 36 statistics functions at the crate root and in their modules.
- The API includes weighted percentiles and a weighted median, two corrected weighted variances,
  a two-sample Hodges-Lehmann shift, and correlation tests with p-values.
- It also includes a faster Kendall correlation, a conditional odds ratio and an exact
  confidence interval for the odds ratio.

### Rust 0.1.0 (2026-12-08)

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

## Technical notes

The gate of the repository replays the reference values, compares the report and runs the tests with default features and in `no_std` mode on the host.
Route O uses exact rationals or mpmath at 60 digits. An independent route S checks route O.
Route X gives 2,598 `f32` and 2,715 `f64` comparison rows from numpy and scipy `float64` values. Sn and Qn have no route X reference, and the reports omit incompatible jump comparisons.
Route P checks properties in Rust tests, for example permutation, shift, scale and test symmetries.
Scale and tolerance are specific to each fixture, so the numbers in the Accuracy section are measured agreements, not universal error bounds.
[PLAN.md](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/PLAN.md) defines the routes and explains the method choices.
Licence: `MIT OR Apache-2.0`, as Cargo.toml states. See [LICENSE-MIT](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/LICENSE-MIT) and [LICENSE-APACHE](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/LICENSE-APACHE).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
