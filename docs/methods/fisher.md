# Methods: fisher

## fisher_exact

Table `[[a, b], [c, d]]`. With fixed margins `P(A = t) = C(a+b, t) C(c+d, a+c-t) / C(N, a+c)`. `Less` sums
`P(A <= a)`, `Greater` sums `P(A >= a)`, `TwoSided` sums the probabilities at most `P(A = a) (1 + 1e-7)`. The
p-value is capped at one; a zero margin gives one. The sample odds ratio `a d / (b c)` is infinite when
`b c = 0 < a d`. Definition of the exact test of a 2 x 2 table.

## fisher_conditional_odds_ratio

The conditional maximum-likelihood odds ratio: weights `C(a+b, t) C(c+d, a+c-t) psi^t` and log-odds bisection
that solves `E_psi[A] = a`. Support endpoints give zero or infinity; a zero margin gives NaN.

## fisher_odds_ratio_interval

Exact conditional interval: log-odds bisection inverts the inclusive tails at `(1 - confidence) / 2` for
`TwoSided`; one-sided bounds use `1 - confidence` (`Less` starts at zero, `Greater` ends at infinity). A zero
margin gives `(0, infinity)`.
Source: no text was read for the inversion; the function stays in the gap list.
