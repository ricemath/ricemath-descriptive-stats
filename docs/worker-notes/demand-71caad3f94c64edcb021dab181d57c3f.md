Implement the six-file Perl distribution scaffold and strict lint configuration.
Add all Perl gate stages without changing existing stages, and the authorized AGENTS quality rule.
Start with distribution tests, verify their failure before implementation, then run focused checks and the full gate.
Leave git writes to the launcher; keep changes within named task paths plus this required record.
Distribution test failed before implementation because MANIFEST was absent; scaffold and lint configs now written. Next: add gate stages and run focused checks.
