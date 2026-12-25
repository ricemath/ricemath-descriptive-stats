# Exact numbers in the new functions (Rust)

Rule: in the files of `tools/exact_scope.txt` an exact number is a fraction of two integers, never
rounded decimal text. `tools/check_exact_numbers.py` (standard library) stops the gate on each other
decimal literal. `tools/gate.sh` runs its `--self-test` and then the check before the cargo steps.

## Files of the scope

- `src/ecdf_tests.rs` (added by `STATS-TWO-SAMPLE-TESTS-RS`)
- `src/censored.rs` (added by `STATS-CENSORED-DATA-RS`)

Both expansion notes (`two-sample-tests-rs.md`, `censored-data-rs.md`) name no other new source file.
No older file got new functions.

## Changed literals

| File | Old text | New text (fraction) |
| --- | --- | --- |
| `src/ecdf_tests.rs` (step of the trapezoid rule) | `.min(0.1)` | `.min(1.0 / 10.0)` (1/10) |
| `src/ecdf_tests.rs` (stop test of the same sum) | `env < 1e-18 * env0` | `env < env0 / 1e18` (divide by the positive power of ten) |

Every other decimal literal of the scope is exact in binary (`0.5`, `2.0`, `700.0`, ...) and passes
without a mark.

## Marks

No `cited` or `exact-ok` mark was needed. No file of the scope has a table of constants.

## Results that changed in the last bit

`1.0 / 10.0` rounds to the same `f64` as `0.1`, so the step is unchanged. `env0 / 1e18` can differ
from `1e-18 * env0` by one unit in the last place in a stop test. It only decides when the sum ends,
and the skipped tail is far below the tolerance. The reference tests pass with no change of
tolerance, and no fixture changed.

## Oracle

`tools/oracle/gen_ecdf_tests.py` and `tools/oracle/gen_censored.py` hold no exact number as rounded
decimal text. Nothing changes there, and no fixture was made again.

## Public functions

This task adds no public function, so no page section and no `Not in this language:` line change,
and `go/wilcoxon_test.go` stays as it is.
