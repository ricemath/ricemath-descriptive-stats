# Compute Pearson, Spearman and Kendall tau-b correlations

Use `pearson` for the linear correlation coefficient, `spearman` for Spearman's rank correlation rho and `kendall_tau_b` for Kendall's tie-adjusted tau-b. Each takes paired samples and returns a dimensionless value in [-1, 1].

## Correlate two paired samples

```rust
use ricemath_descriptive_stats::{kendall_tau_b, pearson, spearman};
let x = [1.0_f64, 2.0, 3.0, 4.0, 5.0];
let y = [1.0_f64, 4.0, 9.0, 16.0, 25.0];
let mut scratch = [0.0_f64; 15];
let r = pearson(&x, &y)?;
let rho = spearman(&x, &y, &mut scratch)?;
let tau = kendall_tau_b(&x, &y)?;
println!("Pearson {r}, Spearman {rho}, Kendall tau-b {tau}");
assert!(r > 0.9 && r < 1.0);
assert!((rho - 1.0).abs() < 1e-12);
assert!((tau - 1.0).abs() < 1e-12);
Ok(())
```

The relation is monotonic but not linear, so the rank correlations are 1 and Pearson r is below 1. The block runs as `pearson_spearman_kendall_correlations_block_1` in `tests/doc_examples.rs`.

## Inputs

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `x`, `y` | each in its own unit | same length, 2 or more finite pairs | `InvalidInput` |
| `scratch` | your unit U | `spearman`: 3 n elements | `InvalidInput` named `scratch` |

`kendall_tau_b` needs no scratch and counts pairs in quadratic time. Its pair count must be exact in the float type.

## Errors

`InvalidInput { name, reason }` for unequal lengths, fewer than 2 pairs, NaN, infinity or short scratch. `NoValue` when `x` or `y` is constant, because the correlation is then undefined. These functions return the coefficient only, with no p-value.

## Accuracy

From `docs/validation-report.json` (units of `eps * scale`, f64 / f32): `pearson` 1 / 0.184, `spearman` 0 / 0.784, `kendall_tau_b` 0.588 / 0.206.

## Pitfalls

- Pearson measures linear association; a monotonic curve gives r below 1.
- Spearman is Pearson on tie-averaged ranks.
- Check for constant input if your data can be flat.

## Related

[Mean and moments](mean-variance-and-moments.md), [rank ties](sort-median-and-rank-ties.md), [README function index](../../README.md).
