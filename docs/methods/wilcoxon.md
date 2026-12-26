# Methods: wilcoxon

## wilcoxon

Calculates the Wilcoxon signed-rank test of one sample of differences `d_i` (for paired data the caller forms `x_i - y_i`).

Equations: `r` is the count of ranked values and `n0` the count of zeros. The values `|d|` that are ranked get mid-ranks (tied values share the mean rank).
`T+` is the sum of the ranks of the positive `d`. The zero rule decides what is ranked:
`Wilcox` drops the zeros (`r = n - n0`); `Pratt` ranks all `n` values with the zeros first, but adds no rank of a zero to `T+`;
`Zsplit` ranks all `n` values and adds half the rank of each zero to `T+`.
Exact p-value (no zero, no tie among the ranked `|d|`, `r < MANTISSA_DIGITS`): the counts of `T+ = t` are the coefficients of
`product_{i=1..r} (1 + q^i)`, found for `t = 0 ..= floor(r (r + 1) / 4)` by `c[k] += c[k - i]` for `i = 1 ..= r` with descending `k`; the total is `2^r`.
By symmetry `P(T >= t) = P(T <= r (r + 1) / 2 - t)`. `less = P(T <= T+)`, `greater = P(T >= T+)`, `two-sided = min(1, 2 min(less, greater))`.
Normal approximation: `mu = (r (r + 1) - n0' (n0' + 1)) / 4` and
`sigma^2 = (r (r + 1) (2 r + 1) - n0' (n0' + 1) (2 n0' + 1)) / 24 - T_ties / 48`, where `n0' = n0` for `Pratt` and 0 otherwise.
`T_ties` is the tie sum of the sorted `|d|` (the nonzero ones only for `Pratt`; the zeros are included for `Zsplit`). With `c = 1/2` when `continuity`
(otherwise 0) and `delta = T+ - mu`: `less = Phi(-(delta + c) / sigma)`, `greater = 1 - Phi((delta - c) / sigma)`, `two-sided = min(1, 2 (1 - Phi((|delta| - c) / sigma)))`.
The statistic is `T+` for every alternative (this is not `min(T+, T-)`).

Steps: check `data` (at least 1 finite value) and `scratch` (at least `n`, and for `Exact` at least `floor(r (r + 1) / 4) + 1`); count the zeros; copy the `|d|` of the ranked
values into `scratch` and sort; for `Exact` reject a zero or a tie or `r >= MANTISSA_DIGITS` with `InvalidInput` for `method`; add the mid-ranks (found by search in the sorted values) to `T+`;
then the exact counts or the normal tail. `data` is not changed and nothing is allocated.

Range and errors: `InvalidInput` for bad `data`, a short `scratch` or an exact method that cannot be used; `NoValue` when `Wilcox` drops every value or the variance is 0 or less.

Source: Wilcoxon (1945) for the test and Pratt (1959) for the zero rules, as the spec names them. Neither paper was read here, so the locators are missing and the function stays in the gap list.
