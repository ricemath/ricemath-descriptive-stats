# Methods: ecdf_tests

Tests of a distribution function. `cdf_values` slices are sorted in place. Results have no unit.

## kolmogorov_sf

`Q(x) = 2 sum (-1)^(j-1) exp(-2 j^2 x^2)` for `x >= 1`; for `0 < x < 1` the equal form
`1 - sqrt(2 pi)/x sum exp(-(2j-1)^2 pi^2/(8 x^2))`. `Q(0) = 1`. `x` finite and at least 0. Series stop when the
term is below the epsilon of the type.

## kuiper_sf

`Q(x) = 2 sum (4 j^2 x^2 - 1) exp(-2 j^2 x^2)` for `x >= 1`; for `0 < x < 1`
`1 - sqrt(2 pi) pi^2 / x^3 sum j^2 exp(-pi^2 j^2/(2 x^2))`. `Q(0) = 1`. Same range as `kolmogorov_sf`.

## ks_one_sample_work_len

Returns the number of scratch elements (`3 (2k - 1)^2` for the largest `k`) that `kolmogorov_exact_sf` can need
for `n` values. A definition of a size helper.

## ks_one_sample

`D = max(D+, D-)`, `D+ = max (i/n - u_i)`, `D- = max (u_i - (i-1)/n)` for the sorted model values `u_i`.
Asymptotic: `p = kolmogorov_sf(sqrt(n) D)`. Exact: `p = kolmogorov_exact_sf(n, D)`.

## kolmogorov_exact_sf

`P(D_n >= d) = 1 - P(D_n < d)`, `P(D_n < d) = (n!/n^n) (H^n)_(k,k)`, `k = floor(n d) + 1`, with the matrix
power of a `(2k - 1)` square matrix `H`. `d >= 1` gives 0. Scratch `3 (2k - 1)^2` elements.

## ks_two_sample

`D = max |F(t) - G(t)|` after all pooled values equal to `t` are counted; `D = c/(m n)` with
`c = max |i n - j m|` in exact whole numbers. Asymptotic: `p = kolmogorov_sf(sqrt(m n/(m+n)) D)`. Exact: the count `A(i, j)` of orders of the pooled sample with
`|i n - j m| < c` gives `p = 1 - A(m, n)/C(m+n, m)` in whole numbers; it refuses pooled ties.

## kuiper_one_sample

`V = D+ + D-` of `ks_one_sample`; `p = kuiper_sf(sqrt(n) V)`.

## kuiper_two_sample

`V = max_t (F - G) + max_t (G - F)` with the tie rule of `ks_two_sample`; `p = kuiper_sf(sqrt(m n/(m+n)) V)`.
Scratch `m + n` elements.

## anderson_darling_sf

`P(X > x)` for `X = sum_(j>=1) Y_j / (j (j + 1))`, `Y_j` independent chi-square with `copies` degrees of
freedom. Transform `M(s) = P(s)^(-copies/2)`, `P(s) = prod (1 - 2 s/(j (j+1)))
= -cos((pi/2) sqrt(1 + 8 s))/(2 pi s)`. For `x > 0` and `0 < c < 1`:
`P(X > x) = (1/pi) integral_0^inf Re[exp(-s x) M(s)/s] dy`, `s = c + i y`, by numerical integration.

## anderson_darling_sf_at

The same integral with an explicit contour abscissa `c` (`0 < c < 1`), to check that it does not depend on `c`.

## anderson_darling_one_sample

`A2 = -n - (1/n) sum (2i - 1)(ln u_i + ln(1 - u_(n+1-i)))` for sorted `u_i` strictly between 0 and 1;
`p = anderson_darling_sf(A2, 1)`.

## anderson_darling_k_sample

`A2 = (1/N) sum_i (1/n_i) sum_(j<L) l_j (N M_ij - n_i B_j)^2/(B_j (N - B_j))` over the distinct pooled values
`z_1 < ... < z_L` (`l_j` count equal to `z_j`, `B_j` count at most `z_j`, `M_ij` count of sample `i` at most
`z_j`), `N >= 4`, `k >= 2`.

Source for the functions of this file except `ks_one_sample_work_len`: the limit laws and statistics are
published results; no text was read; they stay in the gap list.
