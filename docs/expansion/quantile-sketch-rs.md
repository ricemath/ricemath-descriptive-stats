# Quantile sketch with a relative error bound (Rust)

Module `ricemath_descriptive_stats::streaming`, type `QuantileSketch`. This note derives the method.
No paper was read for it; the family of methods with bins of constant relative width is named in
`spec/derivations/streaming_quantiles.md` only as a citation with `read: none`.

## Derivation

Let `a` in (0, 1) be the wanted relative error and `g = (1 + a) / (1 - a)`. Let `m > 0` be the
smallest absolute value that the memory covers. Bin `k` (k = 0, 1, ..., L-1) holds the positive
values `x` with `m g^(k-1) < x <= m g^k`; bin 0 holds `x = m` (smaller values are outside).

Take the estimate `e_k = 2 m g^k / (g + 1)`. For `x` in bin `k`, `x` lies in `(m g^k / g, m g^k]`.

- At the top, `x = m g^k`: `(x - e_k) / x = 1 - 2 / (g + 1) = (g - 1) / (g + 1)`.
- At the bottom, `x = m g^k / g`: `(e_k - x) / x = 2 g / (g + 1) - 1 = (g - 1) / (g + 1)`.

Since `g = (1 + a) / (1 - a)`, `(g - 1) / (g + 1) = a`. The relative error `|e_k - x| / x` is
linear in `1/x` inside the bin, so its largest value is at the two ends and equals `a`. Negative
values use the same bins on `|x|` in a second slice, and zero has its own counter.

## Quantile and the mark

The quantile of rank `r = ceil(q n)` (at least 1) is the `r`-th smallest value. The sketch keeps
the order of the values by region: negative values over the range (most negative), negative bins
from the largest `k` down, negative values under the range, zeros, positive values under the range,
positive bins from `k = 0` up, positive values over the range. The cumulative count tells the region
of rank `r`. In a bin or in the zero region the exact quantile is a value of that bin, so the
estimate is within `a` of it (`bound_holds = true`). In a region outside the range the sketch holds
no bin for the value: it returns the nearest end of the range and `bound_holds = false`. A quantile
is never returned without this mark.

## Determinism

There is no random number and no compaction. A bin index depends on the value only (binary search
over the limits `m g^k`, computed with `Float::exp`), and counts are integers, so equal data in any
order gives equal counts, and a merge (sum of counts, equal settings only) equals one pass.

## Memory and cost

`2 L` counts of 8 bytes plus five counters, from the caller. The covered range is
`[m, m g^(L-1)]`; for `a = 0.01`, `g` is about 1.0202 and 2000 bins cover about 17 decades. A push
costs `log2(L)` evaluations of `exp`.

## Limits

The float rounding of `exp` can put a value on the wrong side of a bin limit by one unit in the
last place, so the bound holds up to a few units of the type epsilon. The counts of the type
are exact up to `2^53` (`f64`) or `2^24` (`f32`).
