Plan: read gate.sh notebook step, fix stale check (tests/notebook_tools.rs), run focused tests only.
Fixed rustfmt in tests/notebook_tools.rs (review finding). Lib .so not built; building capi release for focused test.
Focused tests pass (notebook_tools 3/3). Committing. Last line.
gen_notebook: ruff-clean, exec replaced by InteractiveInterpreter, output bytes identical. Next: check_notebook lint, noqa removal done.
Last: lint fixes done; notebook_tools 3/3 and lint_standard 2/2 pass. Committed; stopping.
