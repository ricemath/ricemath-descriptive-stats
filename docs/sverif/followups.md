KEY_TAIL: SVERIF-FIX-R4-1-TEN-FRESH-INPUTS
TITLE: Supply ten fresh inputs per function for the binding replays
SIZE: m
DEPENDS_ON: none
TEXT: Finding F8 (D5.15) of docs/sverif/report.md. The four binding harnesses now read tests/sverif/generated/fresh_points.tsv, but 33 of the 36 functions have fewer than ten distinct input tuples. Expand the independent oracle generator to supply at least ten distinct (x, y, args) tuples per function; output fields from the same call count once. Generate all reference values through the existing oracle definitions, never by hand. Turn on tests/sverif.rs::fresh_binding_inputs_cover_ten_per_function. Preserve the route O/X bounds and existing points. Replay the expanded file through the existing C, wasm, Go and Python harnesses; do not fix numerical implementation code in this row. If a numerical discrepancy appears, retain its evidence for a separate fix row.
Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the regenerated fresh file, when tests/sverif.rs::fresh_binding_inputs_cover_ten_per_function runs without ignore, then all 36 functions have at least ten distinct input tuples and the test passes in under 5 seconds.
2. Given the regenerated file, when tests/sverif.rs::fresh_points_f64_route_o and fresh_points_f64_route_x run, then all rows satisfy their existing bounds and neither the bound rules nor an existing point is weakened.
3. Given the expanded file, when capi/tests/replay.rs::fresh_points_replay, node wasm/tests/replay.mjs, go/replay_test.go::TestFreshPointsRustReplay and python/tests/test_fixture_replay.py::test_values_rows_within_bound run through the gate, then every callable f64 row agrees with Rust (equal bits for C, wasm and Python; within 1 ulp for Go), and each replay test runs in under 5 seconds.
4. Given the head, when tools/gate.sh runs with local temporary and cache folders, then it exits 0 and its last line is GATE GREEN.
