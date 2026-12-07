# Worker notes: STATS-SVERIF-4-RECHECK-2

Plan: read docs/sverif/report.md and followups.md, find open findings (grade below A, SKIPPED, no).
Un-ignore their tests in tests/sverif.rs, run `cargo test --offline --test sverif`, close those that pass.
Retry SKIPPED statements with mpmath. Update the report table, findings and last line SVERIF: <grade>.
Rewrite followups.md (R3 rows or the grade A line). Run the gate. No change to src/ or other Limits folders.

- start: reading the report and the followups.
- open before: F5, F6, F7, F8. No #[ignore] in tests/sverif.rs. doctests 38 passed -> F7 closed.
- buffers.tsv has scratch/order/out error rows (owner chose that file) -> F5 closed.
- docs/mutants/3-root-functions.md is PARTIAL (233/1469) -> F6 open. F8 untouched -> open. Grade B.
- added 2 tests for SKIPPED parts of D4.11, D4.14; sverif 42 passed. Report and followups (5 R3 rows) written.
- next: commit, run the gate.
