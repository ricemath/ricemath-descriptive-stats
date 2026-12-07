KEY_TAIL: SVERIF-FIX-R3-1-MUTANTS-OF-CORRELATION-AND-TESTS
TITLE: Finish the mutation record of correlation, fisher, mann_whitney and wilcoxon
SIZE: m
DEPENDS_ON: none
TEXT: Finding F6 (D7.8) of docs/sverif/report.md. docs/mutants/3-root-functions.md is a PARTIAL run: 233 of 1469 mutants were tested (part of src/correlation.rs), at about 5 mutants a minute. Run the command of that record with `--re` or `--shard` over the untested mutants of src/correlation.rs, src/fisher.rs, src/mann_whitney.rs and src/wilcoxon.rs, add the counts to the record, give each missed mutant a reason or a killing test, and state in the record which mutants are still not tested. No ignored test to turn on. Files it may change: docs/mutants/, tests/mutants_3_root_functions.rs. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given docs/mutants/3-root-functions.md, when it is read, then it gives the command, and the caught, missed, timeout and not-tested counts of src/correlation.rs, src/fisher.rs, src/mann_whitney.rs and src/wilcoxon.rs.
2. Given the record, when each missed mutant of these four modules is read, then it has a reason or the name of a test that kills it.
3. Given the head, when `cargo test --offline --test mutants_3_root_functions` runs, then every test passes and each new test runs in under 5 seconds.
4. Given the head, when `tools/gate.sh` runs, then its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-R3-2-MUTANTS-OF-MOMENTS-AND-LOCATION
TITLE: Record the mutation run of moments and location
SIZE: m
DEPENDS_ON: none
TEXT: Finding F6 (D7.8) of docs/sverif/report.md. docs/mutants/3-root-functions.md has no tested mutant of src/moments.rs or src/location.rs. Run the command of that record with `-f src/moments.rs -f src/location.rs` (with `--shard` if the session is too short), add the counts to the record, and give each missed mutant a reason or a killing test. No ignored test to turn on. Files it may change: docs/mutants/, tests/mutants_3_root_functions.rs. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given docs/mutants/3-root-functions.md, when it is read, then it gives the command and the caught, missed, timeout and not-tested counts of src/moments.rs and src/location.rs.
2. Given the record, when each missed mutant of these two modules is read, then it has a reason or the name of a test that kills it.
3. Given the head, when `cargo test --offline --test mutants_3_root_functions` runs, then every test passes and each new test runs in under 5 seconds.
4. Given the head, when `tools/gate.sh` runs, then its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-R3-3-MUTANTS-OF-ORDER-QUANTILE-AND-SCALE
TITLE: Record the mutation run of order, quantile and scale
SIZE: m
DEPENDS_ON: none
TEXT: Finding F6 (D7.8) of docs/sverif/report.md. docs/mutants/3-root-functions.md has no tested mutant of src/order.rs, src/quantile.rs or src/scale.rs. Run the command of that record with `-f src/order.rs -f src/quantile.rs -f src/scale.rs` (with `--shard` if the session is too short), add the counts to the record, and give each missed mutant a reason or a killing test. When the three rows of F6 are done, change the status line of the record from PARTIAL to complete only if no mutant is left untested. No ignored test to turn on. Files it may change: docs/mutants/, tests/mutants_3_root_functions.rs. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given docs/mutants/3-root-functions.md, when it is read, then it gives the command and the caught, missed, timeout and not-tested counts of src/order.rs, src/quantile.rs and src/scale.rs.
2. Given the record, when each missed mutant of these three modules is read, then it has a reason or the name of a test that kills it.
3. Given the head, when `cargo test --offline --test mutants_3_root_functions` runs, then every test passes and each new test runs in under 5 seconds.
4. Given the head, when `tools/gate.sh` runs, then its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-R3-4-FRESH-POINTS-IN-C-AND-WASM
TITLE: Replay the fresh points in the C and wasm bindings
SIZE: m
DEPENDS_ON: none
TEXT: Finding F8 (D5.15) of docs/sverif/report.md. capi/tests/replay.rs and wasm/examples/fixture_results.rs read only tests/fixtures/; neither reads tests/sverif/generated/fresh_points.tsv. Add a replay of the f64 rows of that file to each, and check that each result has the same f64 bits as the Rust call on the same inputs (an error must have the same kind and name). No ignored test to turn on. Files it may change: capi/tests/, wasm/examples/, wasm/tests/. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given tests/sverif/generated/fresh_points.tsv, when the C replay runs in `cargo test --offline`, then each row gives the same f64 bits as the Rust call and the replayed row count is printed.
2. Given the same file, when the wasm replay runs in the gate, then each row gives the same f64 bits as the Rust call.
3. Given the head, when the new tests run, then each runs in under 5 seconds.
4. Given the head, when `tools/gate.sh` runs, then its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-R3-5-FRESH-POINTS-IN-GO-AND-PYTHON
TITLE: Replay the fresh points in the Go and Python bindings
SIZE: m
DEPENDS_ON: none
TEXT: Finding F8 (D5.15) of docs/sverif/report.md. go/replay_test.go and python/tests/test_fixture_replay.py read only tests/fixtures/; neither reads tests/sverif/generated/fresh_points.tsv. Add a replay of the f64 rows of that file to each: Python must give the same f64 bits as the Rust result, Go must agree within 1 ulp. No ignored test to turn on. Files it may change: go/replay_test.go, python/tests/test_fixture_replay.py. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given tests/sverif/generated/fresh_points.tsv, when `go test ./...` runs in go/, then each row agrees with the Rust result within 1 ulp.
2. Given the same file, when the Python replay runs in the gate, then each row gives the same f64 bits as the Rust result.
3. Given the head, when the new tests run, then each runs in under 5 seconds.
4. Given the head, when `tools/gate.sh` runs, then its last line is GATE GREEN.
