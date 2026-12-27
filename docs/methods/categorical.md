# Methods: categorical

Counts are `u64`. Differences `O - E` are formed from exact integers where possible.

## chi_square_independence

Tests the independence of rows and columns of a table of counts. `E_ij = (row i)(column j) / N`,
`chi2 = sum (O - E)^2 / E`, `df = (r - 1)(c - 1)`. With `yates` (2 x 2 only) each term is
`max(0, |O - E| - 1/2)^2 / E`. The p-value is the upper chi-square tail. An independent table gives
`chi2 = 0`, `p = 1`. Errors: `InvalidInput` for a bad shape, a zero margin or too large counts.
Definition of the Pearson chi-square test of independence.

## expected_counts

Writes `E_ij = (row i)(column j) / N` to `out` (row-major). Errors: those of `chi_square_independence` and
`InvalidInput "out"` when `out` is shorter than `rows * cols`.

## chi_square_gof

Tests observed counts against expected counts: `chi2 = sum (O - E)^2 / E`, `df = k - 1 - estimated_parameters`.
Errors: expected value not above 0 or not finite, different lengths, sums of observed and expected that differ
by more than 1e-8 relative, or a bad `df`.

## chi_square_gof_uniform

Calls `chi_square_gof` with equal expected counts `N / k`. Errors: fewer than 2 classes or a total of 0.

## g_test_gof

Likelihood-ratio statistic `G = 2 sum O ln(O / E)` (a term with `O = 0` is 0), `df = k - 1 - estimated_parameters`,
upper chi-square tail. Errors: those of `chi_square_gof`.

## g_test_independence

As `chi_square_independence`, with each term `O ln(O / E) - (O - E)` (the total is the same because the sums
of `O` and `E` agree, and the terms do not cancel for a near-independent table); a cell with `O = 0` gives
`E`. The statistic is twice the sum.

## cramers_v

`V = sqrt(chi2 / (N min(r - 1, c - 1)))`, from 0 to 1, with `chi2` of `chi_square_independence` (no `yates`).
Errors: those of `chi_square_independence`.

## phi_coefficient

`phi = (a d - b c) / sqrt((a + b)(c + d)(a + c)(b + d))` for `[[a, b], [c, d]]`, in `[-1, 1]`. Errors:
`NoValue` when a margin is 0; `InvalidInput "table"` when a count is too large.

## mcnemar

Tests paired yes/no counts `b` and `c`. Not exact: statistic `(b - c)^2 / (b + c)`, 1 df, p from the chi-square
tail. Exact: statistic `min(b, c)`, two-sided binomial `p = min(1, 2 P(X <= min(b, c)))` with
`X ~ Binomial(b + c, 1/2)`; summed in exact integers for `b + c <= 1000`, and by the regularized incomplete beta
function `I_(1/2)(n - m, m + 1)` beyond.

Derivation: the pairs with equal answers carry no information. Under equal marginal probabilities each of the `b + c` pairs that differ is of the first kind with probability 1/2, independently, so `b` is `Binomial(b + c, 1/2)`; the exact two-sided p-value is `min(1, 2 P(X <= min(b, c)))` by the symmetry of that law. `b - c` is a sum of `b + c` terms of `+1` or `-1` with mean 0 and variance 1, so its variance is `b + c`, and `(b - c)^2/(b + c)` is about chi-square with 1 degree of freedom.
