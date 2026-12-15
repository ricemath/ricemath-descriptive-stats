# Mutation record 3: the root functions of D1.1 (finding F6, D7.8)

Status: PARTIAL run. The run was stopped after 233 of 1469 mutants because the session had a 40-minute
limit and 2 CPU cores (about 5 mutants a minute). A continuation must run the rest.

## Command

```
CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=1 nice -n 10 cargo mutants -p ricemath-descriptive-stats -j 2 --timeout 60 \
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
| Tested before the stop (src/correlation.rs, 233 of its 329, file order) | 233 |
| Caught | 200 |
| Missed | 11 |
| Timeout | 0 |
| Unviable | 22 |
| Not tested (stopped) | 1236 |

## Missed mutants

Line numbers are those of commit 290b214. All 11 are equivalent; no test can kill them. The reasons are the facts of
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

Extra test: `tests/mutants_3_root_functions.rs` checks the tie correction of `y` in kendall_tau_b
(`pairs - n2`, line 308). The run caught the mutant 308:39 `-` to `/` already; the test pins it with a
small case derived from the definition and fails on that mutant (applied by hand).

## State of the four modules of the continuation

The counts are from the run at commit 290b214. No newer mutant run is recorded here.

| Module | Caught | Missed | Timeout | Unviable | Not tested |
|---|---|---|---|---|---|
| src/correlation.rs | 200 | 11 | 0 | 22 | 96 of 329 (the end of the file, in file order) |
| src/fisher.rs | 0 | 0 | 0 | 0 | all |
| src/mann_whitney.rs | 0 | 0 | 0 | 0 | all |
| src/wilcoxon.rs | 0 | 0 | 0 | 0 | all |

`cargo mutants --list` on the current source (2026-12-15) gives these mutant numbers. The command lists the
mutants and tests none of them.

| Module | Mutants listed |
|---|---|
| src/correlation.rs | 329 |
| src/fisher.rs | 477 |
| src/mann_whitney.rs | 120 |
| src/wilcoxon.rs | 127 |

The counts of src/correlation.rs in the table above are for the old source. On the current source, all 329
mutants of src/correlation.rs are still to be tested.

## Remaining work

Continuation (2026-12-15): the source has changed since commit 290b214, so src/correlation.rs is run
again in full. The keeper (`cargo-mutants`) gets one request at a time: src/correlation.rs first, then
src/fisher.rs, src/mann_whitney.rs and src/wilcoxon.rs.

Run the command above with `--re` or `--shard` over the 1236 untested mutants (the rest of
src/correlation.rs and the other eight modules), and give each missed mutant a reason or a killing test.

## Run of src/moments.rs and src/location.rs (finding F6, D7.8)

Output: `docs/sources/mutants-moments-location/mutants.out/outcomes.json` (made by the keeper, commit 24cd3111).
Command (the keeper form; `--shard` is not available, and the run was not split):

```
cargo mutants --package=ricemath-descriptive-stats --file=src/moments.rs --file=src/location.rs --timeout=120 \
  --output=docs/sources/mutants-moments-location
```

| | src/moments.rs | src/location.rs | Total |
|---|---|---|---|
| Mutants found | 150 | 47 | 197 |
| Caught | 118 | 36 | 154 |
| Missed | 1 | 0 | 1 |
| Timeout | 0 | 2 | 2 |
| Unviable | 31 | 9 | 40 |
| Not tested | 0 | 0 | 0 |

Both modules are tested in full: the not-tested count is 0.

| Location | Mutation | Reason or killing test |
|---|---|---|
| moments.rs 161:19 weighted_center | `*` to `+` in `w * x` | Equivalent in exact arithmetic: the first mean `m0` is only a start value. The second pass adds `sum w (x - m0) / total`, so `m0 + correction` equals `sum w x / total` for any `m0`. Only the last bits can differ, and no test can pin them without a fixture of a hand-typed value. |
| location.rs 213:23 cut_index | `+` to `-` | Timeout: `count` falls, so `count < k` stays true and the loop never ends. The run counts a timeout as a detection. |
| location.rs 213:23 cut_index | `+` to `*` | Timeout: `count` stays 0 (0 * 1), so the loop never ends. Detected in the same way. |

The mutants of the two modules no longer appear under "Not tested". The earlier PARTIAL status of the first
run still holds for the other seven modules.
