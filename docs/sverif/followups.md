KEY_TAIL: SVERIF-FIX-R2-1-DOC-EXAMPLES-OF-LATER-FUNCTIONS
TITLE: Add a doc example to each of the 7 later functions without one
SIZE: m
DEPENDS_ON: none
TEXT: Finding F7 (D6.4) of docs/sverif/report.md. `cargo test --offline --doc` gives 31 passed, fewer than the 36 public functions: the docs of kendall_tau_b_merge, fisher_conditional_odds_ratio, fisher_odds_ratio_interval, hodges_lehmann_shift, weighted_quantile, weighted_quantile_sorted and weighted_median have no example. Add one example that compiles and runs to each (doc comments only, no code change; an expected value comes from a fixture row or an exact relation, never typed from memory). No ignored test to turn on. Files it may change: the doc comments of src/correlation.rs, src/fisher.rs, src/location.rs, src/quantile.rs.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given src/, when the doc of each of the 7 functions is read, then it holds one example code block.
2. Given the head, when `cargo test --offline --doc` runs, then at least 36 doctests pass and none fails.
3. Given src/ at the head, when it is compared with the base, then only doc comment lines are changed.
4. Given the head, when `tools/gate.sh` runs, then its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-R2-2-FIXTURE-ROWS-FOR-SLICE-ERRORS
TITLE: Add fixture rows for the scratch, order and out errors
SIZE: m
DEPENDS_ON: none
TEXT: Finding F5 (D7.7) of docs/sverif/report.md. The `error` column of tests/fixtures/values.tsv has no `InvalidInput:scratch`, `InvalidInput:order` or `InvalidInput:out` row; these errors are tested only in tests/sverif.rs (`range_ends`, `rank_short_slices`). Add generator cases in tools/oracle/ so that the fixtures hold at least one row of each, regenerate the fixtures and the MANIFEST with the generators, and replay them in every binding. No ignored test to turn on. Files it may change: tools/oracle/, tests/fixtures/, tests/common/mod.rs.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given tests/fixtures/values.tsv, when `cut -f8 tests/fixtures/values.tsv | sort | uniq -c` runs, then scratch, order and out each have at least one row.
2. Given the generators of tools/oracle/, when they run, then the fixture files equal the committed files and `python3 -I tools/check_fixtures.py` exits 0.
3. Given the head, when `cargo test --offline` runs, then the fixture replay passes for the new rows.
4. Given the head, when `tools/gate.sh` runs, then its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-R2-3-MUTANT-RECORD-OF-ROOT-FUNCTIONS
TITLE: Record a mutation run over the 25 root functions
SIZE: m
DEPENDS_ON: none
TEXT: Finding F6 (D7.8) of docs/sverif/report.md. docs/mutants/ holds partial records only (1-correlation.md, 2-fisher-moments.md, capi-1-text.md); no record states the surviving mutants of the 25 root functions of D1.1. Run the mutation tool over the modules of the 25 functions, write one record with the command, the counts and each surviving mutant with its reason, and add tests that kill the survivors that a test can kill. No ignored test to turn on. Files it may change: docs/mutants/, tests/. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given docs/mutants/, when it is read, then one record names the command, the module list of the 25 functions and the caught, missed and timeout counts.
2. Given the record, when each missed mutant is read, then it has a reason or a test that now kills it.
3. Given the head, when `cargo test --offline` runs, then every new test passes in under 5 seconds.
4. Given the head, when `tools/gate.sh` runs, then its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-R2-4-ROUTE-X-AND-CROSS-BINDING-POINTS
TITLE: Check the fresh points against numpy and scipy and across the bindings
SIZE: m
DEPENDS_ON: none
TEXT: Finding F4 (D2.1 to D2.22 route X parts, D5.15) of docs/sverif/report.md. mpmath 1.4.1, numpy 2.5.5 and scipy 1.18.1 are now present, but tools/sverif/fresh_points.py writes `upstream none` and no test compares a fresh point with numpy or scipy or passes the same points to the C, wasm, Go and Python bindings. Fill the upstream column from the route X functions that PROVENANCE.md names, check it in tests/sverif.rs within the route X bound, and add a cross-binding check of the fresh points. No ignored test to turn on. Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs, docs/sverif/report.md. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given tests/sverif/generated/fresh_points.tsv, when it is read, then its header names the numpy and scipy versions and each route X function has an upstream value.
2. Given the head, when `cargo test --offline --test sverif` runs, then each upstream value agrees with the crate within its route X bound, or the test is ignored with a new finding.
3. Given the same fresh points, when the C, wasm and Python bindings are called, then the f64 bits equal the Rust result, and Go agrees within 1 ulp.
4. Given docs/sverif/report.md, when it is read, then D5.15 and the route X parts of D2 are yes or no with evidence.
5. Given the head, when `tools/gate.sh` runs, then its last line is GATE GREEN.
