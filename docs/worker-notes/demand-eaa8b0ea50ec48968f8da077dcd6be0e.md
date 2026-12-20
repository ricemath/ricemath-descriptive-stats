I checked the repository rules and confirmed the requested release changes are not on the base.
I will apply only the specified release metadata, documentation, and matching test expectations.
I will first demonstrate the new README assertion failing, then run the focused check and repository gate.
No publishing or Git writes will be performed.
Completed the release edits; preserved the unrelated historical Perl version mention. The initial gate caught the unfinished version edits; rerunning now.
Focused README tests passed (9/9); reviewed the base diff and confirmed the requested release edits, with required worker notes as the only extra file. The full gate is running.
Rust lint and release consistency checks passed; the full gate has reached the Rust tests. Diff review found an existing wheel filename regex outside the enumerated edits; waiting for the actual gate outcome before deciding whether it blocks completion.
Stopped at the exact-scope boundary: the gate failed version_tree::lock_files_state_the_crate_version on the unlisted Python lockfile. Recorded an owner question about that lockfile and the unlisted old wheel filename regex; all requested edits and nine README tests are complete.
