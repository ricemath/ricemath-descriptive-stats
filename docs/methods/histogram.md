# Methods: histogram

Data must be finite and nonempty. Bin rule for counts: bin `i` is `[edges[i], edges[i + 1])`; the last bin also holds its upper edge; values outside the edges are not counted. Checks run in the order data, edges, output slice.

## histogram_counts

Writes `edges.len() - 1` counts and returns the number of values inside the edges. Edges: at least 2, finite, strictly increasing. Definition of a histogram.

## histogram_density

`count_i / (m (e_(i+1) - e_i))`, `m` the number of values inside the edges. Integrates to 1 over the edges. Unit: 1 / data unit. `NoValue` when `m = 0`. Definition.

## histogram_equal_counts

Edges `lo + (hi - lo) i / bins`, `i = 0..=bins`, then the bin rule above. `lo` and `hi` finite, `hi > lo`, `bins > 0`. Definition.

## histogram_equal_density

`count_i / (m w)` with `w = (hi - lo) / bins`. `NoValue` when `m = 0`. Definition.

## histogram_weighted

`sums[i]` is the sum of `weights[j]` over the values in bin `i`; returns the total weight inside the edges. Weights finite, nonnegative, same length as data. Definition.

## histogram_weighted_density

`sums_i / (W (e_(i+1) - e_i))`, `W` the weight inside the edges. `NoValue` when `W = 0`. Definition.

## bin_width_sturges

`(max - min) / k` with `k = ceil(log2 n) + 1`. `NoValue` when all values are equal.

Derivation: a binomial histogram with `k` bins has `2^(k-1)` values (the sum of the binomial coefficients of order `k - 1`), so `n = 2^(k-1)` and `k = 1 + log2 n`. Definition: the code rounds up to `k = ceil(log2 n) + 1` and uses the width `(max - min)/k`.

## bin_width_scott

`(24 sqrt(pi))^(1/3) s n^(-1/3)`, `s` the sample standard deviation (divisor `n - 1`), needs 2 values.

Derivation: for a histogram with bin width `h`, the integrated variance is `1/(n h)` and the integrated squared bias is `(h^2/12) R(f')` with `R(f') = integral f'^2` (inside a bin the estimate is the mean of `f` over the bin, which differs from `f(x)` by about `f'(x)` times the offset of `x` from the bin centre, and the squared offset has mean `h^2/12`). The sum `1/(n h) + (h^2/12) R(f')` has its minimum where `-1/(n h^2) + h R(f')/6 = 0`, so `h = (6/(n R(f')))^(1/3)`. For a normal density `R(f') = 1/(4 sqrt(pi) s^3)`, so `h = (24 sqrt(pi))^(1/3) s n^(-1/3)`, with the sample standard deviation `s`.

## bin_width_freedman_diaconis

`2 IQR n^(-1/3)` with the type 7 IQR; sorts `data` in place; needs 2 values.

Derivation: the same minimum `h = (6/(n R(f')))^(1/3)` as `bin_width_scott`, with the scale `s` replaced by a robust one. Definition: the rule `2 IQR n^(-1/3)` is a definition; for normal data `2 IQR = 2.70 s` against `3.49 s` of the Scott rule, a robust and smaller width.

## bandwidth_scott

`h = s n^(-1/5)`, `s` with divisor `n - 1`.

Derivation: for the Gaussian kernel the integrated variance is `1/(2 sqrt(pi) n h)` and the integrated squared bias is `(h^4/4) R(f'')`. The minimum is at `h^5 = 1/(2 sqrt(pi) n R(f''))`; a normal density has `R(f'') = 3/(8 sqrt(pi) s^5)`, so `h = (4/3)^(1/5) s n^(-1/5)`. Definition: this rule rounds `(4/3)^(1/5) = 1.059` to 1, so `h = s n^(-1/5)`.

## bandwidth_silverman

`h = (4 / 3)^(1/5) s n^(-1/5)`, `s` with divisor `n - 1`.

Derivation: the minimum of `1/(2 sqrt(pi) n h) + (h^4/4) R(f'')` satisfies `-1/(2 sqrt(pi) n h^2) + h^3 R(f'') = 0`, so `h^5 = 1/(2 sqrt(pi) n R(f''))`. With the normal value `R(f'') = 3/(8 sqrt(pi) s^5)` this is `h^5 = 4 s^5/(3 n)`, so `h = (4/3)^(1/5) s n^(-1/5)`.

## kde_gaussian

`f(at) = 1 / (n h sqrt(2 pi)) sum_i exp(-((at - x_i) / h)^2 / 2)`. `bandwidth` finite and above 0; `at` finite. Unit: 1 / data unit. Definition of the Gaussian kernel density estimate.

## kde_gaussian_cdf

`F(at) = (1 / n) sum_i Phi((at - x_i) / h)`, `Phi` the standard normal distribution function; lies in `[0, 1]`. Definition: the integral of the estimate above.
