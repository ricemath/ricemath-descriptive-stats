# ricemath-descriptive-stats

**Languages:** [Rust](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-descript <<cut 1435 chars by kit>>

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

For Perl, install with `cpanm Math::RiceMath::Stats@0.1.2`. If the registry does not have this version, build it from the source: see [docs/perl.md](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/perl.md) for the C li <<cut 12 chars by kit>>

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

The [guide index](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/guide/index.md) shows the page for each question. For details of every function, see the [specifications](https://github.com/ricemath/ricemath-descripti <<cut 26 chars by kit>>

### Function index

The crate root re-exports all the functions below.
The crate has no units: `U` is the physical unit of your data, for example seconds, and `U²` is its square.
Ranks, probabilities, proportions, weights and correlations have no dimension. `n` is the sample length.
All functions return `Result<_, Error>`. `()` means that the function returns no quantity.

- [`sort_values`](#sort_values): returns `()`; sorted data (U); inputs mutable data (U). IEEE total order; empty input is allowed.
- [`median`](#median): ret
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 163679 bytes)
