# Methods: anova

## anova_one_way

Calculates the F test of one mean for `k >= 2` groups (and the effect sizes of the result).

Equations: `m` is the grand mean, `m_i` the group means, `N = sum n_i`.
`SSB = sum n_i (m_i - m)^2`, `SSW = sum_i sum_j (y_ij - m_i)^2`, `df_between = k - 1`, `df_within = N - k`,
`F = (SSB / (k - 1)) / (SSW / (N - k))`. The p-value is the upper tail of the F distribution with the two
degrees of freedom, taken from the regularized incomplete beta function in `f64`. Sums are formed in `T`.

Steps: check the groups (`k >= 2`, each `n_i >= 1`, `N > k`), form the group means and the grand mean, add
the two sums of squares, form F, then the tail. The inputs are not changed and nothing is allocated.

Range and errors: `InvalidInput` for a bad group count or size; values must be finite.

Source: the equations are the one-way analysis of variance of the NIST/SEMATECH handbook, section 7.4.3.3
(taken from the request text; the handbook itself was not read here).

## anova_one_way_from_summary

Calculates the same F test from the counts, means and standard deviations of the groups.

Equations: `SSW = sum (n_i - 1) s_i^2`; all other equations are those of `anova_one_way`.

Steps: check that `n`, `mean` and `sd` have equal length `k >= 2`, each `n_i >= 1`, each `sd_i` finite and at
least 0 (not used when `n_i = 1`), `N > k`; form the grand mean from `n_i m_i`; add `SSB` and `SSW`; form F and
the tail as in `anova_one_way`.

Source: as `anova_one_way`.

## kruskal_wallis

Calculates the rank test of one distribution for `k >= 2` groups.

Equation: all `N` values are ranked together with mid-ranks for ties. With `R_i` the rank sum of group `i`,
`Rbar_i = R_i / n_i` and `Rbar = (N + 1) / 2`:
`H = (N - 1) sum n_i (Rbar_i - Rbar)^2 / sum (r - Rbar)^2`. Without ties this is
`12 / (N (N + 1)) sum R_i^2 / n_i - 3 (N + 1)`; with ties it is that form divided by the usual tie factor.
The p-value is the upper chi-square tail with `k - 1` degrees of freedom.

Steps: pool and rank with mid-ranks, form the rank sums, form H, take the tail.

Source: NIST/SEMATECH e-Handbook of Statistical Methods, Section 7.4.1 (the place was read by the planner on 2026-12-26 and given in the task text; this repository took it via that text). The page prints H = 12/(N (N + 1)) sum R_i^2/n_i - 3 (N + 1), about chi-square with k - 1 degrees of freedom. The code agrees without ties.

Derivation of the tie form: with `S = sum (r - Rbar)^2` over the mid-ranks, `sum n_i (Rbar_i - Rbar)^2 = sum R_i^2/n_i - N (N + 1)^2/4`. Without ties `S = N (N^2 - 1)/12`, so `(N - 1)/S = 12/(N (N + 1))` and `H` becomes the printed form. A tie group of `t` equal values gets one mid-rank; the ranks `r_1..r_t` it replaces have a sum of squares about their mean of `t (t^2 - 1)/12`, which is lost. Thus `S = (N^3 - N)/12 - sum (t^3 - t)/12 = ((N^3 - N)/12) (1 - sum (t^3 - t)/(N^3 - N))`, and the H of the code is the printed H divided by that factor (`tie_correction`).
