# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| mpmath | 1.4.1 | BSD-3-Clause | documentation | the oracle (routes O and S) and the generated constants, imported by `tools/oracle/formulas.py`; called for values, source not read |
| numpy | 2.5.5 | BSD-3-Clause | documentation | the random samples of `samples.tsv` (PCG64) and route X (`quantile`, `median`, `sort`, `var`, `average`); called for values, source not read |
| scipy (`scipy.stats`) | 1.18.1 | BSD-3-Clause | documentation | route X values (`rankdata`, `describe`, `skew`, `kurtosis`, `trim_mean`, `mstats.winsorize`, `median_abs_deviation`, `mannwhitneyu`, `wilcoxon`, `fisher_exact`, `pearsonr`, `spearmanr`, `kendalltau`); called for values, source not read |
| Hyndman, R. J. and Fan, Y., Sample quantiles in statistical packages (1996) | as published | paper (cite, no text copied) | text | the nine quantile types; not read for the seed (`read: none`) |
| Rousseeuw, P. J. and Croux, C., Alternatives to the median absolute deviation (1993) | as published | paper (cite, no text copied) | text | `Sn` and `Qn`; not read for the seed (`read: none`) |
| Hodges and Lehmann (1963), Mann and Whitney (1947), Wilcoxon (1945), Pratt (1959), Fisher (1922), Kendall (1945) | as published | papers (cite, no text copied) | text | the estimator and the tests; not read for the seed (`read: none`) |
| Microsoft Excel C API reference (public documentation on Microsoft Learn) | as published | public documentation (cite, no text copied) | documentation | interoperability facts only for `excel-xll/src/xll_abi.h`; no documentation text, SDK header (xlcall.h) or sample code is copied; the Excel XLL SDK files are not used. Owner-approved 2026-12-04. |

The oracle ran in a private Python environment (Python 3.14.4, scipy 1.18.1, mpmath 1.4.1, numpy 2.5.5).
The fixture header names these versions.

The Rust code is written new from the mathematical definitions. No upstream code is ported. The methods
of the seed and of the stub docs (the exact floor of `n p` with a fused multiply-add, the compensated sums,
the corrected two-pass moments with scaled deviations, the Gaussian binomial and `(1 + q^i)` products for
the exact null distributions, the hypergeometric ratios of the Fisher test) were chosen in the seed
session from the definitions and checked against the oracle.

scipy, numpy and mpmath were called for values only; their source code was not read. The numpy quantile
method names map to the Hyndman-Fan type numbers as written in `spec/quantile.yaml`.

Do not read (owner rule, see `AGENTS.md`): Numerical Recipes (any edition, also its code), GSL, R and its
packages, the Perl modules `Statistics::*` (owner decision D9), and any other GPL or LGPL code. Their
existence may be named; their text and code may not be read or copied.

Statement: the authors did not read, translate or run the source or tests of any LGPL or GPL library, of
R, of a Perl `Statistics::*` module or of Numerical Recipes while writing this repository. Nothing was
downloaded.

## Citations

Each paper below has `read: none` and `locator: missing` in the specifications. The formulas come from
the mathematical definitions. Nobody read these source texts to write them.

| Source | Used for | Read |
|---|---|---|
| Hyndman and Fan (1996), *Sample quantiles in statistical packages* | the nine quantile types | none |
| Rousseeuw and Croux (1993), *Alternatives to the median absolute deviation* | Sn and Qn | none |
| Hodges and Lehmann (1963), *Estimates of location based on rank tests* | Hodges-Lehmann estimators | none |
| Mann and Whitney (1947), *On a test of whether one of two random variables is stochastically larger than the other* | the Mann-Whitney test | none |
| Wilcoxon (1945), *Individual comparisons by ranking methods*; Pratt (1959), *Remarks on zeros and ties in the Wilcoxon signed rank procedures* | the signed-rank test and its zero rules | none |
| Fisher (1922), *On the interpretation of chi-squared from contingency tables, and the calculation of P* | the exact test of a 2x2 table | none |
| Kendall (1945), *The treatment of ties in ranking problems* | Kendall tau-b | none |

mpmath 1.4.1, numpy 2.5.5 and scipy 1.18.1 gave reference values only. Nobody read their source code.
