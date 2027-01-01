# Methods: location

Data must be finite, with a length that `T` counts exactly. `NoValue` marks a nonfinite result.

## trimmed_mean

Sort `data` in place. Cut `k = floor(n * proportion)` values from each end (the product uses the exact binary value of `proportion`), then average the rest. `0 <= proportion < 1/2`. Definition of the trimmed mean.

## winsorized_mean

Sort `data` in place. Replace the `k = floor(n * proportion)` values at each end by the nearest retained value, then average all `n`. Same range of `proportion`. Definition of the winsorized mean.

## hodges_lehmann

The median of the `n (n + 1) / 2` Walsh averages `(x_i + x_j) / 2`, `i <= j`. The code writes them to `scratch` (midpoints that avoid overflow), sorts that part and takes the median. Needs `scratch.len() >= n (n + 1) / 2`; the input is unchanged. Source: the estimator of Hodges and Lehmann (1963); the paper was not read, so the locator is missing.

## hodges_lehmann_shift

The median of all `m n` differences `x_i - y_j`, written to `scratch` and sorted there. Positive when `x` lies above `y`. An overflowing difference gives `NoValue`. Source: Hodges and Lehmann (1963); not read.

## trimmed_mean_u

The plain call supplies the value unchanged. Independent standard deviations follow the first-order rule `s² = sum (derivative × input standard deviation)²`. For fixed ordering, retained trimmed observations have derivative `1/(n-2k)`. Winsorized endpoints have derivative `(k+1)/n`, other retained observations `1/n`, and discarded observations zero; when a single observation remains its derivative is one. A tie across unequal coefficients with nonzero input uncertainty is unavailable. The proportion is an exact setting.

## winsorized_mean_u

The plain call supplies the value unchanged. Independent standard deviations follow the first-order rule `s² = sum (derivative × input standard deviation)²`. For fixed ordering, retained trimmed observations have derivative `1/(n-2k)`. Winsorized endpoints have derivative `(k+1)/n`, other retained observations `1/n`, and discarded observations zero; when a single observation remains its derivative is one. A tie across unequal coefficients with nonzero input uncertainty is unavailable. The proportion is an exact setting.
