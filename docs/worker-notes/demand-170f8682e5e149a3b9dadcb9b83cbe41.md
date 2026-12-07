# Worker notes: STATS-SVERIF-FIX-2-F32-RULE-IN-DOCS
Plan: add one f32-rule line (owner decision D45) to the doc comment of each of the 36 public functions.
mad_normal, sn, qn: "computes in f64 and rounds once"; all others: "computes in the caller's number type".
Doc comments only, no code change. Then run cargo test --doc and tools/gate.sh.
- 33 of 36 docs given a number-type line (4 say f64-then-round-once, as the code does); mad_normal/sn/qn left: code multiplies in T, conflicts with DoD 1.
- 2026-12-07T09:51:24Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-170f8682e5e149a3b9dadcb9b83cbe41.md, src/correlation.rs, src/fisher.rs, src/location.rs, src/mann_whitney.rs, src/moments.rs, src/order.rs, src/quantile.rs, src/scale.rs, src/wilcoxon.rs.
- 2026-12-07T09:52:24Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: docs/worker-notes/demand-170f8682e5e149a3b9dadcb9b83cbe41.md, src/correlation.rs, src/fisher.rs, src/location.rs, src/mann_whitney.rs, src/moments.rs, src/order.rs, src/quantile.rs, src/scale.rs, src/wilcoxon.rs.
- 2026-12-07T09:53:24Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: docs/worker-notes/demand-170f8682e5e149a3b9dadcb9b83cbe41.md, src/correlation.rs, src/fisher.rs, src/location.rs, src/mann_whitney.rs, src/moments.rs, src/order.rs, src/quantile.rs, src/scale.rs, src/wilcoxon.rs.
- 2026-12-07T09:54:25Z launcher: no commit for 60 s; 302 s elapsed. Files changed so far: docs/worker-notes/demand-170f8682e5e149a3b9dadcb9b83cbe41.md, src/correlation.rs, src/fisher.rs, src/location.rs, src/mann_whitney.rs, src/moments.rs, src/order.rs, src/quantile.rs, src/scale.rs, src/wilcoxon.rs.
