# Methods: t_tests

Student `t` quantiles and tails come from the distribution code of this crate. `InvalidInput` names the bad argument; `NoValue` marks zero spread.

## t_test_one_sample

`t = (mean - mu0) / (s / sqrt(n))`, `df = n - 1`, `s` with divisor `n - 1`. Interval: `mean +- q s / sqrt(n)` with `q` the Student quantile at `(1 + confidence) / 2`. Needs 2 values; constant `x` gives `NoValue`. Source: the textbook one-sample test; no text was read.

## t_test_paired

The one-sample test of `x_i - y_i` against 0. Lengths must match. Source: as above.

## t_test_one_sample_from_summary

The same test from `mean`, `sd` (divisor `n - 1`) and `n >= 2`. `sd = 0` gives `NoValue`. Source: as above.

## t_test_two_sample

Estimate `mean(x) - mean(y)`. Pooled form: `df = n1 + n2 - 2` and the pooled variance. Welch form: standard error `sqrt(s1^2/n1 + s2^2/n2)` and a non-integer `df` of the Welch-Satterthwaite type. Both samples constant gives `NoValue`. Source: textbook; no text was read.

## t_test_two_sample_from_summary

The same two forms from the mean, standard deviation and count of each group. Source: as above.

## cohen_d

`(mean(x) - mean(y)) / sp`, `sp` the pooled standard deviation. Dimensionless. A common definition; no source was read.

## hedges_g

`cohen_d * (1 - 3 / (4 (n1 + n2) - 9))`. Dimensionless. A published small-sample correction; no source was read.
