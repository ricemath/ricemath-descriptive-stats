# Numbers with an uncertainty

The ECDF tails `kolmogorov_sf_u`, `kuiper_sf_u`, `anderson_darling_sf_u`, `anderson_darling_sf_at_u` and `kolmogorov_exact_sf_u` propagate a measured tail argument. `location::trimmed_mean_u` and `location::winsorized_mean_u` propagate independent observations with an exact cut proportion and caller-owned work memory. Inputs use `num_core::measured::Measured`; outputs use `Uncertain` from the same module.

```rust
use num_core::measured::Measured;
use ricemath_descriptive_stats::location::trimmed_mean_u;
let data = [1.0_f64, 2.0, 4.0, 10.0].map(|x| Measured::new(x, 0.1).unwrap());
let result = trimmed_mean_u(&data, 0.25, &mut [0.0; 4])?;
assert_eq!(result.value, 3.0);
Ok(())
```

## Precision and limits

The value is exactly the plain function result. First-order propagation assumes independent inputs and small errors. The means use analytic derivatives for fixed ordering; uncertain ties across unequal selection weights return an error. ECDF tails use central differences that check both sides and two widths, with a one-sided estimate at a domain edge. An unresolved finite slope returns an error. A tail argument within two standard deviations of a domain limit carries a `NearLimit` warning. Exact inputs have zero output standard deviation and need no slope.

Other sample, quantile, fit and whole-task functions need caller Monte Carlo propagation. Confidence interval routines take estimated probabilities or variances and confidence settings; these are not independent measured inputs. The reasons for the audited functions are in the number-form index.

## Where to go next

- [Compute means, variances, skewness and excess kurtosis](mean-variance-and-moments.md)
- [Give honest limits for the ratio of two means](ratio-of-means.md)
- [Guide index](index.md)
