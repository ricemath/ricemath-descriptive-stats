# demand-62ef872e notes
Plan: clear 4 clippy::too_many_arguments expects in capi/src/lib.rs (pair_scratch, rank_sum, signed_rank, spearman_p) by grouping pointer+len pairs into small private structs; no arithmetic change; drop capi line from tools/lint/baseline.txt; run gate.
- edits done: In/Scratch slice structs, packed! adapters, 4 expects removed, baseline line removed; running clippy
- clippy limit is 8: added tuple arms to export!/packed! for the 3 test adapters; rerun clippy
- 2026-12-07T06:37:04Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: capi/src/lib.rs, docs/worker-notes/demand-62ef872ef80b48f99e081e9beeb154de.md, tools/lint/baseline.txt.
- 2026-12-07T06:38:04Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: capi/src/lib.rs, docs/worker-notes/demand-62ef872ef80b48f99e081e9beeb154de.md, tools/lint/baseline.txt.
- 2026-12-07T06:39:05Z launcher: no commit for 60 s; 302 s elapsed. Files changed so far: capi/src/lib.rs, docs/worker-notes/demand-62ef872ef80b48f99e081e9beeb154de.md, tools/lint/baseline.txt.
- 2026-12-07T06:40:06Z launcher: no commit for 60 s; 363 s elapsed. Files changed so far: capi/src/lib.rs, docs/worker-notes/demand-62ef872ef80b48f99e081e9beeb154de.md, tools/lint/baseline.txt.
- gen_capi regex rejects a marker on export! lines; route via call! macro on body ident instead
- 2026-12-07T06:42:07Z launcher: no commit for 60 s; 483 s elapsed. Files changed so far: capi/src/lib.rs, docs/worker-notes/demand-62ef872ef80b48f99e081e9beeb154de.md, tools/lint/baseline.txt.
- 2026-12-07T06:43:07Z launcher: no commit for 60 s; 544 s elapsed. Files changed so far: capi/src/lib.rs, docs/worker-notes/demand-62ef872ef80b48f99e081e9beeb154de.md, tools/lint/baseline.txt.
- 2026-12-07T06:44:08Z launcher: no commit for 60 s; 604 s elapsed. Files changed so far: capi/src/lib.rs, docs/worker-notes/demand-62ef872ef80b48f99e081e9beeb154de.md, tools/lint/baseline.txt.
- 2026-12-07T06:45:08Z launcher: no commit for 60 s; 665 s elapsed. Files changed so far: capi/src/lib.rs, docs/worker-notes/demand-62ef872ef80b48f99e081e9beeb154de.md, tools/lint/baseline.txt.
- gate GREEN (capi replay, C smoke, header regen unchanged); done. Last line.
