# Methods: mann_whitney

## mann_whitney

The caller picks `Method::Exact` or `Method::Asymptotic`. Pool `x` (m values) and `y` (n values) in `scratch`, sort the pool, rank with ties averaged; `U = R_x - m (m + 1) / 2`. Exact method (no ties): the null distribution of `U` from the Gaussian binomial coefficient counts; the two-sided p-value is twice the smaller inclusive tail, capped at 1. Asymptotic method: the normal approximation with variance `m n / 12 (N + 1 - sum(t^3 - t) / (N (N - 1)))`, `N = m + n`, `t` the tie group sizes, and an optional continuity correction of one half. `NoValue` when the standard deviation is 0. Source: Mann and Whitney (1947); the paper was not read, so the locator is missing.
