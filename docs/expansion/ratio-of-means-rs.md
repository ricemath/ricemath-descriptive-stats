# Ratio of two sample means (row STATS-RATIO-OF-MEANS-RS)

No source text was read for this derivation. Fieller (1954) and Welch (1947) are cited for the
methods that the code uses; their text was not read (`read: none`, locator `missing`).

## The set of ratios

Let `mx` and `my` be the two means, `vx` and `vy` the variances of the means, `c` their
covariance, `t` the Student quantile and `df` the degrees of freedom. The t test of
`mean(x) - r mean(y) = 0` is not refused when

    (mx - r my)^2 <= t^2 (vx - 2 r c + r^2 vy).

Move everything to one side: `A r^2 - 2 B r + C <= 0` with

    A = my^2 - t^2 vy,   B = mx my - t^2 c,   C = mx^2 - t^2 vx.

## Five shapes

- `A > 0` (the t test of `mean(y) = 0` is refused): the discriminant is not negative and the
  set is the bounded interval between the two roots (`Bounded`).
- `A < 0` and `D > 0`: the set is outside the two roots, two half-lines (`Outside`).
- `A < 0` and `D <= 0`: every `r` fits (`Unlimited`).
- `A = 0`: the inequality is linear, `-2 B r + C <= 0`: `AtLeast(C / 2B)` for `B > 0`,
  `AtMost(C / 2B)` for `B < 0`.
- Both standard errors 0: the limits are equal to the ratio; `my = 0` is an error.

## The discriminant without cancellation

`D = B^2 - A C`. Expand the product: the terms `mx^2 my^2` cancel by algebra, and

    D = t^2 ( Q - t^2 (vx vy - c^2) ),   Q = vx my^2 - 2 c mx my + vy mx^2.

`Q` is a sum of non-negative parts for `c = 0`, and `vx vy - c^2 = (1 - rho^2) vx vy`.
The code uses this form, so no difference of two large products is formed. `A` and `C` are
written as `(my - t sy)(my + t sy)` and `(mx - t sx)(mx + t sx)`. The roots are
`q / A` and `C / q` with `q = B + sign(B) sqrt(D)`, which avoids a second cancellation.
All values are divided by their common largest magnitude first: the ratio does not change, and
data near 1e150 do not overflow.

## Variances and degrees of freedom

- Pooled: `sp^2 = ((n1 - 1) s1^2 + (n2 - 1) s2^2) / (n1 + n2 - 2)`, `vx = sp^2 / n1`,
  `vy = sp^2 / n2`, `c = 0`, `df = n1 + n2 - 2` (exact for normal data).
- Welch: `vx = s1^2 / n1`, `vy = s2^2 / n2`, `c = 0`; the degrees of freedom are the Welch value for
  `mean(x) - r mean(y)` at the estimated ratio `r = mx / my`,
  `(a + b)^2 / (a^2 / (n1 - 1) + b^2 / (n2 - 1))` with `a = vx`, `b = r^2 vy`. This is an
  approximation: the true ratio is not known.
- Paired: sample variances and covariance with divisor `n - 1`, divided by `n`;
  `df = n - 1` (exact for normal data).

## Checks

`tests/ratio.rs` replays `tests/data/ratio.tsv` (made by `tools/oracle/gen_ratio.py`, mpmath at
50 digits), runs the paired t test at ratios inside and outside the limits, compares the data
form with the summary form and measures coverage for seeded normal data.
