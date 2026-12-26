# Streaming moments (Rust)

Module `ricemath_descriptive_stats::streaming` (not re-exported at the crate root: the types hold
all the functions as methods). `no_std`, no allocation, `f32` and `f64` through `Float`.
Derivations: `spec/derivations/streaming.md`. Check values: `tools/oracle/gen_streaming.py`
(exact fractions) writes `tests/data/streaming.tsv` and `tests/data/streaming_f32.tsv`.

## Signatures (later tasks for other languages read these)

```rust
RunningMoments<T>: new() -> Self; push(&mut self, x: T) -> Result<(), Error>;
  push_slice(&mut self, xs: &[T]) -> Result<(), Error>; merge(&mut self, other: &Self) -> Result<(), Error>;
  count() -> u64; mean(), variance(), variance_population(), standard_deviation(), standard_error(),
  min(), max() -> Result<T, Error>; skewness(bias: Bias), kurtosis(bias: Bias) -> Result<T, Error>; reset()
RunningWeighted<T>: new(); push(x: T, w: T) -> Result<(), Error>; merge(&other); count(); sum_of_weights() -> T;
  mean(), variance(); reset()
RunningCovariance<T>: new(); push(x: T, y: T) -> Result<(), Error>; merge(&other); count();
  covariance(), correlation(), slope(), intercept() -> Result<T, Error>; reset()
ExponentialMoments<T>: new(alpha: T) -> Result<Self, Error>; push(x: T) -> Result<(), Error>; count();
  mean(), variance(), standard_deviation() -> Result<T, Error>; reset()
```

Divisors: `variance` n - 1, `variance_population` n; `RunningWeighted::variance` is the weighted
sum divided by the sum of weights, as `weighted_variance`. `skewness` and `kurtosis` follow the
batch functions, including the corrected forms. A count under the minimum of a result gives the
same error as the batch function (`InvalidInput`, argument `data`, "has too few values"); zero
spread gives `NoValue`.

`size_of::<RunningMoments<f64>>()` is 64 bytes (a test checks `<= 64`).

## Measured accuracy (tests/streaming.rs, 60 data sets of 1 to 2000 values)

- Push one by one against the exact values: mean, variance within 1e-12 relative; skewness and
  kurtosis within 1e-12 (1e-9 on the sets with offset 1e9; floor 1 for ratios near zero).
- Merge in both orders at 3 split points: within 1e-13 relative (1e-9 for the ratios of the offset sets).
- Against the batch `skewness` and `kurtosis` of the crate: 1e-12, but only 1e-5 on the offset
  sets: the batch ratios have their own error of about 1e-6 there; the streaming result is the
  one that agrees with the exact values.
- `f32` on 6 sets of 1000 values: within 1e-4 relative.
- Weighted: 1e-12; covariance, correlation, slope: 1e-12; exponential: 1e-12 against the direct weighted sums.

## Notes

- Draft `docs/sverif/proposed/online_moments.yaml` (`Moments<T>`): it differs in meaning (`push`
  checks and returns a `Result`, `variance(bias)`, no higher moments), so `RunningMoments` was built
  as the work list says and the draft stays where it is. `RunningMoments` stands for it and does the same job
  and more; a later task may close the draft.
- `mean_u()` is not added: the crate has no uncertainty type of ricemath-core. `standard_error`
  is the Type A standard uncertainty of the mean.
- `_u`, `_propagate` and `_f32` forms: not added. The types are generic over `f32` and `f64`; a
  first-order uncertainty rule for the moments of a stream needs the covariance of the inputs,
  which the state does not keep.
- No spec yaml: `tools/check_specs.py` knows only modules with free `pub fn`. The derivation note
  `spec/derivations/streaming.md` holds the formulas and citations.
- No crate-root re-export: there is no plain function; the page check of the gate and the Go function
  list read only root re-exports and free `pub fn`, so no language page or Go change is needed.
- Left out: a `RunningMoments` for a `Bias` option of `variance`, higher moments than the fourth,
  streaming quantiles.

## Languages (C bindings task)

Now available: the C library (`rm_stats_running_moments_*`, `rm_stats_running_weighted_*`,
`rm_stats_running_covariance_*`, `rm_stats_exponential_moments_*`, each with an `_f32` twin; the
state is a 64-byte struct of `uint64_t words[8]` owned by the caller), Python (ctypes classes,
`python/pyrmathstats/_streaming.py`), C#, Java, Perl, MATLAB and Octave, R, Fortran
(`fortran/src/ricemath_stats_streaming.f90`) and COBOL (`cobol/copy/RMSTATS-STREAMING.cpy`).
Tests: `capi/tests/streaming.rs`, `python/tests/test_streaming.py`, `fortran/test/test_streaming.f90`,
`cobol/tests/streaming.cob` and the test of each other language folder. The Excel XLL is left out on
purpose: a worksheet cell holds no state.

## Languages (native ports task)

Now also available: Go (`go/streaming.go`, generic types with methods; test `go/streaming_test.go`), Ada (`Ricemath_Descriptive_Stats.Streaming`, `ada/src/ricemath_descriptive_stats-streaming.ads`; test `ada/tests/check_streaming.adb`) and JavaScript (`wasm/js/streaming.js`, classes in plain JavaScript; test `wasm/tests/streaming.mjs`). The Excel add-in (`excel/`) is left out on purpose: a worksheet cell holds no state, and its page says so.
