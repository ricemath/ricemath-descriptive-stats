# Estimate robust scale with MAD and Rousseeuw-Croux Sn and Qn

Use `mad`, `mad_normal`, `sn` and `qn` to measure the spread of a sample with outliers, as a robust alternative to the standard deviation. `mad` is the median absolute deviation, `mad_normal` scales it to match the normal standard deviation, and `sn` and `qn` are the Rousseeuw-Croux scale estimators. Results have the unit of your data.

## Measure the spread of a sample with an outlier

```rust
use ricemath_descriptive_stats::{mad, mad_normal, qn, sn};
let base = [1.0_f64, 2.0, 3.0, 4.0, 100.0];
let mut data = base;
let mut scratch = [0.0_f64; 16];
let raw = mad(&mut data, &mut scratch)?;
let mut data2 = base;
let normal = mad_normal(&mut data2, &mut scratch)?;
let sn_scale = sn(&base, &mut scratch)?;
let qn_scale = qn(&base, &mut scratch)?;
println!("MAD {raw}, normal MAD {normal}, Sn {sn_scale}, Qn {qn_scale}");
assert!((raw - 1.0).abs() < 1e-12);
assert!(normal > raw);
assert!(sn_scale > 0.0 && qn_scale > 0.0);
Ok(())
```

The median is 3 and the absolute deviations are 2, 1, 0, 1 and 97, so the raw MAD is 1. The block runs as `median_absolute_deviation_sn_qn_block_1` in `tests/doc_examples.rs`.

## Inputs

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `data` | your unit U | `mad`, `mad_normal`: 1 or more finite values; `sn`, `qn`: 2 or more | `InvalidInput` |
| `scratch` | your unit U | `mad`, `mad_normal`: n elements; `sn`: 2 n; `qn`: n (n - 1) / 2 | `InvalidInput` named `scratch` |

`mad` and `mad_normal` sort your slice in place. `sn` and `qn` leave it unchanged.

## Errors

`InvalidInput { name, reason }` for too few values, NaN, infinity or a short scratch slice. `NoValue` when the result is outside the range of the float type. Propagate with `?`.

## Accuracy

`mad_normal` multiplies the MAD by the constant `MAD_NORMAL`. `sn` and `qn` use the asymptotic normal constants `SN_NORMAL` and `QN_NORMAL` with no small-sample factor, as README.md states. From `docs/validation-report.json` (units of `eps * scale`, f64 / f32): `mad` 0.336 / 0.0812, `mad_normal` 0.336 / 0.254, `sn` 0.419 / 0.149, `qn` 0.0923 / 0.106.

## Pitfalls

- Use `mad_normal`, not `mad`, when you compare with a standard deviation.
- `qn` scratch grows with the square of n.
- For very small samples the asymptotic constants of `sn` and `qn` are not corrected.

## Related

[Robust location](robust-location-estimators.md), [mean and moments](mean-variance-and-moments.md), [README function index](../../README.md).
