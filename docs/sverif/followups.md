KEY_TAIL: SVERIF-FIX-1-PLAN-SCOPE-AND-ROOT-EXPORTS
TITLE: Align PLAN.md decision 10 and the root exports with the 36 implemented functions
SIZE: m
DEPENDS_ON: none
TEXT: Findings F1 (D1.6, D1.7, D6.6) of docs/sverif/report.md. PLAN.md decision 10 lists correlation p-values, weighted quantiles and medians and the O(n log n) Kendall tau as "Not in 0.1", but the specs, src/ and every binding have them; src/lib.rs has no root `pub use` for the 11 functions of D1.6. Update PLAN.md (and README.md where it names the function list) to the 36 functions, and either add the root `pub use` lines or write in PLAN.md why they stay module-only. No ignored test to turn on. Files it may change: PLAN.md, README.md, src/lib.rs, tests/reexports.rs.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given PLAN.md at the head, when decision 10 is read, then it names none of the 11 functions of D1.6 as "not in 0.1".
2. Given src/lib.rs, when its `pub use` lines are read, then each of the 11 functions is re-exported at the root, or PLAN.md states the module-only rule.
3. Given tests/reexports.rs, when `cargo test --offline --test reexports` runs, then it passes and calls each root name it lists.
4. Given the head, when `tools/gate.sh` runs, then its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-2-F32-RULE-IN-DOCS
TITLE: State the f32 rule of decision D45 in each public function doc
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 (D6.2, D6.3) of docs/sverif/report.md. The docs of mad_normal, sn and qn do not say that they compute in f64 and round once; the docs of the general functions do not say that they use the caller's number type. Add one f32-rule line to each of the 36 public function docs (doc comments only, no code change). No ignored test to turn on. Files it may change: the doc comments of src/correlation.rs, src/fisher.rs, src/location.rs, src/mann_whitney.rs, src/moments.rs, src/order.rs, src/quantile.rs, src/scale.rs, src/wilcoxon.rs.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given src/scale.rs, when the docs of mad_normal, sn and qn are read, then each says it computes in f64 and rounds once.
2. Given the other public functions of src/, when their docs are read, then each says it computes in the caller's number type.
3. Given the head, when `cargo test --offline --doc` runs, then every doctest passes.
4. Given the head, when `tools/gate.sh` runs, then its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-3-PYTHON-FIXTURE-REPLAY
TITLE: Replay the fixtures through the Python ctypes binding
SIZE: m
DEPENDS_ON: none
TEXT: Finding F3 (D5.14, with D5.12 and D5.13 of F4) of docs/sverif/report.md. python/tests holds test_example.py only (2 tests); no test replays tests/fixtures/values.tsv or values_f32.tsv through python/ricemath_stats. Add a replay run with the route tolerances, and a check that each error code maps to its exception class. No ignored test to turn on. Files it may change: python/tests/, and a Rust test under tests/ that runs it when Python is present. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the built C library, when the Python replay runs, then every row of values.tsv and values_f32.tsv is replayed within its row bound and the count of rows is printed.
2. Given a NaN input and a constant input, when the Python functions are called, then the invalid-input and no-value exception classes of _errors.py are raised.
3. Given python/ricemath_stats/__init__.pyi, when its names are compared with `__all__`, then they are equal.
4. Given the head, when `tools/gate.sh` runs, then its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-4-SKIPPED-STATEMENT-TESTS
TITLE: Add tests for the dod.md statements that SVERIF-2 marked SKIPPED
SIZE: m
DEPENDS_ON: none
TEXT: Finding F4 of docs/sverif/report.md: the SKIPPED rows of the statement table (D1.3 to D1.5, D2.5, D2.6, D2.8, D2.10 to D2.17, D2.20 to D2.22, D3.1, D3.2, D3.4 to D3.8, D3.10 to D3.18, D4.1 to D4.10, D4.12, D4.13, D4.15 to D4.19, D7.6 to D7.8). Extend tools/sverif/fresh_points.py to the remaining functions and add the edge, error and property tests to tests/sverif.rs. A test that fails becomes an `#[ignore = "SVERIF F<n>: ..."]` test and a new finding. No ignored test to turn on. Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given tests/sverif/generated/fresh_points.tsv, when it is read, then it has fresh rows for each of the 36 functions and no input row of tests/fixtures/.
2. Given the head, when `cargo test --offline --test sverif` runs, then every test that is not ignored passes in under 5 seconds each.
3. Given docs/sverif/report.md, when it is read, then each statement that was SKIPPED for want of a test is yes or no with its evidence.
4. Given the head, when `tools/gate.sh` runs, then its last line is GATE GREEN.
