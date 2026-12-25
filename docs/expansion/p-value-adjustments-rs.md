# P-value adjustments (Rust): expansion note

## New signatures

- `p_adjust<T: Float>(p: &[T], method: AdjustMethod, out: &mut [T], work: &mut [usize]) -> Result<(), Error>`
- `reject<T: Float>(p: &[T], alpha: T, method: AdjustMethod, out_flags: &mut [bool], work: &mut [usize]) -> Result<usize, Error>`
- `AdjustMethod`: Bonferroni, Sidak, Holm, HolmSidak, Hochberg, BenjaminiHochberg, BenjaminiYekutieli.

## Accuracy

Checked by `tests/p_adjust.rs` against exact step-rule sets from `tests/fixtures/p_adjust_cases.tsv`
(200 lists, m = 1 to 60, with ties, zeros and ones; five alpha values), and against the hand case.
Adjusted values agree within 1e-12.

## Left out

- No `_u` (uncertainty) form: the adjusted values are probabilities, with no first-order propagation rule here.
- No `_f32` form beyond the generic `T: Float` signature, which already accepts `f32`.
- C, Python, C#, Java and Perl have these functions; other language folders are ported by later tasks.

## Sources

Holm and Hochberg step rules: "Holm-Bonferroni method" (Wikipedia), `read: via` this task, 2026-12-24.
Benjamini-Hochberg and Benjamini-Yekutieli rules: "False discovery rate" (Wikipedia), `read: via` this task, 2026-12-24.
Derived from these rules and not read as formulas: the adjusted-value forms of Hochberg, BH and BY.
