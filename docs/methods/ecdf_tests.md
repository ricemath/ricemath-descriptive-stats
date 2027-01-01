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

Source: NIST/SEMATECH e-Handbook of Statistical Methods, Section 1.3.5.16 (the place was read by the planner on 2026-12-26 and given in the task text; this repository took it via that text). The page prints D = max over i of (F(Y_i) - (i - 1)/N, i/N - F(Y_i)) for a continuous, fully specified F; the code agrees. The p-value series is not on this page (see `kolmogorov_sf`, still open).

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

The same integral with an explicit contour abscissa `c`, to check that it does not depend on `c`.
The step of the trapezoidal rule is `min(pi min(c, 1 - c)/20, 0.1)`: the pole of the integrand at 0 is at the
distance `c`, the branch limit is at the distance `1 - c`. Earlier versions used only `1 - c` and gave
16.4 for `x = 0.49`, 24 copies, `c = 0.001`. The function now returns `InvalidInput "c"` when `c < 0.001`,
when `c > 0.5` for 10 or more copies (the integrand is large and cancels), or when the estimated rounding
error (`2.3e-16` times the sum of the integrand sizes) is above 1e-9, or when the result is outside 0 to 1.
A returned value is always a probability.

### Measured error of `anderson_darling_sf`

`anderson_darling_sf` starts at `c = 1 - 1/(2 + sqrt(x))` (at most 0.3 for 10 or more copies) and halves `c`
while the estimated rounding error is above `max(1e-9 |p|, 1e-12)`. Measured (release build) against
`anderson_darling_sf_at` with `c = 0.05` (an independent contour; no mpmath was available offline), for `x` in
0.05, 0.2, 0.49, 1, 2, 5, 10, 30, 100:

| copies | largest absolute difference | note |
|---|---|---|
| 1 | 2e-12 for `x <= 30` | relative 1e-6 at `x = 30` (1.6595e-14 against 1.6605e-14 at `c = 0.05`) |
| 2 | 5e-13 for `x <= 30` | |
| 5 | 1e-12 for `x <= 30` | relative 5e-7 at `x = 30` |
| 24 | 1e-12 for `x <= 60` | `x = 30`: 0.0645943612079 for `c` from 0.01 to 0.5 (before: 0.06461, 2.6e-4 relative error) |
| 100 | 1e-11 for `x <= 150` | `x = 100`: 0.484294955751 |
| 1000 | not checkable | every `c` is refused by `anderson_darling_sf_at`; the public value is 1 within 1e-8 for `x <= 700`, which is the expected tail far below the mean |

Below about 1e-17 an absolute floor of the small-`c` integral hides the tail; the public value uses a larger `c`
for one copy (relative accuracy to `x = 700`), and for many copies the tail below 1e-18 is only a
bound. The tolerance of the tests stays 1e-8 absolute.

## anderson_darling_one_sample

`A2 = -n - (1/n) sum (2i - 1)(ln u_i + ln(1 - u_(n+1-i)))` for sorted `u_i` strictly between 0 and 1;
`p = anderson_darling_sf(A2, 1)`.

Source: NIST/SEMATECH e-Handbook of Statistical Methods, Section 1.3.5.14 (the place was read by the planner on 2026-12-26 and given in the task text; this repository took it via that text). The page prints A^2 = -N - S with S = sum ((2 i - 1)/N) (ln F(Y_i) + ln(1 - F(Y_(N+1-i)))) for ordered data and a fully specified F; the code agrees (the argument is the sorted `F(Y_i)`).

## anderson_darling_k_sample

`A2 = (1/N) sum_i (1/n_i) sum_(j<L) l_j (N M_ij - n_i B_j)^2/(B_j (N - B_j))` over the distinct pooled values
`z_1 < ... < z_L` (`l_j` count equal to `z_j`, `B_j` count at most `z_j`, `M_ij` count of sample `i` at most
`z_j`), `N >= 4`, `k >= 2`.

Source for the functions of this file except `ks_one_sample_work_len`: the limit laws and statistics are
published results; no text was read; they stay in the gap list.

## kolmogorov_sf_u

The plain call supplies the value unchanged. Independent standard deviations follow the first-order rule `s² = sum (derivative × input standard deviation)²`. Central differences in `f64` compare left and right slopes at two widths. Domain boundaries use a one-sided estimate. No finite agreed slope gives `NoValue`; a domain limit within two input standard deviations gives `NearLimit`. Only the tail argument is measured; sample size and contour position are exact settings.

## kuiper_sf_u

The plain call supplies the value unchanged. Independent standard deviations follow the first-order rule `s² = sum (derivative × input standard deviation)²`. Central differences in `f64` compare left and right slopes at two widths. Domain boundaries use a one-sided estimate. No finite agreed slope gives `NoValue`; a domain limit within two input standard deviations gives `NearLimit`. Only the tail argument is measured; sample size and contour position are exact settings.

## anderson_darling_sf_u

The plain call supplies the value unchanged. Independent standard deviations follow the first-order rule `s² = sum (derivative × input standard deviation)²`. Central differences in `f64` compare left and right slopes at two widths. Domain boundaries use a one-sided estimate. No finite agreed slope gives `NoValue`; a domain limit within two input standard deviations gives `NearLimit`. Only the tail argument is measured; sample size and contour position are exact settings.

## anderson_darling_sf_at_u

The plain call supplies the value unchanged. Independent standard deviations follow the first-order rule `s² = sum (derivative × input standard deviation)²`. Central differences in `f64` compare left and right slopes at two widths. Domain boundaries use a one-sided estimate. No finite agreed slope gives `NoValue`; a domain limit within two input standard deviations gives `NearLimit`. Only the tail argument is measured; sample size and contour position are exact settings.

## kolmogorov_exact_sf_u

The plain call supplies the value unchanged. Independent standard deviations follow the first-order rule `s² = sum (derivative × input standard deviation)²`. Central differences in `f64` compare left and right slopes at two widths. Domain boundaries use a one-sided estimate. No finite agreed slope gives `NoValue`; a domain limit within two input standard deviations gives `NearLimit`. Only the tail argument is measured; sample size and contour position are exact settings.
