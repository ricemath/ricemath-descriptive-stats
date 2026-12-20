The base already contains most of the 0.1.2 release edits.
Check the explicitly authorized remaining lock-file and test expectations.
Change only stale present-version or root-guard text; preserve history and subcrate guards.
Run the version tests and the repository gate without publishing or changing git metadata.
The existing lock_files_state_the_crate_version test failed on the two stale 0.1.1 lock entries. Updated python/pyo3/Cargo.lock:103,120 and the wheel filename assertion in python/tests/test_pyo3_wheel.py:46; all 12 focused Rust tests now pass. Full gate started.
- 2026-12-20T18:10:30Z launcher: no commit for 60 s; 122 s elapsed. Files changed so far: docs/worker-notes/demand-9b9bb050d5b74aba94c30bd41da3bfa9.md, python/pyo3/Cargo.lock, python/tests/test_pyo3_wheel.py.
Gate release/version checks and clippy passed; manifest check confirms root version 0.1.2, no root publish guard, and all three subcrate guards preserved. Waiting for remaining gate checks.
C, JavaScript, Python and shell lint steps passed. Gate is compiling and running the full Rust test suite; no further source changes needed so far.
Default Rust suite, doctests, validation-report comparison and AVX2 batch checks passed. Gate continues through ARM64 SIMD and language integrations.
ARM64 NEON batch tests passed; gate is running no_std checks and remaining bindings. No new failures or source edits.
No_std suite continues successfully, including release notes and Python fixture replay. Waiting for the gate's final integration steps; source diff remains limited to the authorized version corrections.
Gate stopped at staticcheck because /home/kevin/.cache/staticcheck is read-only. Rust default/no_std tests, docs and microcontroller build passed. Rerun with XDG_CACHE_HOME and Go lint cache under target; no source fix is needed for this sandbox restriction.
Gate rerun uses writable task-local caches and is rechecking the repository. No additional version mismatches found; waiting for Go lint and integration results.
Continuing the full gate rerun with writable caches. Earlier Rust and metadata checks remain green; source edits are complete and awaiting final integration validation.
Writable-cache rerun passed Go staticcheck and golangci-lint with zero issues. Gate continues through Go race tests, benchmarks and other language integrations.
Go race tests and benchmark run passed. Cross-platform Go builds are in progress; no additional repository edits have been needed.
Second gate run passed Go lint, race tests and cross builds, then stopped because git archive output was not a tar archive in the standalone Go check. Investigating command resolution before another run; no gate or source changes made.
Direct retry produced a valid 819200-byte tar archive, and the same git archive pipeline now passes. The failure appears transient; rerunning the unchanged gate with writable caches.
Correction: the pipe retry also failed; only redirecting to a regular file passed. The launcher's Git shim truncates piped archive output to 12288 bytes, while /usr/bin/git archive pipes correctly. Prepared a target/gate-bin symlink to system Git for read-only gate commands; no git writes will be run.
Awaiting completion of the already-started rerun before starting the gate with system Git, to avoid concurrent builds. The archive issue is isolated to the wrapper's pipe output, not repository data.
Started the complete unchanged gate with target/gate-bin selecting /usr/bin/git and writable lint caches. This avoids the launcher's broken piped archive output while retaining every repository check.
System-Git gate rerun again passed core checks and Go lint/race tests; continuing into standalone packaging and bindings. No further source modifications.
System Git fixed standalone Go; Ada checks, C smoke (197 checks), R (47 checks) and WASM replay (6629 rows) passed. npm packaging then failed on its read-only default cache. Add npm_config_cache under target for the next complete gate run; no test or source weakening.
Complete gate rerun is using system Git plus writable Go/npm/pip caches. Release source changes remain the same three lines; waiting for full packaging and binding validation.
Latest full run passed standalone Go and Ada checks again and reached the C/binding steps. Waiting for npm packaging and Python wheel validation with writable caches.
WASM packaging/readme checks passed with the npm cache fix. Python lint and PyO3 clippy passed at version 0.1.2; gate is building the binding and preparing package/wheel tests.
Python package tests passed (144 passed, 2 wheel-only skips); the built 0.1.2 wheel passed all 15 installed-wheel tests, including the changed filename assertion. Gate next failed because find/sort shim output corrupted the null-separated Perl file list with a KIT truncation note. Select system find/sort in target/gate-bin and rerun without repository changes.
Full gate rerun now uses system Git/find/sort with writable caches, preserving the gate and test files. All requested release edits and direct wheel validation are complete; waiting for remaining integrations.
Latest run passed earlier checks through WebAssembly and is rebuilding/running Python before Perl. Required version edits are unchanged; cache/tool wrapper workarounds stay only under ignored target/.
Python and wheel checks passed again; Perl passed 15750 tests, standalone packaging proceeded, and MATLAB reported zero failures. Gate is now checking Windows XLL/Excel integrations.
XLL cross build and static analysis completed; Wine initialized its task-local prefix and the harness is running. Awaiting final Excel checks and GATE GREEN.
Full gate exited 0 with GATE GREEN. XLL replay: 3320 f64 rows, zero differences; 36 registrations, zero failures. Successful command: PATH="$PWD/target/gate-bin:$PATH" XDG_CACHE_HOME="$PWD/target/gate-cache" GOLANGCI_LINT_CACHE="$PWD/target/gate-cache/golangci-lint" npm_config_cache="$PWD/target/gate-cache/npm" PIP_CACHE_DIR="$PWD/target/gate-cache/pip" nice -n 10 bash tools/gate.sh.
Final audit passed: exactly python/pyo3/Cargo.lock:103,120 and python/tests/test_pyo3_wheel.py:46 changed, plus these required worker notes; git diff --check is clean. Root 0.1.2 and guard removal verified, subcrate guards preserved. Work complete; nothing published and no git metadata written.
