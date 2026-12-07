# Worker notes: STATS-SVERIF-FIX-R2-2 (fixture rows for slice errors)

Plan: follow the owner answer (Option 2). Add a generator in tools/oracle/ that writes
tests/fixtures/buffers.tsv with InvalidInput:scratch, :order and :out rows, list it in the
MANIFEST, and replay it in Rust only (tests/common/mod.rs + tests/buffers.rs). Keep gate green.

- Read AGENTS.md, oracle layout, MANIFEST and common replay code.
- gen_buffers.py + check_fixtures.py header list done; buffers.tsv 36 rows; next: Rust replay
- tests/buffers.rs + common::replay_buffers pass (f64, f32); next: gate
- dead_code in other test files: moved replay loop to tests/buffers.rs, common keeps read/error_ok pub(crate); clippy clean; running gate
