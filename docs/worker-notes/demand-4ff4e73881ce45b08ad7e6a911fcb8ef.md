# STATS-SVERIF-FIX-4 worker notes
Plan: extend tools/sverif/fresh_points.py to all 36 functions (route O from tools/oracle/formulas.py),
regenerate the TSV, add edge/error/property tests in tests/sverif.rs, and update the SKIPPED rows
of docs/sverif/report.md with yes/no plus evidence. Failing tests become #[ignore = "SVERIF F<n>: ..."].
