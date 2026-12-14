I will reproduce the README Excel-link failure and inspect the reported version mismatch.
I will make the smallest correction supported by the repository rules and existing tests.
I will run focused checks and the declared project gate, recording results here.
The named Node regression passes: README already has one Excel-guide link after the supplied merge. The version check also passes; the reported mismatch is not present. Next I will run the full gate without changing passing code or tests.
All five focused documentation checks pass, including page section order and the complete Excel function index. The gate has passed version, pages, fixtures, specs, Rust formatting, clippy and lint-standard checks; it is continuing through bindings.
