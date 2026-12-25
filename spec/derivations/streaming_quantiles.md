# Spec of `RunningHistogram`, `QuantileSketch` and the skip forms (module `streaming`)

Status: implemented in `src/streaming.rs`; tested in `tests/streaming_quantiles.rs`. Like
`streaming.md`, this is a note and not a `tools/check_specs.py` spec: the module has types with
methods and no free `pub fn`. The derivation of the sketch is in `docs/expansion/quantile-sketch-rs.md`.

## Signatures

```rust
RunningHistogram<'a, T>: new(edges: &'a [T], counts: &'a mut [u64]) -> Result<Self, Error>;
  push(x: T); push_slice(&[T]); push_slice_skipping(&[T]) -> Result<usize, Error>;
  merge(&RunningHistogram<T>) (equal edges only); count(), below(), above() -> u64; counts() -> &[u64];
  density(out: &mut [T]); quantile_bins(q: T) -> Result<(T, T), Error>; reset()
QuantileSketch<'a, T>: new(relative_error: T, min_abs: T, pos: &'a mut [u64], neg: &'a mut [u64]);
  push; push_slice; push_slice_skipping -> Result<usize, Error>; merge; count(); relative_error() -> T;
  covered_range() -> Result<(T, T), Error>; outside_count() -> u64;
  quantile(q: T) -> Result<SketchQuantile<T>, Error> (value, bound_holds); reset()
push_slice_skipping on RunningMoments, RunningWeighted (xs, ws), RunningCovariance (xs, ys) and ExponentialMoments
```

## Rules

- Histogram bin `i` is `[e_i, e_(i+1))`, the last bin is closed; values outside are in `below` and `above`.
- Density is `c_i / (n w_i)` with `n` the total including `below` and `above`.
- `quantile_bins(q)` returns the bin where the cumulative count (starting with `below`) first reaches
  `q n` and is above 0; an error when that is `below` or `above`.
- Sketch: see the expansion note. A quantile is the value at rank `ceil(q n)` (at least 1), the type 1
  quantile of Hyndman and Fan 1996 (the paper was not read; the rule is the definition).
- `push_slice_skipping` adds values for which every input is finite and returns the number of skipped
  values (pairs for the two-input types).

## Citations

```yaml
citations:
  - source: "Masson, C., Rim, J. E. and Lee, H. K. (2019). DDSketch. Proceedings of the VLDB Endowment 12(12), 2195-2205. doi:10.14778/3352063.3352135"
    locator: "missing"
    read: none
    used_for: "named as a method of the same family (bins of constant relative width); the code follows the derivation in docs/expansion/quantile-sketch-rs.md, not the paper"
  - source: "Welford, B. P. (1962). Note on a Method for Calculating Corrected Sums of Squares and Products. Technometrics 4(3), 419-420. doi:10.1080/00401706.1962.10490022"
    locator: "missing"
    read: none
    used_for: "running mean and sums of squares of RunningMoments (derived in streaming.md)"
  - source: "Chan, T. F., Golub, G. H. and LeVeque, R. J. (1983). Algorithms for Computing the Sample Variance: Analysis and Recommendations. The American Statistician 37(3), 242-247. doi:10.1080/00031305.1983.10483115"
    locator: "missing"
    read: none
    used_for: "merge of two parts of RunningMoments (derived in streaming.md)"
```

The publication data were checked in the Crossref register on 2026-12-25 (task text); no text of
these works was read for this row.

## Validation

- Exact quantiles of sorted data for uniform, normal, long-tail, constant and two-group data
  (`sketch_quantiles_within_stated_error`).
- One pass against merged parts and against reversed order (`sketch_merge_equals_one_pass_and_order_is_free`).
- Range beyond the memory is marked (`sketch_marks_range_beyond_memory`).
- Two NaN values are skipped and counted (`skip_forms_count_the_skipped`).
- Histogram counts, merge, density and quantile bins (`histogram_counts_merge_density_and_quantile_bins`,
  `histogram_edges_outliers_and_errors`).
