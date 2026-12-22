# Mutation record 3: the root functions of D1.1 (finding F6, D7.8)

Status: complete. The continuation runs below cover all 1469 mutants in the nine root-function
modules: 1005 caught, 34 missed (each with a reason), 37 timeout, 393 unviable, 0 not tested.

The initial run stopped after 233 mutants because of the session limit. Its counts below are
historical and are superseded by the complete continuation runs; they are not added to the totals.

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

## Historical continuation plan

Continuation (2026-12-15): the source has changed since commit 290b214, so src/correlation.rs is run
again in full. The keeper (`cargo-mutants`) gets one request at a time: src/correlation.rs first, then
src/fisher.rs, src/mann_whitney.rs and src/wilcoxon.rs.

Run the command above with `--re` or `--shard` over the 1236 untested mutants (the rest of
src/correlation.rs and the other eight modules), and give each missed mutant a reason or a killing test.

Note: the `mutants.out/` folders named below are local run output. Git does not track them; the
tables and reasons in this document are the kept record.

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

These two modules have no untested mutants. At this stage the other seven modules still needed
continuation runs; those results follow below.

## Run of the four modules (finding F6, D7.8; continuation of 2026-12-15)

Outputs (made by the keeper): `docs/sources/mutants-correlation/mutants.out/outcomes.json` (commit 4d9fa803),
`docs/sources/mutants-mw-wilcoxon/mutants.out/outcomes.json` (commit 7d94b550) and
`docs/sources/mutants-fisher/mutants.out/outcomes.json` (commit 13a0c6ac). Each baseline run succeeded.
Commands (the keeper form; `--re` and `--shard` are not available, so the split is by file):

```
cargo mutants --package=ricemath-descriptive-stats --file=src/correlation.rs --timeout=120 --jobs=2 --output=docs/sources/mutants-correlation
cargo mutants --package=ricemath-descriptive-stats --file=src/mann_whitney.rs --file=src/wilcoxon.rs --timeout=120 --jobs=2 --output=docs/sources/mutants-mw-wilcoxon
cargo mutants --package=ricemath-descriptive-stats --file=src/fisher.rs --timeout=120 --jobs=2 --output=docs/sources/mutants-fisher
```

This run replaces the partial counts of the sections above for these four modules (it ran on the current source).
All four modules are tested in full.

| Module | Mutants found | Caught | Missed | Timeout | Unviable | Not tested |
|---|---|---|---|---|---|---|
| src/correlation.rs | 329 | 288 | 14 | 1 | 26 | 0 |
| src/fisher.rs | 477 | 154 | 15 | 25 | 283 | 0 |
| src/mann_whitney.rs | 120 | 105 | 2 | 0 | 13 | 0 |
| src/wilcoxon.rs | 127 | 113 | 0 | 0 | 14 | 0 |
| Total | 1053 | 660 | 31 | 26 | 336 | 0 |

Not tested in these four modules: none. At this stage src/order.rs, src/quantile.rs and src/scale.rs
still needed a run; its results follow below. A timeout counts as a detection.

### Missed mutants of src/correlation.rs

| Location | Mutation | Reason or killing test |
|---|---|---|
| 116:37 correlation_test | `<` to `<=` | Equivalent: at `r64 == 0.0` the code sets `two = 1.0`, so `small = 0.5` and `1.0 - small == small`. |
| 117:34 correlation_test | `>` to `>=` | Equivalent: same fact as 116:37. |
| 129:34 beta_lower | `/` to `%` | Equivalent: `tiny` is only the divisor of `1/tiny`, which is added to 1 and absorbed. |
| 131:20 beta_lower | `<` to `<=` | Equivalent: a value of exactly `tiny` is returned as itself. |
| 132:18 beta_lower | `<` to `==`, `>`, `<=` (3 mutants) | Equivalent: only `v == 0` reaches the test, and the sign of `tiny` changes no bit of the result. |
| 132:26 beta_lower | delete `-` | Equivalent: the `-tiny` branch needs `v < 0` with `abs(v) < tiny`, which cannot occur. |
| 284:16 kendall_tau_b | `-` to `/` | Equivalent: odd `n`, where `(n / 1) / 2 == (n - 1) / 2` in integer division. |
| 300:24 kendall_tau_b | `<` to `<=` | Equivalent: the `if` above has shown `xi != xj`. |
| 300:37 kendall_tau_b | `<` to `<=` | Equivalent: the `if` above has shown `yi != yj`. |
| 336:16 kendall_tau_b_merge | `-` to `/` | Equivalent: same fact as 284:16 (odd `n`). |
| 401:29 pair_sort | `/` to `*` | Equivalent: the heap-build range grows to `0..2n`; `pair_sift` ends at once for a root of `n / 2` or more (`root < end / 2` is false), so the extra roots do nothing. |
| 413:17 merge_inversions | `<` to `<=` | Equivalent: with `width == len` the extra pass has one chunk with an empty right half; it counts no inversion and leaves the values in order. |

The timeout 387:27 (pair_sift, `+` to `/` in `2 * root + 1`) is a detection.

### Missed mutants of src/mann_whitney.rs

| Location | Mutation | Reason or killing test |
|---|---|---|
| 165:18 exact_total | `>` to `>=` | Equivalent in practice: `count == limit` (2^51 for f64) needs a binomial count that is a power of two at that size, which needs about 2^51 observations; no test can build it. |
| 201:23 exact_cdf | `>` to `>=` | Equivalent: at `u == product / 2` the reflected tail `1 - P(U <= u - 1)` equals the direct tail `P(U <= u)` by the symmetry of the null distribution; only the last bits can differ. |

### Missed mutants of src/fisher.rs

All 15 are equivalent; no test can kill them.

| Location | Mutation | Reason or killing test |
|---|---|---|
| 96:35, 96:64, 96:79 fisher_exact (5 mutants) | `+` to `-` or `*` | Equivalent: `mode` is only the reference point of the weights, and every p-value uses weights relative to it; any mode in `low..=high` gives the same result up to rounding, and the clamp `.max(low).min(high)` keeps it in range. |
| 102:20 fisher_exact | `<` to `<=` | Equivalent: the loop runs only while `t != a`, so `t == a` never reaches this test. |
| 105:21 fisher_exact | `<` to `==`, `<=` (2 mutants) | Equivalent: the test only stops the loop early when `observed` underflows; a weight under `MIN_POSITIVE` is far below `cutoff` relative to the mode and changes no sum. |
| 131:23 fisher_exact | `<` to `<=` | Equivalent: same underflow guard as 105:21. |
| 285:60 equation | `>` to `>=` | Equivalent: the bisection only finds a mode; a neighbouring index gives the same weights relative to it. |
| 306:29, 306:48 equation (2 mutants) | `<` to `<=`, `>` to `>=` | Equivalent: at `t == bound` the ratio is 0, so `weight` is 0 and the loop breaks before `add`; no sum changes. |
| 309:27 equation | `<` to `==`, `<=` (2 mutants) | Equivalent: same underflow guard as 105:21. |
| 328:26 solve | `<` to `<=` | Equivalent: `residual == 0.0` exactly decides only which half the bisection keeps; the bracket then shrinks to the same root within rounding. |

The 25 timeouts of src/fisher.rs (lines 94, 104, 130, 166 to 168, 283 to 286, 308, 324) are detections: each
mutant keeps a loop from ending.

### Missed mutants of src/wilcoxon.rs

None (0 missed, 0 timeout).

No new test: every missed mutant is equivalent.


## Run of src/order.rs, src/quantile.rs and src/scale.rs (finding F6, D7.8)

Input artifact: `docs/sources/mutants-order-quantile-scale/mutants.out/outcomes.json` in keeper
commit a50f43a023cd4e6e07d2122fdaa6896794720c1a (SHA-256
`39e7947803bf9b463bf4aecc8a67ce9400887fad65c843a568a3458505fbe840`).
The artifact remains available in that commit; it is not retained in this task tree because
`docs/sources/` is outside the task scope. The counts and reasons below are the retained record.
The output identifies cargo-mutants 27.1.0 and a
run from 2026-12-22 17:28:01 to 17:59:25 UTC. The unmutated baseline succeeded (22.79 s build,
9.27 s test). No log files were needed to count or classify the results.

Reproduction command: the original command above restricted to these three files. The supplied
outcomes retain the cargo test arguments, but not the invoking cargo-mutants command, so this is
not a claim about the keeper's exact invocation. No shard is needed for the supplied complete run.

```sh
CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=1 nice -n 10 cargo mutants -p ricemath-descriptive-stats -j 2 --timeout 60 \
  --output /tmp/mut-f6-order-quantile-scale \
  -f src/order.rs -f src/quantile.rs -f src/scale.rs -- --lib --tests
```

Counts come from the mutant scenarios' `summary` fields, excluding the baseline. There are 219
mutant outcomes, matching `total_mutants`; every mutant has a terminal outcome.

| Module | Mutants found | Caught | Missed | Timeout | Unviable | Not tested |
|---|---|---|---|---|---|---|
| src/order.rs | 28 | 24 | 0 | 3 | 1 | 0 |
| src/quantile.rs | 148 | 129 | 1 | 6 | 12 | 0 |
| src/scale.rs | 43 | 38 | 1 | 0 | 4 | 0 |
| Total | 219 | 191 | 2 | 9 | 17 | 0 |

### Missed mutants of these three modules

Locations are the line and column recorded in the supplied outcomes. Both misses are equivalent;
no killing test is claimed. src/order.rs has no missed mutant.

| Location | Mutation | Reason or killing test |
|---|---|---|
| quantile.rs 250:32 weighted_quantile | `/` to `*` in `data.len() / 2` | Equivalent: the reverse heap-build range grows from `0..n/2` to `0..2n`. For every extra root, `sift_pairs` immediately returns because its loop requires `root < end / 2`. The original roots then run in the same order on unchanged data and weights. Valid f32/f64 slices bound `n` so `2n` cannot overflow `usize`. Only the number of empty calls changes. |
| scale.rs 197:16 pair_count | `-` to `/` in `(n - 1) / 2` | Equivalent: this branch is reached only for odd `n`. Writing `n = 2k + 1`, integer division gives `(n / 1) / 2 = k = (n - 1) / 2`. Both factors of the checked multiplication, its result and any error are unchanged. |

The nine timeouts are recorded as detections, separately from caught mutants: order.rs 122:17
(`<` to `<=`), 128:37 (`<=` to `>`) and 130:25 (`+` to `*`); quantile.rs 194:15 (`<` to `<=`),
195:24 (`-` to `/`), 195:39 (`/` to `%`), 195:32 (`-` to `+`), and 199:24 (`-` to `+` or `/`).
Unviable mutants are retained as their own category, not counted as caught.

No new test is needed for these equivalent misses. The existing focused test remains
`cargo test --offline --test mutants_3_root_functions`; it has no ignored tests. Together with the
197 moments/location and 1053 correlation/Fisher/Mann-Whitney/Wilcoxon outcomes above, this run
leaves zero untested mutants in the record.
