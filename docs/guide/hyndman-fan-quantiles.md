# Compute percentiles and interquartile ranges with Hyndman-Fan quantiles

Use `quantile`, `quantile_sorted` and `iqr` to compute a sample quantile (percentile, quartile) using one of the nine Hyndman-Fan definitions, types 1 to 9. Type 7 is the default of numpy and many spreadsheets. Results have the unit of your data.

## Compute the lower quartile and the IQR

```rust
use ricemath_descriptive_stats::{QuantileType, iqr, quantile, quantile_sorted};
let mut data = [10.0_f64, 1.0, 3.0, 4.0, 2.0];
let q1 = quantile(&mut data, 0.25, QuantileType::Type7)?;
let q1_again = quantile_sorted(&data, 0.25, QuantileType::Type7)?;
let spread = iqr(&mut data, QuantileType::Type7)?;
println!("Q1 {q1}, IQR {spread}");
assert_eq!(q1, 2.0);
assert_eq!(q1_again, q1);
assert_eq!(spread, 2.0);
Ok(())
```

Output: `Q1 2, IQR 2`. The block runs as `hyndman_fan_quantiles_block_1` in `tests/doc_examples.rs`.

## Inputs

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `data` | your unit U | 1 or more finite values | `InvalidInput` |
| `p` | none (fraction) | finite, in [0, 1] | `InvalidInput` named `p` |
| `kind` | none | `Type1` to `Type9`; `QuantileType::from_number` takes 1 to 9 | no option for other numbers |
| `sorted` | your unit U | ascending (`quantile_sorted` only) | `InvalidInput` |

`quantile` and `iqr` sort your slice in place. `quantile_sorted` does not sort; it checks the order.

## Errors

`InvalidInput { name, reason }` for empty data, NaN, infinity, `p` outside [0, 1] or unsorted input to `quantile_sorted`. Match the variant or propagate with `?`.

## Accuracy

From `docs/validation-report.json` (units of `eps * scale`, f64 / f32): `quantile` 0.671 / 0.517, `quantile_sorted` 0.429 / 0.363, `iqr` 0.336 / 0.216.

## Pitfalls

- `p` is a fraction: use 0.25, not 25.
- Different types give different answers on small samples; name the type you use.
- Call `quantile_sorted` only on sorted data.

## Related

[Sort and median](sort-median-and-rank-ties.md), [robust location](robust-location-estimators.md), [README function index](../../README.md).
