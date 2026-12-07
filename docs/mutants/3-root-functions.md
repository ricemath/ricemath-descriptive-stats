# Mutation record 3: the root functions of D1.1 (finding F6, D7.8)

Status: PARTIAL run. The run was stopped after 234 of 1469 mutants because the session had a 40-minute
limit and 2 CPU cores (about 5 mutants a minute). A continuation must run the rest.

## Command

```
CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=1 nice -n 10 cargo mutants -p ricemath-stats -j 2 --timeout 60 \
  --output /tmp/mut-f6b \
  -f src/correlation.rs -f src/fisher.rs -f src/location.rs -f src/mann_whitney.rs -f src/moments.rs \
  -f src/order.rs -f src/quantile.rs -f src/scale.rs -f src/wilcoxon.rs -- --lib --tests
```

Base: commit 290b214. Unmutated baseline: 27 s build, 7 s test.

## Modules (the root re-exports of `src/lib.rs`)

| Module | Root functions |
|---|---|
| src/correlation.rs | pearson, spearman, kendall_tau_b, kendall_tau_b_merge, pearson_test, spearman_test |
| src/fisher.rs | fisher_exact, fisher_conditional_odds_ratio, fisher_odds_ratio_interval |
| src/location.rs | hodges_lehmann, hodges_lehmann_shift, trimmed_mean, winsorized_mean |
| src/mann_whitney.rs | mann_whitney |
| src/moments.rs | mean, variance, skewness, kurtosis, weighted_mean, weighted_variance, weighted_variance_frequency, weighted_variance_reliability |
| src/order.rs | median, rank, sort_values |
| src/quantile.rs | quantile, quantile_sorted, iqr, weighted_quantile, weighted_quantile_sorted, weighted_median |
| src/scale.rs | mad, mad_normal, qn, sn |
| src/wilcoxon.rs | wilcoxon |

## Counts

| | Count |
|---|---|
| Mutants found | 1469 |
| Tested before the stop (src/correlation.rs, 233 of its 329, file order) | 234 |
| Caught | 200 |
| Missed | 11 |
| Timeout | 1 (308:39, listed below) |
| Unviable | 22 |
| Not tested (stopped) | 1235 |

## Missed and timeout mutants

Line numbers are those of commit 290b214. The first eleven rows are missed, the last row is the timeout. The reasons of the first eleven are the facts of
`docs/mutants/1-correlation.md` (that record used the line numbers before the test module moved them by 4
or 7 lines).

| Location | Mutation | Reason or killing test |
|---|---|---|
| correlation.rs 116:37 correlation_test | `<` to `<=` | Equivalent: at `r64 == 0.0` the code sets `two = 1.0`, so `small = 0.5` and `1.0 - small == small`. |
| correlation.rs 117:34 correlation_test | `>` to `>=` | Equivalent: same fact as 116:37. |
| correlation.rs 129:34 beta_lower | `/` to `%` | Equivalent: `tiny` is used only as the divisor in `1/tiny`, which is added to 1 and absorbed (record 1). |
| correlation.rs 131:20 beta_lower | `<` to `<=` | Equivalent: a value of exactly `tiny` is returned as itself. |
| correlation.rs 132:18 beta_lower | `<` to `<=` | Equivalent: only `v == 0` reaches this test, and the sign of `tiny` changes no bit of the result. |
| correlation.rs 132:18 beta_lower | `<` to `==` | Equivalent: same fact as the line above. |
| correlation.rs 132:18 beta_lower | `<` to `>` | Equivalent: for `v == 0` both `0 < 0` and `0 > 0` are false; a nonzero `v` below `tiny` cannot occur. |
| correlation.rs 132:26 beta_lower | delete `-` | Equivalent: the `-tiny` branch needs `v < 0` with `abs(v) < tiny`, which cannot occur. |
| correlation.rs 284:16 kendall_tau_b | `-` to `/` | Equivalent: odd-`n` branch, where `(n / 1) / 2 == (n - 1) / 2` in integer division. |
| correlation.rs 300:24 kendall_tau_b | `<` to `<=` | Equivalent: the `if` above has shown `xi != xj`, so `xi <= xj` equals `xi < xj`. |
| correlation.rs 300:37 kendall_tau_b | `<` to `<=` | Equivalent: the `if` above has shown `yi != yj`. |
| correlation.rs 308:39 kendall_tau_b | `-` to `/` (`pairs - n2` to `pairs / n2`) | Killed by `kendall_tau_b_subtracts_the_ties_of_y` (`tests/mutants_3_root_functions.rs`); applied by hand and seen to fail. |

The timeout mutant makes a wrong result (a 60 s timeout, not a hang in the test of record); the new test
fails on it in under 1 s.

## Remaining work

Run the command above with `--re` or `--shard` over the 1235 untested mutants (the rest of
src/correlation.rs and the other eight modules), and give each missed mutant a reason or a killing test.
