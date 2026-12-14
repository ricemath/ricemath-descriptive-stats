Continue the existing scalar batch API implementation and preserve its acceptance criteria.
Read the project rules and inspect the batch tests and fixture helpers.
Resolve the retained lint findings without weakening lint rules or changing fixtures.
Run focused Rust tests, then tools/gate.sh, and record the outcome.
Reproduced all 17 unused-helper warnings; replaced the custom fixture loop with common::replay so batch results also receive the O/X checks, without changing shared helpers.
Focused batch tests pass (5 tests, 0.56 s), and Clippy for the batch target passes with warnings denied; full gate is running and has passed pages, fixtures, specs, and formatting.
