# ricemath-stats

Statistics in Rust for `f32` and `f64` that the distribution crates do not cover: the nine sample
quantile types of Hyndman and Fan, moments with stable sums, robust location (trimmed and winsorized
means, Hodges-Lehmann) and robust scale (MAD, `Sn`, `Qn`), ranks with ties, the Mann-Whitney and
Wilcoxon signed-rank tests with exact null distributions, Fisher's exact test for 2x2 tables, and the
Pearson, Spearman and Kendall (tau-b) correlation coefficients. `no_std`, no allocation, no unsafe code,
results bit-identical on every platform (all transcendental math through `libm`).

## Status: started, nothing published

The repository is seeded: the shared API, the checked sort, the median, the ranks, the oracle fixtures of
every planned function and the gate. The SkyBuild factory writes the other functions row by row
(`PLAN.md`). Nothing is on crates.io; the crate has `publish = false`.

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

The release row fills this table (function, what it gives, stated range, measured agreement).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
