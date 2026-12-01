# ricemath-stats

Statistics in Rust for `f32` and `f64` that the distribution crates do not cover: the nine sample
quantile types of Hyndman and Fan, moments with stable sums, robust location (trimmed and winsorized
means, Hodges-Lehmann) and robust scale (MAD, `Sn`, `Qn`), ranks with ties, the Mann-Whitney and
Wilcoxon signed-rank tests with exact null distributions, Fisher's exact test for 2x2 tables, and the
Pearson, Spearman and Kendall (tau-b) correlation coefficients. `no_std`, no allocation, no unsafe code,
results bit-identical on every platform (all transcendental math through `libm`).

## Status: 0.1 complete, not published

All 25 functions of release 0.1 are written and checked against the oracle fixtures (`PLAN.md`). Nothing is on crates.io; the crate has `publish = false`.

The crate does not allocate: a function that sorts sorts your slice in place (its doc says so), and a
function that needs room takes a `scratch` slice of a stated length. A NaN or an infinite value in the
data is an error, never a silent sort order. The jump quantile types 1 to 3 use the exact product `n p`
of the binary value of `p` (so `p = 0.1` is a little above 1/10).

Every function is checked against an oracle in exact rational arithmetic (or mpmath at 60 digits), a
second independent calculation that must agree, numpy and scipy in float64, and properties (permutation,
shift and scale rules, symmetries of the tests). Each tolerance comes from the condition of the problem
and is tight enough that the one-pass variance fails. There is no comparison with R (GPL, not run).

```rust
use ricemath_stats::{TieMethod, median, rank};

let data = [20.0_f64, 10.0, 20.0, 30.0];
let (mut order, mut ranks) = ([0_usize; 4], [0.0_f64; 4]);
rank(&data, TieMethod::Average, &mut order, &mut ranks).unwrap();
assert_eq!(ranks, [2.5, 1.0, 2.5, 4.0]);
assert_eq!(median(&mut data.clone()).unwrap(), 20.0);
```

The crate is unit-neutral: a location or scale result is in the unit of the data; a moment ratio, a rank,
a correlation and a p-value have no unit.

## Functions

Largest error is in units of `eps * scale` (`docs/validation-report.json`), f64 / f32.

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

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
