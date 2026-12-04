Implement the 16 remaining Excel custom functions within the named Excel files.
Read the plan, wrapper contracts, and existing Excel tests before writing failing tests.
Extend fixture replay coverage to require every non-callback f64 member.
Run focused Node tests and the project gate; record results and replay counts here.
Read wrapper contracts and existing tests; wrote part3.test.ts first with two inputs per new binding and module error cases. Replay currently skips 16 missing members.
The first test run failed on missing rank as expected; the wasm build was still running. Added all 16 documented thin bindings with option and workspace validation inside error mapping.
Extended replay argument decoding and required binding coverage, including a missing-rank regression check. The checked-in gate has no Excel steps; run Excel tsc/eslint/prettier and Node tests separately without editing the gate.
