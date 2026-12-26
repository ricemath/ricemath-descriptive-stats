# Methods: ratio

## ratio_of_means

Calculates the ratio `mean(x) / mean(y)` of two independent samples and the set of ratios that the t test does not refuse (Fieller's limits).

Equations: `mx`, `my` are the means, `sx`, `sy` the standard errors of the means (`sd / sqrt(n)`, divisor `n - 1` for `sd`), `rho` the correlation of the two means (0 for independent samples), `t` the Student quantile at `confidence` with `df` degrees of freedom.
A ratio `r` is kept when `(mx - r my)^2 <= t^2 (sx^2 - 2 r rho sx sy + r^2 sy^2)`. With `c = rho sx sy` this is `a r^2 - 2 b r + cc <= 0` where
`a = my^2 - t^2 sy^2`, `b = mx my - t^2 c`, `cc = mx^2 - t^2 sx^2`.
Degrees of freedom: `Pooled`: `df = n1 + n2 - 2` with the pooled `sd`; `Welch`: `df = 1 / (wa^2 / (n1 - 1) + wb^2 / (n2 - 1))` with `wa`, `wb` the shares of `sx^2` and `(ratio sy)^2` in their sum (the sum of the two is 1), taken at the estimated ratio.
Shape of the answer (`RatioKind`): `a > 0`: `Bounded`, the two roots of the quadratic; `a < 0` and the discriminant above 0: `Outside` (two half-lines), otherwise `Unlimited`; `a = 0`: `AtLeast` or `AtMost` with the limit `cc / (2 b)` by the sign of `b`, `Unlimited` when `b = 0` and `cc <= 0`, otherwise `NoValue`.
Both samples constant: `Bounded` with both limits equal to the ratio.

Steps: check both samples (at least 2 finite values) and `confidence`; form the means and standard deviations in two compensated passes; form `sx`, `sy` and `df`; scale `mx`, `my`, `sx`, `sy` by their largest absolute value so no square overflows; form `a`, `b`, `cc`; form the discriminant as `t^2 (q - t^2 det)` with
`q = sx^2 my^2 - 2 c mx my + sy^2 mx^2` and `det = (1 - rho)(1 + rho) sx^2 sy^2` (the large terms cancel by algebra, so no cancellation in floating point); take the roots as `q1 = b +- root_d`, `r1 = q1 / a`, `r2 = cc / q1`, which avoids cancellation.

Range and errors: `InvalidInput` for a bad sample or `confidence`; `NoValue` when `my = 0`, when the ratio or the quantile is not finite, or when no ratio is accepted.

Derivation: the set of accepted ratios follows from squaring the t test of `mx - r my = 0` (variance `sx^2 - 2 r c + r^2 sy^2` of the difference, as written above); the discriminant identity `b^2 - a cc = t^2 (q - t^2 det)` is the one in the code comment and in `docs/expansion/ratio-of-means-rs.md`. No paper was read; Fieller (1954) is the publication of the method and Welch (1947) of the degrees of freedom (see-also).

## ratio_of_means_from_summary

Calculates the same limits from `mean1`, `sd1`, `n1`, `mean2`, `sd2`, `n2`. The equations are those of `ratio_of_means`; the input checks are `InvalidInput` for a mean that is not finite, an `sd` that is not finite or below 0, a count below 2 and a bad `confidence`; `NoValue` when `mean2 = 0`.

Steps: after the checks, the pooled or Welch standard errors and `df` are formed from the summary (the pooled `sd` is scaled by the larger `sd`); for Welch with `mean2 = 0` the degrees of freedom are `n1 + n2 - 2`; the rest is as `ratio_of_means`.

Derivation: as `ratio_of_means`; same publications as see-also.

## ratio_of_means_paired

Calculates the ratio of the means of paired samples and its Fieller limits.

Equations: `sx`, `sy` are `sd / sqrt(n)` of each sample, `rho` is the sample correlation of the pairs (divisor `n - 1`), set to 0 when one `sd` is 0 and limited to `[-1, 1]`, `df = n - 1`. The quadratic and the shapes are those of `ratio_of_means`.

Steps: check both samples (equal length, at least 2 finite values) and `confidence`; form means, standard deviations and the sum of cross products in compensated sums; form `rho`; then as `ratio_of_means`.

Range and errors: `InvalidInput` for a bad sample, different lengths or a bad `confidence`; `NoValue` when the mean of `y` is 0.

Derivation: the variance of `mx - r my` for pairs uses the covariance of the means, `rho sx sy`; the rest is as `ratio_of_means`.
