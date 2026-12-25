# Derivation of the running moments (module `streaming`)

Status: implemented in `src/streaming.rs`; tested in `tests/streaming.rs`; check values from
`tools/oracle/gen_streaming.py` (exact fractions). This file is a derivation note, not a function
spec: the module has types with methods and no free `pub fn`, so `tools/check_specs.py` has no row
for it.

## Sources

- Source: the draft `docs/sverif/proposed/online_moments.yaml` names the papers of Welford (1962)
  and Pebay (2008). `read: via`, via: that draft (the task STATS-STREAMING-MOMENTS-RS named it as
  the way). Locator: missing. The papers were not read; no formula is taken from them.
- Source: the task text STATS-STREAMING-MOMENTS-RS, `read: direct`; it gives the definition
  `M_k = sum (x_i - mean)^k` and the rule of the exponential moments (derived, see below).
- Every formula below is **derived** in this file from the definition. None is "not read".

## Push

Let `n` be the count after the push, `d = x - mean_old`, `s = d / n`. Then
`mean_new = mean_old + s`, and `x - mean_new = (n - 1) s` for the new value. For the `n - 1` old
values put `y_i = x_i - mean_old` (`sum y_i = 0`, `sum y_i^k = M_k_old`); then
`x_i - mean_new = y_i - s`. Expand `sum (y_i - s)^k` with the binomial theorem and add `((n-1) s)^k`:

- `M2 = M2_old + (n-1) s^2 + (n-1)^2 s^2 = M2_old + n (n-1) s^2`
- `M3 = M3_old - 3 s M2_old - (n-1) s^3 + (n-1)^3 s^3 = M3_old - 3 s M2_old + n (n-1) (n-2) s^3`
- `M4 = M4_old - 4 s M3_old + 6 s^2 M2_old + (n-1) s^4 + (n-1)^4 s^4`
  `= M4_old - 4 s M3_old + 6 s^2 M2_old + n (n-1) (n^2 - 3n + 3) s^4`

The code updates `M4`, then `M3`, then `M2`, so each update reads the old lower moments.

## Merge

Parts A and B with counts `na`, `nb`, `n = na + nb`, `delta = mean_B - mean_A`,
`p = delta nb / n`, `q = delta na / n`. Then `mean = mean_A + p`. The deviations of A shift by
`-p` and those of B by `+q`:

- `M2 = A2 + B2 + na p^2 + nb q^2`
- `M3 = A3 + B3 + 3 (q B2 - p A2) + nb q^3 - na p^3`
- `M4 = A4 + B4 + 4 (q B3 - p A3) + 6 (p^2 A2 + q^2 B2) + na p^4 + nb q^4`

The generator applies these rules to exact fractions at 3 split points and asserts that the result
equals the sums of the whole data set, in both orders.

## Weighted and covariance

Weighted: `W' = W + w`, `mean' = mean + (w / W') d`, `M2' = M2 + w d (x - mean')`; merge:
`M2 = A2 + B2 + delta^2 WA WB / W`. Covariance: `mean_x' = mean_x + dx / n`,
`sxy' = sxy + dx (y - mean_y')`, merge: `sxy = A + B + dx dy na nb / n`.

## Exponential moments (derived)

With weights `alpha (1 - alpha)^j` for the j-th newest value and `(1 - alpha)^(n-1)` for the first,
`mean_n = (1 - alpha) mean_(n-1) + alpha x_n`. The variance about `mean_n` with the same weights is
`(1 - alpha) (var_(n-1) + (mean_(n-1) - mean_n)^2) + alpha (x_n - mean_n)^2`. Put
`mean_n - mean_(n-1) = alpha d` and `x_n - mean_n = (1 - alpha) d`: the variance is
`(1 - alpha) (var_(n-1) + alpha d^2)`. The generator confirms this against the direct sums.

## Mean with extra precision

A mean near `1e9` with spread near 1 loses digits when it is updated in one double. The state keeps
the low part `lo` of the mean (error-free two-sum, Knuth); the distance is `d = (x - mean) - lo`.
This is why the state of `f64` is 64 bytes.
