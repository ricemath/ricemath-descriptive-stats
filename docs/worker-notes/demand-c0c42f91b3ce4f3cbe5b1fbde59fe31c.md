Plan: failing fact is golangci-lint cache mkdir permission denied (environment). Check gate.sh for golangci-lint use.
Edited gate.sh to fall back to writable GOLANGCI_LINT_CACHE
