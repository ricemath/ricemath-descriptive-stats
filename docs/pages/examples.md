# Worked examples

These examples show how measured values can answer questions from daily work.

## Find a typical delivery time

Four deliveries took 10, 20, 20 and 40 minutes. The median gives the middle delivery time.

```rust
use ricemath_descriptive_stats::median;

let mut minutes = [10.0_f64, 20.0, 20.0, 40.0];
let typical = median(&mut minutes)?;
println!("median = {typical} minutes");
```

```python
from pyrmathstats import median

minutes = [10.0, 20.0, 20.0, 40.0]
typical = median(minutes)
print(f"median = {typical:g} minutes")
```

Printed result:

```text
median = 20 minutes
```

Half of these deliveries took no more than 20 minutes.

## Estimate a usual repair time

Four repairs took 1, 2, 3 and 4 hours, while one unusual repair took 100 hours. A 20 percent trimmed mean removes one value from each end.

```rust
use ricemath_descriptive_stats::trimmed_mean;

let mut hours = [1.0_f64, 2.0, 3.0, 4.0, 100.0];
let usual = trimmed_mean(&mut hours, 0.2)?;
println!("trimmed mean = {usual} hours");
```

```python
from pyrmathstats import trimmed_mean

hours = [1.0, 2.0, 3.0, 4.0, 100.0]
usual = trimmed_mean(hours, 0.2)
print(f"trimmed mean = {usual:g} hours")
```

Printed result:

```text
trimmed mean = 3 hours
```

The extreme repair has less influence on this summary.

## Check whether two readings rise together

Four paired sensor readings were 1, 2, 3 and 4 units on one sensor, and 2, 4, 6 and 8 units on the other. Pearson correlation summarizes their linear relation.

```rust
use ricemath_descriptive_stats::pearson;

let first = [1.0_f64, 2.0, 3.0, 4.0];
let second = [2.0_f64, 4.0, 6.0, 8.0];
let relation = pearson(&first, &second)?;
println!("Pearson correlation = {relation}");
```

```python
from pyrmathstats import pearson

first = [1.0, 2.0, 3.0, 4.0]
second = [2.0, 4.0, 6.0, 8.0]
relation = pearson(first, second)
print(f"Pearson correlation = {relation:g}")
```

Printed result:

```text
Pearson correlation = 1
```

These readings rise in exact proportion in this sample.
