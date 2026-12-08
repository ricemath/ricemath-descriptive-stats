# Sort samples, find the median and rank ties

Use `sort_values`, `median` and `rank` to sort a sample, find its middle value (the 50th percentile) and give each value a rank with a tie rule: average (also called fractional or mid-rank), min, max, dense or ordinal. Values have the unit of your data; ranks have no unit.

## Find the median and ranks of a sample

```rust
use ricemath_descriptive_stats::{TieMethod, median, rank, sort_values};
let data = [20.0_f64, 10.0, 20.0, 30.0];
let mut sorted = data;
sort_values(&mut sorted)?;
let mut copy = data;
let center = median(&mut copy)?;
let (mut order, mut ranks) = ([0_usize; 4], [0.0_f64; 4]);
rank(&data, TieMethod::Average, &mut order, &mut ranks)?;
println!("sorted {sorted:?}, median {center}, ranks {ranks:?}");
assert_eq!(sorted, [10.0, 20.0, 20.0, 30.0]);
assert_eq!(center, 20.0);
assert_eq!(ranks, [2.5, 1.0, 2.5, 4.0]);
Ok(())
```

Output: `sorted [10.0, 20.0, 20.0, 30.0], median 20, ranks [2.5, 1.0, 2.5, 4.0]`. The block runs as `sort_median_and_rank_ties_block_1` in `tests/doc_examples.rs`.

## Inputs

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `data` | your unit U | finite values; `median` and `rank` need 1 or more | NaN or infinity: `InvalidInput`; `sort_values` accepts empty input |
| `method` | none | `Average`, `Min`, `Max`, `Dense`, `Ordinal` | not applicable |
| `order` | none | at least n elements | `InvalidInput` named `order` |
| `out` | none | at least n elements | `InvalidInput` named `out` |

`median` and `sort_values` sort your slice in place. Pass a copy if you need the order.

## Errors

All three return `Result<_, Error>`. `InvalidInput { name, reason }` names the bad argument. Propagate it with `?` or match on it. Add a wildcard arm, because `Error` is non-exhaustive.

## Accuracy

From `docs/validation-report.json` (largest error in units of `eps * scale`, f64 / f32): `sort_values` 0 / 0, `median` 0 / 0, `rank` 0 / 0.

## Pitfalls

- The median of an even length is the midpoint of the two middle values.
- Ties get different ranks under each rule: the example gives `[2.0, 1.0, 2.0, 3.0]` with `Dense`.
- Values must be finite; NaN and infinity are rejected.
- Lengths must be exactly countable in the float type; f32 limits long samples.

## Related

[Quantiles](hyndman-fan-quantiles.md), [mean and moments](mean-variance-and-moments.md), [robust location](robust-location-estimators.md), [README function index](../../README.md).
