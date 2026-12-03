Not caught before this row: 40; killed by this row: 30 expected (2 checked by hand); listed as equivalent or not killed: 10.

`cargo mutants` was not run in this session (the tool call was not allowed). The sets below come from reading the code and the tests. Only the two location/center sign mutants were applied by hand and seen to fail. Rerun the step 1 command to confirm the rest.

## Killed by `tests/mutants_2_fisher_moments.rs` (expected)

| Location | Mutation | Test |
|---|---|---|
| moments.rs 33 center | `+` to `-` (checked by hand) | `mean_correction_pass_adds_the_residual` |
| moments.rs 157, 164 weighted_center | `*` to `+`; `+` to `-` | `weighted_mean_correction_pass_and_products` |
| moments.rs 37, 38 constant | `false`; `==` to `!=` | `constant_data_has_zero_variance_and_no_shape` |
| moments.rs 70 variance | `-` to `+`; `*` to `+`; `/` to `*` | `variance_uses_the_residual_term_with_the_right_sign_and_size` |
| location.rs 218 location_mean | `+` to `-` (checked by hand) | `location_means_are_correctly_rounded_f32` |
| quantile.rs 211 interpolate | all 8 | `quantile_interpolates_without_overflow` |
| mann_whitney.rs 156, 163 exact_total | `-` to `+`; `>` to `==` | `exact_test_count_limit_depends_on_the_mantissa` |
| fisher.rs 166 table_count | `*` to `/` | `fisher_counts_above_2_pow_32_keep_their_high_word` |

## Equivalent (one code fact each)

| Location | Mutation | Reason |
|---|---|---|
| mann_whitney.rs 163 exact_total | `>` to `>=` | The count equals the limit only if a binomial `C(n+i, i)` is a power of two, which needs `n + i` as a power of two with `i = 1`, so an input of 2^51 values. |
| mann_whitney.rs 194 exact_cdf | `>` to `>=` | At `u == product / 2` the reflected tail `(total - P(U<u))/total` and the direct tail `P(U<=u)/total` are the same integer ratio by symmetry of the counts. |
| fisher.rs 94 (5 mutants) | mode estimate | The mode only sets the scale of the relative weights; the p-value is the ratio `selected / total`, which does not depend on the scale. |
| fisher.rs 100 | `<` to `<=` | The loop runs only while `t != a`, so `t < a` and `t <= a` are the same there. |
| fisher.rs 103, 129 | `<` to `<=` / `==` | A weight that is exactly `MIN_POSITIVE` does not occur; later weights below it add 0 or a subnormal to both sums. |
| fisher.rs 256, 277, 280, 299 | `>` to `>=`, `<` to `<=` / `==` | The ratio is 0 at both support ends, so the weight is 0 and the loop breaks before it adds; a tie in the mode search only moves the mode; a zero residual means the root is at log odds 0, where `exp` of the result is 1.0 on both sides. |
| quantile.rs 232 weighted_quantile | `/` to `*` | Extra roots are beyond the last leaf and `sift_pairs` does nothing for them; the real roots are still visited in descending order. |
| moments.rs 78 scaled_moments | `-` to `+` | The scale only normalizes the moments, and the result does not depend on it, except in rounding bits; no test pins those bits (not killed). |

## Timeouts (30)

All are in loops with a bound that the mutation changes or removes. Only these can run with no limit:

- quantile.rs 188 `index_of`: `<` to `<=` makes `while low < high` run when `low == high`; `low = mid` then leaves both unchanged, so it can loop for ever. Lines 189 and 193 change `mid` and the bound in the same way; `mid` can stay on a value, so no limit stops these.
- location.rs 196 `cut_index`: `count + ONE` to `*` or `-` means `count` never reaches `k`, so the loop has no limit when `k > 0`.
- fisher.rs 295 `solve`: `||` to `&&` removes the stop test; the loop has no iteration limit, only the float midpoint test.
- fisher.rs 254-257 mode search in `equation`: the interval `left .. right` may stop shrinking when `middle` is changed, so there is no limit.
- fisher.rs 92, 102, 128, 164-166, 279: they change the support bounds, the step or the count; the loops end only when `t` reaches the bound, which may never happen. They have no other limit.

No code was changed for these.

## Code that is wrong

None found.
