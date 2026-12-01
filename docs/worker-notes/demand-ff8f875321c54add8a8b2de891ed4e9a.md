Implement robust scale from the repository definitions, without changing the plan.
Add replay tests first and verify missing functions fail compilation.
Implement allocation-free MAD, normal MAD, Sn and Qn using caller scratch.
Run property tests and the configured gate; preserve fixtures and shared code.
Replay tests fail with unresolved imports as required; CodeGraph has zero indexed files, so named source files were read directly. Next implement definitions and property checks.
All eight f32/f64 replay tests pass with required row counts. Added shift, negative scale, permutation, outlier, consistency-constant and input/scratch properties; next run gate.
First complete gate was green. An added extreme-outlier regression exposed derived infinity being rejected as input; saturating unselectable MAD distances preserves the median. Selected Sn/Qn overflow already returns NoValue.
Complete: 17 scale tests pass, including all replay counts and extreme-distance regressions; final tools/gate.sh exits 0 with GATE GREEN, including no_std and thumb target. Only scale module, scale tests, spec status and required worker notes were edited.
