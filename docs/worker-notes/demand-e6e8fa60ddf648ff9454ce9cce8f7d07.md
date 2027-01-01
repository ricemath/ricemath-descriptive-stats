Task: add fixed-seed statistical module laws where existing tests lack them.
Inspect the six modules, existing randomized tests, and documented accuracy.
Write only the law test, changelog part, and required worker notes unless a law exposes a core fault.
Run focused Rust tests, formatting, and clippy; leave the full gate to the factory.
Verified checkout-local CodeGraph status; index has no symbols, so use repository files as fallback.
Created required module-coverage guard first; it must fail until the six module laws exist.
- 2027-01-01T02:39:53Z launcher: no commit for 60 s; 122 s elapsed. Files changed so far: docs/worker-notes/demand-e6e8fa60ddf648ff9454ce9cce8f7d07.md, tests/module_laws_1.rs.
Coverage guard failed as intended, naming anova. Existing module tests replay fixtures or use fixed examples, not seeded laws.
Wrote eight seeded laws across all six modules, including ties, rectangular integer tables, variable lengths, and support endpoints. Running focused tests before adding broader identities.
Added categorical identities, censored reflection, reciprocal Fisher intervals, and histogram unit changes. No implementation fault found in the first focused run.
All twelve module laws plus coverage guard are written. Checking strict all-target clippy and the interval tolerance source before final validation.
Strict all-target clippy passed. Matched Fisher reciprocal tolerance to the existing 128-epsilon contract; added remaining weighted-histogram and censored-test identities.
Added the changelog part and ran the parts writer once. Final formatting and workspace clippy checks now cover the completed law file.
All 15 focused tests passed in 1.72 seconds, including 14 laws with 2,000 cases each. No core source changes or lint exceptions were needed.
Workspace all-target clippy and formatting passed; lint standard remains unchanged. Reviewing final file scope and diagnostic messages.
Improved failure diagnostics: unexpected errors now print the generated input as well as assertion failures. Re-running focused validation after this final test-only change.
Final default-feature run: 15 passed, zero failures or ignored tests, 2.01 seconds. Formatting, workspace all-target clippy with warnings denied, lint-standard check, and diff whitespace check passed. Full gate remains assigned to factory.
Completed all six modules: 14 seeded laws and one coverage guard; final no-default-features run also passed all 15 tests. No implementation faults found; ready for factory full-gate validation.
