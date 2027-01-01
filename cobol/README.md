# COBOL copybooks for ricemath

**Languages:** [Rust](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/vb/README.md)

## What it does

This folder lets a GnuCOBOL 3 program call the Ricemath C library. A call returns a status in `RC`. It does not stop the program. Zero means success.

## Example

Build the C library with `cargo build --release -p ricemath-descriptive-stats-capi`. Compile with `cobc -x -free -I cobol/copy` and link the library of `target/release`. The copybooks in `cobol/copy` give the codes, the error detail and the result records. Pass an array BY REFERENCE and a length BY VALUE.

```cobol
*> Delivery times in minutes: the mean, the median, a quantile, the MAD and a Kolmogorov tail probability, then an error.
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
01 X-ARG                        COMP-2.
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

    MOVE 1.0 TO X-ARG
    CALL STATIC "rm_stats_kolmogorov_sf" USING BY VALUE X-ARG
        BY REFERENCE RESULT RM-ERROR-DETAIL RETURNING RC
    COMPUTE SHOWN ROUNDED = RESULT
    DISPLAY "kolmo    " SHOWN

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
kolmo          0.2700
error kind +0000000001 invalid_input
field p
reason must be finite, at least 0 and at most 1
```

## Errors

The kind of an error is `FUNCTION MOD (RC, 256)`. Call `rm_stats_error_kind_name` for its name. `RM-DETAIL-FIELD` names the input at fault and `RM-DETAIL-REASON` says why.

## Functions

Every function has a single-precision twin with the suffix `_f32`.

### chi_square_gof

**In plain words:** Check whether counts in classes match the counts that you expected. Use this to test a model for the shares of the classes.

**Call:** `CALL STATIC "rm_stats_chi_square_gof" USING ... RETURNING RC`

**Result:** A `CategoricalTest` with the statistic, the degrees of freedom k - 1 - estimated_parameters, the upper-tail p-value in [0, 1] and the smallest expected count.

**It fails when:** An expected value is not above 0 or not finite; the lengths differ; the sums differ by more than 1e-8 relative; the degrees of freedom are below 1.

### chi_square_gof_uniform

**In plain words:** Check whether counts in classes are spread evenly. Use this to test for equal shares, for example the faces of a die.

**Call:** `CALL STATIC "rm_stats_chi_square_gof_uniform" USING ... RETURNING RC`

**Result:** A `CategoricalTest` with the statistic, k - 1 degrees of freedom, the upper-tail p-value in [0, 1] and the expected count N / k.

**It fails when:** There are fewer than 2 classes, the total is 0, or the total overflows or is too large for the type.

### chi_square_independence

**In plain words:** Check whether the rows and the columns of a table of counts are independent. Use this to compare how a count splits across groups.

**Call:** `CALL STATIC "rm_stats_chi_square_independence" USING ... RETURNING RC`

**Result:** A `CategoricalTest` with the unit-free statistic, the degrees of freedom (rows - 1)(cols - 1), the upper-tail p-value in [0, 1] and the smallest expected count. An independent table gives 0 and 1.

**It fails when:** The table has the wrong length, a zero row or column sum, a zero total or a count the type cannot hold; rows or cols is below 2; yates is set for a table that is not 2 x 2.

### cramers_v

**In plain words:** Measure how strongly the rows and the columns of a table of counts are associated. Use this to compare association across tables of different sizes.

**Call:** `CALL STATIC "rm_stats_cramers_v" USING ... RETURNING RC`

**Result:** A unit-free value in [0, 1].

**It fails when:** The table is rejected for the reasons of `chi_square_independence`.

### expected_counts

**In plain words:** Compute the counts that a table would hold if its rows and columns were independent. Use this to see which cells differ most from independence.

**Call:** `CALL STATIC "rm_stats_expected_counts" USING ... RETURNING RC`

**Result:** Nothing; the first `rows * cols` values of `out` hold the expected counts, row by row.

**It fails when:** The table has the wrong length, a zero row or column sum or a zero total; out is shorter than rows * cols.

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

### generalized_kendall

**In plain words:** Measure how two paired variables move together when some values are limits. Use this when one or both variables have detection limits.

**Call:** `CALL STATIC "rm_stats_generalized_kendall" USING ... RETURNING RC`

**Result:** A `CensoredKendall`: `tau` in [-1, 1], `score`, `variance`, `statistic` and `p_value` in [0, 1].

**It fails when:** A common data rule is broken, the lengths differ, fewer than three pairs are given, no order is known in one variable, or the variance is zero.

### kolmogorov_sf

**In plain words:** Find the tail probability of the Kolmogorov limit law.

**Call:** `CALL STATIC "rm_stats_kolmogorov_sf" USING ... RETURNING RC`; arguments: x, out, detail. Pass numbers BY VALUE and records or arrays BY REFERENCE. The result records are in the copybooks `RMSTATS-RESULTS` and `RMSTATS-REGRESSION`.

**Inputs:** `x`: a unit-free finite number, 0 or more.

**Result:** A unit-free probability in [0, 1]; accuracy near the type epsilon.

**It fails when:** `x` is negative, NaN or infinite. `RC` is not zero and `RM-DETAIL-FIELD` names the cause.

### kuiper_sf

**In plain words:** Find the tail probability of the Kuiper limit law.

**Call:** `CALL STATIC "rm_stats_kuiper_sf" USING ... RETURNING RC`; arguments: x, out, detail. Pass numbers BY VALUE and records or arrays BY REFERENCE. The result records are in the copybooks `RMSTATS-RESULTS` and `RMSTATS-REGRESSION`.

**Inputs:** `x`: a unit-free finite number, 0 or more.

**Result:** A unit-free probability in [0, 1]; accuracy near the type epsilon.

**It fails when:** `x` is negative, NaN or infinite. `RC` is not zero and `RM-DETAIL-FIELD` names the cause.

### kolmogorov_exact_sf

**In plain words:** Find the exact tail probability of the one-sample Kolmogorov-Smirnov statistic for n values.

**Call:** `CALL STATIC "rm_stats_kolmogorov_exact_sf" USING ... RETURNING RC`; arguments: n, d, scratch, scratch_len, out, detail. Pass numbers BY VALUE and records or arrays BY REFERENCE. The result records are in the copybooks `RMSTATS-RESULTS` and `RMSTATS-REGRESSION`.

**Inputs:** `n`: the number of values, 1 or more. `d`: a unit-free statistic from 0 up; 1 or more gives 0. `scratch`: writable work space; 3 (2k - 1)^2 elements with k = floor(n d) + 1, at most `ks_one_sample_work_len(n)`.

**Result:** A unit-free probability in [0, 1].

**It fails when:** `n` is 0, `d` is not finite or is negative, or scratch is too short. `RC` is not zero and `RM-DETAIL-FIELD` names the cause.

### ks_one_sample

**In plain words:** Test one sample against a fixed model with the Kolmogorov-Smirnov test.

**Call:** `CALL STATIC "rm_stats_ks_one_sample" USING ... RETURNING RC`; arguments: cdf_values, cdf_values_len, method, scratch, scratch_len, out, detail. Pass numbers BY VALUE and records or arrays BY REFERENCE. The result records are in the copybooks `RMSTATS-RESULTS` and `RMSTATS-REGRESSION`.

**Inputs:** `cdf_values`: model distribution function values from 0 to 1 (unit-free), any order; sorted in place. `method`: `Exact` or `Asymptotic`. `scratch`: writable work space, used by `Exact` only; see `ks_one_sample_work_len`.

**Result:** A `TestResult`: unit-free D and a p-value in [0, 1].

**It fails when:** A value is outside 0 to 1 or not finite, the slice is empty, or scratch is too short. The exact p-value has a small absolute error. `RC` is not zero and `RM-DETAIL-FIELD` names the cause.

### ks_two_sample

**In plain words:** Test whether two independent samples come from the same distribution with the Kolmogorov-Smirnov test.

**Call:** `CALL STATIC "rm_stats_ks_two_sample" USING ... RETURNING RC`; arguments: x, x_len, y, y_len, method, scratch, scratch_len, out, detail. Pass numbers BY VALUE and records or arrays BY REFERENCE. The result records are in the copybooks `RMSTATS-RESULTS` and `RMSTATS-REGRESSION`.

**Inputs:** `x`, `y`: nonempty finite samples in the same unit. `method`: `Exact` or `Asymptotic`. `scratch`: m + n elements; `Exact` also n + 1.

**Result:** A `TestResult`: unit-free D and a p-value in [0, 1]. Inputs stay unchanged.

**It fails when:** A data rule is broken or scratch is too short. `Exact` rejects pooled ties and C(m + n, m) above 2^(precision bits - 2). `RC` is not zero and `RM-DETAIL-FIELD` names the cause.

### kuiper_one_sample

**In plain words:** Test one sample against a fixed model with the Kuiper test.

**Call:** `CALL STATIC "rm_stats_kuiper_one_sample" USING ... RETURNING RC`; arguments: cdf_values, cdf_values_len, out, detail. Pass numbers BY VALUE and records or arrays BY REFERENCE. The result records are in the copybooks `RMSTATS-RESULTS` and `RMSTATS-REGRESSION`.

**Inputs:** `cdf_values`: model distribution function values from 0 to 1 (unit-free); sorted in place.

**Result:** A `TestResult`: unit-free V and a p-value in [0, 1].

**It fails when:** The slice is empty or has a value outside 0 to 1. `RC` is not zero and `RM-DETAIL-FIELD` names the cause.

### kuiper_two_sample

**In plain words:** Test whether two independent samples come from the same distribution with the Kuiper test.

**Call:** `CALL STATIC "rm_stats_kuiper_two_sample" USING ... RETURNING RC`; arguments: x, x_len, y, y_len, scratch, scratch_len, out, detail. Pass numbers BY VALUE and records or arrays BY REFERENCE. The result records are in the copybooks `RMSTATS-RESULTS` and `RMSTATS-REGRESSION`.

**Inputs:** `x`, `y`: nonempty finite samples in the same unit. `scratch`: m + n elements.

**Result:** A `TestResult`: unit-free V and a p-value in [0, 1]. Inputs stay unchanged.

**It fails when:** A data rule is broken or scratch is too short. `RC` is not zero and `RM-DETAIL-FIELD` names the cause.

### anderson_darling_sf

**In plain words:** Find the tail probability of the limit law of the Anderson-Darling statistic.

**Call:** `CALL STATIC "rm_stats_anderson_darling_sf" USING ... RETURNING RC`; arguments: x, copies, out, detail. Pass numbers BY VALUE and records or arrays BY REFERENCE. The result records are in the copybooks `RMSTATS-RESULTS` and `RMSTATS-REGRESSION`.

**Inputs:** `x`: a unit-free finite number; 0 or less gives 1, above 700 gives 0. `copies`: a whole number from 1 to 1000.

**Result:** A unit-free probability in [0, 1]; the checks in `tests/ecdf_tests.rs` agree with an independent mpmath integral to 1e-8.

**It fails when:** `x` is NaN or infinite, or `copies` is outside 1 to 1000. `RC` is not zero and `RM-DETAIL-FIELD` names the cause.

### anderson_darling_sf_at

**In plain words:** Find the Anderson-Darling tail probability with a chosen contour position.

**Call:** `CALL STATIC "rm_stats_anderson_darling_sf_at" USING ... RETURNING RC`; arguments: x, copies, c, out, detail. Pass numbers BY VALUE and records or arrays BY REFERENCE. The result records are in the copybooks `RMSTATS-RESULTS` and `RMSTATS-REGRESSION`.

**Inputs:** `x`: above 0 and at most 700. `copies`: from 1 to 1000. `c`: above 0 and below 1.

**Result:** A unit-free number near a probability (not clamped).

**It fails when:** An argument is outside its range. `RC` is not zero and `RM-DETAIL-FIELD` names the cause.

### anderson_darling_one_sample

**In plain words:** Test one sample against a fixed model with the Anderson-Darling test.

**Call:** `CALL STATIC "rm_stats_anderson_darling_one_sample" USING ... RETURNING RC`; arguments: cdf_values, cdf_values_len, out, detail. Pass numbers BY VALUE and records or arrays BY REFERENCE. The result records are in the copybooks `RMSTATS-RESULTS` and `RMSTATS-REGRESSION`.

**Inputs:** `cdf_values`: model distribution function values above 0 and below 1 (unit-free); sorted in place.

**Result:** A `TestResult`: unit-free A2 and a limit-law p-value in [0, 1].

**It fails when:** The slice is empty or has a value that is not above 0 and below 1. `RC` is not zero and `RM-DETAIL-FIELD` names the cause.

### anderson_darling_k_sample

**In plain words:** Test whether k samples come from the same distribution with the Anderson-Darling test.

**Call:** `CALL STATIC "rm_stats_anderson_darling_k_sample" USING ... RETURNING RC`; arguments: data, data_len, sizes, sizes_len, scratch, scratch_len, out, detail. Pass numbers BY VALUE and records or arrays BY REFERENCE. The result records are in the copybooks `RMSTATS-RESULTS` and `RMSTATS-REGRESSION`.

**Inputs:** `data`: the samples one after the other, finite, in the same unit. `sizes`: the length of each sample, k of 2 or more, each 1 or more, adding up to the length of `data`, at least 4. `scratch`: 2 N elements.

**Result:** An `AdKSampleResult` with unit-free `statistic`, `mean`, `variance` and `p_value`. Inputs stay unchanged.

**It fails when:** A data rule is broken, `sizes` is wrong or scratch is too short. `NoValue` means all values are equal. `RC` is not zero and `RM-DETAIL-FIELD` names the cause.

### g_test_gof

**In plain words:** Check whether counts in classes match the counts that you expected, with the likelihood-ratio form. Use this when you prefer G to chi-square.

**Call:** `CALL STATIC "rm_stats_g_test_gof" USING ... RETURNING RC`

**Result:** A `CategoricalTest` with G, the degrees of freedom k - 1 - estimated_parameters, the upper-tail p-value in [0, 1] and the smallest expected count.

**It fails when:** The same inputs as `chi_square_gof` are rejected.

### g_test_independence

**In plain words:** Check whether the rows and the columns of a table of counts are independent, with the likelihood-ratio form. Use this when you prefer G to chi-square.

**Call:** `CALL STATIC "rm_stats_g_test_independence" USING ... RETURNING RC`

**Result:** A `CategoricalTest` with G, the degrees of freedom (rows - 1)(cols - 1), the upper-tail p-value in [0, 1] and the smallest expected count.

**It fails when:** The table is rejected for the reasons of `chi_square_independence`.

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

### kaplan_meier

**In plain words:** Estimate how the values of a set with limits are spread, when some values are only known to be above or below a limit. Use this for survival times, detection limits and similar data.

**Call:** `CALL STATIC "rm_stats_kaplan_meier" USING ... RETURNING RC`

**Result:** A `KaplanMeier`: `steps` (the count of distinct measured values), `below_first` (the estimate of P(X < first value): 0 for `Right`) and its variance. `values` and `detected` stay unchanged.

**It fails when:** A common data rule is broken, `detected` has another length than `values`, `order` or an output is too short, or no value is measured.

### kaplan_meier_at

**In plain words:** Read the estimated share of the population at or below a point from the result of `kaplan_meier`.

**Call:** `CALL STATIC "rm_stats_kaplan_meier_at" USING ... RETURNING RC`

**Result:** The estimate at `t`, a unit-free number in [0, 1].

**It fails when:** `t` is not finite, a slice is empty or not finite, the two slices differ in length, or `below_first` is not finite.

### kaplan_meier_interval

**In plain words:** Give a confidence interval for the estimated share at one point that always stays between 0 and 1.

**Call:** `CALL STATIC "rm_stats_kaplan_meier_interval" USING ... RETURNING RC`

**Result:** A `CensoredInterval` with `low` and `high`, unit-free numbers with 0 < low < cdf < high < 1 when the variance is positive.

**It fails when:** `cdf` is outside [0, 1], `variance` is negative or not finite, `level` is outside (0, 1), or the product estimate is 0 or 1.

### kaplan_meier_mean

**In plain words:** Estimate the mean of a set of values with limits, with its variance. The mean is a bound when the largest values are limits.

**Call:** `CALL STATIC "rm_stats_kaplan_meier_mean" USING ... RETURNING RC`

**Result:** A `KaplanMeierMean`: `mean` in unit U, `variance` in unit U squared and `restricted`.

**It fails when:** A common data rule is broken, `detected` has another length, `order` is too short, no value is measured, or a result is not finite.

### kaplan_meier_quantile

**In plain words:** Find the smallest measured value below which a chosen share of the population lies, from the result of `kaplan_meier`. Use 0.5 for the median.

**Call:** `CALL STATIC "rm_stats_kaplan_meier_quantile" USING ... RETURNING RC`

**Result:** A value of the data in unit U.

**It fails when:** `p` is outside (0, 1), an input is not valid, `p` is at or below `below_first`, or no estimate reaches `p`.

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

### logrank_test

**In plain words:** Check whether two groups with limits differ in how their values are spread. Use this to compare survival times or measurements with detection limits.

**Call:** `CALL STATIC "rm_stats_logrank_test" USING ... RETURNING RC`

**Result:** A `LogrankResult`: `score`, `variance`, `statistic` (positive when the first sample has larger values) and `p_value` in [0, 1].

**It fails when:** A common data rule is broken, a flag slice has another length, `order` is too short, no value is measured, or the variance is zero.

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

### mcnemar

**In plain words:** Check whether paired yes/no results changed in one direction more than in the other. Use this for before-and-after data on the same subjects.

**Call:** `CALL STATIC "rm_stats_mcnemar" USING ... RETURNING RC`

**Result:** A TestResult with the unit-free statistic ((b - c)^2 / (b + c), or min(b, c) when exact) and the p-value in [0, 1].

**It fails when:** b + c is 0, or it overflows or is too large for the type.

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

### p_adjust

**In plain words:** Correct many p-values at once, so that false findings stay under control. Use Bonferroni, Sidak, Holm or Holm-Sidak to control the chance of any false finding; use Benjamini-Hochberg or Benjamini-Yekutieli to control the share of false findings.

**Call:** `CALL STATIC "rm_stats_p_adjust" USING ... RETURNING RC`

**Result:** `p_adjust` writes the adjusted p-values, in the input order, each in [0, 1]. `reject` writes the flags and returns the number of rejections.

**It fails when:** `p` is empty, or holds a NaN, an infinite value or a value outside [0, 1]; `alpha` is not in (0, 1); an output or `work` slice is shorter than `p`.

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

### phi_coefficient

**In plain words:** Measure the association of two yes/no variables, with a sign. Use this for a two-by-two table of counts.

**Call:** `CALL STATIC "rm_stats_phi_coefficient" USING ... RETURNING RC`

**Result:** A unit-free value in [-1, 1].

**It fails when:** A margin of the table is 0 (no value), or a product of counts is too large.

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

### reject

**In plain words:** Decide which tests stay significant after the correction, at a level you choose. It uses the same methods as `p_adjust`, applied to the p-values directly, and returns how many tests are rejected.

**Call:** `CALL STATIC "rm_stats_reject" USING ... RETURNING RC`

**Result:** `reject` writes one flag per p-value, in the input order: 1 for a rejected test, 0 otherwise; it returns the number of rejections.

**It fails when:** `p` is empty, or holds a NaN, an infinite value or a value outside [0, 1]; `alpha` is not in (0, 1); an output or `work` slice is shorter than `p`.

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

### histogram_counts

**In plain words:** Count how many values fall in each interval you choose. Use this to see how data spread over your own bins.

**Call:** `CALL STATIC "rm_stats_histogram_counts" USING ... RETURNING RC`; arguments: data, data_len, edges, edges_len, counts, counts_len, inside, detail. Pass numbers BY VALUE and records or arrays BY REFERENCE. The result records are in the copybooks `RMSTATS-RESULTS` and `RMSTATS-REGRESSION`.

**Inputs:** `data`: values in X; finite, not empty. `edges`: bin limits in X; finite, strictly increasing, at least 2. `counts`: work slice of `edges.len() - 1` whole numbers; the function overwrites it.

**Result:** The number of values inside the edges. `counts` holds one whole number per bin.

**It fails when:** `data` is empty or not finite. `edges` has fewer than 2 values or does not increase. `counts` is too short. `RC` is not zero and `RM-DETAIL-FIELD` names the cause.

### histogram_density

**In plain words:** Turn bin counts into a density that adds up to 1. Use this to compare data with a density curve.

**Call:** `CALL STATIC "rm_stats_histogram_density" USING ... RETURNING RC`; arguments: data, data_len, edges, edges_len, counts, counts_len, density, density_len, detail. Pass numbers BY VALUE and records or arrays BY REFERENCE. The result records are in the copybooks `RMSTATS-RESULTS` and `RMSTATS-REGRESSION`.

**Inputs:** `data`: values in X; finite, not empty. `edges`: bin limits in X; finite, strictly increasing. `counts`: work slice of `edges.len() - 1` whole numbers. `density`: output slice of `edges.len() - 1` values, in 1 per X.

**Result:** `density` holds one value per bin.

**It fails when:** An input rule of `histogram_counts` is broken, `density` is too short, or no value lies inside the edges. `RC` is not zero and `RM-DETAIL-FIELD` names the cause.

### histogram_equal_counts

**In plain words:** Count values in bins of equal width between two limits. Use this for a quick histogram of a known range.

**Call:** `CALL STATIC "rm_stats_histogram_equal_counts" USING ... RETURNING RC`; arguments: data, data_len, lo, hi, bins, counts, counts_len, inside, detail. Pass numbers BY VALUE and records or arrays BY REFERENCE. The result records are in the copybooks `RMSTATS-RESULTS` and `RMSTATS-REGRESSION`.

**Inputs:** `data`: values in X; finite, not empty. `lo`, `hi`: limits in X; finite, `hi` above `lo`. `bins`: number of bins, at least 1. `counts`: work slice of at least `bins` whole numbers.

**Result:** The number of values inside `[lo, hi]`. `counts` holds one whole number per bin.

**It fails when:** `data` is empty or not finite. `lo` is not finite. `hi` is not above `lo`. `bins` is 0. `counts` is too short. `RC` is not zero and `RM-DETAIL-FIELD` names the cause.

### histogram_equal_density

**In plain words:** Turn counts in equal bins into a density that adds up to 1. Use this to plot a density from a known range.

**Call:** `CALL STATIC "rm_stats_histogram_equal_density" USING ... RETURNING RC`; arguments: data, data_len, lo, hi, bins, counts, counts_len, density, density_len, detail. Pass numbers BY VALUE and records or arrays BY REFERENCE. The result records are in the copybooks `RMSTATS-RESULTS` and `RMSTATS-REGRESSION`.

**Inputs:** `data`: values in X; finite, not empty. `lo`, `hi`: limits in X; finite, `hi` above `lo`. `bins`: number of bins, at least 1. `counts`: work slice of `bins` whole numbers. `density`: output slice of `bins` values.

**Result:** `density` holds one value per bin.

**It fails when:** An input rule of `histogram_equal_counts` is broken, `density` is too short, or no value lies in `[lo, hi]`. `RC` is not zero and `RM-DETAIL-FIELD` names the cause.

### histogram_weighted

**In plain words:** Add up the weights of the values in each interval. Use this when every value stands for several observations.

**Call:** `CALL STATIC "rm_stats_histogram_weighted" USING ... RETURNING RC`; arguments: data, data_len, weights, weights_len, edges, edges_len, sums, sums_len, out, detail. Pass numbers BY VALUE and records or arrays BY REFERENCE. The result records are in the copybooks `RMSTATS-RESULTS` and `RMSTATS-REGRESSION`.

**Inputs:** `data`: values in X; finite, not empty. `weights`: finite, not negative, same length as `data`. `edges`: bin limits in X; finite, strictly increasing. `sums`: output slice of `edges.len() - 1` values, in the unit of the weights.

**Result:** The total weight inside the edges. `sums` holds one total per bin.

**It fails when:** `data`, `weights` or `edges` break an input rule, the lengths differ, or `sums` is too short. `RC` is not zero and `RM-DETAIL-FIELD` names the cause.

### histogram_weighted_density

**In plain words:** Turn weighted bin totals into a density that adds up to 1. Use this for weighted data and a density plot.

**Call:** `CALL STATIC "rm_stats_histogram_weighted_density" USING ... RETURNING RC`; arguments: data, data_len, weights, weights_len, edges, edges_len, density, density_len, detail. Pass numbers BY VALUE and records or arrays BY REFERENCE. The result records are in the copybooks `RMSTATS-RESULTS` and `RMSTATS-REGRESSION`.

**Inputs:** `data`: values in X; finite, not empty. `weights`: finite, not negative, same length as `data`. `edges`: bin limits in X; finite, strictly increasing. `density`: output slice of `edges.len() - 1` values.

**Result:** `density` holds one value per bin.

**It fails when:** An input rule of `histogram_weighted` is broken, or the weight inside the edges is 0. `RC` is not zero and `RM-DETAIL-FIELD` names the cause.

### bin_width_sturges

**In plain words:** Suggest a bin width from the number of values. Use this for a first look at roughly normal data.

**Call:** `CALL STATIC "rm_stats_bin_width_sturges" USING ... RETURNING RC`; arguments: data, data_len, out, detail. Pass numbers BY VALUE and records or arrays BY REFERENCE. The result records are in the copybooks `RMSTATS-RESULTS` and `RMSTATS-REGRESSION`.

**Inputs:** `data`: values in X; finite, not empty. The result is in X.

**Result:** A bin width in X.

**It fails when:** `data` is empty or not finite. All values are equal. `RC` is not zero and `RM-DETAIL-FIELD` names the cause.

### bin_width_scott

**In plain words:** Suggest a bin width from the spread of the data. Use this for smooth, roughly normal data.

**Call:** `CALL STATIC "rm_stats_bin_width_scott" USING ... RETURNING RC`; arguments: data, data_len, out, detail. Pass numbers BY VALUE and records or arrays BY REFERENCE. The result records are in the copybooks `RMSTATS-RESULTS` and `RMSTATS-REGRESSION`.

**Inputs:** `data`: values in X; finite, at least 2. The result is in X.

**Result:** A bin width in X.

**It fails when:** `data` has fewer than 2 values or is not finite. All values are equal. `RC` is not zero and `RM-DETAIL-FIELD` names the cause.

### bin_width_freedman_diaconis

**In plain words:** Suggest a bin width from the interquartile range. Use this when outliers may be present.

**Call:** `CALL STATIC "rm_stats_bin_width_freedman_diaconis" USING ... RETURNING RC`; arguments: data, data_len, out, detail. Pass numbers BY VALUE and records or arrays BY REFERENCE. The result records are in the copybooks `RMSTATS-RESULTS` and `RMSTATS-REGRESSION`.

**Inputs:** `data`: values in X; finite, at least 2; sorted in place. The result is in X.

**Result:** A bin width in X.

**It fails when:** `data` has fewer than 2 values or is not finite. The interquartile range is 0. `RC` is not zero and `RM-DETAIL-FIELD` names the cause.

### bandwidth_scott

**In plain words:** Choose how much to smooth a density estimate, by the rule of Scott. Use this as the default smoothing.

**Call:** `CALL STATIC "rm_stats_bandwidth_scott" USING ... RETURNING RC`; arguments: data, data_len, out, detail. Pass numbers BY VALUE and records or arrays BY REFERENCE. The result records are in the copybooks `RMSTATS-RESULTS` and `RMSTATS-REGRESSION`.

**Inputs:** `data`: values in X; finite, at least 2. The result is in X.

**Result:** A bandwidth in X.

**It fails when:** `data` has fewer than 2 values or is not finite. All values are equal. `RC` is not zero and `RM-DETAIL-FIELD` names the cause.

### bandwidth_silverman

**In plain words:** Choose how much to smooth a density estimate, by the normal-reference rule. Use this for smooth, roughly normal data.

**Call:** `CALL STATIC "rm_stats_bandwidth_silverman" USING ... RETURNING RC`; arguments: data, data_len, out, detail. Pass numbers BY VALUE and records or arrays BY REFERENCE. The result records are in the copybooks `RMSTATS-RESULTS` and `RMSTATS-REGRESSION`.

**Inputs:** `data`: values in X; finite, at least 2. The result is in X.

**Result:** A bandwidth in X.

**It fails when:** `data` has fewer than 2 values or is not finite. All values are equal. `RC` is not zero and `RM-DETAIL-FIELD` names the cause.

### kde_gaussian

**In plain words:** Estimate the density of the data at a point with a smooth bump on every value. Use this for a smooth density curve.

**Call:** `CALL STATIC "rm_stats_kde_gaussian" USING ... RETURNING RC`; arguments: data, data_len, bandwidth, at, out, detail. Pass numbers BY VALUE and records or arrays BY REFERENCE. The result records are in the copybooks `RMSTATS-RESULTS` and `RMSTATS-REGRESSION`.

**Inputs:** `data`: values in X; finite, not empty. `bandwidth`: in X; finite, above 0. `at`: the point in X; finite.

**Result:** The density at `at`, in 1 per X.

**It fails when:** `data` is empty or not finite. `bandwidth` is not above 0. `at` is not finite. `RC` is not zero and `RM-DETAIL-FIELD` names the cause.

### kde_gaussian_cdf

**In plain words:** Estimate the share of the data below a point, smoothed. Use this for a smooth cumulative curve.

**Call:** `CALL STATIC "rm_stats_kde_gaussian_cdf" USING ... RETURNING RC`; arguments: data, data_len, bandwidth, at, out, detail. Pass numbers BY VALUE and records or arrays BY REFERENCE. The result records are in the copybooks `RMSTATS-RESULTS` and `RMSTATS-REGRESSION`.

**Inputs:** `data`: values in X; finite, not empty. `bandwidth`: in X; finite, above 0. `at`: the point in X; finite.

**Result:** A value in [0, 1].

**It fails when:** `data` is empty or not finite. `bandwidth` is not above 0. `at` is not finite. `RC` is not zero and `RM-DETAIL-FIELD` names the cause.

### autocovariance_biased

**In plain words:** How a series moves with its own past, dividing by `n`. Use this for the usual autocovariance function.

**Call:** `CALL STATIC "rm_stats_autocovariance_biased" USING ... RETURNING RC`; arguments: data, data_len, max_lag, out, out_len, detail. Pass numbers BY VALUE and records or arrays BY REFERENCE. The result records are in the copybooks `RMSTATS-RESULTS` and `RMSTATS-REGRESSION`.

**Inputs:** `data`: the series in X; finite, not constant. `max_lag`: the largest lag; below the length of `data`. `out`: output slice of at least `max_lag + 1` elements (values in X squared).

**Result:** `out[k]` holds the value at lag `k`, for `k` from 0 to `max_lag`.

**It fails when:** `data` is empty, not finite or constant. `max_lag` is not below the length. `out` is too short. `RC` is not zero and `RM-DETAIL-FIELD` names the cause.

### autocovariance_unbiased

**In plain words:** How a series moves with its own past, dividing by `n - k`. Use this for short lags when bias matters more than a positive semidefinite result.

**Call:** `CALL STATIC "rm_stats_autocovariance_unbiased" USING ... RETURNING RC`; arguments: data, data_len, max_lag, out, out_len, detail. Pass numbers BY VALUE and records or arrays BY REFERENCE. The result records are in the copybooks `RMSTATS-RESULTS` and `RMSTATS-REGRESSION`.

**Inputs:** `data`: the series in X; finite, not constant. `max_lag`: the largest lag; below the length of `data`. `out`: output slice of at least `max_lag + 1` elements (values in X squared).

**Result:** `out[k]` holds the value at lag `k`, for `k` from 0 to `max_lag`.

**It fails when:** `data` is empty, not finite or constant. `max_lag` is not below the length. `out` is too short. `RC` is not zero and `RM-DETAIL-FIELD` names the cause.

### autocorrelation_biased

**In plain words:** How strongly a series follows its own past, from -1 to 1. Use this for the usual autocorrelation function.

**Call:** `CALL STATIC "rm_stats_autocorrelation_biased" USING ... RETURNING RC`; arguments: data, data_len, max_lag, out, out_len, detail. Pass numbers BY VALUE and records or arrays BY REFERENCE. The result records are in the copybooks `RMSTATS-RESULTS` and `RMSTATS-REGRESSION`.

**Inputs:** `data`: the series in X; finite, not constant. `max_lag`: the largest lag; below the length of `data`. `out`: output slice of at least `max_lag + 1` elements (unit-free values).

**Result:** `out[k]` holds the value at lag `k`, for `k` from 0 to `max_lag`.

**It fails when:** `data` is empty, not finite or constant. `max_lag` is not below the length. `out` is too short. `RC` is not zero and `RM-DETAIL-FIELD` names the cause.

### autocorrelation_unbiased

**In plain words:** How strongly a series follows its own past, with divisor `n - k`. Use this when the lag is a large share of the length.

**Call:** `CALL STATIC "rm_stats_autocorrelation_unbiased" USING ... RETURNING RC`; arguments: data, data_len, max_lag, out, out_len, detail. Pass numbers BY VALUE and records or arrays BY REFERENCE. The result records are in the copybooks `RMSTATS-RESULTS` and `RMSTATS-REGRESSION`.

**Inputs:** `data`: the series in X; finite, not constant. `max_lag`: the largest lag; below the length of `data`. `out`: output slice of at least `max_lag + 1` elements (unit-free values).

**Result:** `out[k]` holds the value at lag `k`, for `k` from 0 to `max_lag`.

**It fails when:** `data` is empty, not finite or constant. `max_lag` is not below the length. `out` is too short. `RC` is not zero and `RM-DETAIL-FIELD` names the cause.

### ljung_box

**In plain words:** Test whether a series has autocorrelation at any of the first lags. Use this to check that residuals look like noise.

**Call:** `CALL STATIC "rm_stats_ljung_box" USING ... RETURNING RC`; arguments: data, data_len, max_lag, out, detail. Pass numbers BY VALUE and records or arrays BY REFERENCE. The result records are in the copybooks `RMSTATS-RESULTS` and `RMSTATS-REGRESSION`.

**Inputs:** `data`: the series in X; finite, not constant. `max_lag`: the number of lags; at least 1 and below the length of `data`.

**Result:** The statistic `Q`; it has no unit.

**It fails when:** `data` is empty, not finite or constant. `max_lag` is 0 or not below the length. `RC` is not zero and `RM-DETAIL-FIELD` names the cause.

## Sample summaries and running statistics

Use `RMSTATS-SUMMARIES` for summary result records and `RMSTATS-STREAMING` for caller-owned running states. Counts and lengths use `BINARY-DOUBLE UNSIGNED`; floating values use `COMP-2`. Initialize each state before use. Histogram edges and count buffers must stay alive and unchanged by the caller until its last call. Each status is returned in `RC`; pass `RM-ERROR-DETAIL` last. Summary record fields use the prefixes `RM-SS-`, `RM-GC-` and `RM-PC-`. `RM-SS-HAS-SKEWNESS` and `RM-SS-HAS-KURTOSIS` are 1 when their value fields are present, else 0. The copybook includes the C padding; do not remove its fillers.

### compare_paired

**In plain words:** Compare before and after values of the same items in one record.





**Inputs:** `before`, `after` (equal length, 2 or more finite values), `confidence`.

**Result:** count, mean_difference (after minus before), sd_difference, t, df, p_two_sided, interval, effect_dz and an approximate interval of dz.

**It fails when:** `before`, `after` or `confidence` is invalid (names the argument); all differences are equal (`NoValue`).

**Method:** see `docs/methods/whole_task.md`.

**Call:** `CALL STATIC "rm_stats_compare_paired" USING ... RETURNING RC`; arguments: before, before_len, after, after_len, confidence, out, detail. Scalars are BY VALUE; pointers, records and arrays are BY REFERENCE.

### compare_two_groups

**In plain words:** Compare the means of two groups with the Welch test, with the effect sizes of Cohen and Hedges.





**Inputs:** `x`, `y` (2 or more finite values each), `confidence`.

**Result:** counts, means, difference, t, df, p_two_sided, interval of the difference, cohen_d, hedges_g and an approximate interval of g.

**It fails when:** `x`, `y` or `confidence` is invalid (names the argument); both groups are constant (`NoValue`).

**Method:** see `docs/methods/whole_task.md`.

**Call:** `CALL STATIC "rm_stats_compare_two_groups" USING ... RETURNING RC`; arguments: x, x_len, y, y_len, confidence, out, detail. Scalars are BY VALUE; pointers, records and arrays are BY REFERENCE.

### describe_sample

**In plain words:** Describe one sample in one record: count, mean, spread, interval of the mean, quartiles and shape.





**Inputs:** `data` (2 or more finite values), `confidence` (a fraction such as 0.95), `work` (a slice as long as `data` or longer, used for the sorted copy).

**Result:** count, mean, variance, std_dev, std_error, mean_low, mean_high, smallest, q1, median, q3, largest, iqr, skewness and kurtosis (both None for too few values or equal values).

**It fails when:** `data`, `confidence` or `work` is invalid (names the argument).

**Method:** see `docs/methods/whole_task.md`.

**Call:** `CALL STATIC "rm_stats_describe_sample" USING ... RETURNING RC`; arguments: data, data_len, confidence, work, work_len, out, detail. Scalars are BY VALUE; pointers, records and arrays are BY REFERENCE.

### exponential_moments_count

**In plain words:** Number of values pushed.

**Call:** `CALL STATIC "rm_stats_exponential_moments_count" USING ... RETURNING RC`; arguments: state, out, detail. Scalars are BY VALUE; pointers, records and arrays are BY REFERENCE.

### exponential_moments_init

**In plain words:** Start an exponentially weighted mean and variance with the smoothing factor `alpha`, above 0 and at most 1.

**Call:** `CALL STATIC "rm_stats_exponential_moments_init" USING ... RETURNING RC`; arguments: state, alpha, detail. Scalars are BY VALUE; pointers, records and arrays are BY REFERENCE.

### exponential_moments_mean

**In plain words:** Exponentially weighted mean, in the unit of the data.

**Call:** `CALL STATIC "rm_stats_exponential_moments_mean" USING ... RETURNING RC`; arguments: state, out, detail. Scalars are BY VALUE; pointers, records and arrays are BY REFERENCE.

### exponential_moments_push

**In plain words:** Add one finite value.

**Call:** `CALL STATIC "rm_stats_exponential_moments_push" USING ... RETURNING RC`; arguments: state, x, detail. Scalars are BY VALUE; pointers, records and arrays are BY REFERENCE.

### exponential_moments_push_array

**In plain words:** Add `data_len` finite values in order.

**Call:** `CALL STATIC "rm_stats_exponential_moments_push_array" USING ... RETURNING RC`; arguments: state, data, data_len, detail. Scalars are BY VALUE; pointers, records and arrays are BY REFERENCE.

### exponential_moments_standard_deviation

**In plain words:** Exponentially weighted standard deviation, in the unit of the data.

**Call:** `CALL STATIC "rm_stats_exponential_moments_standard_deviation" USING ... RETURNING RC`; arguments: state, out, detail. Scalars are BY VALUE; pointers, records and arrays are BY REFERENCE.

### exponential_moments_variance

**In plain words:** Exponentially weighted variance, in the squared unit.

**Call:** `CALL STATIC "rm_stats_exponential_moments_variance" USING ... RETURNING RC`; arguments: state, out, detail. Scalars are BY VALUE; pointers, records and arrays are BY REFERENCE.

### running_covariance_correlation

**In plain words:** Pearson correlation of the pairs, unitless.

**Call:** `CALL STATIC "rm_stats_running_covariance_correlation" USING ... RETURNING RC`; arguments: state, out, detail. Scalars are BY VALUE; pointers, records and arrays are BY REFERENCE.

### running_covariance_count

**In plain words:** Number of pairs pushed.

**Call:** `CALL STATIC "rm_stats_running_covariance_count" USING ... RETURNING RC`; arguments: state, out, detail. Scalars are BY VALUE; pointers, records and arrays are BY REFERENCE.

### running_covariance_covariance

**In plain words:** Sample covariance, in the product of the units of x and y.

**Call:** `CALL STATIC "rm_stats_running_covariance_covariance" USING ... RETURNING RC`; arguments: state, out, detail. Scalars are BY VALUE; pointers, records and arrays are BY REFERENCE.

### running_covariance_init

**In plain words:** Start a running covariance and correlation of pairs. Call it before the first push.

**Call:** `CALL STATIC "rm_stats_running_covariance_init" USING ... RETURNING RC`; arguments: state, detail. Scalars are BY VALUE; pointers, records and arrays are BY REFERENCE.

### running_covariance_intercept

**In plain words:** Least squares intercept of y on x, in the unit of y.

**Call:** `CALL STATIC "rm_stats_running_covariance_intercept" USING ... RETURNING RC`; arguments: state, out, detail. Scalars are BY VALUE; pointers, records and arrays are BY REFERENCE.

### running_covariance_merge

**In plain words:** Merge the state `other` into `state`.

**Call:** `CALL STATIC "rm_stats_running_covariance_merge" USING ... RETURNING RC`; arguments: state, other, detail. Scalars are BY VALUE; pointers, records and arrays are BY REFERENCE.

### running_covariance_push

**In plain words:** Add one pair of finite values.

**Call:** `CALL STATIC "rm_stats_running_covariance_push" USING ... RETURNING RC`; arguments: state, x, y, detail. Scalars are BY VALUE; pointers, records and arrays are BY REFERENCE.

### running_covariance_push_array

**In plain words:** Add `x_len` pairs; the two lengths must be equal.

**Call:** `CALL STATIC "rm_stats_running_covariance_push_array" USING ... RETURNING RC`; arguments: state, x, x_len, y, y_len, detail. Scalars are BY VALUE; pointers, records and arrays are BY REFERENCE.

### running_covariance_slope

**In plain words:** Least squares slope of y on x, in the unit of y per unit of x.

**Call:** `CALL STATIC "rm_stats_running_covariance_slope" USING ... RETURNING RC`; arguments: state, out, detail. Scalars are BY VALUE; pointers, records and arrays are BY REFERENCE.

### running_histogram_init

**In plain words:** Start a running histogram with bin `edges` (strictly increasing, `edges_len` = `counts_len` + 1). The state keeps both pointers: do not free or change the buffers until the last call. `counts` receives the count of each bin.

**Call:** `CALL STATIC "rm_stats_running_histogram_init" USING ... RETURNING RC`; arguments: state, edges, edges_len, counts, counts_len, detail. Scalars are BY VALUE; pointers, records and arrays are BY REFERENCE.

### running_histogram_merge

**In plain words:** Merge the histogram `other` into `state`; the edges must be equal.

**Call:** `CALL STATIC "rm_stats_running_histogram_merge" USING ... RETURNING RC`; arguments: state, other, detail. Scalars are BY VALUE; pointers, records and arrays are BY REFERENCE.

### running_histogram_push_array

**In plain words:** Add `data_len` finite values to the histogram. A failing value stops the call before any change.

**Call:** `CALL STATIC "rm_stats_running_histogram_push_array" USING ... RETURNING RC`; arguments: state, data, data_len, detail. Scalars are BY VALUE; pointers, records and arrays are BY REFERENCE.

### running_histogram_push_array_skipping

**In plain words:** Add the finite values of `data_len` values to the histogram; `skipped` is the number of values that were not finite.

**Call:** `CALL STATIC "rm_stats_running_histogram_push_array_skipping" USING ... RETURNING RC`; arguments: state, data, data_len, skipped, detail. Scalars are BY VALUE; pointers, records and arrays are BY REFERENCE.

### running_histogram_quantile_bins

**In plain words:** Bin that holds the quantile `q` in [0, 1]: its lower and upper edge, in the unit of the data.

**Call:** `CALL STATIC "rm_stats_running_histogram_quantile_bins" USING ... RETURNING RC`; arguments: state, q, out, detail. Scalars are BY VALUE; pointers, records and arrays are BY REFERENCE.

### running_moments_count

**In plain words:** Number of values pushed.

```cobol
CALL STATIC "rm_stats_running_moments_count" USING
    BY REFERENCE RM-MOMENTS
    BY REFERENCE COUNT-OUT
    BY REFERENCE RM-ERROR-DETAIL RETURNING RC
```

Use the records in `RMSTATS-STREAMING`. Real scalars and results are COMP-2; lengths and counts are BINARY-DOUBLE UNSIGNED; bias is BINARY-LONG (0 biased, 1 corrected). `OTHER-STATE` has the same record layout as the destination and its own buffers when applicable. The streaming replay tests these calls against `tests/data/streaming.tsv`.

### running_moments_kurtosis

**In plain words:** Excess kurtosis of the stream, unitless; `bias` 0 is biased, 1 is corrected.

```cobol
CALL STATIC "rm_stats_running_moments_kurtosis" USING
    BY REFERENCE RM-MOMENTS
    BY VALUE BIAS
    BY REFERENCE RES
    BY REFERENCE RM-ERROR-DETAIL RETURNING RC
```

Use the records in `RMSTATS-STREAMING`. Real scalars and results are COMP-2; lengths and counts are BINARY-DOUBLE UNSIGNED; bias is BINARY-LONG (0 biased, 1 corrected). `OTHER-STATE` has the same record layout as the destination and its own buffers when applicable. The streaming replay tests these calls against `tests/data/streaming.tsv`.

### running_moments_max

**In plain words:** Largest value, in the unit of the data.

```cobol
CALL STATIC "rm_stats_running_moments_max" USING
    BY REFERENCE RM-MOMENTS
    BY REFERENCE RES
    BY REFERENCE RM-ERROR-DETAIL RETURNING RC
```

Use the records in `RMSTATS-STREAMING`. Real scalars and results are COMP-2; lengths and counts are BINARY-DOUBLE UNSIGNED; bias is BINARY-LONG (0 biased, 1 corrected). `OTHER-STATE` has the same record layout as the destination and its own buffers when applicable. The streaming replay tests these calls against `tests/data/streaming.tsv`.

### running_moments_min

**In plain words:** Smallest value, in the unit of the data.

```cobol
CALL STATIC "rm_stats_running_moments_min" USING
    BY REFERENCE RM-MOMENTS
    BY REFERENCE RES
    BY REFERENCE RM-ERROR-DETAIL RETURNING RC
```

Use the records in `RMSTATS-STREAMING`. Real scalars and results are COMP-2; lengths and counts are BINARY-DOUBLE UNSIGNED; bias is BINARY-LONG (0 biased, 1 corrected). `OTHER-STATE` has the same record layout as the destination and its own buffers when applicable. The streaming replay tests these calls against `tests/data/streaming.tsv`.

### running_moments_skewness

**In plain words:** Skewness of the stream, unitless; `bias` 0 is biased, 1 is corrected.

```cobol
CALL STATIC "rm_stats_running_moments_skewness" USING
    BY REFERENCE RM-MOMENTS
    BY VALUE BIAS
    BY REFERENCE RES
    BY REFERENCE RM-ERROR-DETAIL RETURNING RC
```

Use the records in `RMSTATS-STREAMING`. Real scalars and results are COMP-2; lengths and counts are BINARY-DOUBLE UNSIGNED; bias is BINARY-LONG (0 biased, 1 corrected). `OTHER-STATE` has the same record layout as the destination and its own buffers when applicable. The streaming replay tests these calls against `tests/data/streaming.tsv`.

### running_moments_standard_deviation

**In plain words:** Sample standard deviation, in the unit of the data.

```cobol
CALL STATIC "rm_stats_running_moments_standard_deviation" USING
    BY REFERENCE RM-MOMENTS
    BY REFERENCE RES
    BY REFERENCE RM-ERROR-DETAIL RETURNING RC
```

Use the records in `RMSTATS-STREAMING`. Real scalars and results are COMP-2; lengths and counts are BINARY-DOUBLE UNSIGNED; bias is BINARY-LONG (0 biased, 1 corrected). `OTHER-STATE` has the same record layout as the destination and its own buffers when applicable. The streaming replay tests these calls against `tests/data/streaming.tsv`.

### running_moments_standard_error

**In plain words:** Standard error of the mean, in the unit of the data.

```cobol
CALL STATIC "rm_stats_running_moments_standard_error" USING
    BY REFERENCE RM-MOMENTS
    BY REFERENCE RES
    BY REFERENCE RM-ERROR-DETAIL RETURNING RC
```

Use the records in `RMSTATS-STREAMING`. Real scalars and results are COMP-2; lengths and counts are BINARY-DOUBLE UNSIGNED; bias is BINARY-LONG (0 biased, 1 corrected). `OTHER-STATE` has the same record layout as the destination and its own buffers when applicable. The streaming replay tests these calls against `tests/data/streaming.tsv`.

### running_moments_variance

**In plain words:** Sample variance (divisor n - 1), in the squared unit.

```cobol
CALL STATIC "rm_stats_running_moments_variance" USING
    BY REFERENCE RM-MOMENTS
    BY REFERENCE RES
    BY REFERENCE RM-ERROR-DETAIL RETURNING RC
```

Use the records in `RMSTATS-STREAMING`. Real scalars and results are COMP-2; lengths and counts are BINARY-DOUBLE UNSIGNED; bias is BINARY-LONG (0 biased, 1 corrected). `OTHER-STATE` has the same record layout as the destination and its own buffers when applicable. The streaming replay tests these calls against `tests/data/streaming.tsv`.

### running_moments_variance_population

**In plain words:** Population variance (divisor n), in the squared unit.

```cobol
CALL STATIC "rm_stats_running_moments_variance_population" USING
    BY REFERENCE RM-MOMENTS
    BY REFERENCE RES
    BY REFERENCE RM-ERROR-DETAIL RETURNING RC
```

Use the records in `RMSTATS-STREAMING`. Real scalars and results are COMP-2; lengths and counts are BINARY-DOUBLE UNSIGNED; bias is BINARY-LONG (0 biased, 1 corrected). `OTHER-STATE` has the same record layout as the destination and its own buffers when applicable. The streaming replay tests these calls against `tests/data/streaming.tsv`.

### running_sketch_init

**In plain words:** Start a running quantile sketch with a relative error in (0, 1) and the smallest absolute value `min_abs` above 0; `pos` and `neg` are count buffers of the same length. The state keeps both pointers: do not free or change the buffers until the last call.

```cobol
CALL STATIC "rm_stats_running_sketch_init" USING
    BY REFERENCE RM-SKETCH
    BY VALUE RELATIVE-ERROR
    BY VALUE MIN-ABS
    BY REFERENCE POS-COUNTS
    BY VALUE BIN-COUNT
    BY REFERENCE NEG-COUNTS
    BY VALUE BIN-COUNT
    BY REFERENCE RM-ERROR-DETAIL RETURNING RC
```

Use the records in `RMSTATS-STREAMING`. Real scalars and results are COMP-2; lengths and counts are BINARY-DOUBLE UNSIGNED; bias is BINARY-LONG (0 biased, 1 corrected). `OTHER-STATE` has the same record layout as the destination and its own buffers when applicable. The streaming replay tests these calls against `tests/data/streaming.tsv`.

### running_sketch_merge

**In plain words:** Merge the sketch `other` into `state`; the error, range and length must be equal.

```cobol
CALL STATIC "rm_stats_running_sketch_merge" USING
    BY REFERENCE RM-SKETCH
    BY REFERENCE OTHER-STATE
    BY REFERENCE RM-ERROR-DETAIL RETURNING RC
```

Use the records in `RMSTATS-STREAMING`. Real scalars and results are COMP-2; lengths and counts are BINARY-DOUBLE UNSIGNED; bias is BINARY-LONG (0 biased, 1 corrected). `OTHER-STATE` has the same record layout as the destination and its own buffers when applicable. The streaming replay tests these calls against `tests/data/streaming.tsv`.

### running_sketch_push_array

**In plain words:** Add `data_len` finite values to the sketch. A failing value stops the call before any change.

```cobol
CALL STATIC "rm_stats_running_sketch_push_array" USING
    BY REFERENCE RM-SKETCH
    BY REFERENCE DATA-TBL
    BY VALUE DATA-LEN
    BY REFERENCE RM-ERROR-DETAIL RETURNING RC
```

Use the records in `RMSTATS-STREAMING`. Real scalars and results are COMP-2; lengths and counts are BINARY-DOUBLE UNSIGNED; bias is BINARY-LONG (0 biased, 1 corrected). `OTHER-STATE` has the same record layout as the destination and its own buffers when applicable. The streaming replay tests these calls against `tests/data/streaming.tsv`.

### running_sketch_push_array_skipping

**In plain words:** Add the finite values of `data_len` values to the sketch; `skipped` is the number of values that were not finite.

```cobol
CALL STATIC "rm_stats_running_sketch_push_array_skipping" USING
    BY REFERENCE RM-SKETCH
    BY REFERENCE DATA-TBL
    BY VALUE DATA-LEN
    BY REFERENCE SKIPPED
    BY REFERENCE RM-ERROR-DETAIL RETURNING RC
```

Use the records in `RMSTATS-STREAMING`. Real scalars and results are COMP-2; lengths and counts are BINARY-DOUBLE UNSIGNED; bias is BINARY-LONG (0 biased, 1 corrected). `OTHER-STATE` has the same record layout as the destination and its own buffers when applicable. The streaming replay tests these calls against `tests/data/streaming.tsv`.

### running_sketch_quantile

**In plain words:** Quantile `q` in [0, 1] of the values: the value, and whether the relative error bound holds for it.

```cobol
CALL STATIC "rm_stats_running_sketch_quantile" USING
    BY REFERENCE RM-SKETCH
    BY VALUE Q
    BY REFERENCE RM-SKETCH-QUANTILE
    BY REFERENCE RM-ERROR-DETAIL RETURNING RC
```

Use the records in `RMSTATS-STREAMING`. Real scalars and results are COMP-2; lengths and counts are BINARY-DOUBLE UNSIGNED; bias is BINARY-LONG (0 biased, 1 corrected). `OTHER-STATE` has the same record layout as the destination and its own buffers when applicable. The streaming replay tests these calls against `tests/data/streaming.tsv`.

### running_weighted_count

**In plain words:** Number of values pushed.

```cobol
CALL STATIC "rm_stats_running_weighted_count" USING
    BY REFERENCE RM-WEIGHTED
    BY REFERENCE COUNT-OUT
    BY REFERENCE RM-ERROR-DETAIL RETURNING RC
```

Use the records in `RMSTATS-STREAMING`. Real scalars and results are COMP-2; lengths and counts are BINARY-DOUBLE UNSIGNED; bias is BINARY-LONG (0 biased, 1 corrected). `OTHER-STATE` has the same record layout as the destination and its own buffers when applicable. The streaming replay tests these calls against `tests/data/streaming.tsv`.

### running_weighted_init

**In plain words:** Start a running weighted mean and variance. Call it before the first push.

```cobol
CALL STATIC "rm_stats_running_weighted_init" USING
    BY REFERENCE RM-WEIGHTED
    BY REFERENCE RM-ERROR-DETAIL RETURNING RC
```

Use the records in `RMSTATS-STREAMING`. Real scalars and results are COMP-2; lengths and counts are BINARY-DOUBLE UNSIGNED; bias is BINARY-LONG (0 biased, 1 corrected). `OTHER-STATE` has the same record layout as the destination and its own buffers when applicable. The streaming replay tests these calls against `tests/data/streaming.tsv`.

### running_weighted_mean

**In plain words:** Weighted mean, in the unit of the data.

```cobol
CALL STATIC "rm_stats_running_weighted_mean" USING
    BY REFERENCE RM-WEIGHTED
    BY REFERENCE RES
    BY REFERENCE RM-ERROR-DETAIL RETURNING RC
```

Use the records in `RMSTATS-STREAMING`. Real scalars and results are COMP-2; lengths and counts are BINARY-DOUBLE UNSIGNED; bias is BINARY-LONG (0 biased, 1 corrected). `OTHER-STATE` has the same record layout as the destination and its own buffers when applicable. The streaming replay tests these calls against `tests/data/streaming.tsv`.

### running_weighted_merge

**In plain words:** Merge the state `other` into `state`.

```cobol
CALL STATIC "rm_stats_running_weighted_merge" USING
    BY REFERENCE RM-WEIGHTED
    BY REFERENCE OTHER-STATE
    BY REFERENCE RM-ERROR-DETAIL RETURNING RC
```

Use the records in `RMSTATS-STREAMING`. Real scalars and results are COMP-2; lengths and counts are BINARY-DOUBLE UNSIGNED; bias is BINARY-LONG (0 biased, 1 corrected). `OTHER-STATE` has the same record layout as the destination and its own buffers when applicable. The streaming replay tests these calls against `tests/data/streaming.tsv`.

### running_weighted_push

**In plain words:** Add one finite value with a finite weight above or equal to zero.

```cobol
CALL STATIC "rm_stats_running_weighted_push" USING
    BY REFERENCE RM-WEIGHTED
    BY VALUE X
    BY VALUE WEIGHT
    BY REFERENCE RM-ERROR-DETAIL RETURNING RC
```

Use the records in `RMSTATS-STREAMING`. Real scalars and results are COMP-2; lengths and counts are BINARY-DOUBLE UNSIGNED; bias is BINARY-LONG (0 biased, 1 corrected). `OTHER-STATE` has the same record layout as the destination and its own buffers when applicable. The streaming replay tests these calls against `tests/data/streaming.tsv`.

### running_weighted_push_array

**In plain words:** Add `x_len` values with their weights; the two lengths must be equal.

```cobol
CALL STATIC "rm_stats_running_weighted_push_array" USING
    BY REFERENCE RM-WEIGHTED
    BY REFERENCE X
    BY VALUE DATA-LEN
    BY REFERENCE WEIGHTS
    BY VALUE WEIGHTS-LEN
    BY REFERENCE RM-ERROR-DETAIL RETURNING RC
```

Use the records in `RMSTATS-STREAMING`. Real scalars and results are COMP-2; lengths and counts are BINARY-DOUBLE UNSIGNED; bias is BINARY-LONG (0 biased, 1 corrected). `OTHER-STATE` has the same record layout as the destination and its own buffers when applicable. The streaming replay tests these calls against `tests/data/streaming.tsv`.

### running_weighted_sum_of_weights

**In plain words:** Sum of the weights.

```cobol
CALL STATIC "rm_stats_running_weighted_sum_of_weights" USING
    BY REFERENCE RM-WEIGHTED
    BY REFERENCE RES
    BY REFERENCE RM-ERROR-DETAIL RETURNING RC
```

Use the records in `RMSTATS-STREAMING`. Real scalars and results are COMP-2; lengths and counts are BINARY-DOUBLE UNSIGNED; bias is BINARY-LONG (0 biased, 1 corrected). `OTHER-STATE` has the same record layout as the destination and its own buffers when applicable. The streaming replay tests these calls against `tests/data/streaming.tsv`.

### running_weighted_variance

**In plain words:** Weighted variance (weighted sum divided by the sum of weights), in the squared unit.

```cobol
CALL STATIC "rm_stats_running_weighted_variance" USING
    BY REFERENCE RM-WEIGHTED
    BY REFERENCE RES
    BY REFERENCE RM-ERROR-DETAIL RETURNING RC
```

Use the records in `RMSTATS-STREAMING`. Real scalars and results are COMP-2; lengths and counts are BINARY-DOUBLE UNSIGNED; bias is BINARY-LONG (0 biased, 1 corrected). `OTHER-STATE` has the same record layout as the destination and its own buffers when applicable. The streaming replay tests these calls against `tests/data/streaming.tsv`.

### version

**In plain words:** Static null-terminated crate version.

```cobol
CALL STATIC "rm_stats_version" RETURNING TEXT-PTR
```

The result is a POINTER to static null-terminated text. Set the address of a linkage PIC X field to TEXT-PTR; do not free or change the text. There is no status or error-detail argument. `cobol/tests/rejected.cob` tests this call.

## Not in this language

Not in this language: abs, anova_one_way, anova_one_way_from_summary, bartlett, bartlett_from_summary, brown_forsythe, cohen_d, erfc, exp, f_test_variances, floor, from_f64, from_number, hedges_g, is_finite, is_nan, kruskal_wallis, levene, ln, ln_gamma, max, min, mul_add, number, sqrt, t_test_one_sample, t_test_one_sample_from_summary, t_test_paired, t_test_two_sample, t_test_two_sample_from_summary, to_f64, total_cmp

The reason: the C library does not export these. They are Rust helpers or need a Rust type, so a program in this language cannot call them.

## Running statistics for values that arrive one at a time

The copybook `RMSTATS-STREAMING` gives the states of the five types as records of 64 bytes (`RM-MOMENTS`, `RM-WEIGHTED`, `RM-COVARIANCE`, `RM-EXPONENTIAL`, `RM-HISTOGRAM`, and the `-F32` records for the `_f32` functions). The program owns them. There is no handle and no allocation.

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

## Running histogram buffers

`RM-HISTOGRAM` holds the state. Pass edges as a `COMP-2` table and counts as a `BINARY-DOUBLE UNSIGNED` table. The state retains pointers to both tables. Keep them alive and do not edit them while the state is in use. An interval from `running_histogram_quantile_bins` uses `RM-INTERVAL` from `RMSTATS-RESULTS`; a quantile below or above the edges returns a no-value status. The skipping call reports how many non-finite values it ignored.

## Running quantile sketch buffers

`RM-SKETCH` in `RMSTATS-STREAMING` is a 128-byte state. Its positive and negative count buffers are BINARY-DOUBLE UNSIGNED tables of equal length. Pass the state and tables BY REFERENCE, and the error, smallest absolute value and lengths BY VALUE. Each state needs its own buffers. Keep both buffers alive and unchanged until the last call; do not copy an initialized state to create an independent sketch.

`RM-SKETCH-QUANTILE` holds a COMP-2 value, a BINARY-LONG flag (`RM-SKETCH-BOUND-HOLDS`) and alignment padding. The flag says whether the relative error bound applies. The skipping call writes the number of non-finite values omitted to a BINARY-DOUBLE UNSIGNED field. The replay uses the sample values of `tests/data/streaming.tsv`, checks the bound against sorted sample quantiles, and compares merged and one-pass sketches.

## Ratio of two sample means

Call `rm_stats_ratio_of_means`, `rm_stats_ratio_of_means_from_summary` or `rm_stats_ratio_of_means_paired` (and the `_f32` forms) with `COPY RMSTATS-RATIO.` for the result record `RM-RATIO`. `variances` is 0 pooled or 1 Welch. A limit that does not exist is NaN, and the status field `RM-RATIO-KIND` says which limits exist: `RM-RATIO-BOUNDED` (`RM-RATIO-LOWER` and `RM-RATIO-UPPER`), `RM-RATIO-OUTSIDE` (`RM-RATIO-UP-TO` and `RM-RATIO-FROM`), `RM-RATIO-AT-MOST` (only upper), `RM-RATIO-AT-LEAST` (only lower) or `RM-RATIO-UNLIMITED` (none). Read the kind before you use a limit; an absent limit is never a number. The test `cobol/tests/ratio.cob` replays `tests/data/ratio.tsv`.

## Release notes

The series, histogram, kernel, regression, sample summary and running statistics functions are in this release.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
