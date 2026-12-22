Recheck the SVERIF report after the merged fix rows, using existing evidence and focused tests.
Read the project plan, provenance rules, verification definition, report and follow-ups first.
Update only the authorized verification documents or tests when the evidence requires it.
Run the focused SVERIF tests and the configured gate; record unresolved checks without inventing evidence.
Found the completed mutation record and fresh-point readers in all four bindings; started focused SVERIF/mutation tests and the configured gate before changing the report.
Focused tests passed: 42 SVERIF tests and the mutation regression, with zero ignored. Regenerating the allowed fresh-point file and retrying formerly missing tools; the full gate is still running.
Fresh regeneration changed only the date header: 354 rows, 276 route-X values. Found F8 still lacks the ten distinct inputs per function required by D5.15 (33 functions below ten); added a focused coverage regression before recording it as an ignored open finding.
The new D5.15 regression failed as expected in 0.01 s, listing 33 undersampled functions. Kept it ignored with an explicit F8 reason; grade B will remain, with one tests-only R4 generator follow-up. cargo-public-api is absent; cargo-llvm-cov is installed and its check is running.
Updated the report and replaced five stale R3 rows with one R4 tests-only follow-up. Coverage retry succeeded (42 passed, one F8 ignore; 93.71% line coverage for SVERIF alone). Waiting for the broad gate and collecting final binding replay counts.
Final focused SVERIF run passed 42 tests with the single documented F8 ignore; C replay passed 351 callable rows in 0.04 s. Formatting/diff checks pass; collecting the Go count while the gate continues.
Go fresh replay passed all 354 rows within one ulp in 1.49 s. Compared the final task diff with the original base: only the five permitted verification files/notes changed; all protected paths have an empty diff.
The gate passed Rust tests, docs, no_std, Go lint and Go race tests; it is completing cross builds and binding checks. The final report retains grade B solely for F8 sampling.
The first gate stopped at the standalone-Go archive pipe with a tar-format error. A direct git archive retry produced a valid tar; retrying the unchanged full gate to test whether the streaming failure was transient.
- 2026-12-22T21:08:01Z launcher: no commit for 60 s; 374 s elapsed. Files changed so far: docs/sverif/followups.md, docs/sverif/report.md, docs/worker-notes/demand-fab1b0ddcca94eafb378988a53cbae4c.md, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv.
Isolated the gate archive problem: the launcher git wrapper truncates binary output when piped, while the system git archive pipe validates. The project gate is unchanged; the next run will use the system executable only for its read-only archive command.
- 2026-12-22T21:09:32Z launcher: no commit for 60 s; 464 s elapsed. Files changed so far: docs/sverif/followups.md, docs/sverif/report.md, docs/worker-notes/demand-fab1b0ddcca94eafb378988a53cbae4c.md, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv.
The retry reproduced the launcher archive-pipe fault. Running the unchanged gate with an archive-only shell function selecting system Git; all other commands keep the normal environment.
The archive-only workaround passed the standalone Go check; the unchanged gate is now checking Ada and the remaining bindings. No protected implementation file has changed.
Wasm fresh replay passed 351 callable rows with equal Rust bits. The gate then hit a read-only default npm cache; rerunning with npm_config_cache under target/sverif-cache, retaining the archive-only system-Git workaround and the unchanged gate.
The final gate retry is running with all cache folders inside target; report evidence records the launcher archive and npm cache issues explicitly. No source or gate changes were needed.
The cache-adjusted gate remains in progress; final report and R4 follow-up are written. Waiting for final binding and package checks before closing the verification row.
The final gate passed wasm replay and npm package examples with the local cache; Python binding build/replay and remaining packaging checks are running.
Python package tests passed (144 passed, two skipped); the abi3 wheel built successfully. The gate is checking installed-wheel replay and the remaining bindings.
Installed-wheel tests passed (15 passed). The launcher find wrapper inserted truncation-marker text into Perl filenames; final retry selects system find as well as system git archive, without changing or skipping any project gate step.
All four fresh-point binding comparisons now have passing evidence; the last retry is checking the entire gate with only the documented local-cache and read-only tool-wrapper adjustments.
Final gate retry has passed Rust/no_std and Go checks again; waiting for downstream binding/package checks. The only open report finding is the ten-input coverage gap, backed by its ignored regression.
Python package tests passed again in the final retry; continuing installed-wheel, Perl and remaining gate checks with unmodified project files.
The final gate passed installed-wheel and Perl checks and reached MATLAB/Octave; the system-find adjustment resolved the malformed filename stream.
The gate reached Octave and exposed its package test requirement for output outside the checkout, conflicting with the global target TMPDIR. Retrying with only Octave given a separate run-local external temporary directory; the gate, tests and implementation remain unchanged.
The Octave-scoped temporary-directory retry is running. All four fresh binding replays and the final SVERIF focused tests already pass; no numerical fix is part of this row.
The final retry is progressing with the documented environment adjustments. Keeping the report at B and retaining the ignored F8 sampling regression; waiting for the complete gate result.
- 2026-12-22T21:23:11Z launcher: no commit for 60 s; 1284 s elapsed. Files changed so far: docs/sverif/followups.md, docs/sverif/report.md, docs/worker-notes/demand-fab1b0ddcca94eafb378988a53cbae4c.md, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv.
Python fresh replay again reported 354 identical-bit rows in the final retry. Waiting for Octave and the final gate steps with its separate temporary directory.
Perl passed 135 tests; MATLAB style, lint and generated-file checks passed. The retry is checking the MEX gateway before the package test that previously rejected an in-checkout temporary directory.
MATLAB/Octave passed after the process-scoped temporary-directory adjustment. The gate is running XLL cross-build/static checks; no implementation or test fixes were required.
The complete unchanged gate exited 0 with last line GATE GREEN, including the XLL Wine harness. Recording final evidence and checking the diff against the original base; report grade remains B for F8 alone, with one R4 follow-up and one explicitly ignored regression.
Complete: final diff checks passed, protected paths are unchanged, the gate ended GATE GREEN, and the report/follow-up record the remaining B-grade sampling finding with its demonstrated failing regression.
