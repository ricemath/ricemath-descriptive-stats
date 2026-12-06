# Expansion plan after release 0.1 (row STATS-SVERIF-3-EXPAND)

This document writes no code. It scopes convenience, sibling and adjacent functions for the crate
`ricemath-stats` (catalog shelf row STAT-1) so that a later row can start without more research.

Inputs read: `PLAN.md` (scope of 0.1 and decision 10, the list of items not in 0.1), `spec/` (15 files),
the `pub use` lines of `src/lib.rs`, `PROVENANCE.md`. Sources named below are at the pinned versions of
`PROVENANCE.md`: numpy 2.5.5, scipy 1.18.1 and mpmath 1.4.1 (all BSD-3-Clause), used as value sources only.

SKIPPED: download of upstream documentation. No network was tried in this row. The upstream function names
below are the public API names of `scipy.stats` and numpy; no upstream text or code was read in this row, so
every draft spec cites with `read: none` and `locator: missing` (AGENTS.md section 4).

Note on weighted quantiles: PLAN.md decision 10 lists them as not in 0.1, but `spec/weighted_quantile.yaml`
has `status: implemented`. That sibling item is done and is not a candidate.

Route letters as in `spec/`: O exact rationals or mpmath, X scipy or numpy in float64, P properties.
Size: a Rust function with spec, oracle and fixtures is 1 to 2 rows of size m. Each done-bar binding
(C, wasm, Go, ctypes, pyo3) adds 1 row of size m, so a function with all five bindings is 6 to 7 rows.
The size column reads "Rust rows + binding rows".

## Candidates

| # | Kind | Name and Rust signature sketch | Why a user wants it (source) | Source and licence | Route | Size | Needs |
|---|---|---|---|---|---|---|---|
| 1 | Convenience | `quantiles_sorted(sorted: &[T], ps: &[T], kind, out: &mut [T])` | many quantiles (a box plot, deciles) in one call (numpy.quantile takes an array `q`) | numpy 2.5.5 `quantile`, BSD-3-Clause | O, X, P | 1 + 5 | none |
| 2 | Convenience | `percentile_rank(sorted: &[T], x: T, kind: RankKind) -> Result<T, Error>` | the inverse of the quantile: where a value falls (scipy.stats.percentileofscore) | scipy 1.18.1, BSD-3-Clause | O, X, P | 1 + 5 | `RankKind` enum (strict, weak, mean) in `types.rs` (seed file) |
| 3 | Convenience | `zscore(data: &mut [T], bias: Bias)` in place | standardise a column before correlation or a model (scipy.stats.zscore) | scipy 1.18.1, BSD-3-Clause | O, X, P | 1 + 5 | none; reuses `mean`, `variance` |
| 4 | Convenience | `pearson_from_summary(n, sx, sy, sxx, syy, sxy) -> Result<T, Error>` | users hold sums from a database query, not the raw pairs (frequent use) | textbook identity | O, P | 1 + 5 | decision on a cancellation guard |
| 5 | Convenience | `iqr_normal(data, kind)`: IQR divided by the normal constant | a robust sigma estimate like `mad_normal` (scipy.stats.iqr `scale="normal"`) | scipy 1.18.1, BSD-3-Clause | O, X | 1 + 5 | one more generated constant in `tools/oracle` |
| 6 | Convenience | `weighted_variance_corrected(x, w, WeightKind)` | corrected forms for frequency and reliability weights; PLAN decision 8 deferred it | numpy 2.5.5 `cov(fweights, aweights)`, BSD-3-Clause | O, X, P | 1 + 5 | owner decision on the weight meaning |
| 7 | Sibling | `Moments<T>` accumulator: `push`, `merge`, `mean`, `variance` | streaming data and parallel merge; PLAN item "streaming (online) moments" | Welford (1962), Pebay (2008): papers | O, X, P | 2 + 5 | a state type in a function-only API: owner decision |
| 8 | Sibling | `kendall_tau_b` in `O(n log n)` (same signature, new method) | large n; PLAN item "O(n log n) Kendall tau". The PLAN reason (plain `O(n^2)` first for 0.1) no longer holds once 0.1 is done | Knight (1966): paper; `spec/kendall_merge.yaml` exists | O, X | 1 + 0 | scratch length rule |
| 9 | Sibling | `sn`, `qn` in `O(n log n)` | large n; PLAN item; reason (0.1 uses the plain definitions) no longer holds | Croux and Rousseeuw (1992): paper | O | 2 + 0 | paper must be read (`read: direct`) first |
| 10 | Sibling | small-sample factors of `Sn` and `Qn` | unbiased scale at small n; PLAN decision 9: the factors come from simulations of a paper not read; the reason still holds | Rousseeuw and Croux (1993): paper | O (needs a simulation or a table) | 1 + 0 | read the paper; owner check of any table with its own terms |
| 11 | Sibling | p-values `pearson_p`, `spearman_p`, `kendall_p` | a coefficient without a p-value is half an answer; PLAN reason: needs the t distribution, still holds | scipy 1.18.1 `pearsonr`, BSD-3-Clause | O, X | 1 + 5 each | Student t tail (incomplete beta) in `Float` or `support.rs` (seed files) |
| 12 | Sibling | `Method::Auto` for Mann-Whitney and Wilcoxon | pick exact or normal by size and ties, as users expect | scipy 1.18.1 `mannwhitneyu(method="auto")`, BSD-3-Clause | X, P | 1 + 0 | new variant of `Method` (`#[non_exhaustive]`, so no break); seed file |
| 13 | Adjacent | `theil_sen(x, y, scratch) -> (slope, intercept)` | robust line fit next to Hodges-Lehmann (scipy.stats.theilslopes) | Theil (1950), Sen (1968): papers; scipy 1.18.1, BSD-3-Clause | O, X, P | 2 + 5 | scratch of `n(n-1)/2`; same method as `hl_shift` |
| 14 | Adjacent | `kruskal_wallis(groups)` | the k-sample rank test after Mann-Whitney | scipy 1.18.1 `kruskal`, BSD-3-Clause | X, P | 2 + 5 | chi-squared tail: distributions crate; slice-of-slices input |
| 15 | Adjacent | `ks_two_sample(x, y)` | the next test a user of Mann-Whitney needs | scipy 1.18.1 `ks_2samp`, BSD-3-Clause | O, X | 2 + 5 | exact null distribution (Kolmogorov tail); distributions crate |
| 16 | Adjacent | `t_test_welch(x, y)`, `t_test_one(x, mu)` | the most used test | scipy 1.18.1 `ttest_ind`, BSD-3-Clause | O, X | 1 + 5 each | Student t tail (as 11); distributions crate |

Adjacent candidates 14 to 16 should be owned by the catalog crate for distributions (its name is for the
owner to fix); this crate may not depend on another ricemath crate (AGENTS.md section 1 item 4) without
approval. Data with its own source terms: none; every candidate uses generated samples. Each of the six
draft specs states routes that avoid the code under test (AGENTS.md section 2 item 4).

## Ranked list (best use per size first)

Each line names the draft spec in `docs/sverif/proposed/` and what must be decided before work starts.

1. Candidate 1, `proposed/quantiles_sorted.yaml`: decide that `out.len() == ps.len()` and that one bad `p` fails the whole call with no partial output.
2. Candidate 2, `proposed/percentile_rank.yaml`: decide the three rank kinds and their default, and where `RankKind` lives (seed file `types.rs` needs owner approval).
3. Candidate 3, `proposed/zscore.yaml`: decide the zero-variance rule (`NoValue`, as C3) and that the data is overwritten.
4. Candidate 4, `proposed/pearson_from_summary.yaml`: decide whether to reject sums that lose all digits (a condition guard) or to document the loss.
5. Candidate 13, `proposed/theil_sen.yaml`: decide the median of slopes for even counts, the intercept rule and the scratch size.
6. Candidate 7, `proposed/online_moments.yaml`: decide a stateful struct in a crate of functions, and its merge rule.

Candidates 5 and 6 have no draft: they need an owner choice (a constant, a weight meaning). Candidates 8 to 10
need a read of the papers first. Candidates 11 and 12 and 14 to 16 wait for the Student t and chi-squared tails
and for the owner's choice of the crate that owns the tests.
