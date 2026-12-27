# Methods: censored

All functions take values with limits (`Left` or `Right`). Errors are listed in the rustdoc of each function.

## kaplan_meier

Product-limit estimate of `F(t) = P(X <= t)` at each distinct detected value `y_1 < ... < y_r`. For `Right`,
`F(y_j) = 1 - prod_(i<=j) (1 - d_i/n_i)` with the Greenwood variance; `Left` is the reflected form. Output:
`y_j`, `F(y_j)`, variance.

Source: NIST/SEMATECH e-Handbook of Statistical Methods, Section 8.2.1.5 (the place was read by the planner on 2026-12-26 and given in the task text; this repository took it via that text). The page prints R(t_i) = R(t_(i-1)) (n_i - 1)/n_i with n_i the units in operation just before failure i, and F = 1 - R; for d failures at one time the product of d such factors is (n - d)/n. The code agrees with `1 - prod (1 - d_i/n_i)`. Left-censored data: the same with the time axis reversed (the `Left` form of the code).

## kaplan_meier_at

`F(t)` from the output of `kaplan_meier`: `below_first` for `t < y_1`, else `F(y_j)` of the largest
`y_j <= t`. The step values must be increasing.

Source: NIST/SEMATECH e-Handbook of Statistical Methods, Section 8.2.1.5 (the place was read by the planner on 2026-12-26 and given in the task text; this repository took it via that text). The value at t is the step function of `kaplan_meier`; The page prints R(t_i) = R(t_(i-1)) (n_i - 1)/n_i with n_i the units in operation just before failure i, and F = 1 - R; for d failures at one time the product of d such factors is (n - d)/n. The code agrees with `1 - prod (1 - d_i/n_i)`. Left-censored data: the same with the time axis reversed (the `Left` form of the code).

## kaplan_meier_quantile

The smallest `y_j` with `F(y_j) >= p`, for `0 < p < 1`. `p = 1/2` is the median.

Source: NIST/SEMATECH e-Handbook of Statistical Methods, Section 8.2.1.5 (the place was read by the planner on 2026-12-26 and given in the task text; this repository took it via that text). The quantile is the inverse of the step function of `kaplan_meier` (the smallest step value with F >= p); The page prints R(t_i) = R(t_(i-1)) (n_i - 1)/n_i with n_i the units in operation just before failure i, and F = 1 - R; for d failures at one time the product of d such factors is (n - d)/n. The code agrees with `1 - prod (1 - d_i/n_i)`. Left-censored data: the same with the time axis reversed (the `Left` form of the code).

## kaplan_meier_mean

For `Right`, with `x_max` the largest value, `y_(r+1) = x_max` and `S_j` the survival after `y_j`:
`mean = y_1 + sum_(j=1..r) S_j (y_(j+1) - y_j)`. With `A_j = sum_(i=j..r) S_i (y_(i+1) - y_i)` the variance is
`sum_j A_j^2 d_j/(n_j (n_j - d_j))` (a term with `n_j = d_j` is 0). `Left` reflects the data.

## kaplan_meier_interval

With `P = cdf` for `Left` and `P = 1 - cdf` for `Right`, `z` the standard normal quantile at `(1 + level)/2`
and `u = z sqrt(variance) / (P |ln P|)`, the ends for `P` are `P^exp(u)` and `P^exp(-u)`; for `Right` they are
changed back to `F`. This is the normal interval of `ln(-ln P)`.

## logrank_test

At each distinct detected value `j` of the pooled data, `n_1j`, `n_2j` are the risk sets, `d_1j`, `d_2j` the
detected counts, `n_j = n_1j + n_2j`, `d_j = d_1j + d_2j`. With weight `w_j` (1 for log-rank, `n_j` for Gehan):
`L = sum_j w_j (d_1j - d_j n_1j/n_j)`, divided by its variance over the risk sets; the p-value follows the rustdoc of `logrank_test`.

## generalized_kendall

For `N >= 3` pairs, `a_ij` is +1 when `x_i` is certainly smaller than `x_j`, -1 when certainly larger, 0 when
equal or the order is not known (for `Right` the smaller value must be detected, for `Left` the larger); `b_ij`
is the same for `y`. `S = sum_(i,j) a_ij b_ij` over the ordered pairs. With `A2 = sum a_ij^2`,
`A3 = sum_i (sum_j a_ij)^2 - A2` and `B2`, `B3` the same for `b`,
`Var(S) = 4 A3 B3/(N (N-1)(N-2)) + 2 A2 B2/(N (N-1))`. `tau = S/sqrt(A2 B2)`, `statistic = S/sqrt(Var(S))`,
and the p-value is the normal tail without continuity correction. Time `N^2`, no memory. `NoValue` when
`A2`, `B2` or `Var(S)` is 0.

Source for all functions here: no text was read; they stay in the gap list.
