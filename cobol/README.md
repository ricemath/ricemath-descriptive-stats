# COBOL copybooks for ricemath

**Languages:** [Rust](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/pages/under-construction.md#vb)

## What it does

This folder lets a GnuCOBOL 3 program call the Ricemath C library. A call returns a status in `RC`. It does not stop the program. Zero means success.

## Example

Build the C library with `cargo build --release -p ricemath-descriptive-stats-capi`. Compile with `cobc -x -free -I cobol/copy` and link the library of `target/release`. The copybooks in `cobol/copy` give the codes, the error detail and the result records. Pass an array BY REFERENCE and a length BY VALUE.

```cobol
*> Delivery times in minutes: the mean, the median, a quantile and the MAD, then an error.
IDENTIFICATION DIVISION.
PROGRAM-ID. EXAMPLE.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY RMSTATS-CODES.
COPY RMSTATS-DETAIL.
01 MINUTES.
   05 MIN-V                     COMP-2 OCCURS 7.
01 WORK-TBL.
   05 WORK-V                    COMP-2 OCCURS 7.
01 SCRATCH.
   05 SCRATCH-V                 COMP-2 OCCURS 7.
01 LEN                          BINARY-DOUBLE UNSIGNED VALUE 7.
01 P                            COMP-2.
01 KIND-TYPE                    BINARY-LONG VALUE 6.
01 RESULT                       COMP-2.
01 RC                           BINARY-LONG.
01 KIND                         BINARY-LONG.
01 TEXT-PTR                     POINTER.
01 KIND-NAME                   PIC X(64).
01 FIELD-NAME                  PIC X(32).
01 REASON-TEXT                 PIC X(128).
01 SHOWN                        PIC -(6)9.9(4).
LINKAGE SECTION.
01 C-TEXT                       PIC X(64).
PROCEDURE DIVISION.
    MOVE 31 TO MIN-V(1)  MOVE 28 TO MIN-V(2)  MOVE 35 TO MIN-V(3)
    MOVE 29 TO MIN-V(4)  MOVE 90 TO MIN-V(5)  MOVE 33 TO MIN-V(6)
    MOVE 30 TO MIN-V(7)

    CALL STATIC "rm_stats_mean" USING BY REFERENCE MINUTES BY VALUE LEN
        BY REFERENCE RESULT RM-ERROR-DETAIL RETURNING RC
    COMPUTE SHOWN ROUNDED = RESULT
    DISPLAY "mean     " SHOWN

    MOVE MINUTES TO WORK-TBL
    CALL STATIC "rm_stats_median" USING BY REFERENCE WORK-TBL BY VALUE LEN
        BY REFERENCE RESULT RM-ERROR-DETAIL RETURNING RC
    COMPUTE SHOWN ROUNDED = RESULT
    DISPLAY "median   " SHOWN

    MOVE MINUTES TO WORK-TBL
    MOVE 0.9 TO P
    CALL STATIC "rm_stats_quantile" USING BY REFERENCE WORK-TBL BY VALUE LEN
        P KIND-TYPE BY REFERENCE RESULT RM-ERROR-DETAIL RETURNING RC
    COMPUTE SHOWN ROUNDED = RESULT
    DISPLAY "quantile " SHOWN

    MOVE MINUTES TO WORK-TBL
    CALL STATIC "rm_stats_mad" USING BY REFERENCE WORK-TBL BY VALUE LEN
        BY REFERENCE SCRATCH BY VALUE LEN
        BY REFERENCE RESULT RM-ERROR-DETAIL RETURNING RC
    COMPUTE SHOWN ROUNDED = RESULT
    DISPLAY "mad      " SHOWN

*> A proportion of 2 is not allowed. The call returns a status; the program goes on.
    MOVE 2.0 TO P
    CALL STATIC "rm_stats_quantile" USING BY REFERENCE WORK-TBL BY VALUE LEN
        P KIND-TYPE BY REFERENCE RESULT RM-ERROR-DETAIL RETURNING RC
    COMPUTE KIND = FUNCTION MOD(RC, 256)
    CALL STATIC "rm_stats_error_kind_name" USING BY VALUE RC
        RETURNING TEXT-PTR
    SET ADDRESS OF C-TEXT TO TEXT-PTR
    UNSTRING C-TEXT DELIMITED BY X"00" INTO KIND-NAME
    UNSTRING RM-DETAIL-FIELD DELIMITED BY X"00" INTO FIELD-NAME
    UNSTRING RM-DETAIL-REASON DELIMITED BY X"00" INTO REASON-TEXT
    DISPLAY "error kind " KIND " " FUNCTION TRIM(KIND-NAME)
    DISPLAY "field " FUNCTION TRIM(FIELD-NAME)
    DISPLAY "reason " FUNCTION TRIM(REASON-TEXT)
    STOP RUN.
```

Output:

<!-- expected output of cobol/examples/example.cob -->
```text
mean          39.4286
median        31.0000
quantile      57.0000
mad            2.0000
error kind +0000000001 invalid_input
field p
reason must be finite, at least 0 and at most 1
```

## Errors

The kind of an error is `FUNCTION MOD (RC, 256)`. Call `rm_stats_error_kind_name` for its name. `RM-DETAIL-FIELD` names the input at fault and `RM-DETAIL-REASON` says why.

## Functions

Every function has a single-precision twin with the suffix `_f32`.

### fisher_conditional_odds_ratio

**In plain words:** Estimate how much the odds differ between two groups while keeping the table totals fixed. Use this when you need the estimate that matches a conditional table analysis.

**Call:** `CALL STATIC "rm_stats_fisher_conditional_odds_ratio" USING ... RETURNING RC`

**Result:** A unit-free odds ratio; endpoint tables give zero or infinity, and a zero margin gives NaN.

**It fails when:** The table total overflows or exceeds its permitted range.

### fisher_exact

**In plain words:** Check whether two categories are associated in a table of counts. Use this to compare event rates in two groups, including small groups.

**Call:** `CALL STATIC "rm_stats_fisher_exact" USING ... RETURNING RC`

**Result:** A TestResult with unit-free sample odds ratio and p-value in [0, 1]. A zero margin gives p = 1; the ratio is infinity when only its denominator is zero and NaN when both products are zero.

**It fails when:** The table total overflows or exceeds its permitted range.

### fisher_odds_ratio_interval

**In plain words:** Find bounds for the odds ratio between two groups. Use these bounds to show uncertainty in a table-based comparison.

**Call:** `CALL STATIC "rm_stats_fisher_odds_ratio_interval" USING ... RETURNING RC`

**Result:** Lower and upper unit-free bounds; Less starts at zero, Greater ends at infinity, and a zero margin gives (0, infinity).

**It fails when:** The table total overflows or exceeds its permitted range. Confidence is invalid.

### hodges_lehmann

**In plain words:** Find a typical value from the centres of pairs of observations. Use this as an alternative to the mean when extremes are a concern.

**Call:** `CALL STATIC "rm_stats_hodges_lehmann" USING ... RETURNING RC`

**Result:** The median of all pair midpoints in U, including each value paired with itself; data stay unchanged.

**It fails when:** A common data rule is broken. The pair count overflows or reaches the common count limit, or scratch is too short.

### hodges_lehmann_shift

**In plain words:** Estimate how far one group lies above another. Use this to describe a difference in typical values with less influence from extremes.

**Call:** `CALL STATIC "rm_stats_hodges_lehmann_shift" USING ... RETURNING RC`

**Result:** The median difference x minus y in U; a positive value places x above y. Inputs stay unchanged.

**It fails when:** A common data rule is broken. The calculated result is not finite. The difference count overflows or reaches the common count limit, a difference is nonfinite, or scratch is too short.

### iqr

**In plain words:** Measure the width of the middle half of your measurements. Use this to describe spread when extreme values are a concern.

**Call:** `CALL STATIC "rm_stats_iqr" USING ... RETURNING RC`

**Result:** The interquartile range in U; it sorts `data` in place.

**It fails when:** A common data rule is broken. The calculated result is not finite.

### kendall_tau_b

**In plain words:** Measure whether pairs agree about the ordering of two measurements. Use this when ties must be included in a rank comparison.

**Call:** `CALL STATIC "rm_stats_kendall_tau_b" USING ... RETURNING RC`

**Result:** A unit-free coefficient in [-1, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.

**It fails when:** A common data rule is broken. Lengths differ, an input is constant, or the result is nonfinite. The pair count n * (n - 1) / 2 is not below the common count limit.

### kendall_tau_b_merge

**In plain words:** Measure agreement in the ordering of two measurements for a larger sample. Use this when comparing every pair would take too long.

**Call:** `CALL STATIC "rm_stats_kendall_tau_b_merge" USING ... RETURNING RC`

**Result:** A unit-free coefficient in [-1, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.

**It fails when:** A common data rule is broken. Lengths differ, an input is constant, or the result is nonfinite. The pair count n * (n - 1) / 2 is not below the common count limit. Scratch is too short or its size overflows.

### kurtosis

**In plain words:** Measure how strongly the tails of your measurements differ from a bell-shaped distribution. Use this to describe the influence of unusually distant values.

**Call:** `CALL STATIC "rm_stats_kurtosis" USING ... RETURNING RC`

**Result:** Unit-free excess kurtosis; a normal distribution has reference value zero. Data stay unchanged.

**It fails when:** A common data rule is broken. The calculated result is not finite. Zero spread prevents this result.

### mad

**In plain words:** Measure a typical distance from the middle of your observations. Use this for spread when a few extreme values could dominate variance.

**Call:** `CALL STATIC "rm_stats_mad" USING ... RETURNING RC`

**Result:** A nonnegative spread in U. It sorts `data` in place.

**It fails when:** A common data rule is broken. The calculated result is not finite. The scratch size overflows or scratch is too short.

### mad_normal

**In plain words:** Measure spread with less influence from extremes, on the standard-deviation scale of bell-shaped data. Use this when you want to compare that spread with a standard deviation.

**Call:** `CALL STATIC "rm_stats_mad_normal" USING ... RETURNING RC`

**Result:** A nonnegative spread in U. It sorts `data` in place.

**It fails when:** A common data rule is broken. The calculated result is not finite. The scratch size overflows or scratch is too short.

### mann_whitney

**In plain words:** Check whether values in one independent group tend to be larger than values in another. Use this to compare two groups without assuming a bell-shaped distribution.

**Call:** `CALL STATIC "rm_stats_mann_whitney" USING ... RETURNING RC`

**Result:** A `TestResult`: unit-free U statistic of the first sample and a p-value in [0, 1]. Inputs stay unchanged.

**It fails when:** A common data rule is broken. The pooled count is not exact, storage sizes overflow, or scratch is too short. Exact rejects pooled ties and a combination count C(m + n, m) above 2^(precision bits - 2), with 24 bits for f32 and 53 for f64. The approximation fails if rank variance is zero.

### mean

**In plain words:** Find the average measurement. Use this to describe the overall level when all observations should count equally.

**Call:** `CALL STATIC "rm_stats_mean" USING ... RETURNING RC`

**Result:** The arithmetic mean in U; data stay unchanged.

**It fails when:** A common data rule is broken. The calculated result is not finite.

### median

**In plain words:** Find a typical middle value. Use this when a few very large or small measurements could distort an average.

**Call:** `CALL STATIC "rm_stats_median" USING ... RETURNING RC`

**Result:** The median in U; it sorts `data` in place.

**It fails when:** A common data rule is broken.

### pearson

**In plain words:** Measure how closely two measurements follow a straight-line relation. Use this for paired values such as temperature and length.

**Call:** `CALL STATIC "rm_stats_pearson" USING ... RETURNING RC`

**Result:** A unit-free coefficient in [-1, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.

**It fails when:** A common data rule is broken. Lengths differ, an input is constant, or the result is nonfinite.

### pearson_test

**In plain words:** Check for evidence of a straight-line association between two measurements. Use this when you need a p-value as well as the strength of the relation.

**Call:** `CALL STATIC "rm_stats_pearson_test" USING ... RETURNING RC`

**Result:** A TestResult with a unit-free coefficient in [-1, 1] and p-value in [0, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.

**It fails when:** A common data rule is broken. Lengths differ, an input is constant, or the result is nonfinite.

### qn

**In plain words:** Measure spread from the smaller distances between pairs of observations. Use this as another spread measure that resists extreme values.

**Call:** `CALL STATIC "rm_stats_qn" USING ... RETURNING RC`

**Result:** A nonnegative spread in U. Data stay unchanged; no small-sample correction is applied.

**It fails when:** A common data rule is broken. The calculated result is not finite. The scratch size overflows or scratch is too short.

### quantile

**In plain words:** Find a value at a chosen point in a sorted sample. Use this for a delivery-time percentile or a lower or upper quartile.

**Call:** `CALL STATIC "rm_stats_quantile" USING ... RETURNING RC`

**Result:** A quantile in U. It sorts `data` in place.

**It fails when:** A common data rule is broken. The probability is invalid.

### quantile_sorted

**In plain words:** Find a percentile when your measurements are already in order. This avoids sorting them again.

**Call:** `CALL STATIC "rm_stats_quantile_sorted" USING ... RETURNING RC`

**Result:** A quantile in U. The input stays unchanged.

**It fails when:** A common data rule is broken. The probability is invalid. The input is not in increasing order.

### rank

**In plain words:** Find where each measurement stands in a sorted list. Choose how equal values share their positions.

**Call:** `CALL STATIC "rm_stats_rank" USING ... RETURNING RC`

**Result:** No return value; `out[..n]` holds unit-free ranks starting at 1, and `order[..n]` holds sorted input positions. Data stay unchanged. Average shares the mean rank; Min and Max share the end ranks; Dense uses consecutive group ranks; Ordinal breaks ties by input position.

**It fails when:** A common data rule is broken. Either output buffer is too short.

### skewness

**In plain words:** Check whether one side of your measurements stretches farther than the other. Use this to describe an uneven distribution.

**Call:** `CALL STATIC "rm_stats_skewness" USING ... RETURNING RC`

**Result:** Unit-free skewness; positive values indicate a longer upper side. Data stay unchanged.

**It fails when:** A common data rule is broken. The calculated result is not finite. Zero spread prevents this result.

### sn

**In plain words:** Measure spread from typical distances between observations. Use this when extreme values and an uneven distribution make distance from one centre less useful.

**Call:** `CALL STATIC "rm_stats_sn" USING ... RETURNING RC`

**Result:** A nonnegative spread in U. Data stay unchanged; no small-sample correction is applied.

**It fails when:** A common data rule is broken. The calculated result is not finite. The scratch size overflows or scratch is too short.

### sort_values

**In plain words:** Put measurements in order from smallest to largest. Use this before you inspect a list or call a function that needs sorted values.

**Call:** `CALL STATIC "rm_stats_sort_values" USING ... RETURNING RC`

**Result:** No value; it sorts `data` in place, with negative zero before positive zero.

**It fails when:** A common data rule is broken.

### spearman

**In plain words:** Measure whether larger values of one measurement tend to go with larger values of another. Use this when the relation can bend but keeps the same direction.

**Call:** `CALL STATIC "rm_stats_spearman" USING ... RETURNING RC`

**Result:** A unit-free coefficient in [-1, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.

**It fails when:** A common data rule is broken. Lengths differ, an input is constant, or the result is nonfinite. Scratch is too short or its size overflows.

### spearman_test

**In plain words:** Check for evidence that two measurements tend to move in the same direction. Use this when you need a p-value for a rank-based relation.

**Call:** `CALL STATIC "rm_stats_spearman_test" USING ... RETURNING RC`

**Result:** A TestResult with a unit-free coefficient in [-1, 1] and p-value in [0, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.

**It fails when:** A common data rule is broken. Lengths differ, an input is constant, or the result is nonfinite. Scratch is too short or its size overflows.

### trimmed_mean

**In plain words:** Find an average after removing the smallest and largest observations. Use this to reduce the effect of extreme values.

**Call:** `CALL STATIC "rm_stats_trimmed_mean" USING ... RETURNING RC`

**Result:** A mean in U; it sorts `data` in place.

**It fails when:** A common data rule is broken. The calculated result is not finite. The cut proportion is invalid.

### variance

**In plain words:** Measure how widely your measurements vary around their average. Use the corrected choice to estimate spread in a larger population.

**Call:** `CALL STATIC "rm_stats_variance" USING ... RETURNING RC`

**Result:** The variance in U squared; constant data give zero. Data stay unchanged.

**It fails when:** A common data rule is broken. The calculated result is not finite.

### weighted_mean

**In plain words:** Find an average when observations have different weights. Use this when some measurements must contribute more than others.

**Call:** `CALL STATIC "rm_stats_weighted_mean" USING ... RETURNING RC`

**Result:** The weighted mean in U. Data stay unchanged.

**It fails when:** A common data rule is broken. The calculated result is not finite. A weight rule is broken.

### weighted_median

**In plain words:** Find a middle value when observations have different weights. Use this when some observations must count more than others.

**Call:** `CALL STATIC "rm_stats_weighted_median" USING ... RETURNING RC`

**Result:** A selected data value in U; zero-weight values are never selected. It sorts data and matching weights in place.

**It fails when:** A common data rule is broken. A weight rule is broken.

### weighted_quantile

**In plain words:** Find a percentile when observations have different weights. Use this when some observations must count more than others.

**Call:** `CALL STATIC "rm_stats_weighted_quantile" USING ... RETURNING RC`

**Result:** A selected data value in U; zero-weight values are never selected. It sorts data and matching weights in place.

**It fails when:** A common data rule is broken. A weight rule is broken. The probability is invalid.

### weighted_quantile_sorted

**In plain words:** Find a percentile when observations have different weights. Use this when some observations must count more than others.

**Call:** `CALL STATIC "rm_stats_weighted_quantile_sorted" USING ... RETURNING RC`

**Result:** A selected data value in U; zero-weight values are never selected. Both inputs stay unchanged.

**It fails when:** A common data rule is broken. A weight rule is broken. The probability is invalid. Values are not sorted.

### weighted_variance

**In plain words:** Measure spread when observations have different weights. Use this to describe the supplied weighted data without a sample correction.

**Call:** `CALL STATIC "rm_stats_weighted_variance" USING ... RETURNING RC`

**Result:** The weighted variance in U squared. Data stay unchanged.

**It fails when:** A common data rule is broken. The calculated result is not finite. A weight rule is broken.

### weighted_variance_frequency

**In plain words:** Estimate spread when weights describe how often observations occur. Use this for data collected as values and counts.

**Call:** `CALL STATIC "rm_stats_weighted_variance_frequency" USING ... RETURNING RC`

**Result:** The weighted variance in U squared. Data stay unchanged.

**It fails when:** A common data rule is broken. The calculated result is not finite. A weight rule is broken. The total weight is at most one.

### weighted_variance_reliability

**In plain words:** Estimate spread when weights describe the relative reliability of measurements. Use this when more reliable measurements have more influence.

**Call:** `CALL STATIC "rm_stats_weighted_variance_reliability" USING ... RETURNING RC`

**Result:** The weighted variance in U squared. Data stay unchanged.

**It fails when:** A common data rule is broken. The calculated result is not finite. A weight rule is broken. The corrected denominator is nonpositive or nonfinite, including when only one weight is nonzero.

### wilcoxon

**In plain words:** Check whether paired measurements tend to increase or decrease. Use this for before-and-after differences from the same subjects.

**Call:** `CALL STATIC "rm_stats_wilcoxon" USING ... RETURNING RC`

**Result:** A `TestResult`: the unit-free sum T+ of positive ranks for every alternative, and a p-value in [0, 1]. Data stay unchanged.

**It fails when:** A common data rule is broken. Scratch is too short or its size overflows. Exact rejects ranked zeros, equal absolute differences, or r at least 24 for f32 or 53 for f64. Wilcox fails if all differences are zero; the approximation fails if its variance is zero.

### winsorized_mean

**In plain words:** Find an average after limiting the effect of the smallest and largest observations. Use this when you want to keep the observation count.

**Call:** `CALL STATIC "rm_stats_winsorized_mean" USING ... RETURNING RC`

**Result:** A mean in U; it sorts `data` in place.

**It fails when:** A common data rule is broken. The calculated result is not finite. The cut proportion is invalid.

### linear_band

**In plain words:** Give the range around the line at one `x`. Use this to show where the line, or a new observation, is likely to fall.

**Call:** `CALL STATIC "rm_stats_linear_band" USING ... RETURNING RC`; arguments: x, x length, y, y length, BY VALUE at, level; RM-BAND. The result records are in the copybook `RMSTATS-REGRESSION`.

**Result:** `RM-BAND`: the fitted value and the confidence and prediction limits, in the unit of y.

**It fails when:** A common data rule is broken, the arguments do not fit (for example unequal lengths or a level outside 0 to 1), or the fit has no value (for example all x equal). `RM-DETAIL-FIELD` names the argument.

### linear_fit

**In plain words:** Draw the best straight line through paired points, with how sure the line is. Use this for a trend of `y` against `x`.

**Call:** `CALL STATIC "rm_stats_linear_fit" USING ... RETURNING RC`; arguments: x, x length, y, y length; RM-LINE-FIT. The result records are in the copybook `RMSTATS-REGRESSION`.

**Result:** `RM-LINE-FIT`: slope, intercept, their errors, covariance, r squared, residual sd, t, p and df.

**It fails when:** A common data rule is broken, the arguments do not fit (for example unequal lengths or a level outside 0 to 1), or the fit has no value (for example all x equal). `RM-DETAIL-FIELD` names the argument.

### linear_fit_origin

**In plain words:** Fit a straight line that must pass through the point (0, 0). Use this when zero input must give zero output.

**Call:** `CALL STATIC "rm_stats_linear_fit_origin" USING ... RETURNING RC`; arguments: x, x length, y, y length; RM-ORIGIN-FIT. The result records are in the copybook `RMSTATS-REGRESSION`.

**Result:** `RM-ORIGIN-FIT`: slope, its error, r squared, residual sd, t, p and df.

**It fails when:** A common data rule is broken, the arguments do not fit (for example unequal lengths or a level outside 0 to 1), or the fit has no value (for example all x equal). `RM-DETAIL-FIELD` names the argument.

### linear_fit_weighted

**In plain words:** Fit the best straight line when some points count more than others. Use this when each point has its own reliability.

**Call:** `CALL STATIC "rm_stats_linear_fit_weighted" USING ... RETURNING RC`; arguments: x, x length, y, y length, weights, weights length; RM-LINE-FIT. The result records are in the copybook `RMSTATS-REGRESSION`.

**Result:** `RM-LINE-FIT`, as for `linear_fit`; df is the number of positive weights minus 2.

**It fails when:** A common data rule is broken, the arguments do not fit (for example unequal lengths or a level outside 0 to 1), or the fit has no value (for example all x equal). `RM-DETAIL-FIELD` names the argument.

### multi_fit

**In plain words:** Fit several predictors at once. Use this when `y` depends on more than one measurement.

**Call:** `CALL STATIC "rm_stats_multi_fit" USING ... RETURNING RC`; arguments: design, design length, columns, y, y length, work, work length, coef, coef length, se, se length; RM-FIT-SUMMARY. The result records are in the copybook `RMSTATS-REGRESSION`.

**Result:** The coefficients in the coefficient array, their errors in the error array, and `RM-FIT-SUMMARY` (r squared, residual sd, df). Call `rm_stats_fit_work_len` for the work length.

**It fails when:** A common data rule is broken, the arguments do not fit (for example unequal lengths or a level outside 0 to 1), or the fit has no value (for example all x equal). `RM-DETAIL-FIELD` names the argument.

### poly_fit

**In plain words:** Fit a curve of chosen degree through paired points. Use this for a curved trend.

**Call:** `CALL STATIC "rm_stats_poly_fit" USING ... RETURNING RC`; arguments: x, x length, y, y length, degree, center, work, work length, coef, coef length, se, se length; RM-FIT-SUMMARY. The result records are in the copybook `RMSTATS-REGRESSION`.

**Result:** The degree plus 1 coefficients and errors, and `RM-FIT-SUMMARY` (r squared, residual sd, df). Call `rm_stats_fit_work_len` for the work length.

**It fails when:** A common data rule is broken, the arguments do not fit (for example unequal lengths or a level outside 0 to 1), or the fit has no value (for example all x equal). `RM-DETAIL-FIELD` names the argument.

### theil_sen

**In plain words:** Fit a line that outliers hardly move, with a range for the slope. Use this when some points may be wrong.

**Call:** `CALL STATIC "rm_stats_theil_sen" USING ... RETURNING RC`; arguments: x, x length, y, y length, level, work, work length; RM-THEIL-SEN. The result records are in the copybook `RMSTATS-REGRESSION`.

**Result:** `RM-THEIL-SEN`: slope, intercept and the slope range. Call `rm_stats_theil_sen_work_len` for the work length; the work array is overwritten.

**It fails when:** A common data rule is broken, the arguments do not fit (for example unequal lengths or a level outside 0 to 1), or the fit has no value (for example all x equal). `RM-DETAIL-FIELD` names the argument.

## Not in this language

Not in this language: abs, erfc, exp, floor, from_f64, from_number, generalized_kendall, is_finite, is_nan, kaplan_meier, kaplan_meier_at, kaplan_meier_interval, kaplan_meier_mean, kaplan_meier_quantile, ln, ln_gamma, logrank_test, max, min, mul_add, number, p_adjust, reject, sqrt, to_f64, total_cmp, bartlett, bartlett_from_summary, brown_forsythe, f_test_variances, levene, chi_square_gof, chi_square_gof_uniform, chi_square_independence, cramers_v, expected_counts, g_test_gof, g_test_independence, mcnemar, phi_coefficient, cohen_d, hedges_g, t_test_one_sample, t_test_one_sample_from_summary, t_test_paired, t_test_two_sample, t_test_two_sample_from_summary, anova_one_way, anova_one_way_from_summary, kruskal_wallis

The reason: the C library does not export these. They are Rust helpers or need a Rust type, so a program in this language cannot call them.

## Running statistics for values that arrive one at a time

The copybook `RMSTATS-STREAMING` gives the states of the four types as records of 64 bytes (`RM-MOMENTS`, `RM-WEIGHTED`, `RM-COVARIANCE`, `RM-EXPONENTIAL`, and the `-F32` records for the `_f32` functions). The program owns them. There is no handle and no allocation.

Call `rm_stats_running_moments_init` with the record BY REFERENCE. Then call `rm_stats_running_moments_push` with the record BY REFERENCE and the value BY VALUE (COMP-2), or `rm_stats_running_moments_push_array` with the table BY REFERENCE and the count BY VALUE. `rm_stats_running_moments_merge` joins two records (the exponential type has no merge; its `init` takes `alpha` BY VALUE). Each result has a getter, for example `rm_stats_running_moments_mean`, that fills a COMP-2 and returns the status in `RC`. Results are in the unit of the data. A value that is not finite, an empty state or an `alpha` out of range gives a nonzero status, and the program goes on.

```cobol
CALL STATIC "rm_stats_running_moments_init" USING
    BY REFERENCE RM-MOMENTS RM-ERROR-DETAIL RETURNING RC
CALL STATIC "rm_stats_running_moments_push" USING
    BY REFERENCE RM-MOMENTS BY VALUE X BY REFERENCE RM-ERROR-DETAIL RETURNING RC
CALL STATIC "rm_stats_running_moments_mean" USING
    BY REFERENCE RM-MOMENTS RES BY REFERENCE RM-ERROR-DETAIL RETURNING RC
```

The test `cobol/tests/streaming.cob` replays `tests/data/streaming.tsv` and tests invalid input.

## Release notes

The series, histogram, kernel and regression functions are in this release.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Missing: running percentiles and histograms

This language does not have `RunningHistogram`, `QuantileSketch` or `push_slice_skipping` yet. Go and JavaScript have them.
