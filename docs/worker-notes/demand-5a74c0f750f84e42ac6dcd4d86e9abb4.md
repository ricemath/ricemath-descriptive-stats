Plan: write tools/gen_capi.py (stdlib only) that parses capi/src/lib.rs and writes capi/include/ricemath_stats.h.
Then add four gate steps before GATE GREEN, try the three failure cases once each, run the gate, commit.
Read lib.rs and gate.sh: 36 export! lines, abi arms give the kind-to-type map, 3 fixed functions.
- 2026-12-03T09:20:15Z launcher: no commit for 60 s; 270 s elapsed. Files changed so far: capi/include/ricemath_stats.h, docs/worker-notes/demand-5a74c0f750f84e42ac6dcd4d86e9abb4.md, tools/gate.sh, tools/gen_capi.py.
