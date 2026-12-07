# Worker notes: STATS-SVERIF-4-RECHECK-2

Plan: read docs/sverif/report.md and followups.md, find open findings (grade below A, SKIPPED, no).
Un-ignore their tests in tests/sverif.rs, run `cargo test --offline --test sverif`, close those that pass.
Retry SKIPPED statements with mpmath. Update the report table, findings and last line SVERIF: <grade>.
Rewrite followups.md (R3 rows or the grade A line). Run the gate. No change to src/ or other Limits folders.

- start: reading the report and the followups.
