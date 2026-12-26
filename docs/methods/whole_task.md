# Methods: whole_task

Each function calls the public functions of this crate. Only the interval of an effect size is new. `InvalidInput` names the bad argument; `NoValue` marks zero spread where a test needs it.

## describe_sample

`mean`, `std_error` and the interval come from `t_test_one_sample(data, 0, confidence)`; `variance` from `variance` (divisor `n - 1`); quartiles from `quantile_sorted` type 7 on a sorted copy in `work`; `skewness` and `kurtosis` with `Bias::Corrected` (None below 3 and 4 values, and when all values are equal). Constant data give `std_error = 0` and `mean_low = mean_high = mean`. Source: crate functions; no text was read.

## compare_two_groups

The Welch test `t_test_two_sample(x, y, Variances::Welch, confidence)`, `cohen_d` and `hedges_g`. Interval of `g`: `g -+ z s` with `s^2 = (n1 + n2) / (n1 n2) + g^2 / (2 (n1 + n2))`, `z` the normal quantile at `(1 + confidence) / 2`. The interval is approximate, and more so below 20 values in a group. Related work, not read: Hedges, L. V. (1981), Journal of Educational Statistics 6(2), 107-128, doi:10.3102/10769986006002107; locator missing.

## compare_paired

`t_test_paired(after, before, confidence)`; `sd_difference` is the standard error times `sqrt(n)`; `effect_dz = mean_difference / sd_difference`. Interval: `dz -+ z s` with `s^2 = 1 / n + dz^2 / (2 n)`. The interval is approximate, and more so below 20 pairs.

## Derivation of the interval (delta method)

For a standardized mean difference `e = D / sigma` estimated from large samples, `D_hat` has variance `V_D` and `sigma_hat^2` is nearly independent of `D_hat` with relative variance `1 / (2 df)`. The delta method gives `Var(e_hat) ~ V_D / sigma^2 + e^2 / (2 df)`. For two groups `V_D / sigma^2 = (n1 + n2) / (n1 n2)` and `df ~ n1 + n2`. For pairs `V_D / sigma^2 = 1 / n` and `df ~ n`. The interval is `e_hat -+ z sqrt(Var)`. The normal approximation is poor for small groups; the text of each function says so.
