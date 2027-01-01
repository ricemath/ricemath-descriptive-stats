# SVERIF-2 report: ricemath-descriptive-stats against docs/sverif/dod.md

Base commit a4524b2, 2026-12-07. This row changes no line under src/, capi/, wasm/, go/, python/, spec/,
tests/fixtures/, tests/common/, tools/oracle/, README.md, PLAN.md or Cargo.toml.

## Repair evidence (STATS-SVERIF-FIX-OPEN-FINDINGS)

The sections below retain the earlier checks as history. Current dispositions are
in the final recheck below; the repair itself did not assign a grade.

- `tools/sverif/fresh_points.py` now writes 853 rows. All 354 original numeric rows
  are retained byte for byte. Six additional sample pairs and four tables use a
  separate deterministic stream and the same oracle definitions and bounds.
- Before regeneration, `fresh_binding_inputs_cover_ten_per_function` failed with
  33 short functions. After regeneration it passes without ignore. The complete
  `cargo test --offline --locked -j 2 --test sverif` run passes all 43 tests with
  zero ignored, including route O, route X and rounded-input f32 comparisons.
- C fresh replay: 850 of 853 rows (the three constants have no callable C entry).
  WebAssembly: 850 fresh rows and 7726 total fixture rows with equal native bits.
  Python: 853 fresh rows with identical Rust bits, plus 3077 f64 and 3066 f32
  fixture rows within their existing bounds. Go: 853 fresh rows within one ulp.
- Focused Rust checks for follow-up accounting, root exports, buffers and the
  existing mutation regression pass. All 124 current doctests pass. No new
  mutation run or external-page fetch was performed.
- The optional `cargo public-api` command remains unavailable. The absent route X
  comparisons for D2.20 to D2.22 remain explicitly limited in followups.md.
- The full gate is reserved for the factory by this task's execution rules;
  focused results here do not claim a full gate run on this head.

## Evidence sources (historical)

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
  system python3 has mpmath 1.3.0).
- FIX-R2-4: tools/sverif/fresh_points.py writes the route X value of `gen_fixtures.run` (the numpy and
  scipy calls of PROVENANCE.md) in the upstream column; the header names the mpmath, numpy and scipy
  versions of the run (this run: the system python3, mpmath 1.3.0, numpy 2.3.5, scipy 1.16.3).
  `cargo test --offline --test sverif`: `40 passed; 0 failed; 0 ignored`; `fresh_points_f64_route_x`
  checks 276 upstream rows of 23 functions, all within the route X bound.
- Each statement that was SKIPPED or no was checked again; the rows with `recheck 1` give the command
  and its output.

## Recheck 2 (STATS-SVERIF-4-RECHECK-2)

Base commit 675a1bb, 2026-12-07, after the merges of FIX-R2-1, FIX-R2-2, FIX-R2-3 and FIX-R2-4. This
row changes no line outside tests/sverif.rs and docs/sverif/ (and its worker notes).

- No test carried `#[ignore]` before this row, so no test was turned on. Two tests were added for the
  SKIPPED parts of D4.11 and D4.14 (properties of route P; no oracle digit is needed).
- `cargo test --offline --test sverif`: `42 passed; 0 failed; 0 ignored` in 0.04 s.
- `cargo test --offline --doc`: `38 passed; 0 failed`.
- `grep -oE 'InvalidInput:(scratch|order|out)' tests/fixtures/buffers.tsv | sort | uniq -c`: 20 scratch,
  2 order, 2 out.
- docs/mutants/3-root-functions.md: `Status: PARTIAL run`, 233 of 1469 mutants tested.

## Recheck 3 (STATS-SVERIF-4-RECHECK-3)

Base commit db53663a75fb60bcfaaa9bf0915d29c4fa2c29cc, 2026-12-22. This row changes only
verification documents, tests/sverif.rs, the fresh-point generated file and its worker notes.

- `nice -n 10 cargo test --offline --locked -j 2 --test sverif --test mutants_3_root_functions`:
  SVERIF `42 passed; 0 failed; 0 ignored` in 0.12 s; mutation regression `1 passed; 0 failed;
  0 ignored` in 0.00 s. No test carried `#[ignore]`, so none needed to be turned on.
- Final focused run: `cargo test --offline --locked -j 2 --test sverif`: `42 passed;
  0 failed; 1 ignored` in 0.11 s. The ignore is the sample-coverage finding F8 below.
- `cargo test --offline --locked -j 2 -p ricemath-descriptive-stats-capi --test replay
  fresh_points_replay -- --exact --nocapture`: `replayed 351 of 354 rows`, `1 passed` in
  0.04 s. The three constants have no C entry point; all 36 callable functions are covered.
- In go/, `RICEMATH_REPO_TESTS=1 go test -p 2 -parallel 2 -count=1
  -run '^TestFreshPointsRustReplay$' -v ./...`: `354 f64 rows within 1 ulp of Rust`,
  `PASS` in 1.49 s. Constants are checked through their unit-scale multipliers.
- Gate environment: the launcher's Git wrapper truncated the binary archive pipe in the
  standalone Go step on two runs (`tar: This does not look like a tar archive`). A read-only
  `git archive` from the system Git executable validates. The final gate run selects that
  executable only for `git archive`; tools/gate.sh and all project code are unchanged.
  npm's default cache was read-only, so `npm_config_cache` also points into the run-local
  target/sverif-cache folder. The launcher's `find` wrapper also inserted display-truncation
  text into Perl filenames, so the final run uses system `find`. These adjustments affect
  only this verification process; no project file or test is bypassed. The Octave package
  test requires output outside the checkout, so only the Octave process uses a separate
  run-local temporary directory outside it; the gate retains target/sverif-tmp elsewhere.
- The gate's WebAssembly replay prints `fresh_points.tsv: 351 f64 rows replayed` and
  `wasm replay: 6980 fixture rows with equal bits`. The three constants have no wasm
  function number; the shared stream checks every callable fresh row against native Rust.
- The gate's Python binding replay prints `354 f64 rows replayed with identical Rust bits`.
  Python package tests: `144 passed, 2 skipped`; installed-wheel tests: `15 passed`.
- F6 remains closed: docs/mutants/3-root-functions.md records all 1469 terminal outcomes,
  with 1005 caught, 34 explained misses, 37 timeouts, 393 unviable and 0 not tested.
- All four binding harnesses now read tests/sverif/generated/fresh_points.tsv. The binding
  replay results below check the repaired harnesses. F8 remains open for sample coverage:
  D5.15 requires ten distinct inputs per function, while 33 of the 36 functions have fewer.
- `python3 -I tools/sverif/fresh_points.py`: 354 rows, 276 upstream values across 23 functions;
  only the date header changed. `python3 -I -c 'import mpmath, numpy, scipy;
  print(mpmath.__version__, numpy.__version__, scipy.__version__)'`: `1.3.0 2.3.5 1.16.3`.
  The oracle modules ran successfully; upstream packages were called for values, not read.
- Before ignoring the new regression, `cargo test --offline --locked -j 2 --test sverif
  fresh_binding_inputs_cover_ten_per_function -- --exact`: `0 passed; 1 failed` in 0.01 s.
  Its output lists the 33 functions below ten distinct `(x, y, args)` inputs: most have four,
  variance/skewness/Mann-Whitney/Wilcoxon eight, kurtosis seven, and the Fisher functions six.
  Only quantile, quantile_sorted and iqr reach ten. Multiple output fields count as one input.
  The ignored test now names F8 and this report. No numerical implementation fault was found.

- Final `bash tools/gate.sh`, with target/sverif-tmp, target/sverif-cache and the process
  environment adjustments above: exit 0; last line `GATE GREEN`. No project gate step was edited
  or bypassed by this row. The new SVERIF ignore is the documented open F8 finding.
- `git diff db53663a75fb60bcfaaa9bf0915d29c4fa2c29cc -- src capi wasm go python spec
  tests/fixtures tests/common tools/oracle README.md PLAN.md Cargo.toml`: empty.

## Tools that were missing (with recheck 3 results)

- Original run: upstream packages were missing. Recheck 3: oracle generation and route X run
  successfully with the versions above; no upstream source code was read or downloaded.
- The local mpmath is 1.3.0; PROVENANCE.md names 1.4.1. Recheck 3 regeneration reproduced
  every numeric row of the existing fresh file; its header records the actual package versions.
- Recheck 3: `cargo public-api --version` reports `no such command: public-api`. SKIPPED;
  the existing `pub use` inspection remains the API evidence.
- Recheck 3: `cargo llvm-cov --version`: `cargo-llvm-cov 0.9.1`. With a separate target
  folder, `cargo llvm-cov --offline --locked -j 2 --test sverif --summary-only` exits 0:
  `42 passed; 0 failed; 1 ignored`; total region coverage 91.35%, line coverage 93.71%.
  This is coverage of SVERIF alone, not a correctness or full-suite coverage claim.
- The original run used no Python test runner. The current gate invokes the existing Python
  binding replay under pytest; this row adds no Python tests.

## Statement table

Rows marked final recheck give current results. Other rows retain the earlier
evidence for the same statement; old row counts are historical, not current totals.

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
| D2.1 | partial (B) | Final recheck: route O and available route X pass; mean and weighted_mean each have ten distinct fresh inputs, below the required twenty per type (F9). |
| D2.2 | yes | variance (both Bias) 10 fresh rows within 16 eps scale; route X yes: `fresh_points_f64_route_x` (FIX-R2-4) checks variance 8, skewness 8, kurtosis 7, weighted_variance 4 upstream rows within `k eps scale + |x - o|` |
| D2.3 | yes | median 5 fresh rows route O; route X yes: `fresh_points_f64_route_x` (FIX-R2-4) checks median 4, sort_values 29, rank 29 upstream rows within `k eps scale + |x - o|` |
| D2.4 | partial (B) | Final recheck: quantile and quantile_sorted each have ninety input tuples, ten per type, below forty per type (F9). Available route O and X comparisons pass. |
| D2.5 | partial (B) | `iqr_is_the_quartile_difference` passes on ten median samples times nine types; fifty samples are required (F9). |
| D2.6 | yes | `fresh_points_f64_route_o`: trimmed_mean and winsorized_mean fresh rows route O (cut count `floor(n p)` of formulas.py); route X yes: `fresh_points_f64_route_x` (FIX-R2-4) checks trimmed_mean 4, winsorized_mean 4 (scipy `trim_mean`, `mstats.winsorize`) upstream rows within `k eps scale + |x - o|` |
| D2.7 | yes | hodges_lehmann 5 fresh rows route O; route X yes: `fresh_points_f64_route_x` (FIX-R2-4) checks hodges_lehmann 4 (numpy `median` of the Walsh averages) upstream rows within `k eps scale + |x - o|` |
| D2.8 | yes | hodges_lehmann_shift fresh rows route O (median of x - y, gen_hl_shift.py); `hodges_lehmann_symmetry`: shift of x + 1.5 against x is 1.5 |
| D2.9 | yes | mad 5 fresh rows route O; MAD_NORMAL row equals the constant (D2.11); route X yes: `fresh_points_f64_route_x` (FIX-R2-4) checks mad 4, mad_normal 4 (scipy `median_abs_deviation`) upstream rows within `k eps scale + |x - o|` |
| D2.10 | yes | sn, qn fresh rows (n = 3, 5, 8, 13) route O times SN_NORMAL, QN_NORMAL within 16 eps scale |
| D2.11 | yes | rows MAD_NORMAL, SN_NORMAL, QN_NORMAL of fresh_points.tsv (fresh mpmath, `make_consts`) equal the crate constants within 1 eps |
| D2.12, D2.13, D2.14, D2.15, D2.16 | yes | Final recheck: fresh_points_f64_route_o and fresh_points_f64_route_x pass for available exact and asymptotic rank-test and Fisher rows. |
| D2.17 | partial (B) | Route O passes for the conditional odds ratio and interval; neither has a fresh route X value (F4). |
| D2.18 | yes | pearson (64 eps), spearman, kendall_tau_b (16 eps), 5 fresh pairs each, route O; route X yes: `fresh_points_f64_route_x` (FIX-R2-4) checks pearson 4, spearman 4, kendall_tau_b 4 upstream rows within `k eps scale + |x - o|` |
| D2.19 | partial (B) | `kendall_merge_equals_plain_on_fresh_pairs` passes on the ten fresh pearson pairs; the required hundred pairs are not present (F9). |
| D2.20, D2.21, D2.22 | partial (B) | Final recheck: route O passes. Neither correlation test, the three weighted quantile functions, nor the two corrected weighted variances has a route X value in the fresh file (F4). |
| D2.23 | partial (B) | `fresh_points_f32_against_f64` passes for nine selected functions, using Rust f64 on rounded inputs. It does not compare every function with an independent oracle on rounded inputs or prove twenty inputs per function (F10). |
| D3.1, D3.2 | yes | `range_ends`: empty and too-short data, scratch one too short gives `InvalidInput "scratch"` for 7 scratch functions; `non_finite_inputs_name_the_slice`: NaN, +inf, -inf in each slice of the 36 functions name the slice |
| D3.3 | yes | `signed_zeros_are_ties`: rank of -0 equals rank of +0 |
| D3.4, D3.5, D3.6, D3.7, D3.8 | yes | `large_values`, `f32_overflow_is_no_value`, `probability_ends`, `type_1_at_jump_points`, `sorted_input_rules`; the 2^24 length part of D3.5 not run |
| D3.9 | yes | `constant_input_gives_no_value`: skewness, kurtosis, pearson, spearman, kendall_tau_b give NoValue |
| D3.10, D3.11, D3.12, D3.13, D3.14, D3.15, D3.16, D3.17, D3.18 | yes | `one_value`, `mann_whitney_exact_limits` (f64 27/28, f32 12/13), `wilcoxon_exact_limits` (f64 52/53, f32 23/24), `wilcoxon_zero_rules`, `mann_whitney_all_tied`, `fisher_edges`, fresh rows on both sides of each regime (D3.16), `rank_short_slices`, InvalidInput and NoValue reached (D3.18) |
| D3.19 | yes | `display_names_the_argument`: Display of mean([NaN]) contains `data` |
| D4.1, D4.2, D4.3, D4.4, D4.5, D4.6, D4.7, D4.8, D4.9, D4.10 | yes | `permutation_invariance`, `shift_and_scale`, `quantile_monotone_and_bounded` (all nine types, ends at min and max), `rank_conservation`, `mann_whitney_swaps`, `wilcoxon_negation`, `fisher_symmetries` |
| D4.11 | yes | `fresh_properties`: pearson(x, x) = 1, pearson(x, -x) = -1 at fresh samples; recheck 2: `fresh_correlation_symmetry_and_affine_maps` checks pearson, spearman and kendall_tau_b on their fresh pairs: in [-1, 1], f(x, y) = f(y, x), and the map v -> 2 v + 3 of x or of y keeps the value, within 64 eps (passes) |
| D4.12, D4.13 | yes | `rank_correlations` (cube and exp transforms), `moment_identities` |
| D4.14 | yes | `fresh_properties`: biased times n/(n - 1) equals corrected; recheck 2: `fresh_weighted_variance_relations` on the fresh variance samples: weights all 0.5, 1 or 3 give the biased variance; integer weights 1, 2, 3 give the biased (weighted_variance) and corrected (weighted_variance_frequency) variance of the repeated data, within 256 eps (variance + mean^2) (passes) |
| D4.15, D4.16, D4.17, D4.18, D4.19 | yes | `weight_properties`, `limits`, `mad_identities`, `sort_idempotent`, `hodges_lehmann_symmetry` |
| D4.20 | partial (B) | The same nine-function Rust comparison as D2.23 passes; the remaining functions are not covered by this property (F10). |
| D5.1 | yes | `grep -o 'rm_stats_[a-z0-9_]*(' capi/include/ricemath_descriptive_stats.h`: a pair (f64, `_f32`) for each of the 36 functions, plus version, error_kind, error_kind_name |
| D5.2, D5.3 | yes | recheck 1: capi/tests/smoke.c (gate step "C library: C99 smoke test", also under ASan) checks the codes with the kind in the low byte (257 invalid input, 513 no value, 771 null pointer), `rm_stats_error_kind` and `rm_stats_error_kind_name` (lines 244 to 247), the detail field and reason, NULL out pointers of mean, pearson_test, fisher_exact, and zero-length calls of mean, median, wilcoxon |
| D5.4 | yes | capi/tests/replay.rs and mutants_1_text.rs name all 72 `rm_stats_*` math symbols; the capi tests run in the gate |
| D5.5 | yes | wasm/src/lib.rs `call` dispatches function numbers 0 to 35 (36 functions), generic over f32 and f64 |
| D5.6, D5.7 | yes | recheck 1: the gate runs `node wasm/tests/replay.mjs` (tools/gate.sh line 266): each fixture row is replayed and a thrown `StatsError` must give the status (kind) and field (name) of the native build, with equal bits; the reason text is not compared |
| D5.8 | yes | `grep -ho '^func [A-Z][A-Za-z]*' go/*.go`: all 36 names present |
| D5.9 | yes | recheck 1: go/example_test.go line 78 `errors.Is(err, stats.ErrInvalidInput)`, line 80 `errors.As`; go/replay_test.go line 191 `errors.As` with the name; the gate runs `go vet ./...` and `go test -race ./...` |
| D5.10 | yes | `grep -rn 'import "C"' go/`: empty; go/replay_test.go present |
| D5.11 | yes | python/ricemath_descriptive_stats/_functions.py builds `__all__ = list(FUNCTIONS)` from the `rm_stats_*` names |
| D5.12, D5.13 | yes | python/tests/test_fixture_replay.py (FIX-3): `test_error_classes_of_errors_module` (NaN input gives `InvalidInputError`, constant input gives `NoValueError`, f64 and `_f32`); `test_stub_names_equal_all` (`__init__.pyi` names equal `__all__`) |
| D5.14 | yes | python/tests/test_fixture_replay.py (FIX-3): `test_values_rows_within_bound` replays every row of values.tsv and values_f32.tsv within its route O and route X bound and prints the row count; tests/python_replay.rs runs it in `cargo test` when python3 with pytest is present (F3 fixed) |
| D5.15 | yes | repair: `fresh_binding_inputs_cover_ten_per_function` passes without ignore for all 36 functions; C and wasm replay all 850 callable fresh rows, Python and Go all 853 including constants. See current repair evidence above. |
| D5.16 | yes | recheck 3: python/pyo3 is now present; the gate builds it and runs the Python package tests with its native library. The historical absence claim is superseded. |
| D6.1 | yes | Cargo.toml line 35 `missing_docs = "deny"`; the gate builds |
| D6.2 | yes | recheck 1: `grep -c '^/// Number type:' src/*.rs` gives 36 lines, equal to the `pub fn` count per file (correlation 6, fisher 3, location 4, mann_whitney 1, moments 8, order 3, quantile 6, scale 4, wilcoxon 1); F2 closed |
| D6.3 | yes | recheck 1: src/scale.rs lines 87, 114, 157: "computes in `f64` and rounds once to `T` (decision D45)" for mad_normal, sn, qn; line 54 and the other files: "computes in the caller's type `T`"; F2 closed |
| D6.4 | yes | recheck 2: `cargo test --offline --doc`: `38 passed; 0 failed` (FIX-R2-1), at least one per public function; F7 closed. Recheck 1 was: |
| D6.4 (historical recheck 1, superseded) | superseded | Final recheck: all 131 doctests pass, including the seven formerly missing function examples; F7 remains closed. |
| D6.5 | yes | `grep -n 'read:' spec/*.yaml \| grep -v 'read: none'`: empty |
| D6.6 | yes | recheck 1: PLAN.md decision 10 names the 36 functions of release 0.1; F1 closed |
| D6.7 | yes | `grep -rlE '/home/\|/data/' src docs spec README.md`: hits are only relative `../data/` fixture paths and the text of dod.md |
| D7.1, D7.2 | yes | recheck 1: `grep -rnE 'ricemath\|subprocess\|cargo' tools/oracle/*.py`: only the docstrings of formulas.py and gen_fixtures.py (no import, no call); `python3 -I tools/check_fixtures.py`: `6 files match tests/fixtures/MANIFEST`, exit 0 |
| D7.3 | yes | tests/common/mod.rs `check_value`: bound = `r.k * eps * r.scale` from the row |
| D7.4 | yes | repair: all 43 SVERIF tests run with zero ignored; the formerly ignored F8 regression failed on the original data and passes after expansion. |
| D7.5 | yes | tests/common/mod.rs `check_value` reads `r.k` and `r.scale` |
| D7.6 | yes | `cut -f1 tests/fixtures/values.tsv`: the 25 functions of D1.1 have rows; variant combinations not counted one by one |
| D7.7 | yes | recheck 2: the error column of tests/fixtures/buffers.tsv (FIX-R2-2, place chosen by the owner) has 20 `InvalidInput:scratch`, 2 `InvalidInput:order` and 2 `InvalidInput:out` rows, replayed by tests/buffers.rs in the gate; F5 closed. Before: |
| D7.7 (historical, superseded) | superseded | Final recheck: buffers.tsv supplies twenty scratch, two order and two out errors; all three tests in tests/buffers.rs pass. F5 remains closed. |
| D7.8 | yes | docs/mutants/3-root-functions.md is complete: continuation runs cover all 1469 mutants across nine modules; 1005 caught, 34 missed (each with a reason), 37 timeout, 393 unviable, 0 not tested. The order/quantile/scale run contributes 219 outcomes from the supplied keeper output. F6 closed. |
| D7.9 | pending factory | Historical recheck 3: the unchanged `bash tools/gate.sh` exits 0, last line `GATE GREEN`, with the process-local environment adjustments recorded above. |

## Historical findings (superseded by the current table)

- F1 (D1.6, D1.7, D6.6), grade B: closed by FIX-1. Evidence: src/lib.rs lines 66 to 77 re-export all 36
  functions at the root; PLAN.md decision 10 (lines 74 to 80) names the 11 later functions as part of
  release 0.1.
- F2 (D6.2, D6.3), grade B: closed by FIX-2. Evidence: 36 `/// Number type:` lines, one per `pub fn`;
  src/scale.rs lines 87, 114 and 157 say mad_normal, sn and qn compute in `f64` and round once.
- F3 (D5.14), grade B: closed by FIX-3. Evidence: python/tests/test_fixture_replay.py replays
  values.tsv and values_f32.tsv within the row bounds; the gate runs it under pytest.
- F4 (the remaining SKIPPED rows), grade B: closed by FIX-R2-4. Evidence: the route X parts of D2.1 to
  D2.22 are yes (276 upstream rows, `fresh_points_f64_route_x`) or no with reason (D2.20 to D2.22 have no
  route X); D5.15 is now no, with its open part moved to F8.
- F8 (D5.15): repaired by this task. All four harnesses replay the expanded fresh file.
  `fresh_binding_inputs_cover_ten_per_function` now passes without ignore, proving at
  least ten distinct input tuples for each of the 36 functions. The original failure
  and current binding results are recorded above and in followups.md.
- F5 (D7.7), grade B: closed by FIX-R2-2. Evidence: `grep -oE 'InvalidInput:(scratch|order|out)'
  tests/fixtures/buffers.tsv | sort | uniq -c` prints 2 order, 2 out, 20 scratch; tests/buffers.rs
  replays the file in the gate. values.tsv still has none (the owner chose buffers.tsv).
- F6 (D7.8), grade B: closed by the three continuation rows. docs/mutants/3-root-functions.md
  records terminal outcomes for all 1469 mutants in nine modules, with reasons for all 34 misses
  and zero not tested. The final order/quantile/scale run supplies 219 outcomes (191 caught,
  2 equivalent misses, 9 timeout, 17 unviable). The initial partial run is retained as history.
- F7 (D6.4), grade B: closed by FIX-R2-1. Evidence: `cargo test --offline --doc` gives `38 passed;
  0 failed`. Recheck 1 proof: `cargo test --offline --doc` gives `31 passed`; the docs of
  kendall_tau_b_merge, fisher_conditional_odds_ratio, fisher_odds_ratio_interval, hodges_lehmann_shift,
  weighted_quantile, weighted_quantile_sorted and weighted_median have no example. A document finding;
  the code is not changed in this row.

The current fresh points agree with route O in f64 and f32 agrees with f64 on rounded
inputs within the existing bounds. No SVERIF test remains ignored.

## Grade

Recheck 1: the lowest grade of the open findings (F5, F6, F7, F8) was B (SVERIF: B 2026-12-07 fd64cbe).

Recheck 2: F5 and F7 are closed. The mutation continuations also close F6; F8 remains open with
grade B. The crate grade is B.

Recheck 3: F1 to F7 remain closed. F8 remains grade B because the repaired binding harnesses
have fewer than ten fresh inputs for 33 functions. One tests-only follow-up remains.

## Final independent recheck (2027-01-01)

Verification base: 4fe38fc82d771f043b69129e000a904763746968 (the assigned base).
This section and the current table supersede historical findings and grades above.
No library code, numerical tolerance or fixture value was repaired in this recheck.

Commands below run with `nice -n 10` for Rust and Go and `-j 2` for Cargo.

- `cargo test --offline --locked -j 2 --test sverif --test reexports --test buffers
  --test mutants_3_root_functions --test sverif_followups`: the baseline passed
  43 SVERIF tests, one export test, three buffer tests, one mutation regression
  and one follow-up accounting test; zero failed or ignored.
- `cargo test --offline --locked -j 2 --doc`: 131 passed, zero failed or ignored,
  including all seven formerly missing examples (F2, F7 and historical D6.4).
  The 36 original function docs still state their number type; the scale docs
  explicitly state f64 computation followed by one rounding for mad_normal, sn and qn.
- `python3 -I tools/check_fixtures.py`: nineteen files match the manifest.
  Counting buffers.tsv gives twenty scratch, two order and two out error rows;
  tests/buffers.rs replays them in both number types (F5 and historical D7.7).
- `python3 -I tools/sverif/fresh_points.py`: exit zero; all 853 numeric rows
  reproduce exactly. The date-only header change was restored. There are 678
  route X fields across 23 functions; every callable function has at least ten
  distinct input tuples. The original 354-row subset was already retained by
  the repair; this recheck proves reproduction of the full current stream.
  `python3 -I -c 'import mpmath, numpy, scipy; print(mpmath.__version__,
  numpy.__version__, scipy.__version__)'`: `1.3.0 2.3.5 1.16.3`.
  System Python imports succeed, so no fallback interpreter is needed.
- `cargo test --offline --locked -j 2 -p ricemath-descriptive-stats-capi
  --test replay fresh_points_replay -- --exact --nocapture`: one passed;
  850 of 853 rows replayed. The three constants have no callable C entry.
- After `cargo build --offline --locked -j 2 --release --target
  wasm32-unknown-unknown -p ricemath-descriptive-stats-wasm`, generate the native
  reference with `cargo run --offline --locked -j 2 --quiet
  -p ricemath-descriptive-stats-wasm --example fixture_results -- all`.
  `node wasm/tests/replay.mjs` with that reference and the built module passes:
  850 fresh rows, 7726 total fixture rows with equal bits.
- With `PYTHONPATH=python`, `PYTHONDONTWRITEBYTECODE=1` and
  `RICEMATH_STATS_LIB` set to the C shared library produced by the focused C build,
  `python3 -m pytest -q -s -p no:cacheprovider python/tests/test_fixture_replay.py`:
  four passed in 3.52 seconds. The output confirms 853 fresh rows with identical
  Rust bits and 3077 f64 plus 3066 f32 fixture rows within their existing bounds.
  This existing Python binding check adds no new Python test or dependency.
- In go/, `go test -p 2 -parallel 2 -count=1 -run
  '^TestFreshPointsRustReplay$' -v ./...`: passed; all 853 rows within one ulp.
- Mutation evidence was checked as structured tables, without reading logfiles.
  The completed continuation tables in docs/mutants/3-root-functions.md sum to
  1469 found, 1005 caught, 34 missed, 37 timeout, 393 unviable and zero untested.
  The reasons for misses are recorded there; `kendall_tau_b_subtracts_the_ties_of_y`
  passes. This confirms the kept historical accounting, not a new mutation run.
- `cargo public-api --version`: exits 101, no such command; still SKIPPED.
  `cargo llvm-cov --version`: cargo-llvm-cov 0.9.1. No new coverage run was needed
  for these verification-document changes; the earlier percentage is historical.
- Final `cargo test --offline --locked -j 2 --test sverif --test sverif_followups`:
  44 SVERIF tests and one follow-up test pass, zero failed or ignored.
  The SVERIF tests finish in 0.25 seconds; the new grade test in under 0.01 seconds.
- The suggested `mw-test` Rust invocation failed before running tests because
  its adapter passed unsupported `--collect-only` to Cargo. The named Cargo
  test targets above were run directly and passed; no check was weakened.
  Its Python invocation also selected zero tests under Cargo, so the named
  binding module was executed directly with its existing pytest runner.

The fresh generator's larger sample set closes the ten-input requirement F8,
but it does not meet every count in dod.md: mean and weighted_mean have ten
inputs each, quantile and quantile_sorted have ten per type, the IQR property
uses ten samples and the Kendall comparison uses ten pairs. Their requirements
are respectively twenty per type, forty per type, fifty samples and a hundred
pairs. These are verification limits, not observed numerical failures.

The rounded-input f32 test selects only mean, variance, median, quantile, mad,
hodges_lehmann, pearson, spearman and kendall_tau_b, and its comparator is the
library's f64 result. A successful execution does not prove the independent
rounded-input oracle claim for every function. D2.23 and D4.20 are partial.

## Retained review revalidation (2027-01-01)

The assigned base is `4fe38fc82d771f043b69129e000a904763746968`.
README matches that base byte for byte: `git diff --exit-code
4fe38fc82d771f043b69129e000a904763746968 -- README.md` exits zero.
An independent byte comparison using `git show` also confirms that every line
from repair commit `4e0db31bec7dd8b0bc7e9f74ef7f473e39545f28:README.md`
is retained. The later uncertainty-form paragraph from the assigned base is
preserved. The retained README regression finding is closed without a README edit.

Focused checks rerun after the merge: 44 SVERIF tests, one follow-up accounting
test, three buffer tests, one root-export test and one mutation regression pass,
with zero failures or ignores. All 131 doctests pass. Fixture validation again
reports nineteen matching files, and fresh-point generation reproduces every
numeric row exactly; the generated file is restored after comparison.
System Python imports mpmath, numpy and scipy successfully, with the same versions
recorded above. The optional public-api command is still unavailable.
The mw-test adapter again fails on unsupported Cargo `--collect-only`; the named
Rust targets were run directly with offline, locked Cargo and two jobs.
C replay again passes with 850 of 853 fresh rows. Go replay passes with all
853 rows within one ulp. Python fixture replay passes all four tests in 3.79
seconds: 853 fresh rows with identical Rust bits, 3077 f64 and 3066 f32 fixture
rows within their existing bounds. The release WebAssembly build and native
reference generation succeed; Node replays 7726 fixture rows with equal bits,
including 850 callable fresh rows. These use the same named commands as above;
this replay uses the debug C shared library and the release WebAssembly output.
The three completed mutation continuation tables independently sum again to
1469 found, 1005 caught, 34 missed, 37 timeouts, 393 unviable and zero untested;
the retained reasons were inspected, without reading logfiles or rerunning mutants.
These focused results preserve the grade B limits F4, F9 and F10 and do not
claim a full gate run. The factory must still check the final head.

## Current finding grades

Closed findings have grade A here; an open verification gap retains B.
The optional API tool is recorded separately as a limit. None of these limits
requires a prohibited source; no paid standard or incompatible code is needed.
The report grades the original 36-function SVERIF scope, not later expansion APIs.

| Finding | Disposition | Grade | Evidence or remaining limit |
|---|---|---|---|
| F1 | closed | A | all_functions_at_crate_root passes; PLAN.md decision 10 names all 36 functions. |
| F2 | closed | A | Thirty-six Number type doc lines inspected; scale rounding rules explicit; 131 doctests pass. |
| F3 | closed | A | Python test_fixture_replay.py: four tests pass; 3077 f64 and 3066 f32 fixture rows plus 853 fresh rows. |
| F4 | open | B | Available route X passes, but D2.17 and D2.20-D2.22 still lack the required independent comparisons. |
| F5 | closed | A | buffer_rows_f64, buffer_rows_f32 and rank_needed_length_gives_the_fixture_values pass. |
| F6 | closed | A | Continuation table arithmetic gives zero untested; documented misses and the tie regression checked. Historical outcomes retained, no fresh mutation claim. |
| F7 | closed | A | All 131 doctests pass, including the seven formerly missing examples. |
| F8 | closed | A | Coverage test passes; C and wasm replay 850 callable rows, Python and Go replay 853 including constants. |
| F9 | open | B | Larger fresh counts in D2.1, D2.4, D2.5 and D2.19 are not met by the generator and property loops. |
| F10 | open | B | D2.23 and D4.20 cover only nine functions; D2.23 also lacks an independent oracle on rounded inputs. |

## Grade and gate boundary

The lowest grade of the open findings F4, F9 and F10 is B.
`report_grade_matches_open_findings` checks the current table against the last line;
it first failed because the current finding table did not yet exist.
The full gate is reserved for the factory by the execution rules. D7.9 and the
third acceptance criterion remain pending that run; historical GATE GREEN is
not evidence of a green gate on this head.

SVERIF: B 2027-01-01 4fe38fc82d771f043b69129e000a904763746968
