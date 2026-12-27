# Methods: quantile

## quantile

`Q(p) = (1 - gamma) x(j) + gamma x(j + 1)` with `x(k)` the `k`-th smallest value, `j = floor(n p + m)` and `g = n p + m - j`; `m` and `gamma` depend on `QuantileType` (types 1 to 9, as in the table of Hyndman and Fan). Types 1 to 3 use the exact product `n p` of the binary `p`. `x(0) = x(1)` and `x(n + 1) = x(n)`. Sorts `data` in place; `p` finite in `[0, 1]`. Source: Hyndman and Fan (1996) names the nine types; the paper was not read, so the locator is missing.

## quantile_sorted

The same `Q(p)` on data that is already sorted ascending; the slice is not changed and unsorted input gives `InvalidInput`. Source: as `quantile`.

## iqr

`Q(3/4) - Q(1/4)` of type `kind`; sorts once. `NoValue` when the range exceeds the largest value of `T`.

Derivation: the IQR is defined as `Q(3/4) - Q(1/4)` for the quantile type chosen. For a normal variable it equals `2 Phi^-1(3/4) sigma`, about `1.349 sigma`.

## weighted_quantile

Sorts `data` with `weights` in place (IEEE total order). Returns the first positive-weight value whose cumulative weight is at least `p W` (inverted weighted CDF; no averaging). The comparison uses `hi = p W` and the fused residual `lo = fma(p, W, -hi)`; cumulative and total weights are compensated sums. Zero weights are never chosen. Definition of the inverted weighted CDF.

## weighted_quantile_sorted

The same rule on ascending data without changing slices: the smallest `k` with positive weight and `C_k > hi`, or `C_k == hi` and `lo <= 0`. Linear time, no scratch. Definition of the inverted weighted CDF.

## weighted_median

`weighted_quantile` at `p = 1/2`; sorts both slices in place. Definition of the weighted median.
