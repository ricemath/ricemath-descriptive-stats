# Compute means, variances, skewness and excess kurtosis

Use `mean`, `variance`, `skewness`, `kurtosis`, `weighted_mean` and `weighted_variance` for the arithmetic mean, sample or population variance, skewness (g1, G1) and excess kurtosis (g2, G2) of a sample. The mean carries your unit U; variance has U squared; skewness and kurtosis have no unit.

## Compute the mean and the variance of a sample

```rust
use ricemath_descriptive_stats::{Bias, mean, variance, weighted_mean};
let data = [2.0_f64, 4.0, 4.0, 4.0, 5.0, 5.0, 7.0, 9.0];
let average = mean(&data)?;
let population = variance(&data, Bias::Biased)?;
let sample = variance(&data, Bias::Corrected)?;
let weighted = weighted_mean(&data, &[1.0; 8])?;
println!("mean {average}, variance {population} (biased), {sample} (corrected)");
assert_eq!(average, 5.0);
assert!((population - 4.0).abs() < 1e-12);
assert!((sample - 32.0 / 7.0).abs() < 1e-12);
assert!((weighted - average).abs() < 1e-12);
Ok(())
```

The block runs as `mean_variance_and_moments_block_1` in `tests/doc_examples.rs`.

## Inputs

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `data` | your unit U | finite; `mean` needs 1 or more | `InvalidInput` |
| `bias` | none | `Biased` (divide by n) or `Corrected` (n - 1 for variance) | not applicable |
| corrected variance | U squared | 2 or more values; result in type range | `InvalidInput` |
| corrected skewness | none | 3 or more values | `InvalidInput` |
| corrected kurtosis | none | 4 or more values | `InvalidInput` |
| `weights` | none | same length, finite, >= 0, positive sum | `InvalidInput` named `weights` |

Constant data gives `NoValue` for skewness and kurtosis.

## Errors

`InvalidInput { name, reason }` names the bad argument. `NoValue { reason }` means valid input has no finite result, for example zero spread. Handle both; add a wildcard arm.

## Accuracy

From `docs/validation-report.json` (units of `eps * scale`, f64 / f32): `mean` 0.0659 / 0.109, `variance` 0.283 / 0.145, `skewness` 0.295 / 0.844, `kurtosis` 1.12 / 0.563, `weighted_mean` 0 / 0.12, `weighted_variance` 0 / 0.0749.

## Pitfalls

- `Biased` divides by n; many tools default to n - 1. Pick `Corrected` to match them.
- Variance is in U squared. Take the square root for U.
- `weighted_variance` is the biased form only.
- Excess kurtosis is zero for the normal distribution.

## Related

[Quantiles](hyndman-fan-quantiles.md), [robust location](robust-location-estimators.md), [README function index](../../README.md).
