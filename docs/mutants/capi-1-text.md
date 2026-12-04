Mutants not caught before this row: 2; killed by this row: 2; listed as equivalent: 0.

No mutant is equivalent. Both changes at `text` in `capi/src/lib.rs` (`end -= 1` in the boundary loop) are killed by `capi/tests/mutants_1_text.rs`.

| Location | Mutation | Killed by |
| --- | --- | --- |
| `text`, `end -= 1` | `-=` to `+=` | `multibyte_text_is_cut_at_a_character_boundary_with_final_nul`: the cut moves past the buffer limit and the final nul is lost. |
| `text`, `end -= 1` | `-=` to `/=` | same test: the loop never ends (the cut stays inside the character), so the test does not pass. |
