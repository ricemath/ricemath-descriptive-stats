// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.

package com.ricemath.descriptivestats.kotlin

import com.ricemath.descriptivestats.Stats as JStats

/** Pearson correlation and p-value, both unitless.
 * @param x caller array; mutable native buffers are copied back on success
 * @param y caller array; mutable native buffers are copied back on success
 * @param alternative option code or value, as described in the user page
 * @return Pearson correlation and p-value, both unitless.
 * C function: rm_stats_pearson_test
 */

fun pearsonTest(x: DoubleArray, y: DoubleArray, alternative: Int): TestResult =
    JStats.pearsonTest(x, y, alternative)

/** Pearson correlation and p-value, both unitless.
 * @param x caller array; mutable native buffers are copied back on success
 * @param y caller array; mutable native buffers are copied back on success
 * @param alternative option code or value, as described in the user page
 * @return Pearson correlation and p-value, both unitless.
 * C function: rm_stats_pearson_test_f32
 */

fun pearsonTest(x: FloatArray, y: FloatArray, alternative: Int): TestResultF32 =
    JStats.pearsonTest(x, y, alternative)

/** Chi-square goodness of fit of counts to expected counts.
 * @param observed caller array; mutable native buffers are copied back on success
 * @param expected caller array; mutable native buffers are copied back on success
 * @param estimatedParameters option code or value, as described in the user page
 * @return Chi-square goodness of fit of counts to expected counts.
 * C function: rm_stats_chi_square_gof
 */

fun chiSquareGof(observed: LongArray, expected: DoubleArray, estimatedParameters: Long): Categorical =
    JStats.chiSquareGof(observed, expected, estimatedParameters)

/** Chi-square goodness of fit of counts to expected counts.
 * @param observed caller array; mutable native buffers are copied back on success
 * @param expected caller array; mutable native buffers are copied back on success
 * @param estimatedParameters option code or value, as described in the user page
 * @return Chi-square goodness of fit of counts to expected counts.
 * C function: rm_stats_chi_square_gof_f32
 */

fun chiSquareGof(observed: LongArray, expected: FloatArray, estimatedParameters: Long): CategoricalF32 =
    JStats.chiSquareGof(observed, expected, estimatedParameters)

/** Chi-square goodness of fit of counts to equal expected counts.
 * @param observed caller array; mutable native buffers are copied back on success
 * @return Chi-square goodness of fit of counts to equal expected counts.
 * C function: rm_stats_chi_square_gof_uniform
 */

fun chiSquareGofUniform(observed: LongArray): Categorical =
    JStats.chiSquareGofUniform(observed)

/** Chi-square goodness of fit of counts to equal expected counts.
 * @param observed caller array; mutable native buffers are copied back on success
 * @return Chi-square goodness of fit of counts to equal expected counts.
 * C function: rm_stats_chi_square_gof_uniform_f32
 */

fun chiSquareGofUniformF32(observed: LongArray): CategoricalF32 =
    JStats.chiSquareGofUniformF32(observed)

/** Chi-square test of independence of a row-major table, with an optional Yates correction (0 or 1).
 * @param table caller array; mutable native buffers are copied back on success
 * @param rows option code or value, as described in the user page
 * @param cols option code or value, as described in the user page
 * @param yates option code or value, as described in the user page
 * @return Chi-square test of independence of a row-major table, with an optional Yates correction (0 or 1).
 * C function: rm_stats_chi_square_independence
 */

fun chiSquareIndependence(table: LongArray, rows: Long, cols: Long, yates: Int): Categorical =
    JStats.chiSquareIndependence(table, rows, cols, yates)

/** Chi-square test of independence of a row-major table, with an optional Yates correction (0 or 1).
 * @param table caller array; mutable native buffers are copied back on success
 * @param rows option code or value, as described in the user page
 * @param cols option code or value, as described in the user page
 * @param yates option code or value, as described in the user page
 * @return Chi-square test of independence of a row-major table, with an optional Yates correction (0 or 1).
 * C function: rm_stats_chi_square_independence_f32
 */

fun chiSquareIndependenceF32(table: LongArray, rows: Long, cols: Long, yates: Int): CategoricalF32 =
    JStats.chiSquareIndependenceF32(table, rows, cols, yates)

/** Expected counts of a row-major table; out holds rows times cols values.
 * @param table caller array; mutable native buffers are copied back on success
 * @param rows option code or value, as described in the user page
 * @param cols option code or value, as described in the user page
 * @param out caller array; mutable native buffers are copied back on success
 * C function: rm_stats_expected_counts
 */

fun expectedCounts(table: LongArray, rows: Long, cols: Long, out: DoubleArray): Unit =
    JStats.expectedCounts(table, rows, cols, out)

/** Expected counts of a row-major table; out holds rows times cols values.
 * @param table caller array; mutable native buffers are copied back on success
 * @param rows option code or value, as described in the user page
 * @param cols option code or value, as described in the user page
 * @param out caller array; mutable native buffers are copied back on success
 * C function: rm_stats_expected_counts_f32
 */

fun expectedCounts(table: LongArray, rows: Long, cols: Long, out: FloatArray): Unit =
    JStats.expectedCounts(table, rows, cols, out)

/** G test of goodness of fit of counts to expected counts.
 * @param observed caller array; mutable native buffers are copied back on success
 * @param expected caller array; mutable native buffers are copied back on success
 * @param estimatedParameters option code or value, as described in the user page
 * @return G test of goodness of fit of counts to expected counts.
 * C function: rm_stats_g_test_gof
 */

fun gTestGof(observed: LongArray, expected: DoubleArray, estimatedParameters: Long): Categorical =
    JStats.gTestGof(observed, expected, estimatedParameters)

/** G test of goodness of fit of counts to expected counts.
 * @param observed caller array; mutable native buffers are copied back on success
 * @param expected caller array; mutable native buffers are copied back on success
 * @param estimatedParameters option code or value, as described in the user page
 * @return G test of goodness of fit of counts to expected counts.
 * C function: rm_stats_g_test_gof_f32
 */

fun gTestGof(observed: LongArray, expected: FloatArray, estimatedParameters: Long): CategoricalF32 =
    JStats.gTestGof(observed, expected, estimatedParameters)

/** G test of independence of a row-major table.
 * @param table caller array; mutable native buffers are copied back on success
 * @param rows option code or value, as described in the user page
 * @param cols option code or value, as described in the user page
 * @return G test of independence of a row-major table.
 * C function: rm_stats_g_test_independence
 */

fun gTestIndependence(table: LongArray, rows: Long, cols: Long): Categorical =
    JStats.gTestIndependence(table, rows, cols)

/** G test of independence of a row-major table.
 * @param table caller array; mutable native buffers are copied back on success
 * @param rows option code or value, as described in the user page
 * @param cols option code or value, as described in the user page
 * @return G test of independence of a row-major table.
 * C function: rm_stats_g_test_independence_f32
 */

fun gTestIndependenceF32(table: LongArray, rows: Long, cols: Long): CategoricalF32 =
    JStats.gTestIndependenceF32(table, rows, cols)

/** Cramer's V of a row-major table, unitless.
 * @param table caller array; mutable native buffers are copied back on success
 * @param rows option code or value, as described in the user page
 * @param cols option code or value, as described in the user page
 * @return Cramer's V of a row-major table, unitless.
 * C function: rm_stats_cramers_v
 */

fun cramersV(table: LongArray, rows: Long, cols: Long): Double =
    JStats.cramersV(table, rows, cols)

/** Cramer's V of a row-major table, unitless.
 * @param table caller array; mutable native buffers are copied back on success
 * @param rows option code or value, as described in the user page
 * @param cols option code or value, as described in the user page
 * @return Cramer's V of a row-major table, unitless.
 * C function: rm_stats_cramers_v_f32
 */

fun cramersVF32(table: LongArray, rows: Long, cols: Long): Float =
    JStats.cramersVF32(table, rows, cols)

/** Phi coefficient of a 2 by 2 table given as a, b, c, d counts, unitless.
 * @param a option code or value, as described in the user page
 * @param b option code or value, as described in the user page
 * @param cc option code or value, as described in the user page
 * @param d option code or value, as described in the user page
 * @return Phi coefficient of a 2 by 2 table given as a, b, c, d counts, unitless.
 * C function: rm_stats_phi_coefficient
 */

fun phiCoefficient(a: Long, b: Long, cc: Long, d: Long): Double =
    JStats.phiCoefficient(a, b, cc, d)

/** Phi coefficient of a 2 by 2 table given as a, b, c, d counts, unitless.
 * @param a option code or value, as described in the user page
 * @param b option code or value, as described in the user page
 * @param cc option code or value, as described in the user page
 * @param d option code or value, as described in the user page
 * @return Phi coefficient of a 2 by 2 table given as a, b, c, d counts, unitless.
 * C function: rm_stats_phi_coefficient_f32
 */

fun phiCoefficientF32(a: Long, b: Long, cc: Long, d: Long): Float =
    JStats.phiCoefficientF32(a, b, cc, d)

/** Paired-count test of the discordant counts b and c; exact is 0 or 1.
 * @param b option code or value, as described in the user page
 * @param cc option code or value, as described in the user page
 * @param exact option code or value, as described in the user page
 * @return Paired-count test of the discordant counts b and c; exact is 0 or 1.
 * C function: rm_stats_mcnemar
 */

fun mcnemar(b: Long, cc: Long, exact: Int): TestResult =
    JStats.mcnemar(b, cc, exact)

/** Paired-count test of the discordant counts b and c; exact is 0 or 1.
 * @param b option code or value, as described in the user page
 * @param cc option code or value, as described in the user page
 * @param exact option code or value, as described in the user page
 * @return Paired-count test of the discordant counts b and c; exact is 0 or 1.
 * C function: rm_stats_mcnemar_f32
 */

fun mcnemarF32(b: Long, cc: Long, exact: Int): TestResultF32 =
    JStats.mcnemarF32(b, cc, exact)

/** Adjusted p-values; method is a code 0 to 6: bonferroni, sidak, holm, holm-sidak, hochberg, bh, by.
 * @param p caller array; mutable native buffers are copied back on success
 * @param method option code or value, as described in the user page
 * @param out caller array; mutable native buffers are copied back on success
 * @param work caller array; mutable native buffers are copied back on success
 * C function: rm_stats_p_adjust
 */

fun pAdjust(p: DoubleArray, method: Int, out: DoubleArray, work: LongArray): Unit =
    JStats.pAdjust(p, method, out, work)

/** Adjusted p-values; method is a code 0 to 6: bonferroni, sidak, holm, holm-sidak, hochberg, bh, by.
 * @param p caller array; mutable native buffers are copied back on success
 * @param method option code or value, as described in the user page
 * @param out caller array; mutable native buffers are copied back on success
 * @param work caller array; mutable native buffers are copied back on success
 * C function: rm_stats_p_adjust_f32
 */

fun pAdjust(p: FloatArray, method: Int, out: FloatArray, work: LongArray): Unit =
    JStats.pAdjust(p, method, out, work)

/** Rejection flags (0 or 1 bytes) at level alpha; count is the number rejected.
 * @param p caller array; mutable native buffers are copied back on success
 * @param alpha option code or value, as described in the user page
 * @param method option code or value, as described in the user page
 * @param flags caller array; mutable native buffers are copied back on success
 * @param work caller array; mutable native buffers are copied back on success
 * @return Rejection flags (0 or 1 bytes) at level alpha; count is the number rejected.
 * C function: rm_stats_reject
 */

fun reject(p: DoubleArray, alpha: Double, method: Int, flags: ByteArray, work: LongArray): Long =
    JStats.reject(p, alpha, method, flags, work)

/** Rejection flags (0 or 1 bytes) at level alpha; count is the number rejected.
 * @param p caller array; mutable native buffers are copied back on success
 * @param alpha option code or value, as described in the user page
 * @param method option code or value, as described in the user page
 * @param flags caller array; mutable native buffers are copied back on success
 * @param work caller array; mutable native buffers are copied back on success
 * @return Rejection flags (0 or 1 bytes) at level alpha; count is the number rejected.
 * C function: rm_stats_reject_f32
 */

fun reject(p: FloatArray, alpha: Float, method: Int, flags: ByteArray, work: LongArray): Long =
    JStats.reject(p, alpha, method, flags, work)

/** Spearman correlation and p-value, both unitless.
 * @param x caller array; mutable native buffers are copied back on success
 * @param y caller array; mutable native buffers are copied back on success
 * @param alternative option code or value, as described in the user page
 * @param scratch caller array; mutable native buffers are copied back on success
 * @return Spearman correlation and p-value, both unitless.
 * C function: rm_stats_spearman_test
 */

fun spearmanTest(x: DoubleArray, y: DoubleArray, alternative: Int, scratch: DoubleArray): TestResult =
    JStats.spearmanTest(x, y, alternative, scratch)

/** Spearman correlation and p-value, both unitless.
 * @param x caller array; mutable native buffers are copied back on success
 * @param y caller array; mutable native buffers are copied back on success
 * @param alternative option code or value, as described in the user page
 * @param scratch caller array; mutable native buffers are copied back on success
 * @return Spearman correlation and p-value, both unitless.
 * C function: rm_stats_spearman_test_f32
 */

fun spearmanTest(x: FloatArray, y: FloatArray, alternative: Int, scratch: FloatArray): TestResultF32 =
    JStats.spearmanTest(x, y, alternative, scratch)

/** Pearson correlation, unitless.
 * @param x caller array; mutable native buffers are copied back on success
 * @param y caller array; mutable native buffers are copied back on success
 * @return Pearson correlation, unitless.
 * C function: rm_stats_pearson
 */

fun pearson(x: DoubleArray, y: DoubleArray): Double =
    JStats.pearson(x, y)

/** Pearson correlation, unitless.
 * @param x caller array; mutable native buffers are copied back on success
 * @param y caller array; mutable native buffers are copied back on success
 * @return Pearson correlation, unitless.
 * C function: rm_stats_pearson_f32
 */

fun pearson(x: FloatArray, y: FloatArray): Float =
    JStats.pearson(x, y)

/** Spearman rank correlation, unitless.
 * @param x caller array; mutable native buffers are copied back on success
 * @param y caller array; mutable native buffers are copied back on success
 * @param scratch caller array; mutable native buffers are copied back on success
 * @return Spearman rank correlation, unitless.
 * C function: rm_stats_spearman
 */

fun spearman(x: DoubleArray, y: DoubleArray, scratch: DoubleArray): Double =
    JStats.spearman(x, y, scratch)

/** Spearman rank correlation, unitless.
 * @param x caller array; mutable native buffers are copied back on success
 * @param y caller array; mutable native buffers are copied back on success
 * @param scratch caller array; mutable native buffers are copied back on success
 * @return Spearman rank correlation, unitless.
 * C function: rm_stats_spearman_f32
 */

fun spearman(x: FloatArray, y: FloatArray, scratch: FloatArray): Float =
    JStats.spearman(x, y, scratch)

/** Kendall tau-b, unitless.
 * @param x caller array; mutable native buffers are copied back on success
 * @param y caller array; mutable native buffers are copied back on success
 * @return Kendall tau-b, unitless.
 * C function: rm_stats_kendall_tau_b
 */

fun kendallTauB(x: DoubleArray, y: DoubleArray): Double =
    JStats.kendallTauB(x, y)

/** Kendall tau-b, unitless.
 * @param x caller array; mutable native buffers are copied back on success
 * @param y caller array; mutable native buffers are copied back on success
 * @return Kendall tau-b, unitless.
 * C function: rm_stats_kendall_tau_b_f32
 */

fun kendallTauB(x: FloatArray, y: FloatArray): Float =
    JStats.kendallTauB(x, y)

/** Kendall tau-b by merge counting, unitless.
 * @param x caller array; mutable native buffers are copied back on success
 * @param y caller array; mutable native buffers are copied back on success
 * @param scratch caller array; mutable native buffers are copied back on success
 * @return Kendall tau-b by merge counting, unitless.
 * C function: rm_stats_kendall_tau_b_merge
 */

fun kendallTauBMerge(x: DoubleArray, y: DoubleArray, scratch: DoubleArray): Double =
    JStats.kendallTauBMerge(x, y, scratch)

/** Kendall tau-b by merge counting, unitless.
 * @param x caller array; mutable native buffers are copied back on success
 * @param y caller array; mutable native buffers are copied back on success
 * @param scratch caller array; mutable native buffers are copied back on success
 * @return Kendall tau-b by merge counting, unitless.
 * C function: rm_stats_kendall_tau_b_merge_f32
 */

fun kendallTauBMerge(x: FloatArray, y: FloatArray, scratch: FloatArray): Float =
    JStats.kendallTauBMerge(x, y, scratch)

/** Fisher exact test of a 2 by 2 table: odds ratio and p-value.
 * @param table caller array; mutable native buffers are copied back on success
 * @param alternative option code or value, as described in the user page
 * @return Fisher exact test of a 2 by 2 table: odds ratio and p-value.
 * C function: rm_stats_fisher_exact
 */

fun fisherExact(table: LongArray, alternative: Int): TestResult =
    JStats.fisherExact(table, alternative)

/** Fisher exact test of a 2 by 2 table: odds ratio and p-value.
 * @param table caller array; mutable native buffers are copied back on success
 * @param alternative option code or value, as described in the user page
 * @return Fisher exact test of a 2 by 2 table: odds ratio and p-value.
 * C function: rm_stats_fisher_exact_f32
 */

fun fisherExactF32(table: LongArray, alternative: Int): TestResultF32 =
    JStats.fisherExactF32(table, alternative)

/** Conditional odds ratio of a 2 by 2 table, unitless.
 * @param table caller array; mutable native buffers are copied back on success
 * @return Conditional odds ratio of a 2 by 2 table, unitless.
 * C function: rm_stats_fisher_conditional_odds_ratio
 */

fun fisherConditionalOddsRatio(table: LongArray): Double =
    JStats.fisherConditionalOddsRatio(table)

/** Conditional odds ratio of a 2 by 2 table, unitless.
 * @param table caller array; mutable native buffers are copied back on success
 * @return Conditional odds ratio of a 2 by 2 table, unitless.
 * C function: rm_stats_fisher_conditional_odds_ratio_f32
 */

fun fisherConditionalOddsRatioF32(table: LongArray): Float =
    JStats.fisherConditionalOddsRatioF32(table)

/** Odds ratio interval of a 2 by 2 table, unitless.
 * @param table caller array; mutable native buffers are copied back on success
 * @param confidence option code or value, as described in the user page
 * @param alternative option code or value, as described in the user page
 * @return Odds ratio interval of a 2 by 2 table, unitless.
 * C function: rm_stats_fisher_odds_ratio_interval
 */

fun fisherOddsRatioInterval(table: LongArray, confidence: Double, alternative: Int): Interval =
    JStats.fisherOddsRatioInterval(table, confidence, alternative)

/** Odds ratio interval of a 2 by 2 table, unitless.
 * @param table caller array; mutable native buffers are copied back on success
 * @param confidence option code or value, as described in the user page
 * @param alternative option code or value, as described in the user page
 * @return Odds ratio interval of a 2 by 2 table, unitless.
 * C function: rm_stats_fisher_odds_ratio_interval_f32
 */

fun fisherOddsRatioInterval(table: LongArray, confidence: Float, alternative: Int): IntervalF32 =
    JStats.fisherOddsRatioInterval(table, confidence, alternative)

/** Mann-Whitney U statistic and p-value.
 * @param x caller array; mutable native buffers are copied back on success
 * @param y caller array; mutable native buffers are copied back on success
 * @param alternative option code or value, as described in the user page
 * @param method option code or value, as described in the user page
 * @param continuity option code or value, as described in the user page
 * @param scratch caller array; mutable native buffers are copied back on success
 * @return Mann-Whitney U statistic and p-value.
 * C function: rm_stats_mann_whitney
 */

fun mannWhitney(x: DoubleArray, y: DoubleArray, alternative: Int, method: Int, continuity: Int, scratch: DoubleArray): TestResult =
    JStats.mannWhitney(x, y, alternative, method, continuity, scratch)

/** Mann-Whitney U statistic and p-value.
 * @param x caller array; mutable native buffers are copied back on success
 * @param y caller array; mutable native buffers are copied back on success
 * @param alternative option code or value, as described in the user page
 * @param method option code or value, as described in the user page
 * @param continuity option code or value, as described in the user page
 * @param scratch caller array; mutable native buffers are copied back on success
 * @return Mann-Whitney U statistic and p-value.
 * C function: rm_stats_mann_whitney_f32
 */

fun mannWhitney(x: FloatArray, y: FloatArray, alternative: Int, method: Int, continuity: Int, scratch: FloatArray): TestResultF32 =
    JStats.mannWhitney(x, y, alternative, method, continuity, scratch)

/** Arithmetic mean, in the unit of the data.
 * @param data caller array; mutable native buffers are copied back on success
 * @return Arithmetic mean, in the unit of the data.
 * C function: rm_stats_mean
 */

fun mean(data: DoubleArray): Double =
    JStats.mean(data)

/** Arithmetic mean, in the unit of the data.
 * @param data caller array; mutable native buffers are copied back on success
 * @return Arithmetic mean, in the unit of the data.
 * C function: rm_stats_mean_f32
 */

fun mean(data: FloatArray): Float =
    JStats.mean(data)

/** Variance, in the squared unit of the data.
 * @param data caller array; mutable native buffers are copied back on success
 * @param bias option code or value, as described in the user page
 * @return Variance, in the squared unit of the data.
 * C function: rm_stats_variance
 */

fun variance(data: DoubleArray, bias: Int): Double =
    JStats.variance(data, bias)

/** Variance, in the squared unit of the data.
 * @param data caller array; mutable native buffers are copied back on success
 * @param bias option code or value, as described in the user page
 * @return Variance, in the squared unit of the data.
 * C function: rm_stats_variance_f32
 */

fun variance(data: FloatArray, bias: Int): Float =
    JStats.variance(data, bias)

/** Skewness, unitless.
 * @param data caller array; mutable native buffers are copied back on success
 * @param bias option code or value, as described in the user page
 * @return Skewness, unitless.
 * C function: rm_stats_skewness
 */

fun skewness(data: DoubleArray, bias: Int): Double =
    JStats.skewness(data, bias)

/** Skewness, unitless.
 * @param data caller array; mutable native buffers are copied back on success
 * @param bias option code or value, as described in the user page
 * @return Skewness, unitless.
 * C function: rm_stats_skewness_f32
 */

fun skewness(data: FloatArray, bias: Int): Float =
    JStats.skewness(data, bias)

/** Excess kurtosis, unitless.
 * @param data caller array; mutable native buffers are copied back on success
 * @param bias option code or value, as described in the user page
 * @return Excess kurtosis, unitless.
 * C function: rm_stats_kurtosis
 */

fun kurtosis(data: DoubleArray, bias: Int): Double =
    JStats.kurtosis(data, bias)

/** Excess kurtosis, unitless.
 * @param data caller array; mutable native buffers are copied back on success
 * @param bias option code or value, as described in the user page
 * @return Excess kurtosis, unitless.
 * C function: rm_stats_kurtosis_f32
 */

fun kurtosis(data: FloatArray, bias: Int): Float =
    JStats.kurtosis(data, bias)

/** Weighted mean, in the unit of the data.
 * @param data caller array; mutable native buffers are copied back on success
 * @param weights caller array; mutable native buffers are copied back on success
 * @return Weighted mean, in the unit of the data.
 * C function: rm_stats_weighted_mean
 */

fun weightedMean(data: DoubleArray, weights: DoubleArray): Double =
    JStats.weightedMean(data, weights)

/** Weighted mean, in the unit of the data.
 * @param data caller array; mutable native buffers are copied back on success
 * @param weights caller array; mutable native buffers are copied back on success
 * @return Weighted mean, in the unit of the data.
 * C function: rm_stats_weighted_mean_f32
 */

fun weightedMean(data: FloatArray, weights: FloatArray): Float =
    JStats.weightedMean(data, weights)

/** Weighted variance, in the squared unit of the data.
 * @param data caller array; mutable native buffers are copied back on success
 * @param weights caller array; mutable native buffers are copied back on success
 * @return Weighted variance, in the squared unit of the data.
 * C function: rm_stats_weighted_variance
 */

fun weightedVariance(data: DoubleArray, weights: DoubleArray): Double =
    JStats.weightedVariance(data, weights)

/** Weighted variance, in the squared unit of the data.
 * @param data caller array; mutable native buffers are copied back on success
 * @param weights caller array; mutable native buffers are copied back on success
 * @return Weighted variance, in the squared unit of the data.
 * C function: rm_stats_weighted_variance_f32
 */

fun weightedVariance(data: FloatArray, weights: FloatArray): Float =
    JStats.weightedVariance(data, weights)

/** Frequency-weighted variance, in the squared unit of the data.
 * @param data caller array; mutable native buffers are copied back on success
 * @param weights caller array; mutable native buffers are copied back on success
 * @return Frequency-weighted variance, in the squared unit of the data.
 * C function: rm_stats_weighted_variance_frequency
 */

fun weightedVarianceFrequency(data: DoubleArray, weights: DoubleArray): Double =
    JStats.weightedVarianceFrequency(data, weights)

/** Frequency-weighted variance, in the squared unit of the data.
 * @param data caller array; mutable native buffers are copied back on success
 * @param weights caller array; mutable native buffers are copied back on success
 * @return Frequency-weighted variance, in the squared unit of the data.
 * C function: rm_stats_weighted_variance_frequency_f32
 */

fun weightedVarianceFrequency(data: FloatArray, weights: FloatArray): Float =
    JStats.weightedVarianceFrequency(data, weights)

/** Reliability-weighted variance, in the squared unit of the data.
 * @param data caller array; mutable native buffers are copied back on success
 * @param weights caller array; mutable native buffers are copied back on success
 * @return Reliability-weighted variance, in the squared unit of the data.
 * C function: rm_stats_weighted_variance_reliability
 */

fun weightedVarianceReliability(data: DoubleArray, weights: DoubleArray): Double =
    JStats.weightedVarianceReliability(data, weights)

/** Reliability-weighted variance, in the squared unit of the data.
 * @param data caller array; mutable native buffers are copied back on success
 * @param weights caller array; mutable native buffers are copied back on success
 * @return Reliability-weighted variance, in the squared unit of the data.
 * C function: rm_stats_weighted_variance_reliability_f32
 */

fun weightedVarianceReliability(data: FloatArray, weights: FloatArray): Float =
    JStats.weightedVarianceReliability(data, weights)

/** Sort the values in place, ascending.
 * @param data caller array; mutable native buffers are copied back on success
 * C function: rm_stats_sort_values
 */

fun sortValues(data: DoubleArray): Unit =
    JStats.sortValues(data)

/** Sort the values in place, ascending.
 * @param data caller array; mutable native buffers are copied back on success
 * C function: rm_stats_sort_values_f32
 */

fun sortValues(data: FloatArray): Unit =
    JStats.sortValues(data)

/** Median, in the unit of the data; sorts the data in place.
 * @param data caller array; mutable native buffers are copied back on success
 * @return Median, in the unit of the data; sorts the data in place.
 * C function: rm_stats_median
 */

fun median(data: DoubleArray): Double =
    JStats.median(data)

/** Median, in the unit of the data; sorts the data in place.
 * @param data caller array; mutable native buffers are copied back on success
 * @return Median, in the unit of the data; sorts the data in place.
 * C function: rm_stats_median_f32
 */

fun median(data: FloatArray): Float =
    JStats.median(data)

/** Ranks of the data; the order buffer and the output both hold one value per datum.
 * @param data caller array; mutable native buffers are copied back on success
 * @param method option code or value, as described in the user page
 * @param order caller array; mutable native buffers are copied back on success
 * @param out caller array; mutable native buffers are copied back on success
 * C function: rm_stats_rank
 */

fun rank(data: DoubleArray, method: Int, order: LongArray, out: DoubleArray): Unit =
    JStats.rank(data, method, order, out)

/** Ranks of the data; the order buffer and the output both hold one value per datum.
 * @param data caller array; mutable native buffers are copied back on success
 * @param method option code or value, as described in the user page
 * @param order caller array; mutable native buffers are copied back on success
 * @param out caller array; mutable native buffers are copied back on success
 * C function: rm_stats_rank_f32
 */

fun rank(data: FloatArray, method: Int, order: LongArray, out: FloatArray): Unit =
    JStats.rank(data, method, order, out)

/** Trimmed mean, in the unit of the data; sorts the data in place.
 * @param data caller array; mutable native buffers are copied back on success
 * @param proportion option code or value, as described in the user page
 * @return Trimmed mean, in the unit of the data; sorts the data in place.
 * C function: rm_stats_trimmed_mean
 */

fun trimmedMean(data: DoubleArray, proportion: Double): Double =
    JStats.trimmedMean(data, proportion)

/** Trimmed mean, in the unit of the data; sorts the data in place.
 * @param data caller array; mutable native buffers are copied back on success
 * @param proportion option code or value, as described in the user page
 * @return Trimmed mean, in the unit of the data; sorts the data in place.
 * C function: rm_stats_trimmed_mean_f32
 */

fun trimmedMean(data: FloatArray, proportion: Float): Float =
    JStats.trimmedMean(data, proportion)

/** Winsorized mean, in the unit of the data; sorts the data in place.
 * @param data caller array; mutable native buffers are copied back on success
 * @param proportion option code or value, as described in the user page
 * @return Winsorized mean, in the unit of the data; sorts the data in place.
 * C function: rm_stats_winsorized_mean
 */

fun winsorizedMean(data: DoubleArray, proportion: Double): Double =
    JStats.winsorizedMean(data, proportion)

/** Winsorized mean, in the unit of the data; sorts the data in place.
 * @param data caller array; mutable native buffers are copied back on success
 * @param proportion option code or value, as described in the user page
 * @return Winsorized mean, in the unit of the data; sorts the data in place.
 * C function: rm_stats_winsorized_mean_f32
 */

fun winsorizedMean(data: FloatArray, proportion: Float): Float =
    JStats.winsorizedMean(data, proportion)

/** Hodges-Lehmann location, in the unit of the data.
 * @param data caller array; mutable native buffers are copied back on success
 * @param scratch caller array; mutable native buffers are copied back on success
 * @return Hodges-Lehmann location, in the unit of the data.
 * C function: rm_stats_hodges_lehmann
 */

fun hodgesLehmann(data: DoubleArray, scratch: DoubleArray): Double =
    JStats.hodgesLehmann(data, scratch)

/** Hodges-Lehmann location, in the unit of the data.
 * @param data caller array; mutable native buffers are copied back on success
 * @param scratch caller array; mutable native buffers are copied back on success
 * @return Hodges-Lehmann location, in the unit of the data.
 * C function: rm_stats_hodges_lehmann_f32
 */

fun hodgesLehmann(data: FloatArray, scratch: FloatArray): Float =
    JStats.hodgesLehmann(data, scratch)

/** Hodges-Lehmann shift of two samples, in the unit of the data.
 * @param x caller array; mutable native buffers are copied back on success
 * @param y caller array; mutable native buffers are copied back on success
 * @param scratch caller array; mutable native buffers are copied back on success
 * @return Hodges-Lehmann shift of two samples, in the unit of the data.
 * C function: rm_stats_hodges_lehmann_shift
 */

fun hodgesLehmannShift(x: DoubleArray, y: DoubleArray, scratch: DoubleArray): Double =
    JStats.hodgesLehmannShift(x, y, scratch)

/** Hodges-Lehmann shift of two samples, in the unit of the data.
 * @param x caller array; mutable native buffers are copied back on success
 * @param y caller array; mutable native buffers are copied back on success
 * @param scratch caller array; mutable native buffers are copied back on success
 * @return Hodges-Lehmann shift of two samples, in the unit of the data.
 * C function: rm_stats_hodges_lehmann_shift_f32
 */

fun hodgesLehmannShift(x: FloatArray, y: FloatArray, scratch: FloatArray): Float =
    JStats.hodgesLehmannShift(x, y, scratch)

/** Quantile, in the unit of the data; sorts the data in place.
 * @param data caller array; mutable native buffers are copied back on success
 * @param p option code or value, as described in the user page
 * @param kind option code or value, as described in the user page
 * @return Quantile, in the unit of the data; sorts the data in place.
 * C function: rm_stats_quantile
 */

fun quantile(data: DoubleArray, p: Double, kind: Int): Double =
    JStats.quantile(data, p, kind)

/** Quantile, in the unit of the data; sorts the data in place.
 * @param data caller array; mutable native buffers are copied back on success
 * @param p option code or value, as described in the user page
 * @param kind option code or value, as described in the user page
 * @return Quantile, in the unit of the data; sorts the data in place.
 * C function: rm_stats_quantile_f32
 */

fun quantile(data: FloatArray, p: Float, kind: Int): Float =
    JStats.quantile(data, p, kind)

/** Quantile of sorted data, in the unit of the data.
 * @param sorted caller array; mutable native buffers are copied back on success
 * @param p option code or value, as described in the user page
 * @param kind option code or value, as described in the user page
 * @return Quantile of sorted data, in the unit of the data.
 * C function: rm_stats_quantile_sorted
 */

fun quantileSorted(sorted: DoubleArray, p: Double, kind: Int): Double =
    JStats.quantileSorted(sorted, p, kind)

/** Quantile of sorted data, in the unit of the data.
 * @param sorted caller array; mutable native buffers are copied back on success
 * @param p option code or value, as described in the user page
 * @param kind option code or value, as described in the user page
 * @return Quantile of sorted data, in the unit of the data.
 * C function: rm_stats_quantile_sorted_f32
 */

fun quantileSorted(sorted: FloatArray, p: Float, kind: Int): Float =
    JStats.quantileSorted(sorted, p, kind)

/** Interquartile range, in the unit of the data; sorts the data in place.
 * @param data caller array; mutable native buffers are copied back on success
 * @param kind option code or value, as described in the user page
 * @return Interquartile range, in the unit of the data; sorts the data in place.
 * C function: rm_stats_iqr
 */

fun iqr(data: DoubleArray, kind: Int): Double =
    JStats.iqr(data, kind)

/** Interquartile range, in the unit of the data; sorts the data in place.
 * @param data caller array; mutable native buffers are copied back on success
 * @param kind option code or value, as described in the user page
 * @return Interquartile range, in the unit of the data; sorts the data in place.
 * C function: rm_stats_iqr_f32
 */

fun iqr(data: FloatArray, kind: Int): Float =
    JStats.iqr(data, kind)

/** Weighted quantile, in the unit of the data; reorders both inputs.
 * @param data caller array; mutable native buffers are copied back on success
 * @param weights caller array; mutable native buffers are copied back on success
 * @param p option code or value, as described in the user page
 * @return Weighted quantile, in the unit of the data; reorders both inputs.
 * C function: rm_stats_weighted_quantile
 */

fun weightedQuantile(data: DoubleArray, weights: DoubleArray, p: Double): Double =
    JStats.weightedQuantile(data, weights, p)

/** Weighted quantile, in the unit of the data; reorders both inputs.
 * @param data caller array; mutable native buffers are copied back on success
 * @param weights caller array; mutable native buffers are copied back on success
 * @param p option code or value, as described in the user page
 * @return Weighted quantile, in the unit of the data; reorders both inputs.
 * C function: rm_stats_weighted_quantile_f32
 */

fun weightedQuantile(data: FloatArray, weights: FloatArray, p: Float): Float =
    JStats.weightedQuantile(data, weights, p)

/** Weighted quantile of sorted data, in the unit of the data.
 * @param sorted caller array; mutable native buffers are copied back on success
 * @param weights caller array; mutable native buffers are copied back on success
 * @param p option code or value, as described in the user page
 * @return Weighted quantile of sorted data, in the unit of the data.
 * C function: rm_stats_weighted_quantile_sorted
 */

fun weightedQuantileSorted(sorted: DoubleArray, weights: DoubleArray, p: Double): Double =
    JStats.weightedQuantileSorted(sorted, weights, p)

/** Weighted quantile of sorted data, in the unit of the data.
 * @param sorted caller array; mutable native buffers are copied back on success
 * @param weights caller array; mutable native buffers are copied back on success
 * @param p option code or value, as described in the user page
 * @return Weighted quantile of sorted data, in the unit of the data.
 * C function: rm_stats_weighted_quantile_sorted_f32
 */

fun weightedQuantileSorted(sorted: FloatArray, weights: FloatArray, p: Float): Float =
    JStats.weightedQuantileSorted(sorted, weights, p)

/** Weighted median, in the unit of the data; reorders both inputs.
 * @param data caller array; mutable native buffers are copied back on success
 * @param weights caller array; mutable native buffers are copied back on success
 * @return Weighted median, in the unit of the data; reorders both inputs.
 * C function: rm_stats_weighted_median
 */

fun weightedMedian(data: DoubleArray, weights: DoubleArray): Double =
    JStats.weightedMedian(data, weights)

/** Weighted median, in the unit of the data; reorders both inputs.
 * @param data caller array; mutable native buffers are copied back on success
 * @param weights caller array; mutable native buffers are copied back on success
 * @return Weighted median, in the unit of the data; reorders both inputs.
 * C function: rm_stats_weighted_median_f32
 */

fun weightedMedian(data: FloatArray, weights: FloatArray): Float =
    JStats.weightedMedian(data, weights)

/** Median absolute deviation, in the unit of the data; sorts the data in place.
 * @param data caller array; mutable native buffers are copied back on success
 * @param scratch caller array; mutable native buffers are copied back on success
 * @return Median absolute deviation, in the unit of the data; sorts the data in place.
 * C function: rm_stats_mad
 */

fun mad(data: DoubleArray, scratch: DoubleArray): Double =
    JStats.mad(data, scratch)

/** Median absolute deviation, in the unit of the data; sorts the data in place.
 * @param data caller array; mutable native buffers are copied back on success
 * @param scratch caller array; mutable native buffers are copied back on success
 * @return Median absolute deviation, in the unit of the data; sorts the data in place.
 * C function: rm_stats_mad_f32
 */

fun mad(data: FloatArray, scratch: FloatArray): Float =
    JStats.mad(data, scratch)

/** Normal-consistent median absolute deviation, in the unit of the data; sorts the data in place.
 * @param data caller array; mutable native buffers are copied back on success
 * @param scratch caller array; mutable native buffers are copied back on success
 * @return Normal-consistent median absolute deviation, in the unit of the data; sorts the data in place.
 * C function: rm_stats_mad_normal
 */

fun madNormal(data: DoubleArray, scratch: DoubleArray): Double =
    JStats.madNormal(data, scratch)

/** Normal-consistent median absolute deviation, in the unit of the data; sorts the data in place.
 * @param data caller array; mutable native buffers are copied back on success
 * @param scratch caller array; mutable native buffers are copied back on success
 * @return Normal-consistent median absolute deviation, in the unit of the data; sorts the data in place.
 * C function: rm_stats_mad_normal_f32
 */

fun madNormal(data: FloatArray, scratch: FloatArray): Float =
    JStats.madNormal(data, scratch)

/** Sn scale, in the unit of the data.
 * @param data caller array; mutable native buffers are copied back on success
 * @param scratch caller array; mutable native buffers are copied back on success
 * @return Sn scale, in the unit of the data.
 * C function: rm_stats_sn
 */

fun sn(data: DoubleArray, scratch: DoubleArray): Double =
    JStats.sn(data, scratch)

/** Sn scale, in the unit of the data.
 * @param data caller array; mutable native buffers are copied back on success
 * @param scratch caller array; mutable native buffers are copied back on success
 * @return Sn scale, in the unit of the data.
 * C function: rm_stats_sn_f32
 */

fun sn(data: FloatArray, scratch: FloatArray): Float =
    JStats.sn(data, scratch)

/** Qn scale, in the unit of the data.
 * @param data caller array; mutable native buffers are copied back on success
 * @param scratch caller array; mutable native buffers are copied back on success
 * @return Qn scale, in the unit of the data.
 * C function: rm_stats_qn
 */

fun qn(data: DoubleArray, scratch: DoubleArray): Double =
    JStats.qn(data, scratch)

/** Qn scale, in the unit of the data.
 * @param data caller array; mutable native buffers are copied back on success
 * @param scratch caller array; mutable native buffers are copied back on success
 * @return Qn scale, in the unit of the data.
 * C function: rm_stats_qn_f32
 */

fun qn(data: FloatArray, scratch: FloatArray): Float =
    JStats.qn(data, scratch)

/** Wilcoxon signed-rank statistic and p-value.
 * @param data caller array; mutable native buffers are copied back on success
 * @param zero option code or value, as described in the user page
 * @param alternative option code or value, as described in the user page
 * @param method option code or value, as described in the user page
 * @param continuity option code or value, as described in the user page
 * @param scratch caller array; mutable native buffers are copied back on success
 * @return Wilcoxon signed-rank statistic and p-value.
 * C function: rm_stats_wilcoxon
 */

fun wilcoxon(data: DoubleArray, zero: Int, alternative: Int, method: Int, continuity: Int, scratch: DoubleArray): TestResult =
    JStats.wilcoxon(data, zero, alternative, method, continuity, scratch)

/** Wilcoxon signed-rank statistic and p-value.
 * @param data caller array; mutable native buffers are copied back on success
 * @param zero option code or value, as described in the user page
 * @param alternative option code or value, as described in the user page
 * @param method option code or value, as described in the user page
 * @param continuity option code or value, as described in the user page
 * @param scratch caller array; mutable native buffers are copied back on success
 * @return Wilcoxon signed-rank statistic and p-value.
 * C function: rm_stats_wilcoxon_f32
 */

fun wilcoxon(data: FloatArray, zero: Int, alternative: Int, method: Int, continuity: Int, scratch: FloatArray): TestResultF32 =
    JStats.wilcoxon(data, zero, alternative, method, continuity, scratch)

/** Straight-line fit of y on x: slope, intercept, errors, r squared and slope test.
 * @param x caller array; mutable native buffers are copied back on success
 * @param y caller array; mutable native buffers are copied back on success
 * @return Straight-line fit of y on x: slope, intercept, errors, r squared and slope test.
 * C function: rm_stats_linear_fit
 */

fun linearFit(x: DoubleArray, y: DoubleArray): LineFit =
    JStats.linearFit(x, y)

/** Straight-line fit of y on x: slope, intercept, errors, r squared and slope test.
 * @param x caller array; mutable native buffers are copied back on success
 * @param y caller array; mutable native buffers are copied back on success
 * @return Straight-line fit of y on x: slope, intercept, errors, r squared and slope test.
 * C function: rm_stats_linear_fit_f32
 */

fun linearFit(x: FloatArray, y: FloatArray): LineFitF32 =
    JStats.linearFit(x, y)

/** Weighted straight-line fit of y on x; the weights are not negative.
 * @param x caller array; mutable native buffers are copied back on success
 * @param y caller array; mutable native buffers are copied back on success
 * @param weights caller array; mutable native buffers are copied back on success
 * @return Weighted straight-line fit of y on x; the weights are not negative.
 * C function: rm_stats_linear_fit_weighted
 */

fun linearFitWeighted(x: DoubleArray, y: DoubleArray, weights: DoubleArray): LineFit =
    JStats.linearFitWeighted(x, y, weights)

/** Weighted straight-line fit of y on x; the weights are not negative.
 * @param x caller array; mutable native buffers are copied back on success
 * @param y caller array; mutable native buffers are copied back on success
 * @param weights caller array; mutable native buffers are copied back on success
 * @return Weighted straight-line fit of y on x; the weights are not negative.
 * C function: rm_stats_linear_fit_weighted_f32
 */

fun linearFitWeighted(x: FloatArray, y: FloatArray, weights: FloatArray): LineFitF32 =
    JStats.linearFitWeighted(x, y, weights)

/** Fit of a line through the origin: slope, error, r squared and slope test.
 * @param x caller array; mutable native buffers are copied back on success
 * @param y caller array; mutable native buffers are copied back on success
 * @return Fit of a line through the origin: slope, error, r squared and slope test.
 * C function: rm_stats_linear_fit_origin
 */

fun linearFitOrigin(x: DoubleArray, y: DoubleArray): OriginFit =
    JStats.linearFitOrigin(x, y)

/** Fit of a line through the origin: slope, error, r squared and slope test.
 * @param x caller array; mutable native buffers are copied back on success
 * @param y caller array; mutable native buffers are copied back on success
 * @return Fit of a line through the origin: slope, error, r squared and slope test.
 * C function: rm_stats_linear_fit_origin_f32
 */

fun linearFitOrigin(x: FloatArray, y: FloatArray): OriginFitF32 =
    JStats.linearFitOrigin(x, y)

/** Fitted value at one x with confidence and prediction limits, in the unit of y.
 * @param x caller array; mutable native buffers are copied back on success
 * @param y caller array; mutable native buffers are copied back on success
 * @param at option code or value, as described in the user page
 * @param level option code or value, as described in the user page
 * @return Fitted value at one x with confidence and prediction limits, in the unit of y.
 * C function: rm_stats_linear_band
 */

fun linearBand(x: DoubleArray, y: DoubleArray, at: Double, level: Double): Band =
    JStats.linearBand(x, y, at, level)

/** Fitted value at one x with confidence and prediction limits, in the unit of y.
 * @param x caller array; mutable native buffers are copied back on success
 * @param y caller array; mutable native buffers are copied back on success
 * @param at option code or value, as described in the user page
 * @param level option code or value, as described in the user page
 * @return Fitted value at one x with confidence and prediction limits, in the unit of y.
 * C function: rm_stats_linear_band_f32
 */

fun linearBand(x: FloatArray, y: FloatArray, at: Float, level: Float): BandF32 =
    JStats.linearBand(x, y, at, level)

/** Polynomial fit in powers of x minus the center; the caller gives the work, coefficient and error buffers.
 * @param x caller array; mutable native buffers are copied back on success
 * @param y caller array; mutable native buffers are copied back on success
 * @param degree option code or value, as described in the user page
 * @param center option code or value, as described in the user page
 * @param work caller array; mutable native buffers are copied back on success
 * @param coef caller array; mutable native buffers are copied back on success
 * @param se caller array; mutable native buffers are copied back on success
 * @return Polynomial fit in powers of x minus the center; the caller gives the work, coefficient and error buffers.
 * C function: rm_stats_poly_fit
 */

fun polyFit(x: DoubleArray, y: DoubleArray, degree: Long, center: Double, work: DoubleArray, coef: DoubleArray, se: DoubleArray): FitSummary =
    JStats.polyFit(x, y, degree, center, work, coef, se)

/** Polynomial fit in powers of x minus the center; the caller gives the work, coefficient and error buffers.
 * @param x caller array; mutable native buffers are copied back on success
 * @param y caller array; mutable native buffers are copied back on success
 * @param degree option code or value, as described in the user page
 * @param center option code or value, as described in the user page
 * @param work caller array; mutable native buffers are copied back on success
 * @param coef caller array; mutable native buffers are copied back on success
 * @param se caller array; mutable native buffers are copied back on success
 * @return Polynomial fit in powers of x minus the center; the caller gives the work, coefficient and error buffers.
 * C function: rm_stats_poly_fit_f32
 */

fun polyFit(x: FloatArray, y: FloatArray, degree: Long, center: Float, work: FloatArray, coef: FloatArray, se: FloatArray): FitSummaryF32 =
    JStats.polyFit(x, y, degree, center, work, coef, se)

/** Multiple linear fit of a row-major design matrix; the caller gives the work, coefficient and error buffers.
 * @param design caller array; mutable native buffers are copied back on success
 * @param columns option code or value, as described in the user page
 * @param y caller array; mutable native buffers are copied back on success
 * @param work caller array; mutable native buffers are copied back on success
 * @param coef caller array; mutable native buffers are copied back on success
 * @param se caller array; mutable native buffers are copied back on success
 * @return Multiple linear fit of a row-major design matrix; the caller gives the work, coefficient and error buffers.
 * C function: rm_stats_multi_fit
 */

fun multiFit(design: DoubleArray, columns: Long, y: DoubleArray, work: DoubleArray, coef: DoubleArray, se: DoubleArray): FitSummary =
    JStats.multiFit(design, columns, y, work, coef, se)

/** Multiple linear fit of a row-major design matrix; the caller gives the work, coefficient and error buffers.
 * @param design caller array; mutable native buffers are copied back on success
 * @param columns option code or value, as described in the user page
 * @param y caller array; mutable native buffers are copied back on success
 * @param work caller array; mutable native buffers are copied back on success
 * @param coef caller array; mutable native buffers are copied back on success
 * @param se caller array; mutable native buffers are copied back on success
 * @return Multiple linear fit of a row-major design matrix; the caller gives the work, coefficient and error buffers.
 * C function: rm_stats_multi_fit_f32
 */

fun multiFit(design: FloatArray, columns: Long, y: FloatArray, work: FloatArray, coef: FloatArray, se: FloatArray): FitSummaryF32 =
    JStats.multiFit(design, columns, y, work, coef, se)

/** Theil-Sen line with a slope range at a confidence level; the work buffer is overwritten.
 * @param x caller array; mutable native buffers are copied back on success
 * @param y caller array; mutable native buffers are copied back on success
 * @param level option code or value, as described in the user page
 * @param work caller array; mutable native buffers are copied back on success
 * @return Theil-Sen line with a slope range at a confidence level; the work buffer is overwritten.
 * C function: rm_stats_theil_sen
 */

fun theilSen(x: DoubleArray, y: DoubleArray, level: Double, work: DoubleArray): TheilSen =
    JStats.theilSen(x, y, level, work)

/** Theil-Sen line with a slope range at a confidence level; the work buffer is overwritten.
 * @param x caller array; mutable native buffers are copied back on success
 * @param y caller array; mutable native buffers are copied back on success
 * @param level option code or value, as described in the user page
 * @param work caller array; mutable native buffers are copied back on success
 * @return Theil-Sen line with a slope range at a confidence level; the work buffer is overwritten.
 * C function: rm_stats_theil_sen_f32
 */

fun theilSen(x: FloatArray, y: FloatArray, level: Float, work: FloatArray): TheilSenF32 =
    JStats.theilSen(x, y, level, work)

/** Histogram counts for the bin edges; inside is the number of values inside the edges.
 * @param data caller array; mutable native buffers are copied back on success
 * @param edges caller array; mutable native buffers are copied back on success
 * @param counts caller array; mutable native buffers are copied back on success
 * @param inside caller array; mutable native buffers are copied back on success
 * C function: rm_stats_histogram_counts
 */

fun histogramCounts(data: DoubleArray, edges: DoubleArray, counts: LongArray, inside: LongArray): Unit =
    JStats.histogramCounts(data, edges, counts, inside)

/** Histogram counts for the bin edges; inside is the number of values inside the edges.
 * @param data caller array; mutable native buffers are copied back on success
 * @param edges caller array; mutable native buffers are copied back on success
 * @param counts caller array; mutable native buffers are copied back on success
 * @param inside caller array; mutable native buffers are copied back on success
 * C function: rm_stats_histogram_counts_f32
 */

fun histogramCounts(data: FloatArray, edges: FloatArray, counts: LongArray, inside: LongArray): Unit =
    JStats.histogramCounts(data, edges, counts, inside)

/** Histogram density for the bin edges, in 1 per unit of the data.
 * @param data caller array; mutable native buffers are copied back on success
 * @param edges caller array; mutable native buffers are copied back on success
 * @param counts caller array; mutable native buffers are copied back on success
 * @param density caller array; mutable native buffers are copied back on success
 * C function: rm_stats_histogram_density
 */

fun histogramDensity(data: DoubleArray, edges: DoubleArray, counts: LongArray, density: DoubleArray): Unit =
    JStats.histogramDensity(data, edges, counts, density)

/** Histogram density for the bin edges, in 1 per unit of the data.
 * @param data caller array; mutable native buffers are copied back on success
 * @param edges caller array; mutable native buffers are copied back on success
 * @param counts caller array; mutable native buffers are copied back on success
 * @param density caller array; mutable native buffers are copied back on success
 * C function: rm_stats_histogram_density_f32
 */

fun histogramDensity(data: FloatArray, edges: FloatArray, counts: LongArray, density: FloatArray): Unit =
    JStats.histogramDensity(data, edges, counts, density)

/** Histogram counts for equal bins from lo to hi; inside is the number of values inside.
 * @param data caller array; mutable native buffers are copied back on success
 * @param lo option code or value, as described in the user page
 * @param hi option code or value, as described in the user page
 * @param bins option code or value, as described in the user page
 * @param counts caller array; mutable native buffers are copied back on success
 * @param inside caller array; mutable native buffers are copied back on success
 * C function: rm_stats_histogram_equal_counts
 */

fun histogramEqualCounts(data: DoubleArray, lo: Double, hi: Double, bins: Long, counts: LongArray, inside: LongArray): Unit =
    JStats.histogramEqualCounts(data, lo, hi, bins, counts, inside)

/** Histogram counts for equal bins from lo to hi; inside is the number of values inside.
 * @param data caller array; mutable native buffers are copied back on success
 * @param lo option code or value, as described in the user page
 * @param hi option code or value, as described in the user page
 * @param bins option code or value, as described in the user page
 * @param counts caller array; mutable native buffers are copied back on success
 * @param inside caller array; mutable native buffers are copied back on success
 * C function: rm_stats_histogram_equal_counts_f32
 */

fun histogramEqualCounts(data: FloatArray, lo: Float, hi: Float, bins: Long, counts: LongArray, inside: LongArray): Unit =
    JStats.histogramEqualCounts(data, lo, hi, bins, counts, inside)

/** Histogram density for equal bins from lo to hi, in 1 per unit of the data.
 * @param data caller array; mutable native buffers are copied back on success
 * @param lo option code or value, as described in the user page
 * @param hi option code or value, as described in the user page
 * @param bins option code or value, as described in the user page
 * @param counts caller array; mutable native buffers are copied back on success
 * @param density caller array; mutable native buffers are copied back on success
 * C function: rm_stats_histogram_equal_density
 */

fun histogramEqualDensity(data: DoubleArray, lo: Double, hi: Double, bins: Long, counts: LongArray, density: DoubleArray): Unit =
    JStats.histogramEqualDensity(data, lo, hi, bins, counts, density)

/** Histogram density for equal bins from lo to hi, in 1 per unit of the data.
 * @param data caller array; mutable native buffers are copied back on success
 * @param lo option code or value, as described in the user page
 * @param hi option code or value, as described in the user page
 * @param bins option code or value, as described in the user page
 * @param counts caller array; mutable native buffers are copied back on success
 * @param density caller array; mutable native buffers are copied back on success
 * C function: rm_stats_histogram_equal_density_f32
 */

fun histogramEqualDensity(data: FloatArray, lo: Float, hi: Float, bins: Long, counts: LongArray, density: FloatArray): Unit =
    JStats.histogramEqualDensity(data, lo, hi, bins, counts, density)

/** Weighted histogram sums; the result is the total weight inside the edges.
 * @param data caller array; mutable native buffers are copied back on success
 * @param weights caller array; mutable native buffers are copied back on success
 * @param edges caller array; mutable native buffers are copied back on success
 * @param sums caller array; mutable native buffers are copied back on success
 * @return Weighted histogram sums; the result is the total weight inside the edges.
 * C function: rm_stats_histogram_weighted
 */

fun histogramWeighted(data: DoubleArray, weights: DoubleArray, edges: DoubleArray, sums: DoubleArray): Double =
    JStats.histogramWeighted(data, weights, edges, sums)

/** Weighted histogram sums; the result is the total weight inside the edges.
 * @param data caller array; mutable native buffers are copied back on success
 * @param weights caller array; mutable native buffers are copied back on success
 * @param edges caller array; mutable native buffers are copied back on success
 * @param sums caller array; mutable native buffers are copied back on success
 * @return Weighted histogram sums; the result is the total weight inside the edges.
 * C function: rm_stats_histogram_weighted_f32
 */

fun histogramWeighted(data: FloatArray, weights: FloatArray, edges: FloatArray, sums: FloatArray): Float =
    JStats.histogramWeighted(data, weights, edges, sums)

/** Weighted histogram density for the bin edges, in 1 per unit of the data.
 * @param data caller array; mutable native buffers are copied back on success
 * @param weights caller array; mutable native buffers are copied back on success
 * @param edges caller array; mutable native buffers are copied back on success
 * @param density caller array; mutable native buffers are copied back on success
 * C function: rm_stats_histogram_weighted_density
 */

fun histogramWeightedDensity(data: DoubleArray, weights: DoubleArray, edges: DoubleArray, density: DoubleArray): Unit =
    JStats.histogramWeightedDensity(data, weights, edges, density)

/** Weighted histogram density for the bin edges, in 1 per unit of the data.
 * @param data caller array; mutable native buffers are copied back on success
 * @param weights caller array; mutable native buffers are copied back on success
 * @param edges caller array; mutable native buffers are copied back on success
 * @param density caller array; mutable native buffers are copied back on success
 * C function: rm_stats_histogram_weighted_density_f32
 */

fun histogramWeightedDensity(data: FloatArray, weights: FloatArray, edges: FloatArray, density: FloatArray): Unit =
    JStats.histogramWeightedDensity(data, weights, edges, density)

/** Sturges bin width, in the unit of the data.
 * @param data caller array; mutable native buffers are copied back on success
 * @return Sturges bin width, in the unit of the data.
 * C function: rm_stats_bin_width_sturges
 */

fun binWidthSturges(data: DoubleArray): Double =
    JStats.binWidthSturges(data)

/** Sturges bin width, in the unit of the data.
 * @param data caller array; mutable native buffers are copied back on success
 * @return Sturges bin width, in the unit of the data.
 * C function: rm_stats_bin_width_sturges_f32
 */

fun binWidthSturges(data: FloatArray): Float =
    JStats.binWidthSturges(data)

/** Scott bin width, in the unit of the data.
 * @param data caller array; mutable native buffers are copied back on success
 * @return Scott bin width, in the unit of the data.
 * C function: rm_stats_bin_width_scott
 */

fun binWidthScott(data: DoubleArray): Double =
    JStats.binWidthScott(data)

/** Scott bin width, in the unit of the data.
 * @param data caller array; mutable native buffers are copied back on success
 * @return Scott bin width, in the unit of the data.
 * C function: rm_stats_bin_width_scott_f32
 */

fun binWidthScott(data: FloatArray): Float =
    JStats.binWidthScott(data)

/** Freedman-Diaconis bin width, in the unit of the data; sorts the data in place.
 * @param data caller array; mutable native buffers are copied back on success
 * @return Freedman-Diaconis bin width, in the unit of the data; sorts the data in place.
 * C function: rm_stats_bin_width_freedman_diaconis
 */

fun binWidthFreedmanDiaconis(data: DoubleArray): Double =
    JStats.binWidthFreedmanDiaconis(data)

/** Freedman-Diaconis bin width, in the unit of the data; sorts the data in place.
 * @param data caller array; mutable native buffers are copied back on success
 * @return Freedman-Diaconis bin width, in the unit of the data; sorts the data in place.
 * C function: rm_stats_bin_width_freedman_diaconis_f32
 */

fun binWidthFreedmanDiaconis(data: FloatArray): Float =
    JStats.binWidthFreedmanDiaconis(data)

/** Scott kernel bandwidth, in the unit of the data.
 * @param data caller array; mutable native buffers are copied back on success
 * @return Scott kernel bandwidth, in the unit of the data.
 * C function: rm_stats_bandwidth_scott
 */

fun bandwidthScott(data: DoubleArray): Double =
    JStats.bandwidthScott(data)

/** Scott kernel bandwidth, in the unit of the data.
 * @param data caller array; mutable native buffers are copied back on success
 * @return Scott kernel bandwidth, in the unit of the data.
 * C function: rm_stats_bandwidth_scott_f32
 */

fun bandwidthScott(data: FloatArray): Float =
    JStats.bandwidthScott(data)

/** Silverman kernel bandwidth, in the unit of the data.
 * @param data caller array; mutable native buffers are copied back on success
 * @return Silverman kernel bandwidth, in the unit of the data.
 * C function: rm_stats_bandwidth_silverman
 */

fun bandwidthSilverman(data: DoubleArray): Double =
    JStats.bandwidthSilverman(data)

/** Silverman kernel bandwidth, in the unit of the data.
 * @param data caller array; mutable native buffers are copied back on success
 * @return Silverman kernel bandwidth, in the unit of the data.
 * C function: rm_stats_bandwidth_silverman_f32
 */

fun bandwidthSilverman(data: FloatArray): Float =
    JStats.bandwidthSilverman(data)

/** Gaussian kernel density at one point, in 1 per unit of the data.
 * @param data caller array; mutable native buffers are copied back on success
 * @param bandwidth option code or value, as described in the user page
 * @param at option code or value, as described in the user page
 * @return Gaussian kernel density at one point, in 1 per unit of the data.
 * C function: rm_stats_kde_gaussian
 */

fun kdeGaussian(data: DoubleArray, bandwidth: Double, at: Double): Double =
    JStats.kdeGaussian(data, bandwidth, at)

/** Gaussian kernel density at one point, in 1 per unit of the data.
 * @param data caller array; mutable native buffers are copied back on success
 * @param bandwidth option code or value, as described in the user page
 * @param at option code or value, as described in the user page
 * @return Gaussian kernel density at one point, in 1 per unit of the data.
 * C function: rm_stats_kde_gaussian_f32
 */

fun kdeGaussian(data: FloatArray, bandwidth: Float, at: Float): Float =
    JStats.kdeGaussian(data, bandwidth, at)

/** Gaussian kernel cumulative distribution at one point, unitless.
 * @param data caller array; mutable native buffers are copied back on success
 * @param bandwidth option code or value, as described in the user page
 * @param at option code or value, as described in the user page
 * @return Gaussian kernel cumulative distribution at one point, unitless.
 * C function: rm_stats_kde_gaussian_cdf
 */

fun kdeGaussianCdf(data: DoubleArray, bandwidth: Double, at: Double): Double =
    JStats.kdeGaussianCdf(data, bandwidth, at)

/** Gaussian kernel cumulative distribution at one point, unitless.
 * @param data caller array; mutable native buffers are copied back on success
 * @param bandwidth option code or value, as described in the user page
 * @param at option code or value, as described in the user page
 * @return Gaussian kernel cumulative distribution at one point, unitless.
 * C function: rm_stats_kde_gaussian_cdf_f32
 */

fun kdeGaussianCdf(data: FloatArray, bandwidth: Float, at: Float): Float =
    JStats.kdeGaussianCdf(data, bandwidth, at)

/** Biased autocovariance for lags 0 to `max_lag`, in the squared unit of the data.
 * @param data caller array; mutable native buffers are copied back on success
 * @param maxLag option code or value, as described in the user page
 * @param out caller array; mutable native buffers are copied back on success
 * C function: rm_stats_autocovariance_biased
 */

fun autocovarianceBiased(data: DoubleArray, maxLag: Long, out: DoubleArray): Unit =
    JStats.autocovarianceBiased(data, maxLag, out)

/** Biased autocovariance for lags 0 to `max_lag`, in the squared unit of the data.
 * @param data caller array; mutable native buffers are copied back on success
 * @param maxLag option code or value, as described in the user page
 * @param out caller array; mutable native buffers are copied back on success
 * C function: rm_stats_autocovariance_biased_f32
 */

fun autocovarianceBiased(data: FloatArray, maxLag: Long, out: FloatArray): Unit =
    JStats.autocovarianceBiased(data, maxLag, out)

/** Unbiased autocovariance for lags 0 to `max_lag`, in the squared unit of the data.
 * @param data caller array; mutable native buffers are copied back on success
 * @param maxLag option code or value, as described in the user page
 * @param out caller array; mutable native buffers are copied back on success
 * C function: rm_stats_autocovariance_unbiased
 */

fun autocovarianceUnbiased(data: DoubleArray, maxLag: Long, out: DoubleArray): Unit =
    JStats.autocovarianceUnbiased(data, maxLag, out)

/** Unbiased autocovariance for lags 0 to `max_lag`, in the squared unit of the data.
 * @param data caller array; mutable native buffers are copied back on success
 * @param maxLag option code or value, as described in the user page
 * @param out caller array; mutable native buffers are copied back on success
 * C function: rm_stats_autocovariance_unbiased_f32
 */

fun autocovarianceUnbiased(data: FloatArray, maxLag: Long, out: FloatArray): Unit =
    JStats.autocovarianceUnbiased(data, maxLag, out)

/** Biased autocorrelation for lags 0 to `max_lag`, unitless.
 * @param data caller array; mutable native buffers are copied back on success
 * @param maxLag option code or value, as described in the user page
 * @param out caller array; mutable native buffers are copied back on success
 * C function: rm_stats_autocorrelation_biased
 */

fun autocorrelationBiased(data: DoubleArray, maxLag: Long, out: DoubleArray): Unit =
    JStats.autocorrelationBiased(data, maxLag, out)

/** Biased autocorrelation for lags 0 to `max_lag`, unitless.
 * @param data caller array; mutable native buffers are copied back on success
 * @param maxLag option code or value, as described in the user page
 * @param out caller array; mutable native buffers are copied back on success
 * C function: rm_stats_autocorrelation_biased_f32
 */

fun autocorrelationBiased(data: FloatArray, maxLag: Long, out: FloatArray): Unit =
    JStats.autocorrelationBiased(data, maxLag, out)

/** Unbiased autocorrelation for lags 0 to `max_lag`, unitless.
 * @param data caller array; mutable native buffers are copied back on success
 * @param maxLag option code or value, as described in the user page
 * @param out caller array; mutable native buffers are copied back on success
 * C function: rm_stats_autocorrelation_unbiased
 */

fun autocorrelationUnbiased(data: DoubleArray, maxLag: Long, out: DoubleArray): Unit =
    JStats.autocorrelationUnbiased(data, maxLag, out)

/** Unbiased autocorrelation for lags 0 to `max_lag`, unitless.
 * @param data caller array; mutable native buffers are copied back on success
 * @param maxLag option code or value, as described in the user page
 * @param out caller array; mutable native buffers are copied back on success
 * C function: rm_stats_autocorrelation_unbiased_f32
 */

fun autocorrelationUnbiased(data: FloatArray, maxLag: Long, out: FloatArray): Unit =
    JStats.autocorrelationUnbiased(data, maxLag, out)

/** Ljung-Box statistic for lags 1 to `max_lag`, unitless.
 * @param data caller array; mutable native buffers are copied back on success
 * @param maxLag option code or value, as described in the user page
 * @return Ljung-Box statistic for lags 1 to `max_lag`, unitless.
 * C function: rm_stats_ljung_box
 */

fun ljungBox(data: DoubleArray, maxLag: Long): Double =
    JStats.ljungBox(data, maxLag)

/** Ljung-Box statistic for lags 1 to `max_lag`, unitless.
 * @param data caller array; mutable native buffers are copied back on success
 * @param maxLag option code or value, as described in the user page
 * @return Ljung-Box statistic for lags 1 to `max_lag`, unitless.
 * C function: rm_stats_ljung_box_f32
 */

fun ljungBox(data: FloatArray, maxLag: Long): Float =
    JStats.ljungBox(data, maxLag)

/** One-sample t test of a mean against mu0; confidence is a fraction.
 * @param x caller array; mutable native buffers are copied back on success
 * @param mu0 option code or value, as described in the user page
 * @param confidence option code or value, as described in the user page
 * @return One-sample t test of a mean against mu0; confidence is a fraction.
 * C function: rm_stats_t_test_one_sample
 */

fun tTestOneSample(x: DoubleArray, mu0: Double, confidence: Double): TTestResult =
    JStats.tTestOneSample(x, mu0, confidence)

/** One-sample t test of a mean against mu0; confidence is a fraction.
 * @param x caller array; mutable native buffers are copied back on success
 * @param mu0 option code or value, as described in the user page
 * @param confidence option code or value, as described in the user page
 * @return One-sample t test of a mean against mu0; confidence is a fraction.
 * C function: rm_stats_t_test_one_sample_f32
 */

fun tTestOneSample(x: FloatArray, mu0: Float, confidence: Float): TTestResultF32 =
    JStats.tTestOneSample(x, mu0, confidence)

/** Two-sample t test; variances 0 pooled, 1 Welch; confidence is a fraction.
 * @param x caller array; mutable native buffers are copied back on success
 * @param y caller array; mutable native buffers are copied back on success
 * @param variances option code or value, as described in the user page
 * @param confidence option code or value, as described in the user page
 * @return Two-sample t test; variances 0 pooled, 1 Welch; confidence is a fraction.
 * C function: rm_stats_t_test_two_sample
 */

fun tTestTwoSample(x: DoubleArray, y: DoubleArray, variances: Int, confidence: Double): TTestResult =
    JStats.tTestTwoSample(x, y, variances, confidence)

/** Two-sample t test; variances 0 pooled, 1 Welch; confidence is a fraction.
 * @param x caller array; mutable native buffers are copied back on success
 * @param y caller array; mutable native buffers are copied back on success
 * @param variances option code or value, as described in the user page
 * @param confidence option code or value, as described in the user page
 * @return Two-sample t test; variances 0 pooled, 1 Welch; confidence is a fraction.
 * C function: rm_stats_t_test_two_sample_f32
 */

fun tTestTwoSample(x: FloatArray, y: FloatArray, variances: Int, confidence: Float): TTestResultF32 =
    JStats.tTestTwoSample(x, y, variances, confidence)

/** Paired t test of x minus y; confidence is a fraction.
 * @param x caller array; mutable native buffers are copied back on success
 * @param y caller array; mutable native buffers are copied back on success
 * @param confidence option code or value, as described in the user page
 * @return Paired t test of x minus y; confidence is a fraction.
 * C function: rm_stats_t_test_paired
 */

fun tTestPaired(x: DoubleArray, y: DoubleArray, confidence: Double): TTestResult =
    JStats.tTestPaired(x, y, confidence)

/** Paired t test of x minus y; confidence is a fraction.
 * @param x caller array; mutable native buffers are copied back on success
 * @param y caller array; mutable native buffers are copied back on success
 * @param confidence option code or value, as described in the user page
 * @return Paired t test of x minus y; confidence is a fraction.
 * C function: rm_stats_t_test_paired_f32
 */

fun tTestPaired(x: FloatArray, y: FloatArray, confidence: Float): TTestResultF32 =
    JStats.tTestPaired(x, y, confidence)

/** One-sample t test from the mean, standard deviation and count.
 * @param mean option code or value, as described in the user page
 * @param sd option code or value, as described in the user page
 * @param n option code or value, as described in the user page
 * @param mu0 option code or value, as described in the user page
 * @param confidence option code or value, as described in the user page
 * @return One-sample t test from the mean, standard deviation and count.
 * C function: rm_stats_t_test_one_sample_from_summary
 */

fun tTestOneSampleFromSummary(mean: Double, sd: Double, n: Long, mu0: Double, confidence: Double): TTestResult =
    JStats.tTestOneSampleFromSummary(mean, sd, n, mu0, confidence)

/** One-sample t test from the mean, standard deviation and count.
 * @param mean option code or value, as described in the user page
 * @param sd option code or value, as described in the user page
 * @param n option code or value, as described in the user page
 * @param mu0 option code or value, as described in the user page
 * @param confidence option code or value, as described in the user page
 * @return One-sample t test from the mean, standard deviation and count.
 * C function: rm_stats_t_test_one_sample_from_summary_f32
 */

fun tTestOneSampleFromSummary(mean: Float, sd: Float, n: Long, mu0: Float, confidence: Float): TTestResultF32 =
    JStats.tTestOneSampleFromSummary(mean, sd, n, mu0, confidence)

/** Two-sample t test from the means, standard deviations and counts.
 * @param mean1 option code or value, as described in the user page
 * @param sd1 option code or value, as described in the user page
 * @param n1 option code or value, as described in the user page
 * @param mean2 option code or value, as described in the user page
 * @param sd2 option code or value, as described in the user page
 * @param n2 option code or value, as described in the user page
 * @param variances option code or value, as described in the user page
 * @param confidence option code or value, as described in the user page
 * @return Two-sample t test from the means, standard deviations and counts.
 * C function: rm_stats_t_test_two_sample_from_summary
 */

fun tTestTwoSampleFromSummary(mean1: Double, sd1: Double, n1: Long, mean2: Double, sd2: Double, n2: Long, variances: Int, confidence: Double): TTestResult =
    JStats.tTestTwoSampleFromSummary(mean1, sd1, n1, mean2, sd2, n2, variances, confidence)

/** Two-sample t test from the means, standard deviations and counts.
 * @param mean1 option code or value, as described in the user page
 * @param sd1 option code or value, as described in the user page
 * @param n1 option code or value, as described in the user page
 * @param mean2 option code or value, as described in the user page
 * @param sd2 option code or value, as described in the user page
 * @param n2 option code or value, as described in the user page
 * @param variances option code or value, as described in the user page
 * @param confidence option code or value, as described in the user page
 * @return Two-sample t test from the means, standard deviations and counts.
 * C function: rm_stats_t_test_two_sample_from_summary_f32
 */

fun tTestTwoSampleFromSummary(mean1: Float, sd1: Float, n1: Long, mean2: Float, sd2: Float, n2: Long, variances: Int, confidence: Float): TTestResultF32 =
    JStats.tTestTwoSampleFromSummary(mean1, sd1, n1, mean2, sd2, n2, variances, confidence)

/** Cohen d effect size of two samples, unitless.
 * @param x caller array; mutable native buffers are copied back on success
 * @param y caller array; mutable native buffers are copied back on success
 * @return Cohen d effect size of two samples, unitless.
 * C function: rm_stats_cohen_d
 */

fun cohenD(x: DoubleArray, y: DoubleArray): Double =
    JStats.cohenD(x, y)

/** Cohen d effect size of two samples, unitless.
 * @param x caller array; mutable native buffers are copied back on success
 * @param y caller array; mutable native buffers are copied back on success
 * @return Cohen d effect size of two samples, unitless.
 * C function: rm_stats_cohen_d_f32
 */

fun cohenD(x: FloatArray, y: FloatArray): Float =
    JStats.cohenD(x, y)

/** Hedges g effect size of two samples, unitless.
 * @param x caller array; mutable native buffers are copied back on success
 * @param y caller array; mutable native buffers are copied back on success
 * @return Hedges g effect size of two samples, unitless.
 * C function: rm_stats_hedges_g
 */

fun hedgesG(x: DoubleArray, y: DoubleArray): Double =
    JStats.hedgesG(x, y)

/** Hedges g effect size of two samples, unitless.
 * @param x caller array; mutable native buffers are copied back on success
 * @param y caller array; mutable native buffers are copied back on success
 * @return Hedges g effect size of two samples, unitless.
 * C function: rm_stats_hedges_g_f32
 */

fun hedgesG(x: FloatArray, y: FloatArray): Float =
    JStats.hedgesG(x, y)

/** One-way analysis of variance; values are the groups end to end, sizes their lengths.
 * @param values caller array; mutable native buffers are copied back on success
 * @param sizes caller array; mutable native buffers are copied back on success
 * @param groupCount option code or value, as described in the user page
 * @return One-way analysis of variance; values are the groups end to end, sizes their lengths.
 * C function: rm_stats_anova_one_way
 */

fun anovaOneWay(values: DoubleArray, sizes: LongArray, groupCount: Long): AnovaResult =
    JStats.anovaOneWay(values, sizes, groupCount)

/** One-way analysis of variance; values are the groups end to end, sizes their lengths.
 * @param values caller array; mutable native buffers are copied back on success
 * @param sizes caller array; mutable native buffers are copied back on success
 * @param groupCount option code or value, as described in the user page
 * @return One-way analysis of variance; values are the groups end to end, sizes their lengths.
 * C function: rm_stats_anova_one_way_f32
 */

fun anovaOneWay(values: FloatArray, sizes: LongArray, groupCount: Long): AnovaResultF32 =
    JStats.anovaOneWay(values, sizes, groupCount)

/** One-way analysis of variance from counts, means and standard deviations.
 * @param n caller array; mutable native buffers are copied back on success
 * @param mean caller array; mutable native buffers are copied back on success
 * @param sd caller array; mutable native buffers are copied back on success
 * @param groupCount option code or value, as described in the user page
 * @return One-way analysis of variance from counts, means and standard deviations.
 * C function: rm_stats_anova_one_way_from_summary
 */

fun anovaOneWayFromSummary(n: LongArray, mean: DoubleArray, sd: DoubleArray, groupCount: Long): AnovaResult =
    JStats.anovaOneWayFromSummary(n, mean, sd, groupCount)

/** One-way analysis of variance from counts, means and standard deviations.
 * @param n caller array; mutable native buffers are copied back on success
 * @param mean caller array; mutable native buffers are copied back on success
 * @param sd caller array; mutable native buffers are copied back on success
 * @param groupCount option code or value, as described in the user page
 * @return One-way analysis of variance from counts, means and standard deviations.
 * C function: rm_stats_anova_one_way_from_summary_f32
 */

fun anovaOneWayFromSummary(n: LongArray, mean: FloatArray, sd: FloatArray, groupCount: Long): AnovaResultF32 =
    JStats.anovaOneWayFromSummary(n, mean, sd, groupCount)

/** Kruskal-Wallis test; scratch holds 2 N values and order holds N indexes.
 * @param values caller array; mutable native buffers are copied back on success
 * @param sizes caller array; mutable native buffers are copied back on success
 * @param groupCount option code or value, as described in the user page
 * @param scratch caller array; mutable native buffers are copied back on success
 * @param order caller array; mutable native buffers are copied back on success
 * @return Kruskal-Wallis test; scratch holds 2 N values and order holds N indexes.
 * C function: rm_stats_kruskal_wallis
 */

fun kruskalWallis(values: DoubleArray, sizes: LongArray, groupCount: Long, scratch: DoubleArray, order: LongArray): KruskalWallisResult =
    JStats.kruskalWallis(values, sizes, groupCount, scratch, order)

/** Kruskal-Wallis test; scratch holds 2 N values and order holds N indexes.
 * @param values caller array; mutable native buffers are copied back on success
 * @param sizes caller array; mutable native buffers are copied back on success
 * @param groupCount option code or value, as described in the user page
 * @param scratch caller array; mutable native buffers are copied back on success
 * @param order caller array; mutable native buffers are copied back on success
 * @return Kruskal-Wallis test; scratch holds 2 N values and order holds N indexes.
 * C function: rm_stats_kruskal_wallis_f32
 */

fun kruskalWallis(values: FloatArray, sizes: LongArray, groupCount: Long, scratch: FloatArray, order: LongArray): KruskalWallisResultF32 =
    JStats.kruskalWallis(values, sizes, groupCount, scratch, order)

/** F test of two variances.
 * @param x caller array; mutable native buffers are copied back on success
 * @param y caller array; mutable native buffers are copied back on success
 * @return F test of two variances.
 * C function: rm_stats_f_test_variances
 */

fun fTestVariances(x: DoubleArray, y: DoubleArray): FTestResult =
    JStats.fTestVariances(x, y)

/** F test of two variances.
 * @param x caller array; mutable native buffers are copied back on success
 * @param y caller array; mutable native buffers are copied back on success
 * @return F test of two variances.
 * C function: rm_stats_f_test_variances_f32
 */

fun fTestVariances(x: FloatArray, y: FloatArray): FTestResultF32 =
    JStats.fTestVariances(x, y)

/** Levene test; centre 0 mean, 1 median, 2 trimmed by trim; work holds N values.
 * @param values caller array; mutable native buffers are copied back on success
 * @param sizes caller array; mutable native buffers are copied back on success
 * @param groupCount option code or value, as described in the user page
 * @param centre option code or value, as described in the user page
 * @param trim option code or value, as described in the user page
 * @param work caller array; mutable native buffers are copied back on success
 * @return Levene test; centre 0 mean, 1 median, 2 trimmed by trim; work holds N values.
 * C function: rm_stats_levene
 */

fun levene(values: DoubleArray, sizes: LongArray, groupCount: Long, centre: Int, trim: Double, work: DoubleArray): LeveneResult =
    JStats.levene(values, sizes, groupCount, centre, trim, work)

/** Levene test; centre 0 mean, 1 median, 2 trimmed by trim; work holds N values.
 * @param values caller array; mutable native buffers are copied back on success
 * @param sizes caller array; mutable native buffers are copied back on success
 * @param groupCount option code or value, as described in the user page
 * @param centre option code or value, as described in the user page
 * @param trim option code or value, as described in the user page
 * @param work caller array; mutable native buffers are copied back on success
 * @return Levene test; centre 0 mean, 1 median, 2 trimmed by trim; work holds N values.
 * C function: rm_stats_levene_f32
 */

fun levene(values: FloatArray, sizes: LongArray, groupCount: Long, centre: Int, trim: Float, work: FloatArray): LeveneResultF32 =
    JStats.levene(values, sizes, groupCount, centre, trim, work)

/** Brown-Forsythe test (Levene about the median); work holds N values.
 * @param values caller array; mutable native buffers are copied back on success
 * @param sizes caller array; mutable native buffers are copied back on success
 * @param groupCount option code or value, as described in the user page
 * @param work caller array; mutable native buffers are copied back on success
 * @return Brown-Forsythe test (Levene about the median); work holds N values.
 * C function: rm_stats_brown_forsythe
 */

fun brownForsythe(values: DoubleArray, sizes: LongArray, groupCount: Long, work: DoubleArray): LeveneResult =
    JStats.brownForsythe(values, sizes, groupCount, work)

/** Brown-Forsythe test (Levene about the median); work holds N values.
 * @param values caller array; mutable native buffers are copied back on success
 * @param sizes caller array; mutable native buffers are copied back on success
 * @param groupCount option code or value, as described in the user page
 * @param work caller array; mutable native buffers are copied back on success
 * @return Brown-Forsythe test (Levene about the median); work holds N values.
 * C function: rm_stats_brown_forsythe_f32
 */

fun brownForsythe(values: FloatArray, sizes: LongArray, groupCount: Long, work: FloatArray): LeveneResultF32 =
    JStats.brownForsythe(values, sizes, groupCount, work)

/** Bartlett test of equal variances.
 * @param values caller array; mutable native buffers are copied back on success
 * @param sizes caller array; mutable native buffers are copied back on success
 * @param groupCount option code or value, as described in the user page
 * @return Bartlett test of equal variances.
 * C function: rm_stats_bartlett
 */

fun bartlett(values: DoubleArray, sizes: LongArray, groupCount: Long): BartlettResult =
    JStats.bartlett(values, sizes, groupCount)

/** Bartlett test of equal variances.
 * @param values caller array; mutable native buffers are copied back on success
 * @param sizes caller array; mutable native buffers are copied back on success
 * @param groupCount option code or value, as described in the user page
 * @return Bartlett test of equal variances.
 * C function: rm_stats_bartlett_f32
 */

fun bartlett(values: FloatArray, sizes: LongArray, groupCount: Long): BartlettResultF32 =
    JStats.bartlett(values, sizes, groupCount)

/** Bartlett test from counts and variances.
 * @param n caller array; mutable native buffers are copied back on success
 * @param variance caller array; mutable native buffers are copied back on success
 * @param groupCount option code or value, as described in the user page
 * @return Bartlett test from counts and variances.
 * C function: rm_stats_bartlett_from_summary
 */

fun bartlettFromSummary(n: LongArray, variance: DoubleArray, groupCount: Long): BartlettResult =
    JStats.bartlettFromSummary(n, variance, groupCount)

/** Bartlett test from counts and variances.
 * @param n caller array; mutable native buffers are copied back on success
 * @param variance caller array; mutable native buffers are copied back on success
 * @param groupCount option code or value, as described in the user page
 * @return Bartlett test from counts and variances.
 * C function: rm_stats_bartlett_from_summary_f32
 */

fun bartlettFromSummary(n: LongArray, variance: FloatArray, groupCount: Long): BartlettResultF32 =
    JStats.bartlettFromSummary(n, variance, groupCount)

/** Kolmogorov limit-law tail probability, unitless.
 * @param x option code or value, as described in the user page
 * @return Kolmogorov limit-law tail probability, unitless.
 * C function: rm_stats_kolmogorov_sf
 */

fun kolmogorovSf(x: Double): Double =
    JStats.kolmogorovSf(x)

/** Kolmogorov limit-law tail probability, unitless.
 * @param x option code or value, as described in the user page
 * @return Kolmogorov limit-law tail probability, unitless.
 * C function: rm_stats_kolmogorov_sf_f32
 */

fun kolmogorovSf(x: Float): Float =
    JStats.kolmogorovSf(x)

/** Kuiper limit-law tail probability, unitless.
 * @param x option code or value, as described in the user page
 * @return Kuiper limit-law tail probability, unitless.
 * C function: rm_stats_kuiper_sf
 */

fun kuiperSf(x: Double): Double =
    JStats.kuiperSf(x)

/** Kuiper limit-law tail probability, unitless.
 * @param x option code or value, as described in the user page
 * @return Kuiper limit-law tail probability, unitless.
 * C function: rm_stats_kuiper_sf_f32
 */

fun kuiperSf(x: Float): Float =
    JStats.kuiperSf(x)

/** Exact Kolmogorov tail probability of n values at distance d, unitless.
 * @param n option code or value, as described in the user page
 * @param d option code or value, as described in the user page
 * @param scratch caller array; mutable native buffers are copied back on success
 * @return Exact Kolmogorov tail probability of n values at distance d, unitless.
 * C function: rm_stats_kolmogorov_exact_sf
 */

fun kolmogorovExactSf(n: Long, d: Double, scratch: DoubleArray): Double =
    JStats.kolmogorovExactSf(n, d, scratch)

/** Exact Kolmogorov tail probability of n values at distance d, unitless.
 * @param n option code or value, as described in the user page
 * @param d option code or value, as described in the user page
 * @param scratch caller array; mutable native buffers are copied back on success
 * @return Exact Kolmogorov tail probability of n values at distance d, unitless.
 * C function: rm_stats_kolmogorov_exact_sf_f32
 */

fun kolmogorovExactSf(n: Long, d: Float, scratch: FloatArray): Float =
    JStats.kolmogorovExactSf(n, d, scratch)

/** Anderson-Darling limit-law tail probability, unitless.
 * @param x option code or value, as described in the user page
 * @param copies option code or value, as described in the user page
 * @return Anderson-Darling limit-law tail probability, unitless.
 * C function: rm_stats_anderson_darling_sf
 */

fun andersonDarlingSf(x: Double, copies: Long): Double =
    JStats.andersonDarlingSf(x, copies)

/** Anderson-Darling limit-law tail probability, unitless.
 * @param x option code or value, as described in the user page
 * @param copies option code or value, as described in the user page
 * @return Anderson-Darling limit-law tail probability, unitless.
 * C function: rm_stats_anderson_darling_sf_f32
 */

fun andersonDarlingSf(x: Float, copies: Long): Float =
    JStats.andersonDarlingSf(x, copies)

/** Anderson-Darling limit-law tail probability on a chosen contour position, unitless.
 * @param x option code or value, as described in the user page
 * @param copies option code or value, as described in the user page
 * @param contour option code or value, as described in the user page
 * @return Anderson-Darling limit-law tail probability on a chosen contour position, unitless.
 * C function: rm_stats_anderson_darling_sf_at
 */

fun andersonDarlingSfAt(x: Double, copies: Long, contour: Double): Double =
    JStats.andersonDarlingSfAt(x, copies, contour)

/** Anderson-Darling limit-law tail probability on a chosen contour position, unitless.
 * @param x option code or value, as described in the user page
 * @param copies option code or value, as described in the user page
 * @param contour option code or value, as described in the user page
 * @return Anderson-Darling limit-law tail probability on a chosen contour position, unitless.
 * C function: rm_stats_anderson_darling_sf_at_f32
 */

fun andersonDarlingSfAt(x: Float, copies: Long, contour: Float): Float =
    JStats.andersonDarlingSfAt(x, copies, contour)

/** Kuiper one-sample test of CDF values (the input is reordered): statistic and p-value.
 * @param cdfValues caller array; mutable native buffers are copied back on success
 * @return Kuiper one-sample test of CDF values (the input is reordered): statistic and p-value.
 * C function: rm_stats_kuiper_one_sample
 */

fun kuiperOneSample(cdfValues: DoubleArray): TestResult =
    JStats.kuiperOneSample(cdfValues)

/** Kuiper one-sample test of CDF values (the input is reordered): statistic and p-value.
 * @param cdfValues caller array; mutable native buffers are copied back on success
 * @return Kuiper one-sample test of CDF values (the input is reordered): statistic and p-value.
 * C function: rm_stats_kuiper_one_sample_f32
 */

fun kuiperOneSample(cdfValues: FloatArray): TestResultF32 =
    JStats.kuiperOneSample(cdfValues)

/** Anderson-Darling one-sample test of CDF values (the input is reordered): statistic and p-value.
 * @param cdfValues caller array; mutable native buffers are copied back on success
 * @return Anderson-Darling one-sample test of CDF values (the input is reordered): statistic and p-value.
 * C function: rm_stats_anderson_darling_one_sample
 */

fun andersonDarlingOneSample(cdfValues: DoubleArray): TestResult =
    JStats.andersonDarlingOneSample(cdfValues)

/** Anderson-Darling one-sample test of CDF values (the input is reordered): statistic and p-value.
 * @param cdfValues caller array; mutable native buffers are copied back on success
 * @return Anderson-Darling one-sample test of CDF values (the input is reordered): statistic and p-value.
 * C function: rm_stats_anderson_darling_one_sample_f32
 */

fun andersonDarlingOneSample(cdfValues: FloatArray): TestResultF32 =
    JStats.andersonDarlingOneSample(cdfValues)

/** Kolmogorov-Smirnov one-sample test of CDF values (the input is reordered): statistic and p-value.
 * @param cdfValues caller array; mutable native buffers are copied back on success
 * @param method option code or value, as described in the user page
 * @param scratch caller array; mutable native buffers are copied back on success
 * @return Kolmogorov-Smirnov one-sample test of CDF values (the input is reordered): statistic and p-value.
 * C function: rm_stats_ks_one_sample
 */

fun ksOneSample(cdfValues: DoubleArray, method: Int, scratch: DoubleArray): TestResult =
    JStats.ksOneSample(cdfValues, method, scratch)

/** Kolmogorov-Smirnov one-sample test of CDF values (the input is reordered): statistic and p-value.
 * @param cdfValues caller array; mutable native buffers are copied back on success
 * @param method option code or value, as described in the user page
 * @param scratch caller array; mutable native buffers are copied back on success
 * @return Kolmogorov-Smirnov one-sample test of CDF values (the input is reordered): statistic and p-value.
 * C function: rm_stats_ks_one_sample_f32
 */

fun ksOneSample(cdfValues: FloatArray, method: Int, scratch: FloatArray): TestResultF32 =
    JStats.ksOneSample(cdfValues, method, scratch)

/** Kolmogorov-Smirnov two-sample test: statistic and p-value.
 * @param x caller array; mutable native buffers are copied back on success
 * @param y caller array; mutable native buffers are copied back on success
 * @param method option code or value, as described in the user page
 * @param scratch caller array; mutable native buffers are copied back on success
 * @return Kolmogorov-Smirnov two-sample test: statistic and p-value.
 * C function: rm_stats_ks_two_sample
 */

fun ksTwoSample(x: DoubleArray, y: DoubleArray, method: Int, scratch: DoubleArray): TestResult =
    JStats.ksTwoSample(x, y, method, scratch)

/** Kolmogorov-Smirnov two-sample test: statistic and p-value.
 * @param x caller array; mutable native buffers are copied back on success
 * @param y caller array; mutable native buffers are copied back on success
 * @param method option code or value, as described in the user page
 * @param scratch caller array; mutable native buffers are copied back on success
 * @return Kolmogorov-Smirnov two-sample test: statistic and p-value.
 * C function: rm_stats_ks_two_sample_f32
 */

fun ksTwoSample(x: FloatArray, y: FloatArray, method: Int, scratch: FloatArray): TestResultF32 =
    JStats.ksTwoSample(x, y, method, scratch)

/** Kuiper two-sample test: statistic and p-value.
 * @param x caller array; mutable native buffers are copied back on success
 * @param y caller array; mutable native buffers are copied back on success
 * @param scratch caller array; mutable native buffers are copied back on success
 * @return Kuiper two-sample test: statistic and p-value.
 * C function: rm_stats_kuiper_two_sample
 */

fun kuiperTwoSample(x: DoubleArray, y: DoubleArray, scratch: DoubleArray): TestResult =
    JStats.kuiperTwoSample(x, y, scratch)

/** Kuiper two-sample test: statistic and p-value.
 * @param x caller array; mutable native buffers are copied back on success
 * @param y caller array; mutable native buffers are copied back on success
 * @param scratch caller array; mutable native buffers are copied back on success
 * @return Kuiper two-sample test: statistic and p-value.
 * C function: rm_stats_kuiper_two_sample_f32
 */

fun kuiperTwoSample(x: FloatArray, y: FloatArray, scratch: FloatArray): TestResultF32 =
    JStats.kuiperTwoSample(x, y, scratch)

/** Anderson-Darling k-sample test of pooled data cut into samples by sizes.
 * @param data caller array; mutable native buffers are copied back on success
 * @param sizes caller array; mutable native buffers are copied back on success
 * @param scratch caller array; mutable native buffers are copied back on success
 * @return Anderson-Darling k-sample test of pooled data cut into samples by sizes.
 * C function: rm_stats_anderson_darling_k_sample
 */

fun andersonDarlingKSample(data: DoubleArray, sizes: LongArray, scratch: DoubleArray): AdK =
    JStats.andersonDarlingKSample(data, sizes, scratch)

/** Anderson-Darling k-sample test of pooled data cut into samples by sizes.
 * @param data caller array; mutable native buffers are copied back on success
 * @param sizes caller array; mutable native buffers are copied back on success
 * @param scratch caller array; mutable native buffers are copied back on success
 * @return Anderson-Darling k-sample test of pooled data cut into samples by sizes.
 * C function: rm_stats_anderson_darling_k_sample_f32
 */

fun andersonDarlingKSample(data: FloatArray, sizes: LongArray, scratch: FloatArray): AdKF32 =
    JStats.andersonDarlingKSample(data, sizes, scratch)

/** Product-limit estimate: steps written to the three output buffers and a summary.
 * @param values caller array; mutable native buffers are copied back on success
 * @param detected caller array; mutable native buffers are copied back on success
 * @param censoring option code or value, as described in the user page
 * @param order caller array; mutable native buffers are copied back on success
 * @param outValues caller array; mutable native buffers are copied back on success
 * @param outCdf caller array; mutable native buffers are copied back on success
 * @param outVariance caller array; mutable native buffers are copied back on success
 * @return Product-limit estimate: steps written to the three output buffers and a summary.
 * C function: rm_stats_kaplan_meier
 */

fun kaplanMeier(values: DoubleArray, detected: ByteArray, censoring: Int, order: LongArray, outValues: DoubleArray, outCdf: DoubleArray, outVariance: DoubleArray): KaplanMeier =
    JStats.kaplanMeier(values, detected, censoring, order, outValues, outCdf, outVariance)

/** Product-limit estimate: steps written to the three output buffers and a summary.
 * @param values caller array; mutable native buffers are copied back on success
 * @param detected caller array; mutable native buffers are copied back on success
 * @param censoring option code or value, as described in the user page
 * @param order caller array; mutable native buffers are copied back on success
 * @param outValues caller array; mutable native buffers are copied back on success
 * @param outCdf caller array; mutable native buffers are copied back on success
 * @param outVariance caller array; mutable native buffers are copied back on success
 * @return Product-limit estimate: steps written to the three output buffers and a summary.
 * C function: rm_stats_kaplan_meier_f32
 */

fun kaplanMeier(values: FloatArray, detected: ByteArray, censoring: Int, order: LongArray, outValues: FloatArray, outCdf: FloatArray, outVariance: FloatArray): KaplanMeierF32 =
    JStats.kaplanMeier(values, detected, censoring, order, outValues, outCdf, outVariance)

/** Product-limit estimate of P(X &lt; t), unitless.
 * @param t option code or value, as described in the user page
 * @param stepsValues caller array; mutable native buffers are copied back on success
 * @param stepsCdf caller array; mutable native buffers are copied back on success
 * @param belowFirst option code or value, as described in the user page
 * @return Product-limit estimate of P(X &lt; t), unitless.
 * C function: rm_stats_kaplan_meier_at
 */

fun kaplanMeierAt(t: Double, stepsValues: DoubleArray, stepsCdf: DoubleArray, belowFirst: Double): Double =
    JStats.kaplanMeierAt(t, stepsValues, stepsCdf, belowFirst)

/** Product-limit estimate of P(X &lt; t), unitless.
 * @param t option code or value, as described in the user page
 * @param stepsValues caller array; mutable native buffers are copied back on success
 * @param stepsCdf caller array; mutable native buffers are copied back on success
 * @param belowFirst option code or value, as described in the user page
 * @return Product-limit estimate of P(X &lt; t), unitless.
 * C function: rm_stats_kaplan_meier_at_f32
 */

fun kaplanMeierAt(t: Float, stepsValues: FloatArray, stepsCdf: FloatArray, belowFirst: Float): Float =
    JStats.kaplanMeierAt(t, stepsValues, stepsCdf, belowFirst)

/** Quantile of the product-limit estimate, in the unit of the data.
 * @param p option code or value, as described in the user page
 * @param stepsValues caller array; mutable native buffers are copied back on success
 * @param stepsCdf caller array; mutable native buffers are copied back on success
 * @param belowFirst option code or value, as described in the user page
 * @return Quantile of the product-limit estimate, in the unit of the data.
 * C function: rm_stats_kaplan_meier_quantile
 */

fun kaplanMeierQuantile(p: Double, stepsValues: DoubleArray, stepsCdf: DoubleArray, belowFirst: Double): Double =
    JStats.kaplanMeierQuantile(p, stepsValues, stepsCdf, belowFirst)

/** Quantile of the product-limit estimate, in the unit of the data.
 * @param p option code or value, as described in the user page
 * @param stepsValues caller array; mutable native buffers are copied back on success
 * @param stepsCdf caller array; mutable native buffers are copied back on success
 * @param belowFirst option code or value, as described in the user page
 * @return Quantile of the product-limit estimate, in the unit of the data.
 * C function: rm_stats_kaplan_meier_quantile_f32
 */

fun kaplanMeierQuantile(p: Float, stepsValues: FloatArray, stepsCdf: FloatArray, belowFirst: Float): Float =
    JStats.kaplanMeierQuantile(p, stepsValues, stepsCdf, belowFirst)

/** Mean of the product-limit estimate and the variance of the mean.
 * @param values caller array; mutable native buffers are copied back on success
 * @param detected caller array; mutable native buffers are copied back on success
 * @param censoring option code or value, as described in the user page
 * @param order caller array; mutable native buffers are copied back on success
 * @return Mean of the product-limit estimate and the variance of the mean.
 * C function: rm_stats_kaplan_meier_mean
 */

fun kaplanMeierMean(values: DoubleArray, detected: ByteArray, censoring: Int, order: LongArray): KaplanMeierMean =
    JStats.kaplanMeierMean(values, detected, censoring, order)

/** Mean of the product-limit estimate and the variance of the mean.
 * @param values caller array; mutable native buffers are copied back on success
 * @param detected caller array; mutable native buffers are copied back on success
 * @param censoring option code or value, as described in the user page
 * @param order caller array; mutable native buffers are copied back on success
 * @return Mean of the product-limit estimate and the variance of the mean.
 * C function: rm_stats_kaplan_meier_mean_f32
 */

fun kaplanMeierMean(values: FloatArray, detected: ByteArray, censoring: Int, order: LongArray): KaplanMeierMeanF32 =
    JStats.kaplanMeierMean(values, detected, censoring, order)

/** Confidence interval of a product-limit value, unitless.
 * @param cdf option code or value, as described in the user page
 * @param variance option code or value, as described in the user page
 * @param censoring option code or value, as described in the user page
 * @param level option code or value, as described in the user page
 * @return Confidence interval of a product-limit value, unitless.
 * C function: rm_stats_kaplan_meier_interval
 */

fun kaplanMeierInterval(cdf: Double, variance: Double, censoring: Int, level: Double): Interval =
    JStats.kaplanMeierInterval(cdf, variance, censoring, level)

/** Confidence interval of a product-limit value, unitless.
 * @param cdf option code or value, as described in the user page
 * @param variance option code or value, as described in the user page
 * @param censoring option code or value, as described in the user page
 * @param level option code or value, as described in the user page
 * @return Confidence interval of a product-limit value, unitless.
 * C function: rm_stats_kaplan_meier_interval_f32
 */

fun kaplanMeierInterval(cdf: Float, variance: Float, censoring: Int, level: Float): IntervalF32 =
    JStats.kaplanMeierInterval(cdf, variance, censoring, level)

/** Two-sample test with limits (weight 0 log-rank, 1 Gehan): score, variance, statistic and p-value.
 * @param x caller array; mutable native buffers are copied back on success
 * @param xDetected caller array; mutable native buffers are copied back on success
 * @param y caller array; mutable native buffers are copied back on success
 * @param yDetected caller array; mutable native buffers are copied back on success
 * @param censoring option code or value, as described in the user page
 * @param weight option code or value, as described in the user page
 * @param alternative option code or value, as described in the user page
 * @param order caller array; mutable native buffers are copied back on success
 * @return Two-sample test with limits (weight 0 log-rank, 1 Gehan): score, variance, statistic and p-value.
 * C function: rm_stats_logrank_test
 */

fun logrankTest(x: DoubleArray, xDetected: ByteArray, y: DoubleArray, yDetected: ByteArray, censoring: Int, weight: Int, alternative: Int, order: LongArray): Logrank =
    JStats.logrankTest(x, xDetected, y, yDetected, censoring, weight, alternative, order)

/** Two-sample test with limits (weight 0 log-rank, 1 Gehan): score, variance, statistic and p-value.
 * @param x caller array; mutable native buffers are copied back on success
 * @param xDetected caller array; mutable native buffers are copied back on success
 * @param y caller array; mutable native buffers are copied back on success
 * @param yDetected caller array; mutable native buffers are copied back on success
 * @param censoring option code or value, as described in the user page
 * @param weight option code or value, as described in the user page
 * @param alternative option code or value, as described in the user page
 * @param order caller array; mutable native buffers are copied back on success
 * @return Two-sample test with limits (weight 0 log-rank, 1 Gehan): score, variance, statistic and p-value.
 * C function: rm_stats_logrank_test_f32
 */

fun logrankTest(x: FloatArray, xDetected: ByteArray, y: FloatArray, yDetected: ByteArray, censoring: Int, weight: Int, alternative: Int, order: LongArray): LogrankF32 =
    JStats.logrankTest(x, xDetected, y, yDetected, censoring, weight, alternative, order)

/** Generalized Kendall test with limits in both variables: coefficient, score, variance, statistic and p-value.
 * @param x caller array; mutable native buffers are copied back on success
 * @param xDetected caller array; mutable native buffers are copied back on success
 * @param xCensoring option code or value, as described in the user page
 * @param y caller array; mutable native buffers are copied back on success
 * @param yDetected caller array; mutable native buffers are copied back on success
 * @param yCensoring option code or value, as described in the user page
 * @param alternative option code or value, as described in the user page
 * @return Generalized Kendall test with limits in both variables: coefficient, score, variance, statistic and p-value.
 * C function: rm_stats_generalized_kendall
 */

fun generalizedKendall(x: DoubleArray, xDetected: ByteArray, xCensoring: Int, y: DoubleArray, yDetected: ByteArray, yCensoring: Int, alternative: Int): CensoredKendall =
    JStats.generalizedKendall(x, xDetected, xCensoring, y, yDetected, yCensoring, alternative)

/** Generalized Kendall test with limits in both variables: coefficient, score, variance, statistic and p-value.
 * @param x caller array; mutable native buffers are copied back on success
 * @param xDetected caller array; mutable native buffers are copied back on success
 * @param xCensoring option code or value, as described in the user page
 * @param y caller array; mutable native buffers are copied back on success
 * @param yDetected caller array; mutable native buffers are copied back on success
 * @param yCensoring option code or value, as described in the user page
 * @param alternative option code or value, as described in the user page
 * @return Generalized Kendall test with limits in both variables: coefficient, score, variance, statistic and p-value.
 * C function: rm_stats_generalized_kendall_f32
 */

fun generalizedKendall(x: FloatArray, xDetected: ByteArray, xCensoring: Int, y: FloatArray, yDetected: ByteArray, yCensoring: Int, alternative: Int): CensoredKendallF32 =
    JStats.generalizedKendall(x, xDetected, xCensoring, y, yDetected, yCensoring, alternative)

/** Ratio of two sample means with Fieller limits (variances 0 pooled, 1 Welch); a missing limit is NaN and kind says which.
 * @param x caller array; mutable native buffers are copied back on success
 * @param y caller array; mutable native buffers are copied back on success
 * @param variances option code or value, as described in the user page
 * @param confidence option code or value, as described in the user page
 * @return Ratio of two sample means with Fieller limits (variances 0 pooled, 1 Welch); a missing limit is NaN and kind says which.
 * C function: rm_stats_ratio_of_means
 */

fun ratioOfMeans(x: DoubleArray, y: DoubleArray, variances: Int, confidence: Double): Ratio =
    JStats.ratioOfMeans(x, y, variances, confidence)

/** Ratio of two sample means with Fieller limits (variances 0 pooled, 1 Welch); a missing limit is NaN and kind says which.
 * @param x caller array; mutable native buffers are copied back on success
 * @param y caller array; mutable native buffers are copied back on success
 * @param variances option code or value, as described in the user page
 * @param confidence option code or value, as described in the user page
 * @return Ratio of two sample means with Fieller limits (variances 0 pooled, 1 Welch); a missing limit is NaN and kind says which.
 * C function: rm_stats_ratio_of_means_f32
 */

fun ratioOfMeans(x: FloatArray, y: FloatArray, variances: Int, confidence: Float): RatioF32 =
    JStats.ratioOfMeans(x, y, variances, confidence)

/** Ratio of two sample means from means, standard deviations and counts; a missing limit is NaN and kind says which.
 * @param mean1 option code or value, as described in the user page
 * @param sd1 option code or value, as described in the user page
 * @param n1 option code or value, as described in the user page
 * @param mean2 option code or value, as described in the user page
 * @param sd2 option code or value, as described in the user page
 * @param n2 option code or value, as described in the user page
 * @param variances option code or value, as described in the user page
 * @param confidence option code or value, as described in the user page
 * @return Ratio of two sample means from means, standard deviations and counts; a missing limit is NaN and kind says which.
 * C function: rm_stats_ratio_of_means_from_summary
 */

fun ratioOfMeansFromSummary(mean1: Double, sd1: Double, n1: Long, mean2: Double, sd2: Double, n2: Long, variances: Int, confidence: Double): Ratio =
    JStats.ratioOfMeansFromSummary(mean1, sd1, n1, mean2, sd2, n2, variances, confidence)

/** Ratio of two sample means from means, standard deviations and counts; a missing limit is NaN and kind says which.
 * @param mean1 option code or value, as described in the user page
 * @param sd1 option code or value, as described in the user page
 * @param n1 option code or value, as described in the user page
 * @param mean2 option code or value, as described in the user page
 * @param sd2 option code or value, as described in the user page
 * @param n2 option code or value, as described in the user page
 * @param variances option code or value, as described in the user page
 * @param confidence option code or value, as described in the user page
 * @return Ratio of two sample means from means, standard deviations and counts; a missing limit is NaN and kind says which.
 * C function: rm_stats_ratio_of_means_from_summary_f32
 */

fun ratioOfMeansFromSummary(mean1: Float, sd1: Float, n1: Long, mean2: Float, sd2: Float, n2: Long, variances: Int, confidence: Float): RatioF32 =
    JStats.ratioOfMeansFromSummary(mean1, sd1, n1, mean2, sd2, n2, variances, confidence)

/** Ratio of the means of paired samples with Fieller limits; a missing limit is NaN and kind says which.
 * @param x caller array; mutable native buffers are copied back on success
 * @param y caller array; mutable native buffers are copied back on success
 * @param confidence option code or value, as described in the user page
 * @return Ratio of the means of paired samples with Fieller limits; a missing limit is NaN and kind says which.
 * C function: rm_stats_ratio_of_means_paired
 */

fun ratioOfMeansPaired(x: DoubleArray, y: DoubleArray, confidence: Double): Ratio =
    JStats.ratioOfMeansPaired(x, y, confidence)

/** Ratio of the means of paired samples with Fieller limits; a missing limit is NaN and kind says which.
 * @param x caller array; mutable native buffers are copied back on success
 * @param y caller array; mutable native buffers are copied back on success
 * @param confidence option code or value, as described in the user page
 * @return Ratio of the means of paired samples with Fieller limits; a missing limit is NaN and kind says which.
 * C function: rm_stats_ratio_of_means_paired_f32
 */

fun ratioOfMeansPaired(x: FloatArray, y: FloatArray, confidence: Float): RatioF32 =
    JStats.ratioOfMeansPaired(x, y, confidence)

/** Describe one sample in one record; work has the length of data or more; confidence is a fraction.
 * @param data caller array; mutable native buffers are copied back on success
 * @param confidence option code or value, as described in the user page
 * @param work caller array; mutable native buffers are copied back on success
 * @return Describe one sample in one record; work has the length of data or more; confidence is a fraction.
 * C function: rm_stats_describe_sample
 */

fun describeSample(data: DoubleArray, confidence: Double, work: DoubleArray): SampleSummary =
    JStats.describeSample(data, confidence, work)

/** Describe one sample in one record; work has the length of data or more; confidence is a fraction.
 * @param data caller array; mutable native buffers are copied back on success
 * @param confidence option code or value, as described in the user page
 * @param work caller array; mutable native buffers are copied back on success
 * @return Describe one sample in one record; work has the length of data or more; confidence is a fraction.
 * C function: rm_stats_describe_sample_f32
 */

fun describeSample(data: FloatArray, confidence: Float, work: FloatArray): SampleSummaryF32 =
    JStats.describeSample(data, confidence, work)

/** Compare two independent groups in one record (Welch); confidence is a fraction.
 * @param x caller array; mutable native buffers are copied back on success
 * @param y caller array; mutable native buffers are copied back on success
 * @param confidence option code or value, as described in the user page
 * @return Compare two independent groups in one record (Welch); confidence is a fraction.
 * C function: rm_stats_compare_two_groups
 */

fun compareTwoGroups(x: DoubleArray, y: DoubleArray, confidence: Double): GroupComparison =
    JStats.compareTwoGroups(x, y, confidence)

/** Compare two independent groups in one record (Welch); confidence is a fraction.
 * @param x caller array; mutable native buffers are copied back on success
 * @param y caller array; mutable native buffers are copied back on success
 * @param confidence option code or value, as described in the user page
 * @return Compare two independent groups in one record (Welch); confidence is a fraction.
 * C function: rm_stats_compare_two_groups_f32
 */

fun compareTwoGroups(x: FloatArray, y: FloatArray, confidence: Float): GroupComparisonF32 =
    JStats.compareTwoGroups(x, y, confidence)

/** Compare paired values (before, after) in one record; confidence is a fraction.
 * @param before caller array; mutable native buffers are copied back on success
 * @param after caller array; mutable native buffers are copied back on success
 * @param confidence option code or value, as described in the user page
 * @return Compare paired values (before, after) in one record; confidence is a fraction.
 * C function: rm_stats_compare_paired
 */

fun comparePaired(before: DoubleArray, after: DoubleArray, confidence: Double): PairedComparison =
    JStats.comparePaired(before, after, confidence)

/** Compare paired values (before, after) in one record; confidence is a fraction.
 * @param before caller array; mutable native buffers are copied back on success
 * @param after caller array; mutable native buffers are copied back on success
 * @param confidence option code or value, as described in the user page
 * @return Compare paired values (before, after) in one record; confidence is a fraction.
 * C function: rm_stats_compare_paired_f32
 */

fun comparePaired(before: FloatArray, after: FloatArray, confidence: Float): PairedComparisonF32 =
    JStats.comparePaired(before, after, confidence)

/** Length in values of the work buffer of a polynomial or multiple fit.
 * @param n number of points
 * @param p number of columns
 * @return work buffer length
 * C function: rm_stats_fit_work_len
 */

fun fitWorkLen(n: Long, p: Long): Long =
    JStats.fitWorkLen(n, p)

/** Length in values of the work buffer of a Theil-Sen fit.
 * @param n number of points
 * @return work buffer length
 * C function: rm_stats_theil_sen_work_len
 */

fun theilSenWorkLen(n: Long): Long =
    JStats.theilSenWorkLen(n)

/** Length in values of the scratch buffer of the exact one-sample KS test.
 * @param n number of values
 * @return scratch buffer length
 * C function: rm_stats_ks_one_sample_work_len
 */

fun ksOneSampleWorkLen(n: Long): Long =
    JStats.ksOneSampleWorkLen(n)

/** Classify an encoded C error.
 * @param code encoded C error
 * @return its category
 * C function: rm_stats_error_kind
 */

fun errorKind(code: Int): ErrorKind =
    JStats.errorKind(code)

/** Name an encoded C error.
 * @param code encoded C error
 * @return native category name
 * C function: rm_stats_error_kind_name
 */

fun errorKindName(code: Int): String =
    JStats.errorKindName(code)

/** Native library version.
 * @return version string
 * C function: rm_stats_version
 */

fun version(): String =
    JStats.version()
