Mutants not caught before this row: 25; killed by this row: 11; listed as equivalent: 14.

Equivalent mutants in `src/correlation.rs` (lines of the base before the test module was added):

| Location | Mutation | Why no test can tell it apart |
|---|---|---|
| line 112 (correlation_test), col 37 | `<` to `<=` | At `r64 == 0.0` the code has set `two = 1.0`, so `small = 0.5` and `1.0 - small == small`. |
| line 113 (correlation_test), col 34 | `>` to `>=` | Same fact: at `r64 == 0.0`, `1.0 - small == small`. |
| line 125 (beta_lower), col 34 | `/` to `%` | `tiny` is only used as the divisor in `1/tiny`, which is then added to 1 and absorbed; `MIN_POSITIVE` gives the same bits as `MIN_POSITIVE / EPSILON` in a 180-input search of zero-denominator cases. |
| line 127 (beta_lower), col 20 | `<` to `<=` | A value of exactly `tiny` is returned as `tiny` with its own sign, so the result is the value itself. |
| line 128 (beta_lower), col 18 | `<` to `<=` | `protect` reaches this test only for `v == 0` (a sum `1 + t` of floats is 0 or at least 2^-53 in size); the sign of `tiny` is then lost, because `1/(+-tiny)` is added to 1 and absorbed, and the later products are mirror images. |
| line 128 (beta_lower), col 18 | `<` to `==` | Same: only `v == 0` reaches it, and the sign of `tiny` does not change a bit of the result. |
| line 128 (beta_lower), col 18 | `<` to `>` | For `v == 0` both `0 < 0` and `0 > 0` are false, and a nonzero `v` with `abs(v) < tiny` cannot occur. |
| line 128 (beta_lower), col 26 | delete `-` | The `-tiny` branch needs `v < 0` with `abs(v) < tiny`, which cannot occur (see above). |
| line 277 (kendall_tau_b), col 16 | `-` to `/` | This is the branch for odd `n`, where `(n / 1) / 2 == (n - 1) / 2` in integer division. |
| line 293 (kendall_tau_b), col 24 | `<` to `<=` | The `if` at line 292 has already shown `xi != xj`, so `xi <= xj` equals `xi < xj`. |
| line 293 (kendall_tau_b), col 37 | `<` to `<=` | The `if` at line 292 has already shown `yi != yj`, so `yi <= yj` equals `yi < yj`. |
| line 321 (kendall_tau_b_merge), col 16 | `-` to `/` | Same as line 277: for odd `n`, `(n / 1) / 2 == (n - 1) / 2`. |
| line 386 (pair_sort), col 29 | `/` to `*` | The extra roots are at least `len / 2`, and `pair_sift` does nothing when `root >= end / 2`. |
| line 398 (merge_inversions), col 17 | `<` to `<=` | The extra pass at `width == len` has an empty right half, so it counts no inversion and copies the values unchanged. |

Killed by this row (test name; file):

- line 103 `>` to `>=`, `/` to `%`, `/` to `*`: `correlation_test_switches_branch_above_the_limit_only` (unit test in `src/correlation.rs`).
- line 125 `/` to `*`, line 127 `<` to `==`: `beta_lower_keeps_a_zero_denominator_finite` (same module).
- line 181 `||` to `&&`: `pearson_one_constant_input_is_zero_variance` (`tests/mutants_1_correlation.rs`).
- line 212 `+` to `-`, `/` to `*`: `center_adds_the_divided_correction` (unit test).
- line 302 `||` to `&&`: `kendall_one_constant_input_is_all_pairs_tied` (`tests/mutants_1_correlation.rs`).
- line 342 `||` to `&&`: `kendall_merge_one_constant_input_is_all_pairs_tied` (`tests/mutants_1_correlation.rs`).
- line 365 `<` to `<=`: `pair_less_is_strict_on_equal_pairs` (unit test).
