# Methods: regression

## linear_fit

Least squares line `y = intercept + slope x` on centred sums (`Sxx`, `Sxy`, `Syy` about the means). Slope `Sxy / Sxx`, intercept `mean y - slope mean x`, residual variance `SSR / (n - 2)`, standard errors and their covariance from it, `r_squared`, `t = slope / se`, and a two-sided Student `t` p-value with `n - 2` degrees of freedom. All `x` equal gives `InvalidInput`; constant `y` gives `NoValue`. Source: ordinary least squares; no text was read, so the function stays in the gap list.

## linear_fit_weighted

Minimises `sum w (y - intercept - slope x)^2` with reliability weights: weighted centred sums, residual variance `sum w r^2 / (m - 2)` with `m` the positive weights (needs 3). Equal weights give `linear_fit`. A common scale of the weights changes no result. Source: weighted least squares; no text was read.

## linear_fit_origin

`slope = sum x y / sum x^2`, `df = n - 1`, uncentred `r_squared = 1 - SSR / sum y^2`; needs 2 points. All `x` zero gives `InvalidInput`; all `y` zero gives `NoValue`. Source: least squares through the origin; no text was read.

## linear_band

`h = 1 / n + (at - mean x)^2 / Sxx`; half widths `t sd sqrt(h)` (confidence of the mean line) and `t sd sqrt(1 + h)` (prediction), `t` the two-sided Student quantile of `level` with `n - 2` degrees of freedom. Source: textbook regression bands; no text was read.

## fit_work_len

`n p + n + 3 p` for `n` points and `p` coefficients; `usize::MAX` on overflow. Definition: the size the QR code uses.

## poly_fit

Design matrix with columns `(x - center)^k`, `k = 0..=degree`; Householder QR solve; the standard errors come from the triangular factor and the residual variance. Needs `n > degree + 1`. Normal equations are never formed. Rank deficiency gives `NoValue`. Source: QR least squares; no text was read.

## multi_fit

`y = X c` with a row-major design of `columns` columns; Householder QR solve, standard errors as for `poly_fit`. Needs `n > columns`. Source: as `poly_fit`.

## theil_sen_work_len

`max(n (n - 1) / 2, n)`; `usize::MAX` on overflow. Definition: the size the Theil-Sen code uses.

## theil_sen

Slopes `(y_j - y_i) / (x_j - x_i)` over the pairs with different `x`, sorted in `work`; slope = their median; intercept = median of `y - slope x`. Range: positions `lo = floor((N - C) / 2)` and `N - 1 - lo` of the sorted slopes, `C = z sqrt(n (n - 1) (2 n + 5) / 18)`, `z` the two-sided normal quantile of `level` (normal approximation, no ties). Source: the median-of-slopes line (Theil; Sen); the papers were not read, so no work is registered.
