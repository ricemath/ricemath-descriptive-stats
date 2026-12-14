I will reproduce the README Excel-link failure and inspect the reported version mismatch.
I will make the smallest correction supported by the repository rules and existing tests.
I will run focused checks and the declared project gate, recording results here.
The named Node regression passes: README already has one Excel-guide link after the supplied merge. The version check also passes; the reported mismatch is not present. Next I will run the full gate without changing passing code or tests.
All five focused documentation checks pass, including page section order and the complete Excel function index. The gate has passed version, pages, fixtures, specs, Rust formatting, clippy and lint-standard checks; it is continuing through bindings.
The full Excel documentation suite, including its runnable example, passes. The gate passed Rust tests in both modes but stopped because staticcheck cannot write its default cache outside this checkout. I will rerun with XDG_CACHE_HOME under target; no repository check will be changed.
The rerun continues with the workspace cache. All six Excel documentation tests pass, and Rust and C binding tests observed so far pass. No source or test correction is needed for the reported failure on the merged checkout.
The workspace cache resolved staticcheck; Go lint, race tests, benchmarks and cross builds passed. The gate now stops at its unchanged git-archive export step because tar receives invalid archive data. I will check the command environment before deciding whether a repository change is justified.
The launcher git shim returned an incomplete binary archive. The same read-only archive command through /usr/bin/git validates with tar. I will run the unchanged gate with system Git first in PATH and the writable workspace cache.
