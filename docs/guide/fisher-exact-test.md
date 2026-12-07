# Test contingency tables with Fisher's exact test

Use `fisher_exact` to test a 2x2 contingency table of counts and get the sample odds ratio and the exact p-value. The margins of the table are fixed. Both results are dimensionless.

## Test a 2x2 table of counts

```rust
use ricemath_descriptive_stats::{Alternative, fisher_exact};
let table = [[3_u64, 1], [1, 3]];
let result = fisher_exact::<f64>(table, Alternative::TwoSided)?;
println!("odds ratio {}, p {}", result.statistic, result.p_value);
assert!((result.statistic - 9.0).abs() < 1e-12);
assert!((result.p_value - 34.0 / 70.0).abs() < 1e-12);
Ok(())
```

The odds ratio is (3 x 3) / (1 x 1) = 9. The block runs as `fisher_exact_test_block_1` in `tests/doc_examples.rs`.

## Inputs

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `table` | counts (`u64`) | `[[a, b], [c, d]]`, total below 2^(mantissa digits) of the float type | `InvalidInput` named `table` |
| `alternative` | none | `TwoSided`, `Less`, `Greater` | not applicable |

You choose the float type of the result, as in `fisher_exact::<f64>`.

## Errors

`InvalidInput` named `table` when the total overflows `u64` or reaches 2^(digits). The odds ratio can be infinite or NaN when a cell is zero, while the p-value is still defined; this is not an error.

## Accuracy

From `docs/validation-report.json` (units of `eps * scale`, f64 / f32): `fisher_exact` 0.00985 / 0.375.

## Pitfalls

- Test the odds ratio for a zero cell before you use it in arithmetic.
- `Less` and `Greater` refer to an odds ratio below or above 1.
- f32 accepts totals below 2^24 only.

## Related

[Mann-Whitney and Wilcoxon](mann-whitney-and-wilcoxon-tests.md), [README function index](../../README.md).
