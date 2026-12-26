# Methods: streaming

All types hold a fixed number of values and never allocate. Pushed values must be finite. `merge` joins two parts; an empty part is the identity.

## RunningMoments

State: count, mean (with a low part kept by two-sum), min, max and central sums `M2`, `M3`, `M4`. With `n` the count after the push, `d = x - mean_old`, `s = d / n`: `M2 += n (n-1) s^2`; `M3 += n (n-1) (n-2) s^3 - 3 s M2_old`; `M4 += n (n-1) (n^2 - 3n + 3) s^4 - 4 s M3_old + 6 s^2 M2_old`. The highest moment updates first. `merge` combines two states by the pairwise rule of the same sums. Results: `mean`, `variance` (`M2 / (n - 1)`), `variance_population`, `standard_deviation`, `standard_error`, `skewness`, `kurtosis` (by `Bias`), `min`, `max`. Update rules were derived in `spec/streaming.yaml` and not copied from a source; the function names stay without a source.

## RunningWeighted

Count, sum of weights, weighted mean and weighted `M2`, updated by the weighted form of the same one-pass rule; `merge` combines two states. `mean` and `variance` as for weights that are reliability weights. Derived in `spec/streaming.yaml`.

## RunningCovariance

Count, both means, `Cxx`, `Cyy`, `Cxy` updated one pair at a time (centred cross sum with the old and new mean); `merge` combines two states. `covariance` = `Cxy / (n - 1)`, `correlation` = `Cxy / sqrt(Cxx Cyy)`, `slope` = `Cxy / Cxx`, `intercept` = `mean y - slope mean x`. Derived in `spec/streaming.yaml`.

## ExponentialMoments

Exponentially weighted mean and variance with `alpha` in `(0, 1]`: each push moves the mean by `alpha (x - mean)` and updates the variance with the matching recursion. `new` rejects a bad `alpha`. Derived in `spec/streaming.yaml`.
