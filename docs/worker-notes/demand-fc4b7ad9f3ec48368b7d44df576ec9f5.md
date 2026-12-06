Read the repository plan and XLL implementation to keep the document accurate.
Add the harness document check first, including examples and registered names.
Write the XLL guide and the single README binding link within the assigned scope.
Run focused checks and tools/gate.sh; record results and any host limitations.
Added docs.c and included it in the fixed harness build; started the gate before creating the missing guide to prove the new check fails.
Focused cross-compiler check found MinGW printf does not accept %zu here; changed document line counters to unsigned. Checking clang-tidy while the gate builds prerequisites.
The cross-compiler now accepts the checker. The guide will reuse the existing binding's argument definitions, with XLL-specific row outputs, memory behavior, build and unsigned installation instructions.
Wrote the complete XLL guide and the single README bullet. The gate is still running; missing-document and mutation checks will temporarily change only the guide and restore it after each harness run.
clang-tidy requested checked fseek instead of rewind and flagged the intentional C inclusion. Used checked fseek and the permitted narrow NOLINT comment explaining the fixed gate build.
README comparison shows exactly the requested one-line bullet. The guide covers all 36 IDs and distinguishes XLL row spills from the Office.js column spills; full-gate compilation continues.
The first gate stopped at the lint baseline because the intentional include exception was new. Removed that exception and am checking an explicit translation-unit include macro; no baseline or gate changes are permitted.
Built the Windows Rust static library successfully and started the focused DLL/harness build. Testing document checks next, including missing guide, edited example and missing function row.
Confirmed the checker counts every C lint suppression against tools/lint/baseline.txt. The allowed files cannot resolve the fixed gate's C-include warning and the zero-exception baseline together; preparing a scoped owner question after focused validation.
The focused link needed the actual Rust native libraries (including synchronization), not the gate's fallback; rebuilt with cargo's reported list. Final strict C compilation and wine validation are running with the narrow include exception retained for owner review.
Final: guide, README bullet and checker are written. Strict MinGW compilation/linking, clang-tidy and cppcheck pass with the narrow include suppression. The full gate failed the lint baseline; the same final failure is reproduced by check_lints.py. Wine cannot start because /run/user/1000/wine is read-only, even with a workspace XDG_RUNTIME_DIR. Runtime example, missing-document and mutation checks remain unverified. NEEDS_OWNER.json requests permission to compile docs.c separately in the gate (recommended), or to amend the exception baseline rule. No protected project files or git metadata were changed by this worker.
