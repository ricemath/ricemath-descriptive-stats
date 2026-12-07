# Worker notes: STATS-SVERIF-FIX-2-F32-RULE-IN-DOCS
Plan: add one f32-rule line (owner decision D45) to the doc comment of each of the 36 public functions.
mad_normal, sn, qn: "computes in f64 and rounds once"; all others: "computes in the caller's number type".
Doc comments only, no code change. Then run cargo test --doc and tools/gate.sh.
