Mutants not caught before this row: 38; killed by this row: 6 (by reasoning and tests, not confirmed by a new mutation run); listed as equivalent: 14; not killed and not proven equivalent: 18 (see the last section).

Lines are given as in the row text; they may have moved. The mutation run was not repeated in this session.

## Killed (tests in `tests/mutants_3_fisher_correlation.rs`)

| Location | Mutation | Test |
| --- | --- | --- |
| correlation.rs 277 `kendall_tau_b` | `n - 1` to `n / 1` | `kendall_even_length_uses_the_exact_pair_count` |
| correlation.rs 321 `kendall_tau_b_merge` | `n - 1` to `n / 1` | `kendall_even_length_uses_the_exact_pair_count` |
| scale.rs 182 `pair_count` | `n - 1` to `n / 1` | `qn_even_length_needs_exactly_the_pair_count` |
| correlation.rs 398 `merge_inversions` | `r < l` to `r <= l` | `kendall_merge_agrees_with_quadratic_on_ties` |
| fisher.rs 129 `fisher_exact` | `weight < MIN_POSITIVE` to `==` | `fisher_extreme_table_underflows_to_zero` |
| moments.rs 37, 38 `constant` | `false`; `==` to `!=` | `constant_data_report_zero_variance` |

## Equivalent

| Location | Mutation | Reason |
| --- | --- | --- |
| correlation.rs 112 | `r64 < 0.0` to `<=` | At `r64 == 0` the two-sided value is 1, so `1 - small` and `small` are both 0.5. |
| correlation.rs 113 | `r64 > 0.0` to `>=` | Same: both branches give 0.5 at `r64 == 0`. |
| correlation.rs 127 | `v.abs() < tiny` to `<=` | At `abs(v) == tiny` the branch returns `+-tiny`, which equals `v`. |
| correlation.rs 128 | `-tiny` deleted | `v < 0` with `abs(v) < 1e-292` cannot occur (`1 + y` is 0 or at least 1e-16 in size); at `v == 0` both branches return `tiny`. |
| correlation.rs 128 | `v < 0.0` to `>` | Same: at `v == 0` the result is `tiny` in both cases. |
| correlation.rs 386 `pair_sort` | `len / 2` to `len * 2` | `pair_sift` loops while `root < end / 2`, so roots above `len / 2` do nothing. |
| quantile.rs 232 | `len / 2` to `len * 2` | Same heap-build loop; extra roots do nothing. |
| fisher.rs 100 | `t < a` to `<=` | The loop body runs only when `t != a`. |
| fisher.rs 103 | `observed < MIN_POSITIVE` to `<=`, `==` | Weights below the minimum are never added, so `p` is 0 for both the break and the long walk. |
| fisher.rs 129 | `weight < MIN_POSITIVE` to `<=` | Needs a weight exactly equal to the smallest normal value. |
| fisher.rs 277 | `t < bound` to `<=`; `t > bound` to `>=` | The extra step has weight 0 (the ratio has a zero factor), which is below the minimum and breaks. |
| fisher.rs 280 | `weight < MIN_POSITIVE` to `<=` | Needs a weight exactly equal to the smallest normal value. |
| mann_whitney.rs 199 | `u > product / 2` to `>=` | At `u == product / 2` the reflected tail is equal by symmetry, and both sums are exact integers. |
| fisher.rs 256, 299 | `>` to `>=`; `residual < 0` to `<=` | Differs only at an exact tie; at the symmetric table the log-odds differ by one float and `exp` rounds both to 1.0. |

## Not killed, not proven equivalent

- correlation.rs 125 `tiny = MIN_POSITIVE / EPSILON` to `%`: changes only a value `v == 0` replaced in `protect`; no input found that reaches it.
- correlation.rs 128 `<` to `<=` and `<` to `==`: differ only if `v == 0` exactly; no input found.
- fisher.rs 94 (five mutants): the mode only picks the start of the walk; results differ in rounding only. No test with a known exact value found.
- fisher.rs 280 `<` to `==`: weights below the minimum add less than 1e-308 relative; no visible change found.
- mann_whitney.rs 163 `count > limit` to `>=`: needs the f32 case m = 1, n = 2^22 - 1 (a count of exactly 2^22). A test was written; it took 6 s in a debug build, over the 5 s limit, so it was removed.
- moments.rs 78 `(x - m).abs()` to `(x + m).abs()`: only the scale changes; the moments differ in rounding only. No test found.
- moments.rs 157 `w * x` to `w + x`: only the first estimate of the centre; the correction pass repairs it.

## Loops with a time-out (29 mutants)

- fisher.rs 92, 102, 128, 164-166, 254-257, 279: the loops in `fisher_exact` (`while t != a`, `while t != bound`) have no iteration limit. A changed sign on `t + 1` or `t - 1` moves `t` away from `a` and the loop does not stop; it ends only if the weight falls below the smallest normal value. A changed line can run it with no limit. Not changed in this row.
- fisher.rs 295 `||` to `&&` in `solve`: the bisection stops only when the middle equals an end; with `&&` it can run with no limit.
- fisher.rs 279 (`equation`): the `while left < right` bisection and the walks have no counter.
- quantile.rs 188, 189, 193 `index_of`: `while low < high` has no counter; a wrong `mid` can leave `low` and `high` unchanged and loop forever.
- `beta_lower` has a limit of 10000 steps and cannot run without a limit.
