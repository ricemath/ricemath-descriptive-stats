# Methods: streaming

All types hold a fixed number of values and never allocate. Pushed values must be finite. `merge` joins two parts; an empty part is the identity.

## RunningMoments

State: count, mean (with a low part kept by two-sum), min, max and central sums `M2`, `M3`, `M4`. With `n` the count after the push, `d = x - mean_old`, `s = d / n`: `M2 += n (n-1) s^2`; `M3 += n (n-1) (n-2) s^3 - 3 s M2_old`; `M4 += n (n-1) (n^2 - 3n + 3) s^4 - 4 s M3_old + 6 s^2 M2_old`. The highest moment updates first. `merge` combines two states by the pairwise rule of the same sums. Results: `mean`, `variance` (`M2 / (n - 1)`), `variance_population`, `standard_deviation`, `standard_error`, `skewness`, `kurtosis` (by `Bias`), `min`, `max`. Update rules were derived in `spec/streaming.yaml` and not copied from a source; the function names stay without a source.

## RunningWeighted

State: count, sum of weights `sw`, sum of squared weights, weighted mean and `M2`. A push needs finite `x` and a weight above 0 (a zero weight is rejected here). Update: `sw += w`, `d = x - mean`, `mean += d w / sw`, `M2 += w d (x - mean_new)`. `merge` combines two states. Derived in `spec/streaming.yaml`.

## RunningCovariance

State: count, means `mx`, `my`, and sums `sxx`, `syy`, `sxy`. Push: `dx = x - mx`, `dy = y - my`, `mx += dx / n`, `my += dy / n`, `sxx += dx (x - mx)`, `syy += dy (y - my)`, `sxy += dx (y - my)`. Results (need 2 pairs): `covariance = sxy / (n - 1)`; `correlation = sxy / (sqrt(sxx) sqrt(syy))` cut to `[-1, 1]` (`NoValue` if `sxx` or `syy` is 0); `slope = sxy / sxx`; `intercept = my - slope mx`. `merge` combines two states. Derived in `spec/streaming.yaml`.

## ExponentialMoments

`alpha` in `(0, 1]` (`new` rejects other values). First push: `mean = x`, `var = 0`. Later pushes: `d = x - mean`, `mean += alpha d`, `var = (1 - alpha) (var + alpha d^2)`. Derived in `spec/streaming.yaml`.
