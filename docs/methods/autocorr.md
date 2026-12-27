# Methods: autocorr

All five functions use the mean `m` of the data and need at least 1 value, finite and not constant, and a
`max_lag` below the length (at least 1 for `ljung_box`). `out` needs `max_lag + 1` elements. The inputs are
not changed.

## autocovariance_biased

Calculates `c_k = (1 / n) sum_(t) (x_t - m)(x_(t+k) - m)` for `k = 0..=max_lag`, written to `out[k]`.
The unit is the unit of the data squared. The divisor `n` gives a positive semidefinite sequence.
This is the definition of the biased autocovariance estimate. Constant data are an error.

## autocovariance_unbiased

Calculates `c_k = (1 / (n - k)) sum_(t) (x_t - m)(x_(t+k) - m)` for `k = 0..=max_lag`. The unit is the unit
of the data squared. This is the definition of the autocovariance estimate with divisor `n - k`.

## autocorrelation_biased

Calculates `r_k = c_k / c_0` with the biased `c_k`. `out[0]` is 1 and every `|r_k|` is at most 1. No unit.
This is the definition of the sample autocorrelation.

## autocorrelation_unbiased

Calculates `r_k = c_k / c_0` with the divisor `n - k` in `c_k` (and `n - 0` in `c_0`). `out[0]` is 1;
`|r_k|` can exceed 1 at large lags. No unit.

## ljung_box

Calculates `Q = n (n + 2) sum_(k=1)^(h) r_k^2 / (n - k)` with the biased autocorrelation `r_k` and
`h = max_lag`. No unit. Under no autocorrelation `Q` follows a chi-square distribution with `h` degrees of
freedom; the function does not compute the p-value.

Steps: form the biased autocorrelation up to lag `h`, add the weighted squares, scale.

Source: NIST/SEMATECH e-Handbook of Statistical Methods, Section 6.4.4.8.1 (the place was read by the planner on 2026-12-26 and given in the task text; this repository took it via that text). The page prints Q = n (n + 2) sum over k = 1..m of r_k^2/(n - k); the code agrees. Ljung and Box (1978) was not read.
