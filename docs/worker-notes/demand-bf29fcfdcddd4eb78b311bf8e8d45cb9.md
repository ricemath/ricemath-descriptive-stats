I will check the repository plan and Go APIs for the 25 requested running-statistics functions.
I will reuse existing methods where they implement the C-header functions, and record their names in coverage documentation.
I will add any missing implementation and replay coverage, regenerate the Go gap list, and run focused checks.
The full gate is reserved for factory validation by the session instructions.
The Go API already implements 24 operations under method names; the weighted slice method is absent. I added failing mapping and weighted-slice tests before implementation.
The new weighted-slice test failed to compile as expected. Implemented the method, added all 25 mappings and README contracts, and extended moments replay to standard deviation and standard error.
Coverage checker now passes with all 25 requested names removed. Focused Go streaming checks are running; checking shared pages and every binding generator for required synchronization.
Focused streaming tests passed (0.536s); shared-page validation and C, Kotlin, PHP, Swift, C#, MATLAB and number-form generator checks all passed without generated changes.
The full Go package tests pass; bibliography, shared text, parts and gap-regression checks pass. Formatting and vet reruns use the Go folder directly. Lint checks need writable cache overrides in this sandbox.
Go lint found the existing moments replay helper exceeded complexity after adding spread checks; extracted those assertions into a separate helper without adding an exception. Standalone-module and race tests are running.
Standalone Go module tests passed (4.634s), staticcheck passed with a writable cache, and the notebook generator check passed using the existing debug C library. Final lint and focused tests are checking the extracted helper.
Finished: all 25 mappings are documented, weighted PushSlice and replay/error coverage are written; full Go tests, standalone tests, focused race tests, vet, staticcheck, golangci-lint (0 issues), formatting, pages and generator checks pass. The full gate was not run under session instructions and remains for the factory.
