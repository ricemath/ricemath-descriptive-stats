# Numbers with an uncertainty

This library has no function that takes an uncertainty. Every function takes plain numbers and returns plain numbers.

```rust
use ricemath_descriptive_stats::mean;
let m = mean(&[1.0_f64, 2.0, 3.0, 4.0])?;
assert_eq!(m, 2.5);
Ok(())
```

## Without uncertainty nothing changes

No call has a form with one standard deviation for each input. No call has an array of standard deviations beside the data. So a plain call is the only call, and its result is the same as before.

The reason is the kind of input. The functions work on samples. The spread of the sample is the uncertainty, and the record of `describe_sample`, `compare_two_groups` and `compare_paired` gives the standard error and the confidence intervals. A second source of uncertainty for each value would be a different model, and this library does not have it.

For that reason there is no `std_dev` input to explain, no warning or unavailable result from propagated inputs, and no first-order method. The `std_dev` field of the `describe_sample` record is an output: the standard deviation of the sample.

## Where to go next

- [Compute means, variances, skewness and excess kurtosis](mean-variance-and-moments.md)
- [Give honest limits for the ratio of two means](ratio-of-means.md)
- [Guide index](index.md)
