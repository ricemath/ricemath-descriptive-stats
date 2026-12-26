# Methods: correlation

## pearson

`r = sum(dx dy) / (sqrt(sum(dx^2)) sqrt(sum(dy^2)))` with `dx = x - mean(x)` from corrected two-pass means,
clamped to `[-1, 1]`. Needs equal lengths, at least two finite values and exact counts. In the caller's type.
Definition of the product-moment coefficient.

## spearman

Pearson's coefficient of the tie-averaged ranks. Sorts a copy in the first `x.len()` elements of `scratch`
(needs `3 * x.len()` elements); the inputs are not changed. Same range as `pearson`.

## kendall_tau_b

`tau_b = (nc - nd) / (sqrt(n0 - n1) sqrt(n0 - n2))`, `nc`, `nd` concordant and discordant pairs, `n1`, `n2`
tied pairs in each input, `n0 = n (n - 1) / 2`. Quadratic time, no scratch.
Source: Kendall (1945) is the publication of the tie form; it was not read, so the function stays in the gap
list.

## kendall_tau_b_merge

The same statistic in `O(n log n)`: pair heapsort and merge-sort inversion counting. Uses the first
`3 * x.len()` elements of `scratch`; signed zeros are ties; inputs unchanged.
Source: the counting method follows Knight (1966), which was not read; the function stays in the gap list.

## pearson_test

`r` of `pearson` and the Student-t p-value with `n - 2` degrees of freedom, `t = r sqrt((n - 2)/(1 - r^2))`
(a regularized incomplete beta tail in `f64`, rounded once to `T`). Needs at least three finite values.
`Greater` tests positive and `Less` negative association.

## spearman_test

`rho` of `spearman` and its asymptotic Student-t p-value with `n - 2` degrees of freedom, as `pearson_test`.
Needs `3 * x.len()` scratch elements.
