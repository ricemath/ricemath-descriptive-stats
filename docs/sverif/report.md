# SVERIF-2 report: ricemath-stats against docs/sverif/dod.md

Base commit a4524b2, 2026-12-07. This row changes no line under src/, capi/, wasm/, go/, python/, spec/,
tests/fixtures/, tests/common/, tools/oracle/, README.md, PLAN.md or Cargo.toml.

## Evidence sources

- Fresh points: `python3 -I tools/sverif/fresh_points.py` wrote tests/sverif/generated/fresh_points.tsv
  (90 rows: mean, variance with ddof 0 and 1, median, quantile types 1 to 9, mad, hodges_lehmann, pearson,
  spearman, kendall_tau_b; n = 3, 5, 8, 13, 21). Header: `mpmath 1.3.0 upstream none`. The script drops a
  row whose input list occurs in a line of tests/fixtures/ (values.tsv, values_f32.tsv, samples.tsv).
- Tests: tests/sverif.rs, 38 tests (FIX-4); `cargo test --offline --test sverif`: `38 passed; 0 failed;
  0 ignored` in 0.2 s. FIX-4 regenerated the fresh file for all 36 functions and the 3 constants (354
  rows; route O and C9 scale from tools/oracle/: gen_fixtures.run and the per-function generators).
- Ignored run: `cargo test --offline --test sverif -- --ignored`: `0 passed; 0 failed` (no finding of
  grade C, D or F, so no ignored test).
- Greps and listings named in the table (run on the base, 2026-12-07).

## Recheck 1 (STATS-SVERIF-4-RECHECK-1)

Base commit fd64cbe, 2026-12-07, after the merges of FIX-1, FIX-2, FIX-3 and FIX-4. This row changes no
line outside docs/sverif/ (and its worker notes).

- `cargo test --offline --test sverif`: `38 passed; 0 failed; 0 ignored` in 0.23 s; `-- --ignored`:
  `0 passed; 0 failed`. No test carries `#[ignore]`, so no test was turned on.
- Tools now present: mpmath 1.4.1, numpy 2.5.5 and scipy 1.18.1 in a separate Python environment (the
  system python3 has mpmath 1.3.0). Route X still has no call in tools/sverif/fresh_points.py and no
  column check in tests/sverif.rs; the route X parts of D2 stay SKIPPED and go to a follow-up row (F4).
- Each statement that was SKIPPED or no was checked again; the rows with `recheck 1` give the command
  and its output.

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
| D1.3 | yes | src/float.rs lines 12 to 14: private `Sealed` implemented for f32 and f64 only (read); no compile-fail doctest, as src/ is outside the scope of FIX-4 |
| D1.4 | yes | `every_function_runs_in_f32_and_f64` (tests/sverif.rs): all 36 functions called with f32 and f64 at every fresh row; f32 refuses only the exact sizes above the D3.11 limit |
| D1.5 | yes | each of the 36 `pub fn` lines of the spec `signatures` fields occurs in src/*.rs after whitespace is made uniform (a script, 36 of 36) |
| D1.6 | yes | recheck 1: src/lib.rs lines 66 to 77 re-export the 11 functions at the root (`pub use correlation::{kendall_tau_b_merge, pearson_test, spearman_test}` and others); F1 closed |
| D1.7 | yes | recheck 1: PLAN.md decision 10 (lines 74 to 80) says release 0.1 has 36 functions and names the 11 later rows; F1 closed |
| D1.8 | yes | `grep -rnE 'todo!\|unimplemented!\|panic!' src/ capi/src wasm/src`: empty |
| D1.9 | yes | `grep -L 'status: implemented' spec/*.yaml`: empty; 15 files |
| D1.10 | yes | recheck 1: a shell loop `grep -q "^$k:"` over the 13 field names for each of the 15 spec/*.yaml files prints 13 for each file (15 x 13) |
| D1.11 | yes | recheck 1: `cut -f1` of values.tsv and values_f32.tsv: each of the 25 functions of D1.1 has rows in both; tests/data/ has f64 and f32 files for correlation_tests, hl_shift, kendall_merge, odds_ratio, weighted_quantile and weighted_variance (the 11 functions of D1.6) |
| D1.12 | yes | src/types.rs unit test (line 150) round-trips 1..=9; doc example `from_number(10) == None` |
| D1.13 | yes | recheck 1: src/types.rs `pub enum` lines: TieMethod Average, Min, Max, Dense, Ordinal; ZeroMethod Wilcox, Pratt, Zsplit; Alternative TwoSided, Less, Greater; Bias Biased, Corrected; Method Exact, Asymptotic (doc: "the normal approximation") under `#[non_exhaustive]` (line 120) |
| D1.14 | yes | src/error.rs: `#[non_exhaustive]`, InvalidInput { name, reason }, NoValue { reason }, Display; test `display_names_the_argument` |
| D1.15 | yes | src/lib.rs line 37 `no_std` without `std`, line 38 `forbid(unsafe_code)`; Cargo.toml `publish = false`, only `libm` |
| D1.16 | yes | recheck 1: `grep -rnE '\bVec\b\|\bBox\b\|\bString\b\|extern crate alloc' src/`: empty; `cargo build --offline --no-default-features`: Finished |
| D2.1 | yes | `fresh_points_f64_route_o`: mean, 5 fresh rows within 16 eps scale (weighted_mean SKIPPED, F4) |
| D2.2 | yes | variance (both Bias) 10 fresh rows within 16 eps scale; skewness, kurtosis, weighted_variance and route X SKIPPED (F4) |
| D2.3 | yes | median 5 fresh rows route O; sort_values, rank and route X SKIPPED (F4) |
| D2.4 | yes | quantile types 1 to 9, 45 fresh rows route O within 16 eps scale; route X SKIPPED (F4) |
| D2.5 | yes | `iqr_is_the_quartile_difference`: 4 fresh samples x 9 types within 32 eps scale; 36 iqr fresh rows route O |
| D2.6 | yes | `fresh_points_f64_route_o`: trimmed_mean and winsorized_mean fresh rows route O (cut count `floor(n p)` of formulas.py); route X SKIPPED (no scipy run) |
| D2.7 | yes | hodges_lehmann 5 fresh rows route O |
| D2.8 | yes | hodges_lehmann_shift fresh rows route O (median of x - y, gen_hl_shift.py); `hodges_lehmann_symmetry`: shift of x + 1.5 against x is 1.5 |
| D2.9 | yes | mad 5 fresh rows route O; mad_normal and the 60-digit constant SKIPPED (F4) |
| D2.10 | yes | sn, qn fresh rows (n = 3, 5, 8, 13) route O times SN_NORMAL, QN_NORMAL within 16 eps scale |
| D2.11 | yes | rows MAD_NORMAL, SN_NORMAL, QN_NORMAL of fresh_points.tsv (fresh mpmath, `make_consts`) equal the crate constants within 1 eps |
| D2.12, D2.13, D2.14, D2.15, D2.16, D2.17 | yes | mann_whitney (exact and normal), wilcoxon (three zero rules, exact and normal), fisher_exact, fisher_conditional_odds_ratio, fisher_odds_ratio_interval fresh rows agree with route O within 64 eps scale; scipy part SKIPPED (no route X run) |
| D2.18 | yes | pearson (64 eps), spearman, kendall_tau_b (16 eps), 5 fresh pairs each, route O; route X SKIPPED |
| D2.19 | yes | `kendall_merge_equals_plain_on_fresh_pairs`: 15 fresh pairs equal within 16 eps |
| D2.20, D2.21, D2.22 | yes | pearson_test, spearman_test, weighted_quantile(_sorted), weighted_median (integer weights 1 to 5), weighted_variance(_frequency, _reliability) fresh rows route O; numpy/scipy part SKIPPED |
| D2.23 | yes | `fresh_points_f32_against_f64`: all 90 rows, f32 within 16 f32 eps scale of f64 on the rounded inputs |
| D3.1, D3.2 | yes | `range_ends`: empty and too-short data, scratch one too short gives `InvalidInput "scratch"` for 7 scratch functions; `non_finite_inputs_name_the_slice`: NaN, +inf, -inf in each slice of the 36 functions name the slice |
| D3.3 | yes | `signed_zeros_are_ties`: rank of -0 equals rank of +0 |
| D3.4, D3.5, D3.6, D3.7, D3.8 | yes | `large_values`, `f32_overflow_is_no_value`, `probability_ends`, `type_1_at_jump_points`, `sorted_input_rules`; the 2^24 length part of D3.5 not run |
| D3.9 | yes | `constant_input_gives_no_value`: skewness, kurtosis, pearson, spearman, kendall_tau_b give NoValue |
| D3.10, D3.11, D3.12, D3.13, D3.14, D3.15, D3.16, D3.17, D3.18 | yes | `one_value`, `mann_whitney_exact_limits` (f64 27/28, f32 12/13), `wilcoxon_exact_limits` (f64 52/53, f32 23/24), `wilcoxon_zero_rules`, `mann_whitney_all_tied`, `fisher_edges`, fresh rows on both sides of each regime (D3.16), `rank_short_slices`, InvalidInput and NoValue reached (D3.18) |
| D3.19 | yes | `display_names_the_argument`: Display of mean([NaN]) contains `data` |
| D4.1, D4.2, D4.3, D4.4, D4.5, D4.6, D4.7, D4.8, D4.9, D4.10 | yes | `permutation_invariance`, `shift_and_scale`, `quantile_monotone_and_bounded` (all nine types, ends at min and max), `rank_conservation`, `mann_whitney_swaps`, `wilcoxon_negation`, `fisher_symmetries` |
| D4.11 | yes | `fresh_properties`: pearson(x, x) = 1, pearson(x, -x) = -1 at fresh samples; symmetry and affine maps SKIPPED |
| D4.12, D4.13 | yes | `rank_correlations` (cube and exp transforms), `moment_identities` |
| D4.14 | yes | `fresh_properties`: biased times n/(n - 1) equals corrected; weighted part SKIPPED |
| D4.15, D4.16, D4.17, D4.18, D4.19 | yes | `weight_properties`, `limits`, `mad_identities`, `sort_idempotent`, `hodges_lehmann_symmetry` |
| D4.20 | yes | `fresh_points_f32_against_f64` (as D2.23) |
| D5.1 | yes | `grep -o 'rm_stats_[a-z0-9_]*(' capi/include/ricemath_stats.h`: a pair (f64, `_f32`) for each of the 36 functions, plus version, error_kind, error_kind_name |
| D5.2, D5.3 | yes | recheck 1: capi/tests/smoke.c (gate step "C library: C99 smoke test", also under ASan) checks the codes with the kind in the low byte (257 invalid input, 513 no value, 771 null pointer), `rm_stats_error_kind` and `rm_stats_error_kind_name` (lines 244 to 247), the detail field and reason, NULL out pointers of mean, pearson_test, fisher_exact, and zero-length calls of mean, median, wilcoxon |
| D5.4 | yes | capi/tests/replay.rs and mutants_1_text.rs name all 72 `rm_stats_*` math symbols; the capi tests run in the gate |
| D5.5 | yes | wasm/src/lib.rs `call` dispatches function numbers 0 to 35 (36 functions), generic over f32 and f64 |
| D5.6, D5.7 | yes | recheck 1: the gate runs `node wasm/tests/replay.mjs` (tools/gate.sh line 266): each fixture row is replayed and a thrown `StatsError` must give the status (kind) and field (name) of the native build, with equal bits; the reason text is not compared |
| D5.8 | yes | `grep -ho '^func [A-Z][A-Za-z]*' go/*.go`: all 36 names present |
| D5.9 | yes | recheck 1: go/example_test.go line 78 `errors.Is(err, stats.ErrInvalidInput)`, line 80 `errors.As`; go/replay_test.go line 191 `errors.As` with the name; the gate runs `go vet ./...` and `go test -race ./...` |
| D5.10 | yes | `grep -rn 'import "C"' go/`: empty; go/replay_test.go present |
| D5.11 | yes | python/ricemath_stats/_functions.py builds `__all__ = list(FUNCTIONS)` from the `rm_stats_*` names |
| D5.12, D5.13 | yes | python/tests/test_fixture_replay.py (FIX-3): `test_error_classes_of_errors_module` (NaN input gives `InvalidInputError`, constant input gives `NoValueError`, f64 and `_f32`); `test_stub_names_equal_all` (`__init__.pyi` names equal `__all__`) |
| D5.14 | yes | python/tests/test_fixture_replay.py (FIX-3): `test_values_rows_within_bound` replays every row of values.tsv and values_f32.tsv within its route O and route X bound and prints the row count; tests/python_replay.rs runs it in `cargo test` when python3 with pytest is present (F3 fixed) |
| D5.15 | SKIPPED | recheck 1: still no harness that passes one fresh point list to C, wasm, Go and Python; not in the file set of this row (F4) |
| D5.16 | yes | no pyo3 folder on the base: absent, not checked |
| D6.1 | yes | Cargo.toml line 35 `missing_docs = "deny"`; the gate builds |
| D6.2 | yes | recheck 1: `grep -c '^/// Number type:' src/*.rs` gives 36 lines, equal to the `pub fn` count per file (correlation 6, fisher 3, location 4, mann_whitney 1, moments 8, order 3, quantile 6, scale 4, wilcoxon 1); F2 closed |
| D6.3 | yes | recheck 1: src/scale.rs lines 87, 114, 157: "computes in `f64` and rounds once to `T` (decision D45)" for mad_normal, sn, qn; line 54 and the other files: "computes in the caller's type `T`"; F2 closed |
| D6.4 | no | recheck 1: `cargo test --offline --doc`: `31 passed`, fewer than 36; no doc example before `pub fn` of kendall_tau_b_merge, fisher_conditional_odds_ratio, fisher_odds_ratio_interval, hodges_lehmann_shift, weighted_quantile, weighted_quantile_sorted, weighted_median (F7) |
| D6.5 | yes | `grep -n 'read:' spec/*.yaml \| grep -v 'read: none'`: empty |
| D6.6 | yes | recheck 1: PLAN.md decision 10 names the 36 functions of release 0.1; F1 closed |
| D6.7 | yes | `grep -rlE '/home/\|/data/' src docs spec README.md`: hits are only relative `../data/` fixture paths and the text of dod.md |
| D7.1, D7.2 | yes | recheck 1: `grep -rnE 'ricemath\|subprocess\|cargo' tools/oracle/*.py`: only the docstrings of formulas.py and gen_fixtures.py (no import, no call); `python3 -I tools/check_fixtures.py`: `6 files match tests/fixtures/MANIFEST`, exit 0 |
| D7.3 | yes | tests/common/mod.rs `check_value`: bound = `r.k * eps * r.scale` from the row |
| D7.4 | yes | `grep -rn '#\[ignore' tests src capi wasm \| grep -vc '= "'`: 0 |
| D7.5 | yes | tests/common/mod.rs `check_value` reads `r.k` and `r.scale` |
| D7.6 | yes | `cut -f1 tests/fixtures/values.tsv`: the 25 functions of D1.1 have rows; variant combinations not counted one by one |
| D7.7 | no | `cut -f8 tests/fixtures/values.tsv \| sort \| uniq -c`: data, method, p, x, y, weights, proportion, table and NoValue have rows; scratch, order and out have none (F5) |
| D7.8 | no | docs/mutants/ holds partial records (1-correlation, 2-fisher-moments, capi-1-text); no record of a run over the 25 root functions (F6) |
| D7.9 | yes | gate run of this row: last line `GATE GREEN` |

## Findings

- F1 (D1.6, D1.7, D6.6), grade B: closed by FIX-1. Evidence: src/lib.rs lines 66 to 77 re-export all 36
  functions at the root; PLAN.md decision 10 (lines 74 to 80) names the 11 later functions as part of
  release 0.1.
- F2 (D6.2, D6.3), grade B: closed by FIX-2. Evidence: 36 `/// Number type:` lines, one per `pub fn`;
  src/scale.rs lines 87, 114 and 157 say mad_normal, sn and qn compute in `f64` and round once.
- F3 (D5.14), grade B: closed by FIX-3. Evidence: python/tests/test_fixture_replay.py replays
  values.tsv and values_f32.tsv within the row bounds; the gate runs it under pytest.
- F4 (the remaining SKIPPED rows), grade B: open. FIX-4 and this recheck turned every SKIPPED row into
  yes or no except D5.15 (no cross-binding fresh point harness) and the route X parts of D2.1 to D2.22
  (no numpy/scipy call in tools/sverif/fresh_points.py). mpmath, numpy and scipy are now present.
- F5 (D7.7), grade B: open. Recheck: `grep -c 'InvalidInput:scratch\|InvalidInput:order\|InvalidInput:out'
  tests/fixtures/values.tsv` prints 0.
- F6 (D7.8), grade B: open. Recheck: `ls docs/mutants` shows 1-correlation.md, 2-fisher-moments.md,
  capi-1-text.md and commit-msg.txt only; no record of a run over the 25 root functions.
- F7 (D6.4), grade B: new, open. Proof: `cargo test --offline --doc` gives `31 passed`; the docs of
  kendall_tau_b_merge, fisher_conditional_odds_ratio, fisher_odds_ratio_interval, hodges_lehmann_shift,
  weighted_quantile, weighted_quantile_sorted and weighted_median have no example. A document finding;
  the code is not changed in this row.

No finding has grade C, D or F: every fresh point agrees with route O in f64, f32 agrees with f64, and no
test is ignored.

## Grade

The crate grade is the lowest grade of the open findings (F4, F5, F6, F7): B.

SVERIF: B 2026-12-07 fd64cbe
