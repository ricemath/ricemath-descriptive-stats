# Methods: regression

## linear_fit

Least squares line `y = intercept + slope x` on centred sums (`Sxx`, `Sxy`, `Syy` about the means). Slope `Sxy / Sxx`, intercept `mean y - slope mean x`, residual variance `SSR / (n - 2)`, standard errors and their covariance from it, `r_squared`, `t = slope / se`, and a two-sided Student `t` p-value with `n - 2` degrees of freedom. All `x` equal gives `InvalidInput`; constant `y` gives `NoValue`.

Derivation: let `r(a, b) = sum (y_i - a - b x_i)^2`. Both partial derivatives vanish: `sum (y_i - a - b x_i) = 0` gives `a = ybar - b xbar`; `sum x_i (y_i - a - b x_i) = 0` after that substitution gives `Sxy - b Sxx = 0`, so `b = Sxy/Sxx` with `Sxx = sum (x_i - xbar)^2 > 0` (not all `x` equal). `r` is a convex quadratic with a positive definite Hessian, so this point is the minimum. The residual vector `e = y - X c` is the projection of the errors on the orthogonal complement of the column space of `X`, which has dimension `n - 2`: with `M = I - X (X^T X)^-1 X^T` symmetric and idempotent, `E(e^T e) = sigma^2 tr(M) = sigma^2 (n - 2)`, so `s^2 = SSR/(n - 2)` is unbiased. For independent errors of equal variance `Cov(c) = s^2 (X^T X)^-1`, which gives `Var(b) = s^2/Sxx`, `Var(a) = s^2 (1/n + xbar^2/Sxx)` and `Cov(a, b) = -s^2 xbar/Sxx`. For normal errors `b` and `s^2` are independent and `(n - 2) s^2/sigma^2` is chi-square with `n - 2` degrees of freedom, so `t = b/se` is Student's `t` with `n - 2` degrees of freedom under a zero true slope. The numeric check is `linear_fit_satisfies_normal_equations` in `tests/citation_values.rs` (the residuals are orthogonal to the columns).

## linear_fit_weighted

Minimises `sum w (y - intercept - slope x)^2` with reliability weights: weighted centred sums, residual variance `sum w r^2 / (m - 2)` with `m` the positive weights (needs 3). Equal weights give `linear_fit`. A common scale of the weights changes no result.

Derivation: write `y* = sqrt(w) y` and `X* = sqrt(w) X` (multiply each row by `sqrt(w_i)`). Then `sum w_i (y_i - a - b x_i)^2 = |y* - X* c|^2`, an ordinary least squares problem, and its normal equations are `X^T W X c = X^T W y`. In terms of the weighted means `xw = sum w x/sum w` and `yw = sum w y/sum w` the solution of the two scalar equations is `b = Sxy_w/Sxx_w` and `a = yw - b xw` (as in `linear_fit` with every sum weighted). If the variance of `y_i` is `sigma^2/w_i`, the scaled errors have equal variance, `Cov(c) = s^2 (X^T W X)^-1`, and `s^2 = sum w r^2/(m - 2)` is unbiased by the projection argument of `linear_fit` on the `m` rows with positive weight (a zero weight removes its row). Equal weights give `linear_fit`; a common factor of all weights cancels in `b`, `a` and `s^2 (X^T W X)^-1`.

## linear_fit_origin

`slope = sum x y / sum x^2`, `df = n - 1`, uncentred `r_squared = 1 - SSR / sum y^2`; needs 2 points. All `x` zero gives `InvalidInput`; all `y` zero gives `NoValue`.

Derivation: with the model `y = b x` the sum `r(b) = sum (y_i - b x_i)^2` has the derivative `-2 sum x_i (y_i - b x_i)`; zero gives `b = sum x y/sum x^2` (the sum is positive unless all `x` are 0). `r` is convex, so this is the minimum. There is one coefficient, so the residual projection has dimension `n - 1`, `s^2 = SSR/(n - 1)` is unbiased and `Var(b) = s^2/sum x^2`; the Student `t` has `n - 1` degrees of freedom. Because the fit has no intercept, the total sum of squares is `sum y^2` about 0 and `r_squared = 1 - SSR/sum y^2`.

## linear_band

`h = 1 / n + (at - mean x)^2 / Sxx`; half widths `t sd sqrt(h)` (confidence of the mean line) and `t sd sqrt(1 + h)` (prediction), `t` the two-sided Student quantile of `level` with `n - 2` degrees of freedom.

Derivation: the fitted mean at `x0` is `a + b x0 = ybar + b (x0 - xbar)`. `ybar` and `b` are uncorrelated (`Cov(ybar, b) = 0` because `sum (x_i - xbar) = 0`), so `Var = s^2 (1/n + (x0 - xbar)^2/Sxx) = s^2 h`. A new value `y0` has an independent error of variance `s^2`, so `Var(y0 - fit) = s^2 (1 + h)`. For normal errors `(fit - mean)/(s sqrt(h))` and `(y0 - fit)/(s sqrt(1 + h))` are Student `t` with `n - 2` degrees of freedom, which gives the half widths `t s sqrt(h)` and `t s sqrt(1 + h)` with `t` the two-sided quantile of the level.

## fit_work_len

`n p + n + 3 p` for `n` points and `p` coefficients; `usize::MAX` on overflow. Definition: the size the QR code uses.

## poly_fit

Design matrix with columns `(x - center)^k`, `k = 0..=degree`; Householder QR solve; the standard errors come from the triangular factor and the residual variance. Needs `n > degree + 1`. Normal equations are never formed. Rank deficiency gives `NoValue`.

Derivation: the problem is `min |y - X c|^2` with the columns `(x - center)^k`. With the Householder factorization `X = Q R` (`Q` has orthonormal columns, `R` is upper triangular and invertible when `X` has full rank) the normal equations `X^T X c = X^T y` become `R^T R c = R^T Q^T y`, so `R c = Q^T y`: back substitution, and no `X^T X` is formed (it would square the condition number). `Cov(c) = s^2 (X^T X)^-1 = s^2 R^-1 R^-T`, with `s^2 = RSS/(n - p)`, `p = degree + 1`, unbiased because the residual is the projection on a space of dimension `n - p`. Centring `x` only changes the basis of the same polynomial space, so the fitted values are the same. A zero diagonal entry of `R` means rank deficiency (`NoValue`).

## multi_fit

`y = X c` with a row-major design of `columns` columns; Householder QR solve, standard errors as for `poly_fit`. Needs `n > columns`.

Derivation: as `poly_fit` with `p = columns`: `X = Q R`, `R c = Q^T y`, `Cov(c) = s^2 R^-1 R^-T`, `s^2 = RSS/(n - columns)` unbiased by the projection argument; the standard errors are the roots of the diagonal of `Cov(c)`.

## theil_sen_work_len

`max(n (n - 1) / 2, n)`; `usize::MAX` on overflow. Definition: the size the Theil-Sen code uses.

## theil_sen

Slopes `(y_j - y_i) / (x_j - x_i)` over the pairs with different `x`, sorted in `work`; slope = their median; intercept = median of `y - slope x`. Range: positions `lo = floor((N - C) / 2)` and `N - 1 - lo` of the sorted slopes, `C = z sqrt(n (n - 1) (2 n + 5) / 18)`, `z` the two-sided normal quantile of `level` (normal approximation, no ties). Source: the median-of-slopes line (Theil; Sen); the papers were not read, so no work is registered.
