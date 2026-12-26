# Give honest limits for the ratio of two means

Use `ratio_of_means` to compare a treated group and a control group by the ratio of their means. The usual `ratio +/- error` is misleading when the mean below the line is uncertain: the true range is not symmetric and can have no end. This function gives the exact set of ratios that a t test does not refuse, and says which shape the set has. The results have no unit.

## Treated and control example

```rust
use ricemath_descriptive_stats::{RatioKind, Variances, ratio_of_means};
let treated = [12.1_f64, 13.4, 11.8, 12.9, 13.1, 12.5];
let control = [6.1_f64, 5.8, 6.4, 6.0, 5.7, 6.2];
let r = ratio_of_means(&treated, &control, Variances::Pooled, 0.95)?;
assert!(matches!(r.kind, RatioKind::Bounded { .. }));
println!("ratio {:.4}", r.ratio);
Ok(())
```

The ratio is 2.0939 and the limits are 1.9394 and 2.2696. The control mean is far from zero, so the limits are an ordinary interval (`Bounded`). The same example runs as `examples/ratio_of_means.rs`.

## When the control is noisy

With a control group of mean 0.37 and a standard deviation near 1.16, the control mean may be zero. The ratio estimate is 34.4545, but the result is `Outside { up_to: -26.6039, from: 10.4282 }`: the data accept every ratio at most -26.6039 and every ratio at least 10.4282, and refuse the ratios between. A `ratio +/- error` would print a narrow, wrong range.

## The five shapes

| `kind` | The accepted ratios |
|---|---|
| `Bounded { lower, upper }` | `lower <= r <= upper` |
| `Outside { up_to, from }` | `r <= up_to` or `r >= from` |
| `AtMost(v)` | `r <= v` |
| `AtLeast(v)` | `r >= v` |
| `Unlimited` | every ratio |

Read the `kind` to see which ratios are accepted. When the t test of `mean(y) = 0` is not refused at the same confidence, the kind is never `Bounded`.

## Choose the variance model

`Variances::Pooled` uses one variance and `n1 + n2 - 2` degrees of freedom (exact for normal data). `Variances::Welch` uses the Welch degrees of freedom at the estimated ratio; this is an approximation. `ratio_of_means_paired` uses the covariance of the pairs and `n - 1` degrees of freedom (exact for normal data). `ratio_of_means_from_summary` takes the mean, standard deviation and count of each group.

## In other languages

The three forms exist in Go, Ada, JavaScript and Excel.

| Form | Go | Ada | JavaScript | Excel |
|---|---|---|---|---|
| Raw samples | `RatioOfMeans` | `Ratio_Of_Means` | `ratioOfMeans` | `STATS.RATIO_OF_MEANS` |
| Summary numbers | `RatioOfMeansFromSummary` | `Ratio_Of_Means_From_Summary` | `ratioOfMeansFromSummary` | `STATS.RATIO_OF_MEANS_FROM_SUMMARY` |
| Paired samples | `RatioOfMeansPaired` | `Ratio_Of_Means_Paired` | `ratioOfMeansPaired` | `STATS.RATIO_OF_MEANS_PAIRED` |

The absent-limit rule: a limit that does not exist is never a number. In Go it is NaN (`HasLower`, `HasUpper`). In Ada the record has no component for it; read `Kind`. In JavaScript it is `null`, and `status` names the shape. In an Excel cell it is `#N/A`, and the last cell names the status. Always read the kind first.

The same three forms exist in MATLAB, COBOL, the Excel XLL and Perl.

| Form | MATLAB | COBOL | Excel XLL | Perl |
|---|---|---|---|---|
| Raw samples | `ricemath.stats.ratio_of_means` | `rm_stats_ratio_of_means` | `STATS.RATIO_OF_MEANS` | `ratio_of_means` |
| Summary numbers | `ricemath.stats.ratio_of_means_from_summary` | `rm_stats_ratio_of_means_from_summary` | `STATS.RATIO_OF_MEANS_FROM_SUMMARY` | `ratio_of_means_from_summary` |
| Paired samples | `ricemath.stats.ratio_of_means_paired` | `rm_stats_ratio_of_means_paired` | `STATS.RATIO_OF_MEANS_PAIRED` | `ratio_of_means_paired` |

In MATLAB a limit that does not exist is NaN and `kind` says which. In COBOL it is NaN and the status field `RM-RATIO-KIND` says which. In the XLL it is the `#N/A` error in its cell. In Perl it is `undef`.

## Errors

`InvalidInput` for fewer than 2 values, a value that is not finite, a negative standard deviation, unequal lengths of paired data, or a `confidence` outside (0, 1). `NoValue` when the mean below the line is 0. When both variances are 0 the limits equal the ratio.

## Sources

Fieller, E. C. (1954), Some Problems in Interval Estimation, Journal of the Royal Statistical Society Series B 16(2), 175-185, doi:10.1111/j.2517-6161.1954.tb00159.x. Welch, B. L. (1947), The generalization of 'Student's' problem when several different population variances are involved, Biometrika 34(1-2), 28-35, doi:10.1093/biomet/34.1-2.28. Neither was read for this page. The derivation is in `docs/expansion/ratio-of-means-rs.md`.
