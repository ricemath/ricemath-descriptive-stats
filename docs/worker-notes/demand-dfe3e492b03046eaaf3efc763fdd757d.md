Task: remove the reported err shadow in go/streaming_quantiles.go without changing behavior.
Read repository rules, inspect the exact site and existing baseline before editing.
Run focused Go formatting, vet, lint and tests plus relevant repository lint checks.
Leave the full gate to the factory as required by this session's budget instructions.
Renamed Density's inner err to countErr; no arithmetic or signature change. The Go file has no Rust lint baseline entry, so no matching count exists to lower. Go vet/tests, golangci-lint and workspace clippy are running; lint inventory and fixture integrity checks passed.
