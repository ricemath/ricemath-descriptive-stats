Resolve the 27 Excel Office.js gaps using existing worksheet conventions.
Read repository rules and Excel coverage before choosing wrappers or technical exclusions.
Keep core Rust and the C header unchanged; regenerate the Excel gap list.
Run focused Excel, coverage, and page checks; the factory runs the full gate.
Excel guide excludes mutable running states; record summaries can spill numeric rows. Writing replay and coverage tests first.
New tests failed on missing summary bindings and coverage rows. Added three spill wrappers and 24 explicit technical exclusions; generating metadata and gap list next.
Built WebAssembly offline. Added replay of all summary fields from plain_api.tsv plus absent moments and invalid-input cases; checking guide examples and types.
All summary reference rows and worksheet examples passed. Extra test lint cannot resolve Node type declarations under the existing config; the gate lints src only. Running that exact source lint and all Excel tests.
Final: 39 Excel tests passed; strengthened four parity tests also passed in 226 ms, including row-major flattening and optional moments. TypeScript, source ESLint, metadata, manifest, page checks and language coverage passed. Exactly 27 gaps removed, zero added. Full gate deferred to factory as instructed; all task work is written.
