# Excel XLL statistical functions

The Windows XLL registers double-precision `STATS.*` worksheet functions. See
[the XLL guide](../docs/excel-xll.md) for installation, errors and existing functions.
Inputs are copied; arrays spill across one row. All records below follow C header field order.
Work buffers are allocated internally. Counts must be whole, nonnegative and below 2^53;
group sizes are at most 2^22. Numeric ranges contain no text, blanks or booleans.
Locations, standard deviations, standard errors and difference intervals have the data unit;
variances and sums of squares have its square. Counts, degrees of freedom, test statistics,
probabilities, effect sizes and association measures are unitless. Presence flags are 0 or 1;
an unavailable skewness or kurtosis is NaN with its presence flag 0.

| Excel name | Arguments | Meaning |
| --- | --- | --- |
| `STATS.ANOVA_ONE_WAY` | `data,sizes` | One-way ANOVA; concatenated groups and their sizes. |
| `STATS.ANOVA_ONE_WAY_FROM_SUMMARY` | `counts,means,sd` | ANOVA from equal-length counts, means and sample standard deviations. |
| `STATS.BARTLETT` | `data,sizes` | Bartlett test of equal variances. |
| `STATS.BARTLETT_FROM_SUMMARY` | `counts,variances` | Bartlett test from equal-length counts and sample variances. |
| `STATS.BROWN_FORSYTHE` | `data,sizes` | Brown-Forsythe test of equal variances. |
| `STATS.LEVENE` | `data,sizes,centre,trim` | Levene test; centre 0 mean, 1 median, 2 trimmed; trim proportion. |
| `STATS.KRUSKAL_WALLIS` | `data,sizes` | Kruskal-Wallis test of concatenated groups. |
| `STATS.F_TEST_VARIANCES` | `x,y` | F test of two sample variances. |
| `STATS.COHEN_D` | `x,y` | Unitless standardized difference of two sample means. |
| `STATS.HEDGES_G` | `x,y` | Unitless standardized difference of two sample means. |
| `STATS.DESCRIBE_SAMPLE` | `data,confidence` | Sample description; confidence strictly between zero and one. |
| `STATS.COMPARE_TWO_GROUPS` | `x,y,confidence` | Sample comparison; confidence strictly between zero and one. |
| `STATS.COMPARE_PAIRED` | `x,y,confidence` | Sample comparison; confidence strictly between zero and one. |
| `STATS.CHI_SQUARE_GOF` | `observed,expected,estimated_parameters` | Goodness of fit; nonnegative integer observed counts, expected counts and fitted parameter count. |
| `STATS.G_TEST_GOF` | `observed,expected,estimated_parameters` | Goodness of fit; nonnegative integer observed counts, expected counts and fitted parameter count. |
| `STATS.CHI_SQUARE_GOF_UNIFORM` | `observed` | Chi-square fit to equal expected counts. |
| `STATS.CHI_SQUARE_INDEPENDENCE` | `table,yates` | Chi-square independence; rectangular count range; yates 0 or 1. |
| `STATS.G_TEST_INDEPENDENCE` | `table` | G test of independence of a rectangular count range. |
| `STATS.CRAMERS_V` | `table` | Unitless association of a rectangular count range. |
| `STATS.EXPECTED_COUNTS` | `table` | Expected counts, flattened row by row. |
| `STATS.PHI_COEFFICIENT` | `table` | Phi coefficient; four counts in row order. |
| `STATS.MCNEMAR` | `discordant,exact` | McNemar test; two discordant counts; exact 0 or 1. |
| `STATS.P_ADJUST` | `p,method` | Adjusted p-values; method 0 Bonferroni, 1 Sidak, 2 Holm, 3 Holm-Sidak, 4 Hochberg, 5 BH, 6 BY. |
| `STATS.REJECT` | `p,alpha,method` | Rejection flags 0 or 1 in input order followed by the rejection count; alpha in [0,1], adjustment method 0 to 6. |
| `STATS.T_TEST_ONE_SAMPLE` | `data,mu0,confidence` | One-sample t test against mu0. |
| `STATS.T_TEST_ONE_SAMPLE_FROM_SUMMARY` | `mean,sd,n,mu0,confidence` | One-sample t test from mean, sample standard deviation and count. |
| `STATS.T_TEST_PAIRED` | `x,y,confidence` | Paired t test of x minus y. |
| `STATS.T_TEST_TWO_SAMPLE` | `x,y,variances,confidence` | Two-sample t test; variances 0 pooled, 1 Welch. |
| `STATS.T_TEST_TWO_SAMPLE_FROM_SUMMARY` | `mean1,sd1,n1,mean2,sd2,n2,variances,confidence` | Two-sample t test from summaries; variances 0 pooled, 1 Welch. |
| `STATS.VERSION` | None | C library version as text. |

Record output columns:

- `TTestResult`: statistic, df, p_two_sided, p_less, p_greater, estimate, standard_error, ci_low, ci_high. Confidence is strictly between zero and one; summaries use sample standard deviations and integer counts below 2^53.
- `AnovaResult`: ss_between, ss_within, ss_total, df_between, df_within, ms_between, ms_within, f, p_value, eta_squared, omega_squared.
- `KruskalWallisResult`: h, df, p_value, tie_correction.
- `FTestResult`: statistic, df1, df2, p_less, p_greater, p_two_sided.
- `LeveneResult`: statistic, df1, df2, p.
- `BartlettResult`: statistic, df, p.
- `Categorical`: statistic, df, p_value, min_expected.
- `SampleSummary`: count, mean, variance, std_dev, std_error, mean_low, mean_high, smallest, q1, median, q3, largest, iqr, skewness, has_skewness, kurtosis, has_kurtosis.
- `GroupComparison`: count_x, count_y, mean_x, mean_y, difference, t, df, p_two_sided, difference_low, difference_high, cohen_d, hedges_g, g_low, g_high.
- `PairedComparison`: count, mean_difference, sd_difference, t, df, p_two_sided, difference_low, difference_high, effect_dz, dz_low, dz_high.

Streaming C state APIs cannot be used as worksheet formulas: formulas receive copies
and cannot retain or mutate caller-owned state between recalculations. The exact
function exceptions are recorded in [language coverage](../docs/language-coverage.md).
