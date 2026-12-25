# PLAN: ricemath-descriptive-stats

Status 2026-12-01: 0.1 complete, not published. All 25 functions are written and checked; the rows below
are done. The rows were drafted for the SkyBuild project of this repository; a row key is written
here by its tail (the service adds the project prefix `STATS-`). Nothing is published. Plan source:
the owner's `ricemathplan` directory (domains/stat-statistics-mc.md row STAT-1, which points to the
`stats` row of the older `ricemath-plan/PLAN.md`; 08-owner-decisions.md; 14-citations-and-validation.md;
29-lint-standard-and-refactory.md).

## Why this crate is worth a first release (D47 = B: a real 0.1 for registration day)

1. The plan ranks `stats` first in both adoption rankings (Rust: rank A 638k, rank B 12.5%).
2. Overlap: `statrs` covers distributions and plain descriptive statistics; it has no Hyndman-Fan
   quantile types, no robust scale (Sn, Qn), no exact rank tests and no Fisher exact test.
3. 0.1 is small and useful alone: 25 functions with exact null distributions, `no_std`, no allocation.
4. Each value is checked against an exact rational or 60-digit oracle, a second route, and scipy/numpy.
5. Risk: overlap grows if `statrs` adds these; the exact-arithmetic rules (C7) stay a difference.

## Scope of release 0.1 (the first slice of the plan size L)

Statistics for `f32` and `f64`, each function one row of the plan:

- Order statistics (seed): the checked in-place sort, the median, the ranks with the tie rules
  average, min, max, dense, ordinal.
- Quantiles: the nine sample quantile types of Hyndman and Fan, on unsorted data (sorted in place)
  or on sorted data; the interquartile range of any type.
- Moments: mean, variance, skewness and excess kurtosis (biased and bias-corrected), weighted mean
  and weighted variance.
- Robust location: trimmed mean, winsorized mean, Hodges-Lehmann estimator.
- Robust scale: the median absolute deviation (raw and normal-consistent), `Sn` and `Qn` of
  Rousseeuw and Croux by the plain `O(n^2)` definitions.
- Rank tests: Mann-Whitney U and Wilcoxon signed-rank, each with the exact null distribution (no
  ties) and the normal approximation with the tie and continuity corrections; the zero rules
  `wilcox`, `pratt`, `zsplit`.
- Fisher's exact test for 2x2 tables, one-sided and two-sided.
- Correlation coefficients: Pearson, Spearman, Kendall tau-b (coefficients only).

Owner rules: licence `MIT OR Apache-2.0`, copyright holder Kevin J. Rice; all transcendental math through
`libm`; `no_std` with the default feature `std`; no allocation; no unsafe code; `publish = false` until the
owner publishes; no dependency on another ricemath crate (a private git dependency cannot be fetched by the
offline gate); dependency `libm` only, no dev-dependency; lint standard v1 from the first commit.

Decisions of the seed session (2026-12-01), each one the owner can change:

1. Changes to the slice of the sheet: the median moved from the robust location row into the seed
   (it proves the chain and the other rows call it); the interquartile range moved from the robust
   scale row into the quantile row (so that the robust scale row does not depend on the quantile row
   and all eight rows run in parallel); ranks with ties are in the seed (Spearman, Mann-Whitney and
   Wilcoxon use the same tie rule).
2. NaN policy: a NaN or an infinite value in the data is `InvalidInput "data"` (or `"x"`, `"y"`,
   `"weights"`), never a silent sort order. The sort order is the IEEE total order (`-0` before
   `+0`); equal values (`-0 == +0`) are ties.
3. A function that sorts takes `&mut [T]` and sorts the caller's slice in place (its doc says so); a
   function that needs room takes a caller `scratch` slice with a stated length; `rank` takes
   `order: &mut [usize]` and `out: &mut [T]`. No length helper functions in 0.1.
4. The jump quantile types 1 to 3 and the cut count `k = floor(n proportion)` of the trimmed and
   winsorized means use the exact product `n p` of the binary value of `p` (design point C7). numpy and
   scipy round `n p` first, so they differ at some points (`p = 0.1`, `n = 10`, type 1: this crate
   gives `x(2)`, numpy `x(1)`; the binary 0.1 is above 1/10). The fixture rows hold the exact rule.
5. Mann-Whitney statistic: `U` of the first sample (as scipy). Wilcoxon statistic: `T+` for every
   alternative (scipy reports `min(T+, T-)` for the two-sided test). The two-sided exact p-value is
   `min(1, 2 min(P(<= t), P(>= t)))`.
6. The exact methods refuse data with ties (`InvalidInput "method"`) and refuse sizes where the counts
   are not exact in the type: Mann-Whitney `C(m + n, m) <= 2^(MANTISSA_DIGITS - 2)`, Wilcoxon
   `r < MANTISSA_DIGITS`. There is no `Method::Auto` in 0.1 (`Method` is `#[non_exhaustive]`).
7. Fisher two-sided rule: the sum over the tables with `P <= P(observed) (1 + 1e-7)`. The odds ratio
   is the sample odds ratio (infinite or NaN at zero cells, as scipy).
8. The weighted variance is the biased form `sum w (x - m)^2 / sum w`; a corrected form depends on the
   meaning of the weights (frequency or reliability) and waits for 0.2.
9. `Sn` and `Qn` use the asymptotic normal consistency constants (generated in mpmath:
   `SN_NORMAL = 1.1926`, `QN_NORMAL = 2.2191`) and no small-sample factors (those come from the
   simulations of the paper, which was not read). The MAD constant `MAD_NORMAL = 1 / Phi^-1(3/4)` is
   generated, not typed. The three constants are public.
10. Not in 0.1 (0.2 or later): confidence intervals other than the exact conditional interval of the
    Fisher odds ratio, `Method::Auto`, `O(n log n)` `Sn` and `Qn`, the small-sample factors of `Sn`
    and `Qn`, other tests (Kolmogorov-Smirnov, chi-squared, t tests), units, the platform matrix. Release 0.1 has 36 statistics functions, all
    re-exported at the crate root (`src/lib.rs`, `tests/reexports.rs`): the 25 of the rows above and
    11 later rows: `pearson_test`, `spearman_test` (correlation p-values), `kendall_tau_b_merge`
    (`O(n log n)` Kendall tau-b), `fisher_conditional_odds_ratio`, `fisher_odds_ratio_interval`,
    `hodges_lehmann_shift`, `weighted_variance_frequency`, `weighted_variance_reliability`,
    `weighted_quantile`, `weighted_quantile_sorted`, `weighted_median`. The C library (`capi/`), the
    WebAssembly module (`wasm/`) and the Python `ctypes` package (`python/`) call the same 36
    functions; none of them is published.
    Linear regression (Rust, module `regression`) was taken out of the later list; see
    `docs/expansion/linear-regression-rs.md`. Other languages follow in later rows.
    Histograms, density estimates and autocorrelation (Rust, modules `histogram` and `autocorr`) were
    taken out of the later list; see `docs/expansion/histogram-density-autocorrelation-rs.md`.
    Kolmogorov-Smirnov, Kuiper and Anderson-Darling tests (Rust, module `ecdf_tests`) were taken out
    of the later list; see `docs/expansion/two-sample-tests-rs.md`.
    t tests for one sample, two samples and pairs, with Cohen's d and Hedges' g (Rust, module `t_tests`),
    were taken out of the later list; see `docs/expansion/t-tests-rs.md`.
    Statistics for data with limits (Rust, module `censored`: Kaplan-Meier estimate, mean, interval,
    log-rank and Gehan test, generalized Kendall) were taken out of the later list; see
    `docs/expansion/censored-data-rs.md`.
    One-way analysis of variance and the Kruskal-Wallis test (Rust, module `anova`) were taken out of
    the later list; see `docs/expansion/anova-kruskal-wallis-rs.md`.
    Streaming (online) moments (Rust, module `streaming`) were taken out of the later list; see
    `docs/expansion/streaming-moments-rs.md`.
    Exact numbers of those files are fractions and the gate checks it; see `docs/expansion/exact-numbers-rs.md`.
    Chi-square and G tests, association measures and the McNemar test (Rust, module `categorical`) were taken out
    of the later list; see `docs/expansion/categorical-tests-rs.md`.

## Design points

| # | Point |
|---|---|
| C1 | A sealed trait `Float`, implemented for `f32` and `f64` only, with the constants (`ZERO`, `ONE`, `TWO`, `HALF`, `NAN`, `INFINITY`, `EPSILON`, `MAX`, `MIN_POSITIVE`, `MANTISSA_DIGITS`) and the operations (`abs`, `min`, `max`, `floor`, `mul_add`, `sqrt`, `exp`, `ln`, `ln_gamma`, `erfc`, `total_cmp`, conversions `from_f64`, `to_f64`). All operations that are not exact go through `libm`. |
| C2 | Units: the crate is unit-neutral. A location or scale result is in the unit of the data; a moment ratio, a rank, a correlation and a p-value have no unit. |
| C3 | `Error` (one `#[non_exhaustive]` enum, `Display`, `core::error::Error`): `InvalidInput { name, reason }` (checked first, in the order of the signature) and `NoValue { reason }` (valid inputs, no finite value: zero variance for a ratio, a constant input of a correlation, a result above the type range). Helpers in `src/error.rs`: `invalid`, `no_value`, `check_data`, `check_len`, `check_probability`, `check_proportion`, `check_sorted`, `value`. |
| C4 | Data: `check_data(name, data, min_len)` checks the length, that every value is finite (C3 and decision 2), and that the length is an exact count in the type (below `2^24` for `f32`); it returns the length as a float. Counts are carried as floats (no `as` cast; `crate::support::count_of`). |
| C5 | Option enums in `src/types.rs`: `QuantileType` (with `from_number`, `number`), `Bias`, `TieMethod`, `Alternative`, `Method`, `ZeroMethod`; the result `TestResult<T> { statistic, p_value }`. |
| C6 | Sums: every sum over data goes through the compensated (Neumaier) sum `crate::support::Sum`. Means are corrected two-pass means; the variance uses `sum d^2 - (sum d)^2 / n`; the skewness and kurtosis divide the deviations by `max |d|` first (no overflow or underflow of `d^3`, `d^4`). |
| C7 | Exact jumps: `crate::support::floor_product(n, p)` gives `floor(n p)` and the fraction `hi + lo` exactly (libm `fma`), so the jump decisions of the quantile types 1 to 3 and the cut counts follow the binary value of `p`. `crate::support::midpoint` halves without overflow. |
| C8 | Ranks: tie groups by `==`; `crate::support::sorted_rank` gives the tie-averaged rank of a value in a sorted slice (two binary searches); `crate::support::tie_sum` gives `sum (t^3 - t)`; `crate::support::normal_sf` is `erfc(z / sqrt 2) / 2` (libm). |
| C9 | Accuracy. Each fixture row holds its bound `|y - o| <= k eps scale` (`eps = 2^-52` or `2^-23`). `scale`: the largest `|x_i|` for order statistics, quantiles (plus `|p dQ/dp|`), robust location and scale (times the consistency constant); `|o| + sum over the data and weights v of |v do/dv|` for the moments and Pearson (the condition of the problem); `|o|` for ranks, rank statistics, Spearman, Kendall, odds ratios and exact p-values; `o (1 + z^2)` for the normal-approximation p-values; `o (1 + sum of |ln Gamma|)` of the nine factorials for the Fisher p-values. `k`: 16, except skewness, kurtosis, weighted variance, the three tests and Pearson (64). scipy and numpy in float64 meet these bounds with a margin (largest `x` error 1.9 `eps scale`, Mann-Whitney). |
| C10 | Fixtures: `tests/fixtures/values.tsv` (3077 rows) and `values_f32.tsv` (3066 rows) for all 25 functions, columns `function variant a1 a2 a3 a4 a5 error o o_dec scale k x`, and `samples.tsv` (67 named slices, 1320 values; a pair is two slices `<name>.x`, `<name>.y`). The `f32` file rounds the data and the arguments to `f32` and computes the oracle at the rounded inputs (data above the `f32` range become infinite: `InvalidInput`). |

## Sources and validation routes

No source text was read in the seed session, and nothing was downloaded: the formulas are the
definitions of the estimators and the tests. Each spec cites the original papers with `read: none` and
no locator (Hyndman and Fan 1996; Rousseeuw and Croux 1993; Hodges and Lehmann 1963; Mann and Whitney
1947; Wilcoxon 1945; Pratt 1959; Fisher 1922; Kendall 1945). No code of another statistics library was
read or copied (`PROVENANCE.md`); scipy and numpy were called for values only. Perl `Statistics::*`
(GPL or Artistic) and R (GPL) were neither read nor run (owner decision D9).

| Route | What | Where |
|---|---|---|
| O | The definitions in exact rational arithmetic (Python `fractions` of the binary inputs); a square root or an error function in mpmath at 60 digits; the null distributions as exact integer polynomials (Gaussian binomial, product of `(1 + q^i)`); the Fisher probabilities as exact integer weights over `C(N, c1)` | `tools/oracle/formulas.py`, the `o` column |
| S | A second calculation: selection by counting instead of sorting (order statistics, quantiles, MAD, `Sn`, `Qn`, Hodges-Lehmann); the inverse empirical distribution function and the plotting positions (quantiles); raw power sums at 100 digits (moments, Pearson); repeated data for integer weights; pair counting for `U`; the recursion `f(m, n, u)` and brute force over sign vectors (null distributions); log-gamma sums at 100 digits (Fisher); counting ranks. The generator stops when O and S differ by more than `1e-20 scale` | the generator only |
| X | numpy 2.5.5 and scipy 1.18.1 in float64 (the functions are named in the fixture header). A coarse check: a value farther than `1e-6 scale` from `o` is dropped (21 quantile, 18 sorted quantile, 3 trimmed and 2 winsorized values, all at the exact-product points of decision 4). `Sn` and `Qn` have no installed reference: route S only | the `x` column |
| P | Properties in the test files: permutation invariance, shift and scale rules (a location moves with a shift, a scale does not), quantiles monotone in `p`, exact frequencies that sum to the total, symmetries of the tests (`U(x, y) + U(y, x) = m n`, negated data swap the alternatives), `f32` agrees with `f64` | the test files |

Hard cases in the fixtures: the exact product `n p` at `p = 0.1`, `0.3`, `0.7` with `n = 10`; `p = 0`,
`1e-300`, `1 - 2^-53`, `1`; samples of 1, 2 and 3 values; signed zeros (`negzero`); many ties (`ties`,
`mw_ties`, `wx_zeros`); data near 1e8 with spread 1 (`offset`, `cor_offset`, `w_offset`: the one-pass
variance fails, `tests/replay_guard.rs`); data near 1e200 and 1e-200 (`big`, `tiny`: `d^3` and `d^4`
overflow and underflow without the scaling of C6); data near the largest value (`huge`); constant data;
exact counts at their limit (Mann-Whitney 20 and 25 values: exact in `f64`, refused in `f32`; Wilcoxon 60
values: refused); Fisher tables with zero cells, equal probabilities (`[[3, 3], [3, 3]]`), a tiny tail
and totals at the count limit.

## Fixture rule for the rows

The rows of 0.1 may NOT change a fixture, the generator, the generated constants or `tests/common/`. The
tolerances are set from the condition of the problem (design point C9), not from the code of the row. If a
row cannot meet a tolerance with a correct method, the author does not change the fixture and writes in the
commit message: the function, the fixture rows (variant, arguments), the largest measured error in units of
the fixture bound, and the method used. The owner then decides on a new generator run.

## Rows

| Row (key tail) | Content | Depends on | Status |
|---|---|---|---|
| seed | Shared API, `order` (sort, median, ranks), oracle, fixtures, stubs, specs, lint standard v1, gate | - | done |
| QUANTILES | `quantile`: `quantile`, `quantile_sorted`, `iqr` | - | done |
| MOMENTS | `moments`: 6 functions | - | done |
| ROBUST-LOCATION | `location`: `trimmed_mean`, `winsorized_mean`, `hodges_lehmann` | - | done |
| ROBUST-SCALE | `scale`: `mad`, `mad_normal`, `sn`, `qn` | - | done |
| MANN-WHITNEY | `mann_whitney`: 1 function | - | done |
| WILCOXON-SIGNED-RANK | `wilcoxon`: 1 function | - | done |
| FISHER-EXACT | `fisher`: `fisher_exact` | - | done |
| CORRELATION | `correlation`: `pearson`, `spearman`, `kendall_tau_b` | - | done |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, `examples/validation_report.rs`, `docs/validation-report.json`, gate step | all rows above | done |
| RELEASE-0-1-DRY-RUN | README table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row | done |
| C-LIBRARY-1 to -7 | `capi/`: 36 statistical functions (72 precision entry points and 3 helpers), C header, static/shared libraries, replay and thread tests, document and checked example | RELEASE-0-1-DRY-RUN | done |
| STATS-WASM-1 to -4 | `wasm/`: numbered module ABI, JavaScript wrapper, gate replay and type check, `docs/wasm.md` and checked Node example (not published) | C-LIBRARY-1 to -7 | done |
| STATS-PYTHON-1 to -4 | `python/`: ctypes package, both precisions, fixture replay and thread tests, `docs/python.md` and checked example (not published, no wheel) | C-LIBRARY-1 to -7 | done |

Each function row edits only its own module file and spec file and creates its own test file, so the eight
rows without a dependency run in parallel without conflicts.

## Not measured or not done

- The tolerance factors `k` are set by rule (design point C9), not measured by a float mirror of each
  method. The seed functions meet them; scipy and numpy meet them in float64 (fixture header); the 22 row functions are tested against them in their own test files. `tests/replay_guard.rs` proves that the oracle values meet the bounds of
  every function, that broken values fail, and that the one-pass variance and the rounded product `n p`
  fail.
- No comparison with R or a Perl module (GPL; not read, not run) or with printed tables of the papers
  (not read). Nothing was downloaded.
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step.
- The generator takes about 11 seconds with 8 processes (oracle virtual environment, Python 3.14.4).
- Speed is not measured. `Sn`, `Qn`, Kendall tau and the Hodges-Lehmann estimator are `O(n^2)` in time
  (and `Qn`, Hodges-Lehmann `O(n^2)` in scratch).
