Plan: write tools/gen_capi.py (stdlib only) that parses capi/src/lib.rs and writes capi/include/ricemath_stats.h.
Then add four gate steps before GATE GREEN, try the three failure cases once each, run the gate, commit.
Read lib.rs and gate.sh: 36 export! lines, abi arms give the kind-to-type map, 3 fixed functions.
