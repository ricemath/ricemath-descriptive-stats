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

`(mean(x) - mean(y)) / sp`, `sp` the pooled standard deviation. Dimensionless.

Derivation: `d` estimates the standardised difference `delta = (mu1 - mu2)/sigma`; `sp^2 = ((n1 - 1) s1^2 + (n2 - 1) s2^2)/(n1 + n2 - 2)` is the unbiased pooled estimate of the common `sigma^2`. Dimensionless: the unit of the difference and of `sp` cancel. Definition: `d = (mean(x) - mean(y))/sp`.

## hedges_g

`cohen_d * (1 - 3 / (4 (n1 + n2) - 9))`. Dimensionless.

Derivation: `d` is a noncentral `t` variable times a constant, so `E(d) = delta/J` with `m = n1 + n2 - 2` and `J = G(m/2)/(sqrt(m/2) G((m - 1)/2))` (`G` the gamma function). Stirling's series gives `J = 1 - 3/(4 m - 1) + O(m^-2)`, and `4 m - 1 = 4 (n1 + n2) - 9`. Thus `g = d (1 - 3/(4 (n1 + n2) - 9))` removes the bias to that order.
