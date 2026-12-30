# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| mpmath | 1.4.1 | BSD-3-Clause | documentation | the oracle (routes O and S) and the generated constants, imported by `tools/oracle/formulas.py`; called for values, source not read |
| numpy | 2.5.5 | BSD-3-Clause | documentation | the random samples of `samples.tsv` (PCG64) and route X (`quantile`, `median`, `sort`, `var`, `average`); called for values, source not read |
| scipy (`scipy.stats`) | 1.18.1 | BSD-3-Clause | documentation | route X values (`rankdata`, `describe`, `skew`, `kurtosis`, `trim_mean`, `mstats.winsorize`, `median_abs_deviation`, `mannwhitneyu`, `wilcoxon`, `fisher_exact`, `pearsonr`, `spearmanr`, `kendalltau`); called for values, source not read |
| R (GNU R) and `Rscript` | as installed | GPL (run only) | none (run only; source not read) | build and test tool for the R package in `r/`, owner decision 2026-12-17; R is not a source for formulas or values; its source and the source of GPL packages are not read, downloaded for reading, or copied |
| testthat | as installed | MIT (run only) | none (run only; source not read) | test runner for the R package in `r/`, owner decision 2026-12-17; its source is not read or copied |
| Hyndman, R. J. and Fan, Y., Sample quantiles in statistical packages (1996) | as published | paper (cite, no text copied) | text | the nine quantile types; not read for the seed (`read: none`) |
| Rousseeuw, P. J. and Croux, C., Alternatives to the median absolute deviation (1993) | as published | paper (cite, no text copied) | text | `Sn` and `Qn`; not read for the seed (`read: none`) |
| Hodges and Lehmann (1963), Mann and Whitney (1947), Wilcoxon (1945), Pratt (1959), Fisher (1922), Kendall (1945) | as published | papers (cite, no text copied) | text | the estimator and the tests; not read for the seed (`read: none`) |
| Microsoft Excel C API reference (public documentation on Microsoft Learn) | as published | public documentation (cite, no text copied) | documentation | interoperability facts only for `excel-xll/src/xll_abi.h`; no documentation text, SDK header (xlcall.h) or sample code is copied; the Excel XLL SDK files are not used. Owner-approved 2026-12-04. |
<!-- parts -->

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
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/docs/ci-template.md | 2026-12-22 | fd27fba2d1f377fa133f9e04ce338f3efc3375f7e29fa2ee2d6e354e838ae625 | docs/sources/ci-template/ci-template.md |

The regression row (`STATS-LINEAR-REGRESSION-RS`) derived least squares, the QR solve, the Student t tail (incomplete beta continued fraction) and the Theil-Sen range from their definitions; no source text was read. mpmath was called for the oracle values only.

The histogram row (`STATS-HISTOGRAM-DENSITY-AUTOCORRELATION-RS`) derived histograms, the bin-width and bandwidth rules, the Gaussian kernel density estimate, the autocovariance and the Ljung-Box statistic from their definitions; no source text was read. mpmath was called for the oracle values only.

The ECDF tests row (`STATS-TWO-SAMPLE-TESTS-RS`) derived the Kolmogorov-Smirnov, Kuiper and Anderson-Darling functions from the definitions in the task text. Methods cited by name: source `read: none`, locator `missing`. mpmath and exact rational arithmetic were used for the oracle values only (`tools/oracle/gen_ecdf_tests.py`).

The censored-data row (`STATS-CENSORED-DATA-RS`) derived the product-limit estimate, the Greenwood variance, the log-rank and Gehan sums and the generalized Kendall statistic from the definitions in the task text; no paper or library source was read. Methods cited by name: source `read: none`, locator `missing`. mpmath and exact fractions were used for the oracle values only (`tools/oracle/gen_censored.py`); variances are checked by full enumeration.

The ANOVA row (`STATS-ANOVA-AND-KRUSKAL-WALLIS-RS`) wrote one-way analysis of variance and the Kruskal-Wallis test from the equations of the task text. The NIST/SEMATECH e-Handbook sections 7.4.3.3 and 7.4.1 are cited `read: via` the work packet (read on 2026-12-24); the tie form of H is derived and confirmed in exact fractions; eta and omega squared are not read from a source. mpmath and exact fractions were used for the oracle values only (`tools/oracle/gen_anova.py`). The NIST Statistical Reference Datasets for ANOVA were not on the machine.
The categorical-tests row (`STATS-CATEGORICAL-TESTS-RS`) derived the chi-square and G statistics, the Yates correction, Cramer's V, phi, the McNemar test and the chi-square and binomial tails from their definitions; no source text was read. The degrees-of-freedom rule of the goodness-of-fit test is from the NIST/SEMATECH e-Handbook, section 1.3.5.15, `read: via` the task text. mpmath and exact fractions were used for the oracle values only.

The ratio-of-means row (`STATS-RATIO-OF-MEANS-RS`) derived the interval of the ratio of two means (the quadratic, its discriminant without cancellation, the pooled, Welch and paired variances) in `docs/expansion/ratio-of-means-rs.md`; no source text was read. Fieller (1954, doi:10.1111/j.2517-6161.1954.tb00159.x) and Welch (1947, doi:10.1093/biomet/34.1-2.28) are cited with `read: none` and locator `missing`; their publication data were checked in the Crossref register on 2026-12-25. mpmath was called for the oracle values only.
