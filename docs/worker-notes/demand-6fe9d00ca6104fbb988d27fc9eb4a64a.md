Port the four Fisher and Mann–Whitney functions into the Go package using the repository Rust definitions.
Write fixture replay and behavior tests first, then implement within the four assigned Go files.
Preserve validation order and numerical operations, and run focused Go tests followed by tools/gate.sh.
Only the required worker notes are outside the assigned Go file set; no Git writes will be made.
Read the Rust algorithms, fixture headers, and Go replay helpers; the packet row counts exclude error rows, so tests will assert actual total and error counts separately.
- 2026-12-02T19:01:55Z launcher: no commit for 61 s; 91 s elapsed. Files changed so far: docs/worker-notes/demand-6fe9d00ca6104fbb988d27fc9eb4a64a.md.
Added replay and property tests before implementation; checking the missing-symbol failure, then porting the fixed-margin ratios and Gaussian-binomial recurrence without dependencies.
The tests failed on the expected undefined public functions before code was added. Implemented all four ports in 687 formatted lines including tests; focused race tests are running.
Completed all Rust property-test ports, including the three conditional-odds tables. Focused tests and the full gate are compiling; fixtures remain untouched.
Focused run passed all numerical and property checks but exposed my mistaken replay count assertions: helper totals already include errors. Corrected totals to 76/73 Fisher and 122/116 Mann–Whitney; packet totals 198/189 are correct. Odds files contain 27 rows each.
Focused race tests now pass: all 198/189 main fixture rows and all conditional-odds fixture rows, with all requested property ports. Formatting tools applied; checking Go lint while the gate finishes Rust builds.
Go lint found one integer-conversion warning and one test-expression simplification. Changed the exact-count helper to unsigned counts and simplified the assertion; no suppression or baseline edit.
Go lint passes with zero issues using a writable temporary cache. Full gate has passed standard and no_std Rust replay suites; awaiting documentation and Go integration checks.
The gate passed Rust, docs, microcontroller build, Go build/vet and formatting, then staticcheck failed writing its default read-only cache. Rerunning the unchanged gate with temporary writable cache environment variables.
Reviewed final arithmetic and validation order against Rust; all requested properties are present, total Go addition is 693 lines, and no dependencies or fixture changes were made. The cache-adjusted full gate is still running.
The cache-adjusted gate passed Go staticcheck/golangci-lint and the complete race-test suite; cross-platform builds are the final pending check.
Finished: tools/gate.sh exited 0 with final line GATE GREEN, including Go cross builds and big-endian vet. All four functions, fixture replays and Rust property-test ports are complete; no tests omitted and no Git writes performed.
