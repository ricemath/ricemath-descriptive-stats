Plan: add the 18 functions (x2 f32) to the table in Stats.pm, extend FFI.pm binding for outputs (scalar out, sort in place, rank order/out buffers, wilcoxon test record), POD, MANIFEST, new perl/t/03-part3.t replaying Rust bits from RICEMATH_STATS_RESULTS (numbers 18..35), update export count in 02-part2.t (36 -> 72, owner answer).
Why: part 3 of the Perl binding; same table-driven design as part 2.
- 0: read perl files, header, wasm replay generator; next: look at replay rows for 18..35 then edit.
- 2026-12-03T18:15:55Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-fa1f53ecffb84b8a8cb552240ad82d68.md.
- tests pass (15393). next: perltidy/perlcritic, gate, commit.
- 2026-12-03T18:17:58Z launcher: no commit for 61 s; 213 s elapsed. Files changed so far: docs/worker-notes/demand-fa1f53ecffb84b8a8cb552240ad82d68.md, perl/MANIFEST, perl/lib/Math/RiceMath/Stats.pm, perl/lib/Math/RiceMath/Stats/FFI.pm, perl/t/02-part2.t, perl/t/03-part3.t.
- 2026-12-03T18:18:59Z launcher: no commit for 60 s; 274 s elapsed. Files changed so far: docs/worker-notes/demand-fa1f53ecffb84b8a8cb552240ad82d68.md, perl/MANIFEST, perl/lib/Math/RiceMath/Stats.pm, perl/lib/Math/RiceMath/Stats/FFI.pm, perl/t/02-part2.t, perl/t/03-part3.t.
- 2026-12-03T18:20:01Z launcher: no commit for 61 s; 336 s elapsed. Files changed so far: docs/worker-notes/demand-fa1f53ecffb84b8a8cb552240ad82d68.md, perl/MANIFEST, perl/lib/Math/RiceMath/Stats.pm, perl/lib/Math/RiceMath/Stats/FFI.pm, perl/t/02-part2.t, perl/t/03-part3.t.
- 2026-12-03T18:21:03Z launcher: no commit for 60 s; 398 s elapsed. Files changed so far: docs/worker-notes/demand-fa1f53ecffb84b8a8cb552240ad82d68.md, perl/MANIFEST, perl/lib/Math/RiceMath/Stats.pm, perl/lib/Math/RiceMath/Stats/FFI.pm, perl/t/02-part2.t, perl/t/03-part3.t.
- 2026-12-03T18:22:03Z launcher: no commit for 60 s; 458 s elapsed. Files changed so far: docs/worker-notes/demand-fa1f53ecffb84b8a8cb552240ad82d68.md, perl/MANIFEST, perl/lib/Math/RiceMath/Stats.pm, perl/lib/Math/RiceMath/Stats/FFI.pm, perl/t/02-part2.t, perl/t/03-part3.t.
- gate green (GATE GREEN); done.
