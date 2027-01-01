# C library (capi/)

The C header is `capi/include/ricemath_descriptive_stats.h`. The full page is `docs/c-api.md`.

## Number types

- `_f32` functions take and give `float`. Each function has one.
- `_ratio` functions take the struct `rm_ratio { int64_t num; int64_t den; }` for each real parameter (an exact ratio `num / den`). `_i64` functions take `int64_t` for each real parameter. The library rounds each number one time to `double` and gives the result of the plain function; no function here has an exact result. A denominator of 0, or an integer that `double` cannot hold (including an integer written as a ratio), gives an error code. For example, both `_i64` with 9007199254740993 and `_ratio` with `{9007199254740993, 1}` return `RM_STATS_INVALID_INPUT`. Noninteger ratios round once to `double`. The `_i64` form is necessary because C changes an `int64_t` to `double` with no message, also above 2^53. An `int32_t` goes into `_i64` with no loss.
- Example, with the output `0 0 0`, `0.270000` three times, then `1 x`:

```text
double a, b, c, d;
int32_t e1 = rm_stats_kolmogorov_sf(1.0, &a, NULL);
int32_t e2 = rm_stats_kolmogorov_sf_ratio((rm_ratio){2, 2}, &b, NULL);
int32_t e3 = rm_stats_kolmogorov_sf_i64(1, &c, NULL);
/* e1, e2, e3 are 0; a, b and c are 0.270000 */
int32_t e4 = rm_stats_kolmogorov_sf_i64(9007199254740993, &d, &detail);
/* rm_stats_error_kind(e4) is 1 and detail.field is "x" */
```

- The functions with a list of real numbers, or a result struct of a running state, have no `_ratio` or `_i64` form: the library would have to allocate a list of `double`. They are in `docs/c-number-forms.tsv` with this reason; `python3 -I tools/gen_capi_forms.py` writes the forms from `docs/number-forms.tsv`.
