# Estimate robust location with trimmed means, winsorized means and Hodges-Lehmann

Use `trimmed_mean`, `winsorized_mean` and `hodges_lehmann` to estimate the centre of a sample with outliers. The trimmed mean drops the tails, the winsorized mean replaces them, and the Hodges-Lehmann estimator is the median of the Walsh averages. Results have the unit of your data.

## Estimate the centre of a sample with an outlier

```rust
use ricemath_descriptive_stats::{hodges_lehmann, trimmed_mean, winsorized_mean};
let base = [1.0_f64, 2.0, 3.0, 4.0, 100.0];
let mut a = base;
let trimmed = trimmed_mean(&mut a, 0.2)?;
let mut b = base;
let winsorized = winsorized_mean(&mut b, 0.2)?;
let mut scratch = [0.0_f64; 15];
let hl = hodges_lehmann(&base, &mut scratch)?;
println!("trimmed {trimmed}, winsorized {winsorized}, Hodges-Lehmann {hl}");
assert!((trimmed - 3.0).abs() < 1e-12);
assert!((winsorized - 3.0).abs() < 1e-12);
assert!((hl - 3.0).abs() < 1e-12);
Ok(())
```

The plain mean of this sample is 22. The block runs as `robust_location_estimators_block_1` in `tests/doc_examples.rs`.

## Inputs

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `data` | your unit U | 1 or more finite values | `InvalidInput` |
| `proportion` | none (fraction) | finite, in [0, 1/2) | `InvalidInput` |
| `scratch` | your unit U | `hodges_lehmann`: n (n + 1) / 2 elements | `InvalidInput` named `scratch` |

Each tail loses floor(n x proportion) values. `trimmed_mean` and `winsorized_mean` sort your slice in place.

## Errors

`InvalidInput { name, reason }` for empty data, NaN, infinity, a proportion outside [0, 1/2) or a short scratch slice. Propagate with `?`.

## Accuracy

From `docs/validation-report.json` (units of `eps * scale`, f64 / f32): `trimmed_mean` 0.4 / 0.475, `winsorized_mean` 0.4 / 0.475, `hodges_lehmann` 0 / 0.

## Pitfalls

- The proportion is per tail, so 0.2 removes 20 % from each end.
- A small proportion can trim nothing: floor(5 x 0.1) is 0.
- Scratch grows with the square of n; large samples need large buffers.

## Related

[Mean and moments](mean-variance-and-moments.md), [quantiles](hyndman-fan-quantiles.md), [README function index](../../README.md).
