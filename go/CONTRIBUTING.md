# Contributing

The Go code is a port. The behaviour comes from the Rust crate and from spec/ of this repository. A change starts there.

## Test

- In go/, run `go test ./...`.
- For everything, run `tools/gate.sh` in the repository root. The last line must be `GATE GREEN`.

## Format and lint

The gate runs `gofumpt`, `goimports`, `go vet`, `staticcheck` and `golangci-lint`. The file .golangci.yml in this folder sets the lint rules. The gate sets `GOPROXY=off`, so use no network.

## Fixtures

The files in go/testdata/fixtures are copies of tests/fixtures. The gate checks this. Do not edit them by hand.

## Problems

Report problems at https://github.com/ricemath/ricemath-descriptive-stats/issues.
