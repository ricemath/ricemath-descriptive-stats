# Compare samples with Mann-Whitney U and Wilcoxon signed-rank tests

Use `mann_whitney` to compare two independent samples (the Wilcoxon rank-sum test) and `wilcoxon` to test paired differences (the signed-rank test). Both return a statistic and a p-value in a `TestResult`, exact or by normal approximation.

## Compare two independent samples with Mann-Whitney U

```rust
use ricemath_descriptive_stats::{Alternative, Method, mann_whitney};
let x = [1.0_f64, 2.0, 3.0];
let y = [4.0_f64, 5.0, 6.0, 7.0];
let mut scratch = [0.0_f64; 16];
let result = mann_whitney(
    &x,
    &y,
    Alternative::TwoSided,
    Method::Exact,
    false,
    &mut scratch,
)?;
println!("U {}, p {}", result.statistic, result.p_value);
assert_eq!(result.statistic, 0.0);
assert!((result.p_value - 2.0 / 35.0).abs() < 1e-12);
Ok(())
```

`statistic` is U of the first sample. Every `x` is below every `y`, so U is 0 and the exact two-sided p-value is 2 / C(7, 3). The block runs as `mann_whitney_and_wilcoxon_tests_block_1` in `tests/doc_examples.rs`.

## Test paired differences with Wilcoxon signed-rank

```rust
use ricemath_descriptive_stats::{Alternative, Method, ZeroMethod, wilcoxon};
let differences = [1.5_f64, -0.5, 2.0, 3.0, -1.0, 4.0];
let mut scratch = [0.0_f64; 32];
let result = wilcoxon(
    &differences,
    ZeroMethod::Wilcox,
    Alternative::TwoSided,
    Method::Exact,
    false,
    &mut scratch,
)?;
println!("T+ {}, p {}", result.statistic, result.p_value);
assert_eq!(result.statistic, 18.0);
assert!(result.p_value > 0.0 && result.p_value <= 1.0);
Ok(())
```

`statistic` is T+, the sum of the ranks of the positive differences. Here the ranks of the positive values are 3, 4, 5 and 6. The block runs as `mann_whitney_and_wilcoxon_tests_block_2` in `tests/doc_examples.rs`.

## Inputs

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `x`, `y` / `data` | your unit U (same unit for `x` and `y`) | 1 or more finite values per sample | `InvalidInput` |
| `alternative` | none | `TwoSided`, `Less`, `Greater` | not applicable |
| `method` | none | `Exact` or `Asymptotic` | `InvalidInput` named `method` if exact is impossible |
| `continuity` | none | `true` or `false`; used by the normal approximation | not applicable |
| `zero` | none | `Wilcox`, `Pratt` or `Zsplit` (`wilcoxon` only) | not applicable |
| `scratch` | your unit U | exact `mann_whitney`: max(m + n, floor(m n / 2) + 1); exact `wilcoxon`: max(n, floor(r (r + 1) / 4) + 1); normal: m + n and n | `InvalidInput` named `scratch` |

## Errors

Exact `mann_whitney` rejects pooled ties and counts C(m + n, m) above 2^(digits - 2). Exact `wilcoxon` rejects ranked zeros, tied magnitudes and r at or above the mantissa digits. These give `InvalidInput` named `method`; choose `Method::Asymptotic` instead, because the crate does not choose for you. `NoValue` when the normal-approximation variance is zero or `Wilcox` discards every value.

## Accuracy

From `docs/validation-report.json` (units of `eps * scale`, f64 / f32): `mann_whitney` 0.985 / 0.609, `wilcoxon` 0.736 / 0.83.

## Pitfalls

- `Alternative::Less` and `Greater` refer to the first sample.
- The statistic is U of `x` and T+ for every alternative.
- Tied values need `Method::Asymptotic`, which applies a tie correction of the variance.

## Related

[Rank ties](sort-median-and-rank-ties.md), [correlations](pearson-spearman-kendall-correlations.md), [README function index](../../README.md).
