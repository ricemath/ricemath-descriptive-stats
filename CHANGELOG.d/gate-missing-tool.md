# Gate stops on a missing tool

- `tools/gate.sh` checks all tools in its first seconds with `require_tools`, prints `MISSING TOOL: name` for each missing one and exits 1. The Ada, ARM64 and XLL steps no longer print SKIPPED.
