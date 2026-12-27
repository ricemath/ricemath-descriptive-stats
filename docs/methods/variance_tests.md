# Methods: variance_tests

## f_test_variances

Calculates the F test of equal variances of two samples.

Equations: `s1^2` and `s2^2` are the sample variances (divisor `n - 1`). `F = s1^2 / s2^2` with
`df1 = n1 - 1` and `df2 = n2 - 1`. The lower tail `p_less = P(F_dist <= F)` and the upper tail
`p_greater = P(F_dist >= F)` come from the regularized incomplete beta function. `p_two_sided = min(1, 2 min(p_less, p_greater))`.
The data may have any unit; `F` and the p-values have no unit.

Steps: check both samples (at least 2 finite values), form the two variances, stop if the variance of `y` is 0,
form `F`, then form the two tails with `inc_beta`. For `F <= 0` the tails are 0 and 1. Nothing is allocated.

Range and errors: `InvalidInput` for a short sample or a value that is not finite; `NoValue` when the variance of `y` is 0 or `F` is not finite.

Source: the test is the definition of the ratio of two sample variances against the F distribution. No text was read.

## levene

Calculates the Levene test of equal variances of `k >= 2` groups, with the mean, the median or the trimmed mean as the group centre.

Equations: `Z_ij = |Y_ij - c_i|` with `c_i` the centre of group `i`. `Zbar_i` is the mean of the `Z` of group `i`, `Zbar` the mean of all `Z`,
`N = sum N_i`. `W = (N - k) / (k - 1) * sum_i N_i (Zbar_i - Zbar)^2 / sum_ij (Z_ij - Zbar_i)^2`.
`p` is the upper tail of F with `(k - 1, N - k)` degrees of freedom.

Steps: check the groups (`k >= 2`, each at least 2 finite values) and the length of `work` (at least `N`); copy each group into `work`, form
its centre, replace the values by `|value - centre|`; add the sums in the order of the data with `Sum`; stop with `NoValue` when the
within sum is 0; form `W`, then the upper tail with `inc_beta`. The inputs are not changed and nothing is allocated.

Range and errors: `InvalidInput` for fewer than 2 groups, a short group, a value that is not finite, a short `work` or a bad trim fraction;
`NoValue` when every `Z` of every group is equal to its group mean.

Source: NIST/SEMATECH e-Handbook of Statistical Methods, Section 1.3.5.10 (the place was read by the planner on 2026-12-26 and given in the task text; this repository took it via that text). The page prints W = ((N - k)/(k - 1)) sum N_i (Zbar_i - Zbar)^2 / sum sum (Z_ij - Zbar_i)^2 with Z_ij = |Y_ij - centre of group i|, the centre being the mean, the median or the 10 % trimmed mean. The code agrees in form; the trim fraction of `Centre::Trimmed` is a parameter.

## brown_forsythe

Calculates the Brown-Forsythe test. It is `levene` with `Centre::Median`; the equations, steps, range and errors are those of `levene`.

Source: as `levene` (same-as entry).

## bartlett

Calculates Bartlett's test of equal variances of `k >= 2` groups.

Equations: `s_i^2` is the sample variance of group `i` (divisor `N_i - 1`), `N = sum N_i`.
`sp^2 = sum (N_i - 1) s_i^2 / (N - k)`.
`T = [(N - k) ln sp^2 - sum (N_i - 1) ln s_i^2] / C` with `C = 1 + (sum 1 / (N_i - 1) - 1 / (N - k)) / (3 (k - 1))`.
`p` is the upper tail of chi-square with `k - 1` degrees of freedom, `Q((k - 1) / 2, T / 2)` from the regularized incomplete gamma function
(series for `x < a + 1`, otherwise a continued fraction with the number of terms doubled until it settles). A negative `T` from rounding is set to 0.

Steps: check the groups (at least 2 finite values), form each variance, stop when one is 0, add the three sums, form `T` and the tail.

Range and errors: `InvalidInput` for fewer than 2 groups, a short group or a value that is not finite; `NoValue` when a group has zero variance.

Source: NIST/SEMATECH e-Handbook of Statistical Methods, Section 1.3.5.7 (the place was read by the planner on 2026-12-26 and given in the task text; this repository took it via that text). The page prints the same T, the same pooled variance and the same correction factor; chi-square with k - 1 degrees of freedom. The code agrees.

## bartlett_from_summary

Calculates Bartlett's test from the group sizes `n_i` and the sample variances `s_i^2`. The equations and steps after the input are those of `bartlett`.

Range and errors: `InvalidInput` for different lengths of `n` and `variance`, fewer than 2 groups, a size below 2, or a variance that is not finite and above 0.

Source: as `bartlett` (same-as entry).
