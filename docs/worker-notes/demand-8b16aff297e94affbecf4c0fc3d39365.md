Implement the CPAN release workflow described in packet STATS-CPAN-PUBLISH-WORKFLOW.
Preserve the task file set and keep the CPAN upload gated to pushed version tags.
Update install documentation and the repository-only distribution test.
Run focused Perl checks, then the declared gate if available.
Focused `00-dist` passes; `20-docs` failed because the local C shared library was not built.
Next build the C API library, then rerun the focused Perl tests and gate.
Formatting created a backup file that the distribution test correctly detected as unlisted.
Removed that temporary backup; rerun focused tests and gate with the formatted test file.
- 2026-12-14T20:49:41Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: docs/worker-notes/demand-8b16aff297e94affbecf4c0fc3d39365.md, perl/t/00-dist.t.
Gate found README's new relative docs link violates the existing absolute-link check.
Changed its target to the repository docs/perl.md URL; rerun gate for final confirmation.
- 2026-12-14T20:51:12Z launcher: no commit for 60 s; 242 s elapsed. Files changed so far: README.md, docs/worker-notes/demand-8b16aff297e94affbecf4c0fc3d39365.md, perl/t/00-dist.t.
- 2026-12-14T20:52:13Z launcher: no commit for 60 s; 303 s elapsed. Files changed so far: README.md, docs/worker-notes/demand-8b16aff297e94affbecf4c0fc3d39365.md, perl/t/00-dist.t.
The gate passed Rust, C, Perl-adjacent, and no_std checks, then staticcheck could not write ~/.cache.
Next rerun with XDG_CACHE_HOME under /tmp so the read-only cache restriction does not block it.
- 2026-12-14T20:53:45Z launcher: no commit for 60 s; 395 s elapsed. Files changed so far: README.md, docs/worker-notes/demand-8b16aff297e94affbecf4c0fc3d39365.md, perl/t/00-dist.t.
- 2026-12-14T20:54:46Z launcher: no commit for 60 s; 456 s elapsed. Files changed so far: README.md, docs/worker-notes/demand-8b16aff297e94affbecf4c0fc3d39365.md, perl/t/00-dist.t.
The Go archive at HEAD is valid when written to a file; the prior streamed archive failed transiently.
Retrying the gate once more to obtain its required final GATE GREEN line.
- 2026-12-14T20:56:48Z launcher: no commit for 60 s; 578 s elapsed. Files changed so far: README.md, docs/worker-notes/demand-8b16aff297e94affbecf4c0fc3d39365.md, perl/t/00-dist.t.
- 2026-12-14T20:57:48Z launcher: no commit for 60 s; 638 s elapsed. Files changed so far: README.md, docs/worker-notes/demand-8b16aff297e94affbecf4c0fc3d39365.md, perl/t/00-dist.t.
The CPAN source and unpacked tarball smoke test passed; full Perl tests and lint checks also pass.
Final status: task code is complete, but tools/gate.sh cannot reach GATE GREEN because its Go archive pipe emits a truncated tar stream here.
