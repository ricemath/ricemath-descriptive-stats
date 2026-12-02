Implement weighted inverted-CDF quantiles within the authorized file set.
Read the plan and shared numeric helpers, then write failing Rust coverage first.
Generate exact reference rows with the new oracle and check both float types.
Run the focused tests and full gate, recording outcomes and any constraints here.
Read the plan, provenance, quantile implementation and existing weighted oracle pattern; added Rust properties first and confirmed the base fails because all three weighted APIs are missing. Next: generate reference rows and implement paired heap sorting and exact-product selection.
Implemented validated weighted APIs, in-place paired heap sort, FMA boundary comparison, exact-fraction generator, two generated tables and spec. Added oracle/error replay with mutation and signed-zero checks; running focused tests before lint and full gate.
Focused tests pass (5 tests, both floats); spec checker accepts 34 functions. Full gate reached clippy successfully, then lint baseline validation failed while generator formatting was being corrected; strict generator ruff now passes. Next rerun gate and confirm reproducible generated data.
Strict generator lint is clean and the gate now passes spec, formatting, clippy and lint checks. Added exact-product jump rows at binary p=0.1 and p=0.3 (W=10), so a rounded-product-only implementation cannot satisfy the oracle. Full workspace tests are running.
All default-feature workspace tests and doctests pass, including the expanded 162-row weighted oracle replay. The gate is checking validation-report parity and no_std next; no protected implementation or seed generator files were changed.
Validation report matches and both generated tables reproduce byte-for-byte on rerun. Focused tests still pass in 0.01s; waiting for the no_std gate build and final documentation/target checks.
Complete: tools/gate.sh exited 0 with final line GATE GREEN, including default/no_std tests, clippy, strict lint, spec checks, validation report, documentation and thumbv7em-none-eabihf build. Weighted tests replay 162 generated rows and all properties pass; base failure was demonstrated before implementation.
