I will check the 23 COBOL interfaces against the existing copybooks, documentation, and replay tests.
I will add the missing CALL declarations and documentation in the existing COBOL style, retaining existing tests where sufficient.
I will regenerate the COBOL gap list and any affected generated pages, then run focused gate checks.
The full gate is reserved for factory validation as required by the session instructions.
The existing streaming replay covers several moment and weighted calls; version is already tested in rejected.cob. I added a regression test for all 23 documented CALL forms and started the focused C library build.
Added all 23 README CALL forms and sketch ABI records. Extended the streaming replay for standard deviation/error, both bias forms of skewness/kurtosis, and weighted scalar/merge/count operations; focused compilation and replay are running. mw-test attempted pytest-style collection on the Rust file, so focused Rust checks use cargo directly.
The Rust regression failed as expected on the stale COBOL gap list. The extended moment/weighted replay passed all 82 rows; next I am adding sketch replay, merge, skipped-input and bound checks before regeneration.
The expanded replay including sketches passes 82 rows. Regenerated the gap list and started shared-page and generator checks across all language folders; the complete COBOL static/shared suite is now running.
All static/shared COBOL programs pass, all requested generator checks pass, and page validation passes. The supplied base loses 47 COBOL gaps (24 from the merged prerequisite and this task's 23), with zero additions; final checks also verify clamped sketch results explicitly.
Focused Rust coverage and existing language/document tests pass. Clippy identified one std-versus-core import in the new test; corrected it and reran focused Clippy and Rust tests. Final static/shared COBOL replay is running after the clamped-bound assertions.
