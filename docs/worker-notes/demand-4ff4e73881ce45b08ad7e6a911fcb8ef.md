# STATS-SVERIF-FIX-4 worker notes
Plan: extend tools/sverif/fresh_points.py to all 36 functions (route O from tools/oracle/formulas.py),
regenerate the TSV, add edge/error/property tests in tests/sverif.rs, and update the SKIPPED rows
of docs/sverif/report.md with yes/no plus evidence. Failing tests become #[ignore = "SVERIF F<n>: ..."].
- 2026-12-07T10:03:49Z launcher: no commit for 60 s; 92 s elapsed. Files changed so far: docs/worker-notes/demand-4ff4e73881ce45b08ad7e6a911fcb8ef.md.
- 2026-12-07T10:05:21Z launcher: no commit for 60 s; 184 s elapsed. Files changed so far: docs/worker-notes/demand-4ff4e73881ce45b08ad7e6a911fcb8ef.md, tools/sverif/fresh_points.py.
- 2026-12-07T10:06:22Z launcher: no commit for 60 s; 245 s elapsed. Files changed so far: docs/worker-notes/demand-4ff4e73881ce45b08ad7e6a911fcb8ef.md, tools/sverif/fresh_points.py.
- 2026-12-07T10:07:23Z launcher: no commit for 60 s; 306 s elapsed. Files changed so far: docs/worker-notes/demand-4ff4e73881ce45b08ad7e6a911fcb8ef.md, tools/sverif/fresh_points.py.
- 2026-12-07T10:08:27Z launcher: no commit for 61 s; 370 s elapsed. Files changed so far: docs/worker-notes/demand-4ff4e73881ce45b08ad7e6a911fcb8ef.md, tools/sverif/fresh_points.py.
- 2026-12-07T10:10:29Z launcher: no commit for 60 s; 492 s elapsed. Files changed so far: docs/worker-notes/demand-4ff4e73881ce45b08ad7e6a911fcb8ef.md, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
- wrote tests/sverif.rs (36-function call table + D-statement tests); running cargo test next
- sverif 38 tests pass; running gate
- clippy fixed; gate run next, then report
- 2026-12-07T10:14:32Z launcher: no commit for 60 s; 735 s elapsed. Files changed so far: docs/worker-notes/demand-4ff4e73881ce45b08ad7e6a911fcb8ef.md, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
- 2026-12-07T10:15:33Z launcher: no commit for 60 s; 796 s elapsed. Files changed so far: docs/worker-notes/demand-4ff4e73881ce45b08ad7e6a911fcb8ef.md, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
- 2026-12-07T10:16:33Z launcher: no commit for 60 s; 856 s elapsed. Files changed so far: docs/worker-notes/demand-4ff4e73881ce45b08ad7e6a911fcb8ef.md, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
- 2026-12-07T10:17:34Z launcher: no commit for 60 s; 917 s elapsed. Files changed so far: docs/worker-notes/demand-4ff4e73881ce45b08ad7e6a911fcb8ef.md, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
- 2026-12-07T10:18:35Z launcher: no commit for 60 s; 978 s elapsed. Files changed so far: docs/worker-notes/demand-4ff4e73881ce45b08ad7e6a911fcb8ef.md, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
- ruff D401 fixed; updating report
- report updated (F5, F6 new); final gate run
- 2026-12-07T10:21:07Z launcher: no commit for 60 s; 1130 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-4ff4e73881ce45b08ad7e6a911fcb8ef.md, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
- 2026-12-07T10:22:07Z launcher: no commit for 60 s; 1190 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-4ff4e73881ce45b08ad7e6a911fcb8ef.md, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
- 2026-12-07T10:23:08Z launcher: no commit for 60 s; 1251 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-4ff4e73881ce45b08ad7e6a911fcb8ef.md, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
- 2026-12-07T10:24:09Z launcher: no commit for 60 s; 1312 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-4ff4e73881ce45b08ad7e6a911fcb8ef.md, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
- 2026-12-07T10:25:09Z launcher: no commit for 60 s; 1372 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-4ff4e73881ce45b08ad7e6a911fcb8ef.md, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
- 2026-12-07T10:26:10Z launcher: no commit for 60 s; 1433 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-4ff4e73881ce45b08ad7e6a911fcb8ef.md, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
- 2026-12-07T10:27:11Z launcher: no commit for 60 s; 1494 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-4ff4e73881ce45b08ad7e6a911fcb8ef.md, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
- 2026-12-07T10:28:11Z launcher: no commit for 60 s; 1554 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-4ff4e73881ce45b08ad7e6a911fcb8ef.md, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
- gate GREEN, 38 sverif tests pass; done
