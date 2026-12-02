I will inspect the existing Fisher and Mann–Whitney Go port and the repository rules.
This attempt addresses the post-check finding: reduce the four task files to at most 400 added lines.
I will preserve the numerical methods and test coverage, then run focused Go tests and the project gate.
The existing port is 693 lines. I identified duplicate Fisher probability walks and will share the traversal; fixture and error replays remain mandatory, with property ports omitted only as needed for the 400-line cap.
The baseline focused race tests passed. The shared traversal now keeps Fisher rounding and conditional log-space weights separate; I am reducing validation duplication and test harness code next.
Shared tail selection now serves both exact and normal Mann–Whitney probabilities. All fixture replays will be retained; the line cap requires omitting property-test ports, which I will name in the final answer.
- 2026-12-02T19:13:15Z launcher: no commit for 60 s; 304 s elapsed. Files changed so far: docs/worker-notes/demand-6fe9d00ca6104fbb988d27fc9eb4a64a.md, go/fisher.go, go/fisher_test.go, go/mann_whitney.go, go/mann_whitney_test.go.
Focused race replays pass for both precisions; the four task files are now below 400 lines. I am running the full gate and checking the final scope.
The gate passed Rust, fixture, formatting, build and vet checks, then hit a read-only staticcheck cache. I will rerun the declared gate with writable temporary cache locations.
Complete: four Go files total 388 lines (398 including these notes); focused race tests and the full gate pass, ending GATE GREEN. Property ports omitted under the packet budget exception: Fisher transpose_and_row_swap, inclusive_tails_and_two_sided_bound, zero_cells_and_equal_probabilities, count_limits_and_overflow; odds_ratio properties; Mann–Whitney symmetry_and_shift, exact_distribution_is_a_probability, invalid_and_degenerate_inputs.
