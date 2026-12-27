# Methods: moments

Every function here needs finite data with a length that `T` counts exactly. Errors: `InvalidInput` for bad data, `NoValue` for a nonfinite result. Sums use Neumaier compensation; the input is not sorted.

## mean

Arithmetic mean `sum x / n`. The code takes `m0 = sum x / n`, then adds the correction `sum (x - m0) / n`. Needs at least 1 value. Same unit as the data. Definition of the arithmetic mean.

## variance

`(sum d^2 - (sum d)^2 / n) / denominator` with `d = x - mean`. The denominator is `n` (`Bias::Biased`) or `n - 1` (`Bias::Corrected`, needs 2 values). Constant data returns exactly 0 before any sum. Unit: data unit squared. Definition of the sample variance.

## skewness

`g1 = m3 / m2^(3/2)` with `m2`, `m3` the central moments of deviations scaled by their largest magnitude. Corrected form: `g1 sqrt(n (n - 1)) / (n - 2)`, needs 3 values. Zero spread gives `NoValue`. No unit. 

Source: NIST/SEMATECH e-Handbook of Statistical Methods, Section 1.3.5.11 (the place was read by the planner on 2026-12-26 and given in the task text; this repository took it via that text). The page prints g1 = (sum (Y - Ybar)^3/N)/s^3 with s using N in the denominator, and the adjusted skewness G1 = sqrt(N (N - 1))/(N - 2) g1; the code agrees with both.

## kurtosis

Excess kurtosis `g2 = m4 / m2^2 - 3` with scaled deviations. Corrected form: `((n + 1) g2 + 6) (n - 1) / ((n - 2) (n - 3))`, needs 4 values. Zero spread gives `NoValue`. No unit. 

Source: NIST/SEMATECH e-Handbook of Statistical Methods, Section 1.3.5.11 (the place was read by the planner on 2026-12-26 and given in the task text; this repository took it via that text). The page prints kurtosis = (sum (Y - Ybar)^4/N)/s^4, less 3 for the excess form; the code agrees. The adjusted (corrected) form `((n + 1) g2 + 6) (n - 1) / ((n - 2) (n - 3))` is not on this page and has no source here: only this part has no source. Derivation of its shape: it is the ratio of the unbiased fourth cumulant estimator to the square of the unbiased variance estimator for normal data, written in g2.

## weighted_mean

`sum w x / sum w`, then a second pass corrects the centre. Weights: same length, finite, nonnegative, positive sum; zero weights are allowed. Definition of the weighted mean.

## weighted_variance

`sum w (x - mean_w)^2 / sum w` with the weighted mean. Same input rules as `weighted_mean`. Unit: data unit squared. Definition of the biased weighted variance.

## weighted_variance_frequency

`sum w (x - mean_w)^2 / (sum w - 1)`: weights count repeated observations. `NoValue` when `sum w <= 1`. Constant data gives exactly 0 when defined. Definition of the frequency-weight variance.

## weighted_variance_reliability

`sum w (x - mean_w)^2 / (W - sum w^2 / W)` with `W = sum w`. `NoValue` when the denominator is not positive (for example one nonzero weight). Constant data gives exactly 0 when defined. The form is the usual reliability-weight correction; no source was read.
