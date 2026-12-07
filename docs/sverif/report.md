# SVERIF-2 report: ricemath-stats against docs/sverif/dod.md

Base commit a4524b2, 2026-12-07. This row changes no line under src/, capi/, wasm/, go/, python/, spec/,
tests/fixtures/, tests/common/, tools/oracle/, README.md, PLAN.md or Cargo.toml.

## Evidence sources

- Fresh points: `python3 -I tools/sverif/fresh_points.py` wrote tests/sverif/generated/fresh_points.tsv
  (90 rows: mean, variance with ddof 0 and 1, median, quantile types 1 to 9, mad, hodges_lehmann, pearson,
  spearman, kendall_tau_b; n = 3, 5, 8, 13, 21). Header: `mpmath 1.3.0 upstream none`. The script drops a
  row whose input list occurs in a line of tests/fixtures/ (values.tsv, values_f32.tsv, samples.tsv).
- Tests: tests/sverif.rs, 7 tests; `cargo test --offline --test sverif`: `7 passed; 0 failed; 0 ignored`.
- Ignored run: `cargo test --offline --test sverif -- --ignored`: `0 passed; 0 failed` (no finding of
  grade C, D or F, so no ignored test).
- Greps and listings named in the table (run on the base, 2026-12-07).

## Tools that were missing

- Upstream sources (scipy, numpy) and route X: no local copy and no download in this run. SKIPPED.
- The local mpmath is 1.3.0; PROVENANCE.md names 1.4.1. Route O uses exact fractions (formulas.py), so
  the version does not change the values; the header states 1.3.0.
- `cargo public-api`: not installed; the `pub use` lines of src/lib.rs were read instead.
- `cargo llvm-cov`: not installed. SKIPPED (coverage is not correctness evidence).
- No Python test runner was used (no pytest rule in this repository).

## Statement table

| id | result | evidence |
|---|---|---|
| D1.1 | yes | src/lib.rs lines 66 to 74 `pub use`: the 25 names, counted |
| D1.2 | yes | src/lib.rs lines 59 to 62 re-export Error, Float, the 7 types and the 3 constants |
| D1.3 | SKIPPED | no compile-fail doctest written in this row (F4) |
| D1.4 | SKIPPED | f32 and f64 calls only for the 9 fresh-point functions (tests/sverif.rs) (F4) |
| D1.5 | SKIPPED | signatures listed (`grep -n 'pub fn' src/*.rs`), not compared field by field with spec (F4) |
| D1.6 | no | the 11 functions exist as `pub fn` in their modules, but src/lib.rs has no root `pub use` for them (F1) |
| D1.7 | no | PLAN.md decision 10 lists correlation p-values, weighted quantiles and medians and the O(n log n) Kendall as "Not in 0.1"; the specs and code have them (F1) |
| D1.8 | yes | `grep -rnE 'todo!\|unimplemented!\|panic!' src/ capi/src wasm/src`: empty |
| D1.9 | yes | `grep -L 'status: implemented' spec/*.yaml`: empty; 15 files |
| D1.10 | SKIPPED | tools/check_specs.py runs in the gate; the 15 x 13 field count was not done here (F4) |
| D1.11 | SKIPPED | fixture coverage per function not counted (F4) |
| D1.12 | yes | src/types.rs unit test (line 150) round-trips 1..=9; doc example `from_number(10) == None` |
| D1.13 | SKIPPED | enum variants not read one by one (F4) |
| D1.14 | yes | src/error.rs: `#[non_exhaustive]`, InvalidInput { name, reason }, NoValue { reason }, Display; test `display_names_the_argument` |
| D1.15 | yes | src/lib.rs line 37 `no_std` without `std`, line 38 `forbid(unsafe_code)`; Cargo.toml `publish = false`, only `libm` |
| D1.16 | SKIPPED | `cargo build --no-default-features` not run separately (F4) |
| D2.1 | yes | `fresh_points_f64_route_o`: mean, 5 fresh rows within 16 eps scale (weighted_mean SKIPPED, F4) |
| D2.2 | yes | variance (both Bias) 10 fresh rows within 16 eps scale; skewness, kurtosis, weighted_variance and route X SKIPPED (F4) |
| D2.3 | yes | median 5 fresh rows route O; sort_values, rank and route X SKIPPED (F4) |
| D2.4 | yes | quantile types 1 to 9, 45 fresh rows route O within 16 eps scale; route X SKIPPED (F4) |
| D2.5 | SKIPPED | iqr property not tested here (F4) |
| D2.6 | SKIPPED | trimmed and winsorized mean not in the fresh set (F4) |
| D2.7 | yes | hodges_lehmann 5 fresh rows route O |
| D2.8 | SKIPPED | hodges_lehmann_shift not in the fresh set (F4) |
| D2.9 | yes | mad 5 fresh rows route O; mad_normal and the 60-digit constant SKIPPED (F4) |
| D2.10 | SKIPPED | sn, qn not in the fresh set (F4) |
| D2.11 | SKIPPED | `tools/check_fixtures.py` runs in the gate; no fresh mpmath constant test (F4) |
| D2.12, D2.13, D2.14, D2.15, D2.16, D2.17 | SKIPPED | tests (Mann-Whitney, Wilcoxon, Fisher, odds ratio) not in the fresh set; no scipy (F4) |
| D2.18 | yes | pearson (64 eps), spearman, kendall_tau_b (16 eps), 5 fresh pairs each, route O; route X SKIPPED |
| D2.19 | yes | `kendall_merge_equals_plain_on_fresh_pairs`: 15 fresh pairs equal within 16 eps |
| D2.20, D2.21, D2.22 | SKIPPED | no fresh points and no scipy/numpy (F4) |
| D2.23 | yes | `fresh_points_f32_against_f64`: all 90 rows, f32 within 16 f32 eps scale of f64 on the rounded inputs |
| D3.1, D3.2 | SKIPPED | range_note ends and the NaN/inf matrix not tested in this row (F4) |
| D3.3 | yes | `signed_zeros_are_ties`: rank of -0 equals rank of +0 |
| D3.4, D3.5, D3.6, D3.7, D3.8 | SKIPPED | not tested in this row (F4) |
| D3.9 | yes | `constant_input_gives_no_value`: skewness, kurtosis, pearson, spearman, kendall_tau_b give NoValue |
| D3.10, D3.11, D3.12, D3.13, D3.14, D3.15, D3.16, D3.17, D3.18 | SKIPPED | not tested in this row (F4) |
| D3.19 | yes | `display_names_the_argument`: Display of mean([NaN]) contains `data` |
| D4.1, D4.2, D4.3, D4.4, D4.5, D4.6, D4.7, D4.8, D4.9, D4.10 | SKIPPED | properties not tested in this row (F4) |
| D4.11 | yes | `fresh_properties`: pearson(x, x) = 1, pearson(x, -x) = -1 at fresh samples; symmetry and affine maps SKIPPED |
| D4.12, D4.13 | SKIPPED | not tested in this row (F4) |
| D4.14 | yes | `fresh_properties`: biased times n/(n - 1) equals corrected; weighted part SKIPPED |
| D4.15, D4.16, D4.17, D4.18, D4.19 | SKIPPED | not tested in this row (F4) |
| D4.20 | yes | `fresh_points_f32_against_f64` (as D2.23) |
| D5.1 | yes | `grep -o 'rm_stats_[a-z0-9_]*(' capi/include/ricemath_stats.h`: a pair (f64, `_f32`) for each of the 36 functions, plus version, error_kind, error_kind_name |
| D5.2, D5.3 | SKIPPED | C error codes and NULL calls not run here (F4) |
| D5.4 | yes | capi/tests/replay.rs and mutants_1_text.rs name all 72 `rm_stats_*` math symbols; the capi tests run in the gate |
| D5.5 | yes | wasm/src/lib.rs `call` dispatches function numbers 0 to 35 (36 functions), generic over f32 and f64 |
| D5.6, D5.7 | SKIPPED | Node scripts (wasm/tests/replay.mjs) not run separately (F4) |
| D5.8 | yes | `grep -ho '^func [A-Z][A-Za-z]*' go/*.go`: all 36 names present |
| D5.9 | SKIPPED | go/errors.go not exercised here; go has `TestErrors` (F4) |
| D5.10 | yes | `grep -rn 'import "C"' go/`: empty; go/replay_test.go present |
| D5.11 | yes | python/ricemath_stats/_functions.py builds `__all__ = list(FUNCTIONS)` from the `rm_stats_*` names |
| D5.12, D5.13 | SKIPPED | `_errors.py` and `__init__.pyi` not compared name by name (F4) |
| D5.14 | no | python/tests holds test_example.py only (2 tests): no fixture replay (F3) |
| D5.15 | SKIPPED | no cross-binding fresh point run (F4) |
| D5.16 | yes | no pyo3 folder on the base: absent, not checked |
| D6.1 | yes | Cargo.toml line 35 `missing_docs = "deny"`; the gate builds |
| D6.2 | no | the f32 rule line is missing from the function docs (F2) |
| D6.3 | no | `grep -rniE 'round(s\|ed)? once\|number type\|in f64' src/scale.rs src/quantile.rs src/moments.rs`: empty (F2) |
| D6.4 | SKIPPED | doctest count not taken (F4) |
| D6.5 | yes | `grep -n 'read:' spec/*.yaml \| grep -v 'read: none'`: empty |
| D6.6 | no | PLAN.md decision 10 contradicts the 36 implemented functions (F1) |
| D6.7 | yes | `grep -rlE '/home/\|/data/' src docs spec README.md`: hits are only relative `../data/` fixture paths and the text of dod.md |
| D7.1, D7.2 | SKIPPED | tools/check_fixtures.py runs in the gate; generator imports not read (F4) |
| D7.3 | yes | tests/common/mod.rs `check_value`: bound = `r.k * eps * r.scale` from the row |
| D7.4 | yes | `grep -rn '#\[ignore' tests src capi wasm \| grep -vc '= "'`: 0 |
| D7.5 | yes | tests/common/mod.rs `check_value` reads `r.k` and `r.scale` |
| D7.6, D7.7, D7.8 | SKIPPED | fixture combinations and the mutants record not counted (F4) |
| D7.9 | yes | gate run of this row: last line `GATE GREEN` |

## Findings

- F1 (D1.6, D1.7, D6.6), grade B. Proof: PLAN.md lines 74 to 77, decision 10, "Not in 0.1 (0.2 or later):
  p-values of the correlation coefficients ..., an `O(n log n)` Kendall tau, ... weighted quantiles and
  medians"; but `grep -n 'pub fn' src/*.rs` shows pearson_test, spearman_test, kendall_tau_b_merge,
  weighted_quantile, weighted_quantile_sorted, weighted_median as public, and every binding exports them.
  src/lib.rs has no root `pub use` for the 11 functions of D1.6. A document and API-surface finding.
- F2 (D6.2, D6.3), grade B. Proof: the command of D6.3 prints nothing; the docs of mad_normal, sn, qn do
  not say "computed in f64 and rounded once", and the general functions do not say "caller's type"
  (owner decision D45).
- F3 (D5.14), grade B. Proof: `grep -c 'def test' python/tests/test_example.py` prints 2; no Python test
  replays tests/fixtures/values.tsv or values_f32.tsv.
- F4 (all SKIPPED rows of the table), grade B. Reasons: no upstream source and no route X in this run,
  `cargo public-api` and `cargo llvm-cov` not installed, and the 40-minute limit of this row: the
  statements marked SKIPPED have no test in tests/sverif.rs yet.

No finding has grade C, D or F: every fresh point of the 9 checked functions agrees with route O in f64,
and f32 agrees with f64 on all 90 rows.

## Grade

The crate grade is the lowest finding grade: B.

SVERIF: B 2026-12-07 a4524b2
