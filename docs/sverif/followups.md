# Verification finding dispositions

This repair uses the existing exact-rational and mpmath oracle and the approved
numpy/scipy value calls. No external page was fetched and no mutation run was made.
The historical reports remain evidence of their respective checks, not current results.

| Finding or statement | Disposition | Proof or reason |
|---|---|---|
| F1 | repaired | Root exports and release scope were repaired previously; `tests/reexports.rs` checks the exports. |
| F2 | repaired | Public function docs state number forms and computation type; `cargo test --offline --locked -j 2 --doc` checks the examples. |
| F3 | repaired | `python/tests/test_fixture_replay.py::test_values_rows_within_bound` replays both fixture types through Python and the C library. |
| F4 | repaired | `tests/sverif.rs::fresh_points_f64_route_x` checks every available upstream row with the existing bound. The route X limitations below remain explicit; F8 covers the former binding sample gap. |
| F5 | repaired | `tests/buffers.rs` replays the generated scratch, order and out error rows. The original absence in values.tsv was superseded by buffers.tsv. |
| F6 | repaired | `docs/mutants/3-root-functions.md` accounts for all 1469 outcomes with zero not tested and reasons for misses; `tests/mutants_3_root_functions.rs` pins the tie-correction regression. This task performs no new mutation run. |
| F7 | repaired | The previously missing function examples were added; `cargo test --offline --locked -j 2 --doc` runs them. |
| F8 | repaired | `tools/sverif/fresh_points.py` now generates 853 rows, retaining all 354 original numeric rows. `tests/sverif.rs::fresh_binding_inputs_cover_ten_per_function` passes without ignore: each of the 36 functions has at least ten distinct input tuples. The same regression failed on the old data with 33 short functions. Route O, route X and rounded-input f32 checks retain their original bounds. |
| API tool | open | `cargo public-api --version` reports no such command. This optional tool check cannot be closed offline without an installed cargo-public-api; root-export tests and signature inspection remain available. No API completeness claim is inferred from the missing tool. |
| D2.20-D2.22 | open | The fresh stream has no route X column for correlation tests, weighted quantiles and corrected weighted variances. The current generator computes these with independent exact-rational/mpmath definitions, not numpy/scipy calls. Route O and property tests pass; a route X claim needs separately reviewed equivalent calls, option semantics and their generated values. This task does not label route O as route X. |
| D6.4 historical | repaired | The superseded no row describes the earlier missing examples; the repaired F7 examples run as doctests. |
| D7.7 historical | repaired | The superseded no row describes missing buffer errors; the repaired F5 uses `tests/buffers.rs` and tests/fixtures/buffers.tsv. |

The F8 data append uses a separate deterministic stream, six additional sample
pairs and four additional tables. Multiple output fields still count as one input.
The scale and k fields come from the existing oracle definitions: a wider tolerance
was not used to obtain a pass. The ten-input floor proves D5.15 sample coverage;
it does not claim the larger sample counts proposed elsewhere in dod.md.

Binding checks for the expanded stream are `capi/tests/replay.rs::fresh_points_replay`,
`node wasm/tests/replay.mjs` with the native fixture-results stream,
`go/replay_test.go::TestFreshPointsRustReplay`, and the Python replay named above.
C and wasm replay all 850 callable rows; Python and Go also check the three constants.
These checks compare C, wasm and Python bits with Rust, and Go with a one-ulp bound.

`tests/sverif_followups.rs::every_finding_has_evidence_or_a_reason` checks this
accounting at run time. It prints one skip line if docs/sverif is absent from the
unpacked crate; the numerical SVERIF tests still run from the packaged fresh file.
The full `tools/gate.sh` run is reserved for the factory in this task; focused
checks do not establish a green full gate on this head. No new grade is assigned.
