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

`(max - min) / k` with `k = ceil(log2 n) + 1`. `NoValue` when all values are equal. Source: the rule of Sturges; no text was read, so the function stays in the gap list.

## bin_width_scott

`(24 sqrt(pi))^(1/3) s n^(-1/3)`, `s` the sample standard deviation (divisor `n - 1`), needs 2 values. Source: the rule of Scott; no text was read. The function stays in the gap list.

## bin_width_freedman_diaconis

`2 IQR n^(-1/3)` with the type 7 IQR; sorts `data` in place; needs 2 values. Source: the rule of Freedman and Diaconis; no text was read. The function stays in the gap list.

## bandwidth_scott

`h = s n^(-1/5)`, `s` with divisor `n - 1`. Source: the rule of Scott; no text was read. The function stays in the gap list.

## bandwidth_silverman

`h = (4 / 3)^(1/5) s n^(-1/5)`, `s` with divisor `n - 1`. Source: the normal-reference rule of Silverman; no text was read. The function stays in the gap list.

## kde_gaussian

`f(at) = 1 / (n h sqrt(2 pi)) sum_i exp(-((at - x_i) / h)^2 / 2)`. `bandwidth` finite and above 0; `at` finite. Unit: 1 / data unit. Definition of the Gaussian kernel density estimate.

## kde_gaussian_cdf

`F(at) = (1 / n) sum_i Phi((at - x_i) / h)`, `Phi` the standard normal distribution function; lies in `[0, 1]`. Definition: the integral of the estimate above.
