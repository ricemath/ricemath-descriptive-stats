Address the reported pyright failure in the Python thread comparison test.
Read the repository plan and rules, then narrow dataclass instances safely.
Run focused Python checks and the declared repository gate to verify the change.
Keep the repair within the authorized files and leave git writes to the launcher.
Reproduced the astuple type error; added an assertion excluding class objects before dataclass conversion. Ruff and focused pyright checks pass; verifying Python tests and the gate next.
Refined the narrowing: pyright requires the instance assertion after is_dataclass, not before it. The final code passes pyright and Ruff; the initial Python suite passed 102 tests in 13.31 s, and the full gate is running on the final code.
The gate passed Rust checks but stopped because staticcheck tried to write its cache outside the writable workspace. Retry with XDG_CACHE_HOME in /tmp; no repository configuration changes are needed.
The cache override cleared staticcheck (zero issues); Rust checks and Go race tests pass. The gate is continuing through cross builds and language bindings.
- 2026-12-03T17:29:51Z launcher: no commit for 61 s; 212 s elapsed. Files changed so far: CHANGELOG.md, PLAN.md, README.md, docs/python.md, docs/worker-notes/demand-7d503970fd834fafaaed26b106e92eb8.md, python/examples/example.py, python/tests/test_example.py, python/tests/test_threads.py.
Finished: pyright reports zero errors, Ruff passes, and the full gate exits zero with GATE GREEN. Its final-code Python suite passes all 102 tests in 12.38 s; the repair is ready for launcher capture.
