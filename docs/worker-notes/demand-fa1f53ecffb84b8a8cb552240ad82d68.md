Plan: add the 18 functions (x2 f32) to the table in Stats.pm, extend FFI.pm binding for outputs (scalar out, sort in place, rank order/out buffers, wilcoxon test record), POD, MANIFEST, new perl/t/03-part3.t replaying Rust bits from RICEMATH_STATS_RESULTS (numbers 18..35), update export count in 02-part2.t (36 -> 72, owner answer).
Why: part 3 of the Perl binding; same table-driven design as part 2.
- 0: read perl files, header, wasm replay generator; next: look at replay rows for 18..35 then edit.
