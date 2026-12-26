# Expansion note: one-way ANOVA and the Kruskal-Wallis test (Rust, module `anova`)

Sources: NIST/SEMATECH e-Handbook of Statistical Methods, section 7.4.3.3 (the ANOVA table) and
section 7.4.1; both `read: via` the work packet of this row (read on 2026-12-24). The tie form of H
is derived for the task text (see below). `eta_squared` and `omega_squared` are two definitions in
common use and were not read from a source. See `spec/anova.yaml`.

## New signatures (later tasks for other languages read these)

All are generic over `T: Float` (`f32`, `f64`). The p-values are computed in `f64` and converted.

```text
pub fn anova_one_way<T: Float>(groups: &[&[T]]) -> Result<AnovaResult<T>, Error>
pub fn anova_one_way_from_summary<T: Float>(n: &[usize], mean: &[T], sd: &[T]) -> Result<AnovaResult<T>, Error>
pub fn kruskal_wallis<T: Float>(groups: &[&[T]], scratch: &mut [T], order: &mut [usize]) -> Result<KruskalWallisResult<T>, Error>
pub struct AnovaResult<T> { ss_between, ss_within, ss_total, df_between, df_within,
    ms_between, ms_within, f, p_value, eta_squared, omega_squared }
pub struct KruskalWallisResult<T> { h, df, p_value, tie_correction }
```

`kruskal_wallis` needs `scratch` of `2 N` values and `order` of `N` indexes (the caller gives the work
memory; the crate does not allocate). All are re-exported at the crate root. The private functions
`f_sf`, `chi_square_sf`, `h_statistic` and `no_tie_denominator` are in `src/anova.rs`; the beta tail is the
existing `beta_lower` of `src/correlation.rs`, now `pub(crate)` (its code is unchanged).

## Decisions

- The draft list in `docs/sverif/expansion.md` names `kruskal_wallis` (candidate 14); no draft file exists
  for it in `docs/sverif/proposed/`, so the name of this row is the same function and no draft was moved.
- A sum of squares is mean-centred in two passes after a shift by the first value, so a common offset of 1e9
  keeps its digits. `ss_total` is `ss_between + ss_within`.
- H uses `(N - 1) sum n_i (Rbar_i - Rbar)^2 / sum (r - Rbar)^2`. The generator confirms in exact fractions that
  without ties it equals the NIST form `12 / (N (N + 1)) sum R_i^2 / n_i - 3 (N + 1)` and that with ties it equals
  that form divided by `1 - sum (t^3 - t) / (N^3 - N)` (the `tie_correction`).
- Zero within variance with different means gives `f = infinity` and `p_value = 0`. All values equal is `NoValue`.
- No `_u` form: the inputs are samples, not measurements with uncertainties. `_f32` is the same function with `T = f32`.

## Measured accuracy

`tests/anova.rs` replays `tests/fixtures/anova.tsv` (made by `tools/oracle/gen_anova.py`: exact fractions, mpmath
tails, 40 cases of 2 to 8 groups of 1 to 60 values, a third of them with an offset of 1e9, many ties). The
tolerance is 1e-11 relative for the sums, F and H and 1e-9 relative for the p-values; all rows pass. The
handbook example (a) of the task text gives SSB 27.897333333333, SSW 17.452, F 9.591107036442809, p 0.00325 (to 5e-6).
Check (b), H = 13.678421052631577 from the handbook rank sums, passes in a unit test of the private function.

## Left out

- Check (c), the NIST Statistical Reference Datasets for ANOVA: open. `docs/sources/` holds none of the files and
  the run is offline, so no digits reached are stated.
- Go, C, Python and other bindings: the next tasks. The three names are on the `Not in this language:` lines of the
  language pages. The Go test `TestEveryRustFunctionHasAGoFunction` does not list the module `anova`, so
  `go/wilcoxon_test.go` needed no change.
- The chi-square approximation of the Kruskal-Wallis p-value is poor for groups of fewer than 5 values; no exact
  null distribution was written.

## Languages that have these functions now

Go, JavaScript and TypeScript, the Excel add-in (Office add-in only), C (`rm_stats_*`), Python, C#, Java and R have all of them. Ada has `anova_one_way` and `anova_one_way_from_summary` but not `kruskal_wallis` yet. The pages of Perl, MATLAB and Octave, Fortran and COBOL still list the names under `Not in this language:`; a later task adds them.
