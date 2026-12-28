<?php
// DO NOT EDIT: written by tools/gen_php.py.

declare(strict_types=1);

namespace RiceMath\DescriptiveStats;

/** One static method for each function of the C library. */
final class Stats
{
    /** Pearson correlation and p-value, both unitless. */
    public static function pearsonTest(array $x, array $y, int $alternative): TestResult
    {
        $args = [$x, $y, $alternative];
        return Native::call('rm_stats_pearson_test', 'in:double:x L:0 in:double:y L:2 s S:TestResult D', $args);
    }

    /** Pearson correlation and p-value, both unitless. */
    public static function pearsonTestF32(array $x, array $y, int $alternative): TestResultF32
    {
        $args = [$x, $y, $alternative];
        return Native::call('rm_stats_pearson_test_f32', 'in:float:x L:0 in:float:y L:2 s S:TestResultF32 D', $args);
    }

    /** Chi-square goodness of fit of counts to expected counts. */
    public static function chiSquareGof(array $observed, array $expected, int $estimatedParameters): Categorical
    {
        $args = [$observed, $expected, $estimatedParameters];
        return Native::call('rm_stats_chi_square_gof', 'in:uint64_t:observed L:0 in:double:expected L:2 s S:Categorical D', $args);
    }

    /** Chi-square goodness of fit of counts to expected counts. */
    public static function chiSquareGofF32(array $observed, array $expected, int $estimatedParameters): CategoricalF32
    {
        $args = [$observed, $expected, $estimatedParameters];
        return Native::call('rm_stats_chi_square_gof_f32', 'in:uint64_t:observed L:0 in:float:expected L:2 s S:CategoricalF32 D', $args);
    }

    /** Chi-square goodness of fit of counts to equal expected counts. */
    public static function chiSquareGofUniform(array $observed): Categorical
    {
        $args = [$observed];
        return Native::call('rm_stats_chi_square_gof_uniform', 'in:uint64_t:observed L:0 S:Categorical D', $args);
    }

    /** Chi-square goodness of fit of counts to equal expected counts. */
    public static function chiSquareGofUniformF32(array $observed): CategoricalF32
    {
        $args = [$observed];
        return Native::call('rm_stats_chi_square_gof_uniform_f32', 'in:uint64_t:observed L:0 S:CategoricalF32 D', $args);
    }

    /** Chi-square test of independence of a row-major table, with an optional Yates correction (0 or 1). */
    public static function chiSquareIndependence(array $table, int $rows, int $cols, int $yates): Categorical
    {
        $args = [$table, $rows, $cols, $yates];
        return Native::call('rm_stats_chi_square_independence', 'in:uint64_t:table s s s S:Categorical D', $args);
    }

    /** Chi-square test of independence of a row-major table, with an optional Yates correction (0 or 1). */
    public static function chiSquareIndependenceF32(array $table, int $rows, int $cols, int $yates): CategoricalF32
    {
        $args = [$table, $rows, $cols, $yates];
        return Native::call('rm_stats_chi_square_independence_f32', 'in:uint64_t:table s s s S:CategoricalF32 D', $args);
    }

    /** Expected counts of a row-major table; out holds rows times cols values. */
    public static function expectedCounts(array $table, int $rows, int $cols, array &$out): void
    {
        $args = [$table, $rows, $cols, &$out];
        Native::call('rm_stats_expected_counts', 'in:uint64_t:table s s io:double:out L:3 D', $args);
    }

    /** Expected counts of a row-major table; out holds rows times cols values. */
    public static function expectedCountsF32(array $table, int $rows, int $cols, array &$out): void
    {
        $args = [$table, $rows, $cols, &$out];
        Native::call('rm_stats_expected_counts_f32', 'in:uint64_t:table s s io:float:out L:3 D', $args);
    }

    /** G test of goodness of fit of counts to expected counts. */
    public static function gTestGof(array $observed, array $expected, int $estimatedParameters): Categorical
    {
        $args = [$observed, $expected, $estimatedParameters];
        return Native::call('rm_stats_g_test_gof', 'in:uint64_t:observed L:0 in:double:expected L:2 s S:Categorical D', $args);
    }

    /** G test of goodness of fit of counts to expected counts. */
    public static function gTestGofF32(array $observed, array $expected, int $estimatedParameters): CategoricalF32
    {
        $args = [$observed, $expected, $estimatedParameters];
        return Native::call('rm_stats_g_test_gof_f32', 'in:uint64_t:observed L:0 in:float:expected L:2 s S:CategoricalF32 D', $args);
    }

    /** G test of independence of a row-major table. */
    public static function gTestIndependence(array $table, int $rows, int $cols): Categorical
    {
        $args = [$table, $rows, $cols];
        return Native::call('rm_stats_g_test_independence', 'in:uint64_t:table s s S:Categorical D', $args);
    }

    /** G test of independence of a row-major table. */
    public static function gTestIndependenceF32(array $table, int $rows, int $cols): CategoricalF32
    {
        $args = [$table, $rows, $cols];
        return Native::call('rm_stats_g_test_independence_f32', 'in:uint64_t:table s s S:CategoricalF32 D', $args);
    }

    /** Cramer's V of a row-major table, unitless. */
    public static function cramersV(array $table, int $rows, int $cols): float
    {
        $args = [$table, $rows, $cols];
        return Native::call('rm_stats_cramers_v', 'in:uint64_t:table s s O:double D', $args);
    }

    /** Cramer's V of a row-major table, unitless. */
    public static function cramersVF32(array $table, int $rows, int $cols): float
    {
        $args = [$table, $rows, $cols];
        return Native::call('rm_stats_cramers_v_f32', 'in:uint64_t:table s s O:float D', $args);
    }

    /** Phi coefficient of a 2 by 2 table given as a, b, c, d counts, unitless. */
    public static function phiCoefficient(int $a, int $b, int $c, int $d): float
    {
        $args = [$a, $b, $c, $d];
        return Native::call('rm_stats_phi_coefficient', 's s s s O:double D', $args);
    }

    /** Phi coefficient of a 2 by 2 table given as a, b, c, d counts, unitless. */
    public static function phiCoefficientF32(int $a, int $b, int $c, int $d): float
    {
        $args = [$a, $b, $c, $d];
        return Native::call('rm_stats_phi_coefficient_f32', 's s s s O:float D', $args);
    }

    /** Paired-count test of the discordant counts b and c; exact is 0 or 1. */
    public static function mcnemar(int $b, int $c, int $exact): TestResult
    {
        $args = [$b, $c, $exact];
        return Native::call('rm_stats_mcnemar', 's s s S:TestResult D', $args);
    }

    /** Paired-count test of the discordant counts b and c; exact is 0 or 1. */
    public static function mcnemarF32(int $b, int $c, int $exact): TestResultF32
    {
        $args = [$b, $c, $exact];
        return Native::call('rm_stats_mcnemar_f32', 's s s S:TestResultF32 D', $args);
    }

    /** Adjusted p-values; method is a code 0 to 6: bonferroni, sidak, holm, holm-sidak, hochberg, bh, by. */
    public static function pAdjust(array $p, int $method, array &$out, array &$work): void
    {
        $args = [$p, $method, &$out, &$work];
        Native::call('rm_stats_p_adjust', 'in:double:p L:0 s io:double:out L:3 io:size_t:work L:5 D', $args);
    }

    /** Adjusted p-values; method is a code 0 to 6: bonferroni, sidak, holm, holm-sidak, hochberg, bh, by. */
    public static function pAdjustF32(array $p, int $method, array &$out, array &$work): void
    {
        $args = [$p, $method, &$out, &$work];
        Native::call('rm_stats_p_adjust_f32', 'in:float:p L:0 s io:float:out L:3 io:size_t:work L:5 D', $args);
    }

    /** Rejection flags (0 or 1 bytes) at level alpha; count is the number rejected. */
    public static function reject(array $p, float $alpha, int $method, array &$flags, array &$work, array &$count): void
    {
        $args = [$p, $alpha, $method, &$flags, &$work, &$count];
        Native::call('rm_stats_reject', 'in:double:p L:0 s s io:uint8_t:flags L:4 io:size_t:work L:6 io:size_t:count D', $args);
    }

    /** Rejection flags (0 or 1 bytes) at level alpha; count is the number rejected. */
    public static function rejectF32(array $p, float $alpha, int $method, array &$flags, array &$work, array &$count): void
    {
        $args = [$p, $alpha, $method, &$flags, &$work, &$count];
        Native::call('rm_stats_reject_f32', 'in:float:p L:0 s s io:uint8_t:flags L:4 io:size_t:work L:6 io:size_t:count D', $args);
    }

    /** Spearman correlation and p-value, both unitless. */
    public static function spearmanTest(array $x, array $y, int $alternative, array &$scratch): TestResult
    {
        $args = [$x, $y, $alternative, &$scratch];
        return Native::call('rm_stats_spearman_test', 'in:double:x L:0 in:double:y L:2 s io:double:scratch L:5 S:TestResult D', $args);
    }

    /** Spearman correlation and p-value, both unitless. */
    public static function spearmanTestF32(array $x, array $y, int $alternative, array &$scratch): TestResultF32
    {
        $args = [$x, $y, $alternative, &$scratch];
        return Native::call('rm_stats_spearman_test_f32', 'in:float:x L:0 in:float:y L:2 s io:float:scratch L:5 S:TestResultF32 D', $args);
    }

    /** Pearson correlation, unitless. */
    public static function pearson(array $x, array $y): float
    {
        $args = [$x, $y];
        return Native::call('rm_stats_pearson', 'in:double:x L:0 in:double:y L:2 O:double D', $args);
    }

    /** Pearson correlation, unitless. */
    public static function pearsonF32(array $x, array $y): float
    {
        $args = [$x, $y];
        return Native::call('rm_stats_pearson_f32', 'in:float:x L:0 in:float:y L:2 O:float D', $args);
    }

    /** Spearman rank correlation, unitless. */
    public static function spearman(array $x, array $y, array &$scratch): float
    {
        $args = [$x, $y, &$scratch];
        return Native::call('rm_stats_spearman', 'in:double:x L:0 in:double:y L:2 io:double:scratch L:4 O:double D', $args);
    }

    /** Spearman rank correlation, unitless. */
    public static function spearmanF32(array $x, array $y, array &$scratch): float
    {
        $args = [$x, $y, &$scratch];
        return Native::call('rm_stats_spearman_f32', 'in:float:x L:0 in:float:y L:2 io:float:scratch L:4 O:float D', $args);
    }

    /** Kendall tau-b, unitless. */
    public static function kendallTauB(array $x, array $y): float
    {
        $args = [$x, $y];
        return Native::call('rm_stats_kendall_tau_b', 'in:double:x L:0 in:double:y L:2 O:double D', $args);
    }

    /** Kendall tau-b, unitless. */
    public static function kendallTauBF32(array $x, array $y): float
    {
        $args = [$x, $y];
        return Native::call('rm_stats_kendall_tau_b_f32', 'in:float:x L:0 in:float:y L:2 O:float D', $args);
    }

    /** Kendall tau-b by merge counting, unitless. */
    public static function kendallTauBMerge(array $x, array $y, array &$scratch): float
    {
        $args = [$x, $y, &$scratch];
        return Native::call('rm_stats_kendall_tau_b_merge', 'in:double:x L:0 in:double:y L:2 io:double:scratch L:4 O:double D', $args);
    }

    /** Kendall tau-b by merge counting, unitless. */
    public static function kendallTauBMergeF32(array $x, array $y, array &$scratch): float
    {
        $args = [$x, $y, &$scratch];
        return Native::call('rm_stats_kendall_tau_b_merge_f32', 'in:float:x L:0 in:float:y L:2 io:float:scratch L:4 O:float D', $args);
    }

    /** Fisher exact test of a 2 by 2 table: odds ratio and p-value. */
    public static function fisherExact(array $table, int $alternative): TestResult
    {
        $args = [$table, $alternative];
        return Native::call('rm_stats_fisher_exact', 'in:uint64_t:table s S:TestResult D', $args);
    }

    /** Fisher exact test of a 2 by 2 table: odds ratio and p-value. */
    public static function fisherExactF32(array $table, int $alternative): TestResultF32
    {
        $args = [$table, $alternative];
        return Native::call('rm_stats_fisher_exact_f32', 'in:uint64_t:table s S:TestResultF32 D', $args);
    }

    /** Conditional odds ratio of a 2 by 2 table, unitless. */
    public static function fisherConditionalOddsRatio(array $table): float
    {
        $args = [$table];
        return Native::call('rm_stats_fisher_conditional_odds_ratio', 'in:uint64_t:table O:double D', $args);
    }

    /** Conditional odds ratio of a 2 by 2 table, unitless. */
    public static function fisherConditionalOddsRatioF32(array $table): float
    {
        $args = [$table];
        return Native::call('rm_stats_fisher_conditional_odds_ratio_f32', 'in:uint64_t:table O:float D', $args);
    }

    /** Odds ratio interval of a 2 by 2 table, unitless. */
    public static function fisherOddsRatioInterval(array $table, float $confidence, int $alternative): Interval
    {
        $args = [$table, $confidence, $alternative];
        return Native::call('rm_stats_fisher_odds_ratio_interval', 'in:uint64_t:table s s S:Interval D', $args);
    }

    /** Odds ratio interval of a 2 by 2 table, unitless. */
    public static function fisherOddsRatioIntervalF32(array $table, float $confidence, int $alternative): IntervalF32
    {
        $args = [$table, $confidence, $alternative];
        return Native::call('rm_stats_fisher_odds_ratio_interval_f32', 'in:uint64_t:table s s S:IntervalF32 D', $args);
    }

    /** Mann-Whitney U statistic and p-value. */
    public static function mannWhitney(array $x, array $y, int $alternative, int $method, int $continuity, array &$scratch): TestResult
    {
        $args = [$x, $y, $alternative, $method, $continuity, &$scratch];
        return Native::call('rm_stats_mann_whitney', 'in:double:x L:0 in:double:y L:2 s s s io:double:scratch L:7 S:TestResult D', $args);
    }

    /** Mann-Whitney U statistic and p-value. */
    public static function mannWhitneyF32(array $x, array $y, int $alternative, int $method, int $continuity, array &$scratch): TestResultF32
    {
        $args = [$x, $y, $alternative, $method, $continuity, &$scratch];
        return Native::call('rm_stats_mann_whitney_f32', 'in:float:x L:0 in:float:y L:2 s s s io:float:scratch L:7 S:TestResultF32 D', $args);
    }

    /** Arithmetic mean, in the unit of the data. */
    public static function mean(array $data): float
    {
        $args = [$data];
        return Native::call('rm_stats_mean', 'in:double:data L:0 O:double D', $args);
    }

    /** Arithmetic mean, in the unit of the data. */
    public static function meanF32(array $data): float
    {
        $args = [$data];
        return Native::call('rm_stats_mean_f32', 'in:float:data L:0 O:float D', $args);
    }

    /** Variance, in the squared unit of the data. */
    public static function variance(array $data, int $bias): float
    {
        $args = [$data, $bias];
        return Native::call('rm_stats_variance', 'in:double:data L:0 s O:double D', $args);
    }

    /** Variance, in the squared unit of the data. */
    public static function varianceF32(array $data, int $bias): float
    {
        $args = [$data, $bias];
        return Native::call('rm_stats_variance_f32', 'in:float:data L:0 s O:float D', $args);
    }

    /** Skewness, unitless. */
    public static function skewness(array $data, int $bias): float
    {
        $args = [$data, $bias];
        return Native::call('rm_stats_skewness', 'in:double:data L:0 s O:double D', $args);
    }

    /** Skewness, unitless. */
    public static function skewnessF32(array $data, int $bias): float
    {
        $args = [$data, $bias];
        return Native::call('rm_stats_skewness_f32', 'in:float:data L:0 s O:float D', $args);
    }

    /** Excess kurtosis, unitless. */
    public static function kurtosis(array $data, int $bias): float
    {
        $args = [$data, $bias];
        return Native::call('rm_stats_kurtosis', 'in:double:data L:0 s O:double D', $args);
    }

    /** Excess kurtosis, unitless. */
    public static function kurtosisF32(array $data, int $bias): float
    {
        $args = [$data, $bias];
        return Native::call('rm_stats_kurtosis_f32', 'in:float:data L:0 s O:float D', $args);
    }

    /** Weighted mean, in the unit of the data. */
    public static function weightedMean(array $data, array $weights): float
    {
        $args = [$data, $weights];
        return Native::call('rm_stats_weighted_mean', 'in:double:data L:0 in:double:weights L:2 O:double D', $args);
    }

    /** Weighted mean, in the unit of the data. */
    public static function weightedMeanF32(array $data, array $weights): float
    {
        $args = [$data, $weights];
        return Native::call('rm_stats_weighted_mean_f32', 'in:float:data L:0 in:float:weights L:2 O:float D', $args);
    }

    /** Weighted variance, in the squared unit of the data. */
    public static function weightedVariance(array $data, array $weights): float
    {
        $args = [$data, $weights];
        return Native::call('rm_stats_weighted_variance', 'in:double:data L:0 in:double:weights L:2 O:double D', $args);
    }

    /** Weighted variance, in the squared unit of the data. */
    public static function weightedVarianceF32(array $data, array $weights): float
    {
        $args = [$data, $weights];
        return Native::call('rm_stats_weighted_variance_f32', 'in:float:data L:0 in:float:weights L:2 O:float D', $args);
    }

    /** Frequency-weighted variance, in the squared unit of the data. */
    public static function weightedVarianceFrequency(array $data, array $weights): float
    {
        $args = [$data, $weights];
        return Native::call('rm_stats_weighted_variance_frequency', 'in:double:data L:0 in:double:weights L:2 O:double D', $args);
    }

    /** Frequency-weighted variance, in the squared unit of the data. */
    public static function weightedVarianceFrequencyF32(array $data, array $weights): float
    {
        $args = [$data, $weights];
        return Native::call('rm_stats_weighted_variance_frequency_f32', 'in:float:data L:0 in:float:weights L:2 O:float D', $args);
    }

    /** Reliability-weighted variance, in the squared unit of the data. */
    public static function weightedVarianceReliability(array $data, array $weights): float
    {
        $args = [$data, $weights];
        return Native::call('rm_stats_weighted_variance_reliability', 'in:double:data L:0 in:double:weights L:2 O:double D', $args);
    }

    /** Reliability-weighted variance, in the squared unit of the data. */
    public static function weightedVarianceReliabilityF32(array $data, array $weights): float
    {
        $args = [$data, $weights];
        return Native::call('rm_stats_weighted_variance_reliability_f32', 'in:float:data L:0 in:float:weights L:2 O:float D', $args);
    }

    /** Sort the values in place, ascending. */
    public static function sortValues(array &$data): void
    {
        $args = [&$data];
        Native::call('rm_stats_sort_values', 'io:double:data L:0 D', $args);
    }

    /** Sort the values in place, ascending. */
    public static function sortValuesF32(array &$data): void
    {
        $args = [&$data];
        Native::call('rm_stats_sort_values_f32', 'io:float:data L:0 D', $args);
    }

    /** Median, in the unit of the data; sorts the data in place. */
    public static function median(array &$data): float
    {
        $args = [&$data];
        return Native::call('rm_stats_median', 'io:double:data L:0 O:double D', $args);
    }

    /** Median, in the unit of the data; sorts the data in place. */
    public static function medianF32(array &$data): float
    {
        $args = [&$data];
        return Native::call('rm_stats_median_f32', 'io:float:data L:0 O:float D', $args);
    }

    /** Ranks of the data; the order buffer and the output both hold one value per datum. */
    public static function rank(array $data, int $method, array &$order, array &$out): void
    {
        $args = [$data, $method, &$order, &$out];
        Native::call('rm_stats_rank', 'in:double:data L:0 s io:size_t:order L:3 L:6 io:double:out D', $args);
    }

    /** Ranks of the data; the order buffer and the output both hold one value per datum. */
    public static function rankF32(array $data, int $method, array &$order, array &$out): void
    {
        $args = [$data, $method, &$order, &$out];
        Native::call('rm_stats_rank_f32', 'in:float:data L:0 s io:size_t:order L:3 L:6 io:float:out D', $args);
    }

    /** Trimmed mean, in the unit of the data; sorts the data in place. */
    public static function trimmedMean(array &$data, float $proportion): float
    {
        $args = [&$data, $proportion];
        return Native::call('rm_stats_trimmed_mean', 'io:double:data L:0 s O:double D', $args);
    }

    /** Trimmed mean, in the unit of the data; sorts the data in place. */
    public static function trimmedMeanF32(array &$data, float $proportion): float
    {
        $args = [&$data, $proportion];
        return Native::call('rm_stats_trimmed_mean_f32', 'io:float:data L:0 s O:float D', $args);
    }

    /** Winsorized mean, in the unit of the data; sorts the data in place. */
    public static function winsorizedMean(array &$data, float $proportion): float
    {
        $args = [&$data, $proportion];
        return Native::call('rm_stats_winsorized_mean', 'io:double:data L:0 s O:double D', $args);
    }

    /** Winsorized mean, in the unit of the data; sorts the data in place. */
    public static function winsorizedMeanF32(array &$data, float $proportion): float
    {
        $args = [&$data, $proportion];
        return Native::call('rm_stats_winsorized_mean_f32', 'io:float:data L:0 s O:float D', $args);
    }

    /** Hodges-Lehmann location, in the unit of the data. */
    public static function hodgesLehmann(array $data, array &$scratch): float
    {
        $args = [$data, &$scratch];
        return Native::call('rm_stats_hodges_lehmann', 'in:double:data L:0 io:double:scratch L:2 O:double D', $args);
    }

    /** Hodges-Lehmann location, in the unit of the data. */
    public static function hodgesLehmannF32(array $data, array &$scratch): float
    {
        $args = [$data, &$scratch];
        return Native::call('rm_stats_hodges_lehmann_f32', 'in:float:data L:0 io:float:scratch L:2 O:float D', $args);
    }

    /** Hodges-Lehmann shift of two samples, in the unit of the data. */
    public static function hodgesLehmannShift(array $x, array $y, array &$scratch): float
    {
        $args = [$x, $y, &$scratch];
        return Native::call('rm_stats_hodges_lehmann_shift', 'in:double:x L:0 in:double:y L:2 io:double:scratch L:4 O:double D', $args);
    }

    /** Hodges-Lehmann shift of two samples, in the unit of the data. */
    public static function hodgesLehmannShiftF32(array $x, array $y, array &$scratch): float
    {
        $args = [$x, $y, &$scratch];
        return Native::call('rm_stats_hodges_lehmann_shift_f32', 'in:float:x L:0 in:float:y L:2 io:float:scratch L:4 O:float D', $args);
    }

    /** Quantile, in the unit of the data; sorts the data in place. */
    public static function quantile(array &$data, float $p, int $kind): float
    {
        $args = [&$data, $p, $kind];
        return Native::call('rm_stats_quantile', 'io:double:data L:0 s s O:double D', $args);
    }

    /** Quantile, in the unit of the data; sorts the data in place. */
    public static function quantileF32(array &$data, float $p, int $kind): float
    {
        $args = [&$data, $p, $kind];
        return Native::call('rm_stats_quantile_f32', 'io:float:data L:0 s s O:float D', $args);
    }

    /** Quantile of sorted data, in the unit of the data. */
    public static function quantileSorted(array $sorted, float $p, int $kind): float
    {
        $args = [$sorted, $p, $kind];
        return Native::call('rm_stats_quantile_sorted', 'in:double:sorted L:0 s s O:double D', $args);
    }

    /** Quantile of sorted data, in the unit of the data. */
    public static function quantileSortedF32(array $sorted, float $p, int $kind): float
    {
        $args = [$sorted, $p, $kind];
        return Native::call('rm_stats_quantile_sorted_f32', 'in:float:sorted L:0 s s O:float D', $args);
    }

    /** Interquartile range, in the unit of the data; sorts the data in place. */
    public static function iqr(array &$data, int $kind): float
    {
        $args = [&$data, $kind];
        return Native::call('rm_stats_iqr', 'io:double:data L:0 s O:double D', $args);
    }

    /** Interquartile range, in the unit of the data; sorts the data in place. */
    public static function iqrF32(array &$data, int $kind): float
    {
        $args = [&$data, $kind];
        return Native::call('rm_stats_iqr_f32', 'io:float:data L:0 s O:float D', $args);
    }

    /** Weighted quantile, in the unit of the data; reorders both inputs. */
    public static function weightedQuantile(array &$data, array &$weights, float $p): float
    {
        $args = [&$data, &$weights, $p];
        return Native::call('rm_stats_weighted_quantile', 'io:double:data L:0 io:double:weights L:2 s O:double D', $args);
    }

    /** Weighted quantile, in the unit of the data; reorders both inputs. */
    public static function weightedQuantileF32(array &$data, array &$weights, float $p): float
    {
        $args = [&$data, &$weights, $p];
        return Native::call('rm_stats_weighted_quantile_f32', 'io:float:data L:0 io:float:weights L:2 s O:float D', $args);
    }

    /** Weighted quantile of sorted data, in the unit of the data. */
    public static function weightedQuantileSorted(array $sorted, array $weights, float $p): float
    {
        $args = [$sorted, $weights, $p];
        return Native::call('rm_stats_weighted_quantile_sorted', 'in:double:sorted L:0 in:double:weights L:2 s O:double D', $args);
    }

    /** Weighted quantile of sorted data, in the unit of the data. */
    public static function weightedQuantileSortedF32(array $sorted, array $weights, float $p): float
    {
        $args = [$sorted, $weights, $p];
        return Native::call('rm_stats_weighted_quantile_sorted_f32', 'in:float:sorted L:0 in:float:weights L:2 s O:float D', $args);
    }

    /** Weighted median, in the unit of the data; reorders both inputs. */
    public static function weightedMedian(array &$data, array &$weights): float
    {
        $args = [&$data, &$weights];
        return Native::call('rm_stats_weighted_median', 'io:double:data L:0 io:double:weights L:2 O:double D', $args);
    }

    /** Weighted median, in the unit of the data; reorders both inputs. */
    public static function weightedMedianF32(array &$data, array &$weights): float
    {
        $args = [&$data, &$weights];
        return Native::call('rm_stats_weighted_median_f32', 'io:float:data L:0 io:float:weights L:2 O:float D', $args);
    }

    /** Median absolute deviation, in the unit of the data; sorts the data in place. */
    public static function mad(array &$data, array &$scratch): float
    {
        $args = [&$data, &$scratch];
        return Native::call('rm_stats_mad', 'io:double:data L:0 io:double:scratch L:2 O:double D', $args);
    }

    /** Median absolute deviation, in the unit of the data; sorts the data in place. */
    public static function madF32(array &$data, array &$scratch): float
    {
        $args = [&$data, &$scratch];
        return Native::call('rm_stats_mad_f32', 'io:float:data L:0 io:float:scratch L:2 O:float D', $args);
    }

    /** Normal-consistent median absolute deviation, in the unit of the data; sorts the data in place. */
    public static function madNormal(array &$data, array &$scratch): float
    {
        $args = [&$data, &$scratch];
        return Native::call('rm_stats_mad_normal', 'io:double:data L:0 io:double:scratch L:2 O:double D', $args);
    }

    /** Normal-consistent median absolute deviation, in the unit of the data; sorts the data in place. */
    public static function madNormalF32(array &$data, array &$scratch): float
    {
        $args = [&$data, &$scratch];
        return Native::call('rm_stats_mad_normal_f32', 'io:float:data L:0 io:float:scratch L:2 O:float D', $args);
    }

    /** Sn scale, in the unit of the data. */
    public static function sn(array $data, array &$scratch): float
    {
        $args = [$data, &$scratch];
        return Native::call('rm_stats_sn', 'in:double:data L:0 io:double:scratch L:2 O:double D', $args);
    }

    /** Sn scale, in the unit of the data. */
    public static function snF32(array $data, array &$scratch): float
    {
        $args = [$data, &$scratch];
        return Native::call('rm_stats_sn_f32', 'in:float:data L:0 io:float:scratch L:2 O:float D', $args);
    }

    /** Qn scale, in the unit of the data. */
    public static function qn(array $data, array &$scratch): float
    {
        $args = [$data, &$scratch];
        return Native::call('rm_stats_qn', 'in:double:data L:0 io:double:scratch L:2 O:double D', $args);
    }

    /** Qn scale, in the unit of the data. */
    public static function qnF32(array $data, array &$scratch): float
    {
        $args = [$data, &$scratch];
        return Native::call('rm_stats_qn_f32', 'in:float:data L:0 io:float:scratch L:2 O:float D', $args);
    }

    /** Wilcoxon signed-rank statistic and p-value. */
    public static function wilcoxon(array $data, int $zero, int $alternative, int $method, int $continuity, array &$scratch): TestResult
    {
        $args = [$data, $zero, $alternative, $method, $continuity, &$scratch];
        return Native::call('rm_stats_wilcoxon', 'in:double:data L:0 s s s s io:double:scratch L:6 S:TestResult D', $args);
    }

    /** Wilcoxon signed-rank statistic and p-value. */
    public static function wilcoxonF32(array $data, int $zero, int $alternative, int $method, int $continuity, array &$scratch): TestResultF32
    {
        $args = [$data, $zero, $alternative, $method, $continuity, &$scratch];
        return Native::call('rm_stats_wilcoxon_f32', 'in:float:data L:0 s s s s io:float:scratch L:6 S:TestResultF32 D', $args);
    }

    /** Straight-line fit of y on x: slope, intercept, errors, r squared and slope test. */
    public static function linearFit(array $x, array $y): LineFit
    {
        $args = [$x, $y];
        return Native::call('rm_stats_linear_fit', 'in:double:x L:0 in:double:y L:2 S:LineFit D', $args);
    }

    /** Straight-line fit of y on x: slope, intercept, errors, r squared and slope test. */
    public static function linearFitF32(array $x, array $y): LineFitF32
    {
        $args = [$x, $y];
        return Native::call('rm_stats_linear_fit_f32', 'in:float:x L:0 in:float:y L:2 S:LineFitF32 D', $args);
    }

    /** Weighted straight-line fit of y on x; the weights are not negative. */
    public static function linearFitWeighted(array $x, array $y, array $weights): LineFit
    {
        $args = [$x, $y, $weights];
        return Native::call('rm_stats_linear_fit_weighted', 'in:double:x L:0 in:double:y L:2 in:double:weights L:4 S:LineFit D', $args);
    }

    /** Weighted straight-line fit of y on x; the weights are not negative. */
    public static function linearFitWeightedF32(array $x, array $y, array $weights): LineFitF32
    {
        $args = [$x, $y, $weights];
        return Native::call('rm_stats_linear_fit_weighted_f32', 'in:float:x L:0 in:float:y L:2 in:float:weights L:4 S:LineFitF32 D', $args);
    }

    /** Fit of a line through the origin: slope, error, r squared and slope test. */
    public static function linearFitOrigin(array $x, array $y): OriginFit
    {
        $args = [$x, $y];
        return Native::call('rm_stats_linear_fit_origin', 'in:double:x L:0 in:double:y L:2 S:OriginFit D', $args);
    }

    /** Fit of a line through the origin: slope, error, r squared and slope test. */
    public static function linearFitOriginF32(array $x, array $y): OriginFitF32
    {
        $args = [$x, $y];
        return Native::call('rm_stats_linear_fit_origin_f32', 'in:float:x L:0 in:float:y L:2 S:OriginFitF32 D', $args);
    }

    /** Fitted value at one x with confidence and prediction limits, in the unit of y. */
    public static function linearBand(array $x, array $y, float $at, float $level): Band
    {
        $args = [$x, $y, $at, $level];
        return Native::call('rm_stats_linear_band', 'in:double:x L:0 in:double:y L:2 s s S:Band D', $args);
    }

    /** Fitted value at one x with confidence and prediction limits, in the unit of y. */
    public static function linearBandF32(array $x, array $y, float $at, float $level): BandF32
    {
        $args = [$x, $y, $at, $level];
        return Native::call('rm_stats_linear_band_f32', 'in:float:x L:0 in:float:y L:2 s s S:BandF32 D', $args);
    }

    /** Polynomial fit in powers of x minus the center; the caller gives the work, coefficient and error buffers. */
    public static function polyFit(array $x, array $y, int $degree, float $center, array &$work, array &$coef, array &$se): FitSummary
    {
        $args = [$x, $y, $degree, $center, &$work, &$coef, &$se];
        return Native::call('rm_stats_poly_fit', 'in:double:x L:0 in:double:y L:2 s s io:double:work L:6 io:double:coef L:8 io:double:se L:10 S:FitSummary D', $args);
    }

    /** Polynomial fit in powers of x minus the center; the caller gives the work, coefficient and error buffers. */
    public static function polyFitF32(array $x, array $y, int $degree, float $center, array &$work, array &$coef, array &$se): FitSummaryF32
    {
        $args = [$x, $y, $degree, $center, &$work, &$coef, &$se];
        return Native::call('rm_stats_poly_fit_f32', 'in:float:x L:0 in:float:y L:2 s s io:float:work L:6 io:float:coef L:8 io:float:se L:10 S:FitSummaryF32 D', $args);
    }

    /** Multiple linear fit of a row-major design matrix; the caller gives the work, coefficient and error buffers. */
    public static function multiFit(array $design, int $columns, array $y, array &$work, array &$coef, array &$se): FitSummary
    {
        $args = [$design, $columns, $y, &$work, &$coef, &$se];
        return Native::call('rm_stats_multi_fit', 'in:double:design L:0 s in:double:y L:3 io:double:work L:5 io:double:coef L:7 io:double:se L:9 S:FitSummary D', $args);
    }

    /** Multiple linear fit of a row-major design matrix; the caller gives the work, coefficient and error buffers. */
    public static function multiFitF32(array $design, int $columns, array $y, array &$work, array &$coef, array &$se): FitSummaryF32
    {
        $args = [$design, $columns, $y, &$work, &$coef, &$se];
        return Native::call('rm_stats_multi_fit_f32', 'in:float:design L:0 s in:float:y L:3 io:float:work L:5 io:float:coef L:7 io:float:se L:9 S:FitSummaryF32 D', $args);
    }

    /** Theil-Sen line with a slope range at a confidence level; the work buffer is overwritten. */
    public static function theilSen(array $x, array $y, float $level, array &$work): TheilSen
    {
        $args = [$x, $y, $level, &$work];
        return Native::call('rm_stats_theil_sen', 'in:double:x L:0 in:double:y L:2 s io:double:work L:5 S:TheilSen D', $args);
    }

    /** Theil-Sen line with a slope range at a confidence level; the work buffer is overwritten. */
    public static function theilSenF32(array $x, array $y, float $level, array &$work): TheilSenF32
    {
        $args = [$x, $y, $level, &$work];
        return Native::call('rm_stats_theil_sen_f32', 'in:float:x L:0 in:float:y L:2 s io:float:work L:5 S:TheilSenF32 D', $args);
    }

    /** Histogram counts for the bin edges; inside is the number of values inside the edges. */
    public static function histogramCounts(array $data, array $edges, array &$counts, array &$inside): void
    {
        $args = [$data, $edges, &$counts, &$inside];
        Native::call('rm_stats_histogram_counts', 'in:double:data L:0 in:double:edges L:2 io:size_t:counts L:4 io:size_t:inside D', $args);
    }

    /** Histogram counts for the bin edges; inside is the number of values inside the edges. */
    public static function histogramCountsF32(array $data, array $edges, array &$counts, array &$inside): void
    {
        $args = [$data, $edges, &$counts, &$inside];
        Native::call('rm_stats_histogram_counts_f32', 'in:float:data L:0 in:float:edges L:2 io:size_t:counts L:4 io:size_t:inside D', $args);
    }

    /** Histogram density for the bin edges, in 1 per unit of the data. */
    public static function histogramDensity(array $data, array $edges, array &$counts, array &$density): void
    {
        $args = [$data, $edges, &$counts, &$density];
        Native::call('rm_stats_histogram_density', 'in:double:data L:0 in:double:edges L:2 io:size_t:counts L:4 io:double:density L:6 D', $args);
    }

    /** Histogram density for the bin edges, in 1 per unit of the data. */
    public static function histogramDensityF32(array $data, array $edges, array &$counts, array &$density): void
    {
        $args = [$data, $edges, &$counts, &$density];
        Native::call('rm_stats_histogram_density_f32', 'in:float:data L:0 in:float:edges L:2 io:size_t:counts L:4 io:float:density L:6 D', $args);
    }

    /** Histogram counts for equal bins from lo to hi; inside is the number of values inside. */
    public static function histogramEqualCounts(array $data, float $lo, float $hi, int $bins, array &$counts, array &$inside): void
    {
        $args = [$data, $lo, $hi, $bins, &$counts, &$inside];
        Native::call('rm_stats_histogram_equal_counts', 'in:double:data L:0 s s s io:size_t:counts L:5 io:size_t:inside D', $args);
    }

    /** Histogram counts for equal bins from lo to hi; inside is the number of values inside. */
    public static function histogramEqualCountsF32(array $data, float $lo, float $hi, int $bins, array &$counts, array &$inside): void
    {
        $args = [$data, $lo, $hi, $bins, &$counts, &$inside];
        Native::call('rm_stats_histogram_equal_counts_f32', 'in:float:data L:0 s s s io:size_t:counts L:5 io:size_t:inside D', $args);
    }

    /** Histogram density for equal bins from lo to hi, in 1 per unit of the data. */
    public static function histogramEqualDensity(array $data, float $lo, float $hi, int $bins, array &$counts, array &$density): void
    {
        $args = [$data, $lo, $hi, $bins, &$counts, &$density];
        Native::call('rm_stats_histogram_equal_density', 'in:double:data L:0 s s s io:size_t:counts L:5 io:double:density L:7 D', $args);
    }

    /** Histogram density for equal bins from lo to hi, in 1 per unit of the data. */
    public static function histogramEqualDensityF32(array $data, float $lo, float $hi, int $bins, array &$counts, array &$density): void
    {
        $args = [$data, $lo, $hi, $bins, &$counts, &$density];
        Native::call('rm_stats_histogram_equal_density_f32', 'in:float:data L:0 s s s io:size_t:counts L:5 io:float:density L:7 D', $args);
    }

    /** Weighted histogram sums; the result is the total weight inside the edges. */
    public static function histogramWeighted(array $data, array $weights, array $edges, array &$sums): float
    {
        $args = [$data, $weights, $edges, &$sums];
        return Native::call('rm_stats_histogram_weighted', 'in:double:data L:0 in:double:weights L:2 in:double:edges L:4 io:double:sums L:6 O:double D', $args);
    }

    /** Weighted histogram sums; the result is the total weight inside the edges. */
    public static function histogramWeightedF32(array $data, array $weights, array $edges, array &$sums): float
    {
        $args = [$data, $weights, $edges, &$sums];
        return Native::call('rm_stats_histogram_weighted_f32', 'in:float:data L:0 in:float:weights L:2 in:float:edges L:4 io:float:sums L:6 O:float D', $args);
    }

    /** Weighted histogram density for the bin edges, in 1 per unit of the data. */
    public static function histogramWeightedDensity(array $data, array $weights, array $edges, array &$density): void
    {
        $args = [$data, $weights, $edges, &$density];
        Native::call('rm_stats_histogram_weighted_density', 'in:double:data L:0 in:double:weights L:2 in:double:edges L:4 io:double:density L:6 D', $args);
    }

    /** Weighted histogram density for the bin edges, in 1 per unit of the data. */
    public static function histogramWeightedDensityF32(array $data, array $weights, array $edges, array &$density): void
    {
        $args = [$data, $weights, $edges, &$density];
        Native::call('rm_stats_histogram_weighted_density_f32', 'in:float:data L:0 in:float:weights L:2 in:float:edges L:4 io:float:density L:6 D', $args);
    }

    /** Sturges bin width, in the unit of the data. */
    public static function binWidthSturges(array $data): float
    {
        $args = [$data];
        return Native::call('rm_stats_bin_width_sturges', 'in:double:data L:0 O:double D', $args);
    }

    /** Sturges bin width, in the unit of the data. */
    public static function binWidthSturgesF32(array $data): float
    {
        $args = [$data];
        return Native::call('rm_stats_bin_width_sturges_f32', 'in:float:data L:0 O:float D', $args);
    }

    /** Scott bin width, in the unit of the data. */
    public static function binWidthScott(array $data): float
    {
        $args = [$data];
        return Native::call('rm_stats_bin_width_scott', 'in:double:data L:0 O:double D', $args);
    }

    /** Scott bin width, in the unit of the data. */
    public static function binWidthScottF32(array $data): float
    {
        $args = [$data];
        return Native::call('rm_stats_bin_width_scott_f32', 'in:float:data L:0 O:float D', $args);
    }

    /** Freedman-Diaconis bin width, in the unit of the data; sorts the data in place. */
    public static function binWidthFreedmanDiaconis(array &$data): float
    {
        $args = [&$data];
        return Native::call('rm_stats_bin_width_freedman_diaconis', 'io:double:data L:0 O:double D', $args);
    }

    /** Freedman-Diaconis bin width, in the unit of the data; sorts the data in place. */
    public static function binWidthFreedmanDiaconisF32(array &$data): float
    {
        $args = [&$data];
        return Native::call('rm_stats_bin_width_freedman_diaconis_f32', 'io:float:data L:0 O:float D', $args);
    }

    /** Scott kernel bandwidth, in the unit of the data. */
    public static function bandwidthScott(array $data): float
    {
        $args = [$data];
        return Native::call('rm_stats_bandwidth_scott', 'in:double:data L:0 O:double D', $args);
    }

    /** Scott kernel bandwidth, in the unit of the data. */
    public static function bandwidthScottF32(array $data): float
    {
        $args = [$data];
        return Native::call('rm_stats_bandwidth_scott_f32', 'in:float:data L:0 O:float D', $args);
    }

    /** Silverman kernel bandwidth, in the unit of the data. */
    public static function bandwidthSilverman(array $data): float
    {
        $args = [$data];
        return Native::call('rm_stats_bandwidth_silverman', 'in:double:data L:0 O:double D', $args);
    }

    /** Silverman kernel bandwidth, in the unit of the data. */
    public static function bandwidthSilvermanF32(array $data): float
    {
        $args = [$data];
        return Native::call('rm_stats_bandwidth_silverman_f32', 'in:float:data L:0 O:float D', $args);
    }

    /** Gaussian kernel density at one point, in 1 per unit of the data. */
    public static function kdeGaussian(array $data, float $bandwidth, float $at): float
    {
        $args = [$data, $bandwidth, $at];
        return Native::call('rm_stats_kde_gaussian', 'in:double:data L:0 s s O:double D', $args);
    }

    /** Gaussian kernel density at one point, in 1 per unit of the data. */
    public static function kdeGaussianF32(array $data, float $bandwidth, float $at): float
    {
        $args = [$data, $bandwidth, $at];
        return Native::call('rm_stats_kde_gaussian_f32', 'in:float:data L:0 s s O:float D', $args);
    }

    /** Gaussian kernel cumulative distribution at one point, unitless. */
    public static function kdeGaussianCdf(array $data, float $bandwidth, float $at): float
    {
        $args = [$data, $bandwidth, $at];
        return Native::call('rm_stats_kde_gaussian_cdf', 'in:double:data L:0 s s O:double D', $args);
    }

    /** Gaussian kernel cumulative distribution at one point, unitless. */
    public static function kdeGaussianCdfF32(array $data, float $bandwidth, float $at): float
    {
        $args = [$data, $bandwidth, $at];
        return Native::call('rm_stats_kde_gaussian_cdf_f32', 'in:float:data L:0 s s O:float D', $args);
    }

    /** Biased autocovariance for lags 0 to `max_lag`, in the squared unit of the data. */
    public static function autocovarianceBiased(array $data, int $maxLag, array &$out): void
    {
        $args = [$data, $maxLag, &$out];
        Native::call('rm_stats_autocovariance_biased', 'in:double:data L:0 s io:double:out L:3 D', $args);
    }

    /** Biased autocovariance for lags 0 to `max_lag`, in the squared unit of the data. */
    public static function autocovarianceBiasedF32(array $data, int $maxLag, array &$out): void
    {
        $args = [$data, $maxLag, &$out];
        Native::call('rm_stats_autocovariance_biased_f32', 'in:float:data L:0 s io:float:out L:3 D', $args);
    }

    /** Unbiased autocovariance for lags 0 to `max_lag`, in the squared unit of the data. */
    public static function autocovarianceUnbiased(array $data, int $maxLag, array &$out): void
    {
        $args = [$data, $maxLag, &$out];
        Native::call('rm_stats_autocovariance_unbiased', 'in:double:data L:0 s io:double:out L:3 D', $args);
    }

    /** Unbiased autocovariance for lags 0 to `max_lag`, in the squared unit of the data. */
    public static function autocovarianceUnbiasedF32(array $data, int $maxLag, array &$out): void
    {
        $args = [$data, $maxLag, &$out];
        Native::call('rm_stats_autocovariance_unbiased_f32', 'in:float:data L:0 s io:float:out L:3 D', $args);
    }

    /** Biased autocorrelation for lags 0 to `max_lag`, unitless. */
    public static function autocorrelationBiased(array $data, int $maxLag, array &$out): void
    {
        $args = [$data, $maxLag, &$out];
        Native::call('rm_stats_autocorrelation_biased', 'in:double:data L:0 s io:double:out L:3 D', $args);
    }

    /** Biased autocorrelation for lags 0 to `max_lag`, unitless. */
    public static function autocorrelationBiasedF32(array $data, int $maxLag, array &$out): void
    {
        $args = [$data, $maxLag, &$out];
        Native::call('rm_stats_autocorrelation_biased_f32', 'in:float:data L:0 s io:float:out L:3 D', $args);
    }

    /** Unbiased autocorrelation for lags 0 to `max_lag`, unitless. */
    public static function autocorrelationUnbiased(array $data, int $maxLag, array &$out): void
    {
        $args = [$data, $maxLag, &$out];
        Native::call('rm_stats_autocorrelation_unbiased', 'in:double:data L:0 s io:double:out L:3 D', $args);
    }

    /** Unbiased autocorrelation for lags 0 to `max_lag`, unitless. */
    public static function autocorrelationUnbiasedF32(array $data, int $maxLag, array &$out): void
    {
        $args = [$data, $maxLag, &$out];
        Native::call('rm_stats_autocorrelation_unbiased_f32', 'in:float:data L:0 s io:float:out L:3 D', $args);
    }

    /** Ljung-Box statistic for lags 1 to `max_lag`, unitless. */
    public static function ljungBox(array $data, int $maxLag): float
    {
        $args = [$data, $maxLag];
        return Native::call('rm_stats_ljung_box', 'in:double:data L:0 s O:double D', $args);
    }

    /** Ljung-Box statistic for lags 1 to `max_lag`, unitless. */
    public static function ljungBoxF32(array $data, int $maxLag): float
    {
        $args = [$data, $maxLag];
        return Native::call('rm_stats_ljung_box_f32', 'in:float:data L:0 s O:float D', $args);
    }

    /** Start a running mean, variance, skewness and kurtosis. Call it before the first push. */
    public static function runningMomentsInit(): State
    {
        $args = [];
        return Native::call('rm_stats_running_moments_init', 'N:RmStatsMoments D', $args);
    }

    /** Start a running mean, variance, skewness and kurtosis. Call it before the first push. */
    public static function runningMomentsInitF32(): State
    {
        $args = [];
        return Native::call('rm_stats_running_moments_init_f32', 'N:RmStatsMomentsF32 D', $args);
    }

    /** Add one finite value, in the unit of the data. */
    public static function runningMomentsPush(State $state, float $x): void
    {
        $args = [$state, $x];
        Native::call('rm_stats_running_moments_push', 'st s D', $args);
    }

    /** Add one finite value, in the unit of the data. */
    public static function runningMomentsPushF32(State $state, float $x): void
    {
        $args = [$state, $x];
        Native::call('rm_stats_running_moments_push_f32', 'st s D', $args);
    }

    /** Add `data_len` finite values in order. A failing value stops the call; earlier values stay in the state. */
    public static function runningMomentsPushArray(State $state, array $data): void
    {
        $args = [$state, $data];
        Native::call('rm_stats_running_moments_push_array', 'st in:double:data L:1 D', $args);
    }

    /** Add `data_len` finite values in order. A failing value stops the call; earlier values stay in the state. */
    public static function runningMomentsPushArrayF32(State $state, array $data): void
    {
        $args = [$state, $data];
        Native::call('rm_stats_running_moments_push_array_f32', 'st in:float:data L:1 D', $args);
    }

    /** Merge the state `other` into `state`, as if its values had been pushed. */
    public static function runningMomentsMerge(State $state, State $other): void
    {
        $args = [$state, $other];
        Native::call('rm_stats_running_moments_merge', 'st st D', $args);
    }

    /** Merge the state `other` into `state`, as if its values had been pushed. */
    public static function runningMomentsMergeF32(State $state, State $other): void
    {
        $args = [$state, $other];
        Native::call('rm_stats_running_moments_merge_f32', 'st st D', $args);
    }

    /** Number of values pushed. */
    public static function runningMomentsCount(State $state): int
    {
        $args = [$state];
        return Native::call('rm_stats_running_moments_count', 'st O:uint64_t D', $args);
    }

    /** Number of values pushed. */
    public static function runningMomentsCountF32(State $state): int
    {
        $args = [$state];
        return Native::call('rm_stats_running_moments_count_f32', 'st O:uint64_t D', $args);
    }

    /** Mean, in the unit of the data. */
    public static function runningMomentsMean(State $state): float
    {
        $args = [$state];
        return Native::call('rm_stats_running_moments_mean', 'st O:double D', $args);
    }

    /** Mean, in the unit of the data. */
    public static function runningMomentsMeanF32(State $state): float
    {
        $args = [$state];
        return Native::call('rm_stats_running_moments_mean_f32', 'st O:float D', $args);
    }

    /** Sample variance (divisor n - 1), in the squared unit. */
    public static function runningMomentsVariance(State $state): float
    {
        $args = [$state];
        return Native::call('rm_stats_running_moments_variance', 'st O:double D', $args);
    }

    /** Sample variance (divisor n - 1), in the squared unit. */
    public static function runningMomentsVarianceF32(State $state): float
    {
        $args = [$state];
        return Native::call('rm_stats_running_moments_variance_f32', 'st O:float D', $args);
    }

    /** Population variance (divisor n), in the squared unit. */
    public static function runningMomentsVariancePopulation(State $state): float
    {
        $args = [$state];
        return Native::call('rm_stats_running_moments_variance_population', 'st O:double D', $args);
    }

    /** Population variance (divisor n), in the squared unit. */
    public static function runningMomentsVariancePopulationF32(State $state): float
    {
        $args = [$state];
        return Native::call('rm_stats_running_moments_variance_population_f32', 'st O:float D', $args);
    }

    /** Sample standard deviation, in the unit of the data. */
    public static function runningMomentsStandardDeviation(State $state): float
    {
        $args = [$state];
        return Native::call('rm_stats_running_moments_standard_deviation', 'st O:double D', $args);
    }

    /** Sample standard deviation, in the unit of the data. */
    public static function runningMomentsStandardDeviationF32(State $state): float
    {
        $args = [$state];
        return Native::call('rm_stats_running_moments_standard_deviation_f32', 'st O:float D', $args);
    }

    /** Standard error of the mean, in the unit of the data. */
    public static function runningMomentsStandardError(State $state): float
    {
        $args = [$state];
        return Native::call('rm_stats_running_moments_standard_error', 'st O:double D', $args);
    }

    /** Standard error of the mean, in the unit of the data. */
    public static function runningMomentsStandardErrorF32(State $state): float
    {
        $args = [$state];
        return Native::call('rm_stats_running_moments_standard_error_f32', 'st O:float D', $args);
    }

    /** Smallest value, in the unit of the data. */
    public static function runningMomentsMin(State $state): float
    {
        $args = [$state];
        return Native::call('rm_stats_running_moments_min', 'st O:double D', $args);
    }

    /** Smallest value, in the unit of the data. */
    public static function runningMomentsMinF32(State $state): float
    {
        $args = [$state];
        return Native::call('rm_stats_running_moments_min_f32', 'st O:float D', $args);
    }

    /** Largest value, in the unit of the data. */
    public static function runningMomentsMax(State $state): float
    {
        $args = [$state];
        return Native::call('rm_stats_running_moments_max', 'st O:double D', $args);
    }

    /** Largest value, in the unit of the data. */
    public static function runningMomentsMaxF32(State $state): float
    {
        $args = [$state];
        return Native::call('rm_stats_running_moments_max_f32', 'st O:float D', $args);
    }

    /** Skewness of the stream, unitless; `bias` 0 is biased, 1 is corrected. */
    public static function runningMomentsSkewness(State $state, int $bias): float
    {
        $args = [$state, $bias];
        return Native::call('rm_stats_running_moments_skewness', 'st s O:double D', $args);
    }

    /** Skewness of the stream, unitless; `bias` 0 is biased, 1 is corrected. */
    public static function runningMomentsSkewnessF32(State $state, int $bias): float
    {
        $args = [$state, $bias];
        return Native::call('rm_stats_running_moments_skewness_f32', 'st s O:float D', $args);
    }

    /** Excess kurtosis of the stream, unitless; `bias` 0 is biased, 1 is corrected. */
    public static function runningMomentsKurtosis(State $state, int $bias): float
    {
        $args = [$state, $bias];
        return Native::call('rm_stats_running_moments_kurtosis', 'st s O:double D', $args);
    }

    /** Excess kurtosis of the stream, unitless; `bias` 0 is biased, 1 is corrected. */
    public static function runningMomentsKurtosisF32(State $state, int $bias): float
    {
        $args = [$state, $bias];
        return Native::call('rm_stats_running_moments_kurtosis_f32', 'st s O:float D', $args);
    }

    /** Start a running weighted mean and variance. Call it before the first push. */
    public static function runningWeightedInit(): State
    {
        $args = [];
        return Native::call('rm_stats_running_weighted_init', 'N:RmStatsWeighted D', $args);
    }

    /** Start a running weighted mean and variance. Call it before the first push. */
    public static function runningWeightedInitF32(): State
    {
        $args = [];
        return Native::call('rm_stats_running_weighted_init_f32', 'N:RmStatsWeightedF32 D', $args);
    }

    /** Add one finite value with a finite weight above or equal to zero. */
    public static function runningWeightedPush(State $state, float $x, float $w): void
    {
        $args = [$state, $x, $w];
        Native::call('rm_stats_running_weighted_push', 'st s s D', $args);
    }

    /** Add one finite value with a finite weight above or equal to zero. */
    public static function runningWeightedPushF32(State $state, float $x, float $w): void
    {
        $args = [$state, $x, $w];
        Native::call('rm_stats_running_weighted_push_f32', 'st s s D', $args);
    }

    /** Add `x_len` values with their weights; the two lengths must be equal. */
    public static function runningWeightedPushArray(State $state, array $x, array $w): void
    {
        $args = [$state, $x, $w];
        Native::call('rm_stats_running_weighted_push_array', 'st in:double:x L:1 in:double:w L:3 D', $args);
    }

    /** Add `x_len` values with their weights; the two lengths must be equal. */
    public static function runningWeightedPushArrayF32(State $state, array $x, array $w): void
    {
        $args = [$state, $x, $w];
        Native::call('rm_stats_running_weighted_push_array_f32', 'st in:float:x L:1 in:float:w L:3 D', $args);
    }

    /** Merge the state `other` into `state`. */
    public static function runningWeightedMerge(State $state, State $other): void
    {
        $args = [$state, $other];
        Native::call('rm_stats_running_weighted_merge', 'st st D', $args);
    }

    /** Merge the state `other` into `state`. */
    public static function runningWeightedMergeF32(State $state, State $other): void
    {
        $args = [$state, $other];
        Native::call('rm_stats_running_weighted_merge_f32', 'st st D', $args);
    }

    /** Number of values pushed. */
    public static function runningWeightedCount(State $state): int
    {
        $args = [$state];
        return Native::call('rm_stats_running_weighted_count', 'st O:uint64_t D', $args);
    }

    /** Number of values pushed. */
    public static function runningWeightedCountF32(State $state): int
    {
        $args = [$state];
        return Native::call('rm_stats_running_weighted_count_f32', 'st O:uint64_t D', $args);
    }

    /** Sum of the weights. */
    public static function runningWeightedSumOfWeights(State $state): float
    {
        $args = [$state];
        return Native::call('rm_stats_running_weighted_sum_of_weights', 'st O:double D', $args);
    }

    /** Sum of the weights. */
    public static function runningWeightedSumOfWeightsF32(State $state): float
    {
        $args = [$state];
        return Native::call('rm_stats_running_weighted_sum_of_weights_f32', 'st O:float D', $args);
    }

    /** Weighted mean, in the unit of the data. */
    public static function runningWeightedMean(State $state): float
    {
        $args = [$state];
        return Native::call('rm_stats_running_weighted_mean', 'st O:double D', $args);
    }

    /** Weighted mean, in the unit of the data. */
    public static function runningWeightedMeanF32(State $state): float
    {
        $args = [$state];
        return Native::call('rm_stats_running_weighted_mean_f32', 'st O:float D', $args);
    }

    /** Weighted variance (weighted sum divided by the sum of weights), in the squared unit. */
    public static function runningWeightedVariance(State $state): float
    {
        $args = [$state];
        return Native::call('rm_stats_running_weighted_variance', 'st O:double D', $args);
    }

    /** Weighted variance (weighted sum divided by the sum of weights), in the squared unit. */
    public static function runningWeightedVarianceF32(State $state): float
    {
        $args = [$state];
        return Native::call('rm_stats_running_weighted_variance_f32', 'st O:float D', $args);
    }

    /** Start a running covariance and correlation of pairs. Call it before the first push. */
    public static function runningCovarianceInit(): State
    {
        $args = [];
        return Native::call('rm_stats_running_covariance_init', 'N:RmStatsCovariance D', $args);
    }

    /** Start a running covariance and correlation of pairs. Call it before the first push. */
    public static function runningCovarianceInitF32(): State
    {
        $args = [];
        return Native::call('rm_stats_running_covariance_init_f32', 'N:RmStatsCovarianceF32 D', $args);
    }

    /** Add one pair of finite values. */
    public static function runningCovariancePush(State $state, float $x, float $y): void
    {
        $args = [$state, $x, $y];
        Native::call('rm_stats_running_covariance_push', 'st s s D', $args);
    }

    /** Add one pair of finite values. */
    public static function runningCovariancePushF32(State $state, float $x, float $y): void
    {
        $args = [$state, $x, $y];
        Native::call('rm_stats_running_covariance_push_f32', 'st s s D', $args);
    }

    /** Add `x_len` pairs; the two lengths must be equal. */
    public static function runningCovariancePushArray(State $state, array $x, array $y): void
    {
        $args = [$state, $x, $y];
        Native::call('rm_stats_running_covariance_push_array', 'st in:double:x L:1 in:double:y L:3 D', $args);
    }

    /** Add `x_len` pairs; the two lengths must be equal. */
    public static function runningCovariancePushArrayF32(State $state, array $x, array $y): void
    {
        $args = [$state, $x, $y];
        Native::call('rm_stats_running_covariance_push_array_f32', 'st in:float:x L:1 in:float:y L:3 D', $args);
    }

    /** Merge the state `other` into `state`. */
    public static function runningCovarianceMerge(State $state, State $other): void
    {
        $args = [$state, $other];
        Native::call('rm_stats_running_covariance_merge', 'st st D', $args);
    }

    /** Merge the state `other` into `state`. */
    public static function runningCovarianceMergeF32(State $state, State $other): void
    {
        $args = [$state, $other];
        Native::call('rm_stats_running_covariance_merge_f32', 'st st D', $args);
    }

    /** Number of pairs pushed. */
    public static function runningCovarianceCount(State $state): int
    {
        $args = [$state];
        return Native::call('rm_stats_running_covariance_count', 'st O:uint64_t D', $args);
    }

    /** Number of pairs pushed. */
    public static function runningCovarianceCountF32(State $state): int
    {
        $args = [$state];
        return Native::call('rm_stats_running_covariance_count_f32', 'st O:uint64_t D', $args);
    }

    /** Sample covariance, in the product of the units of x and y. */
    public static function runningCovarianceCovariance(State $state): float
    {
        $args = [$state];
        return Native::call('rm_stats_running_covariance_covariance', 'st O:double D', $args);
    }

    /** Sample covariance, in the product of the units of x and y. */
    public static function runningCovarianceCovarianceF32(State $state): float
    {
        $args = [$state];
        return Native::call('rm_stats_running_covariance_covariance_f32', 'st O:float D', $args);
    }

    /** Pearson correlation of the pairs, unitless. */
    public static function runningCovarianceCorrelation(State $state): float
    {
        $args = [$state];
        return Native::call('rm_stats_running_covariance_correlation', 'st O:double D', $args);
    }

    /** Pearson correlation of the pairs, unitless. */
    public static function runningCovarianceCorrelationF32(State $state): float
    {
        $args = [$state];
        return Native::call('rm_stats_running_covariance_correlation_f32', 'st O:float D', $args);
    }

    /** Least squares slope of y on x, in the unit of y per unit of x. */
    public static function runningCovarianceSlope(State $state): float
    {
        $args = [$state];
        return Native::call('rm_stats_running_covariance_slope', 'st O:double D', $args);
    }

    /** Least squares slope of y on x, in the unit of y per unit of x. */
    public static function runningCovarianceSlopeF32(State $state): float
    {
        $args = [$state];
        return Native::call('rm_stats_running_covariance_slope_f32', 'st O:float D', $args);
    }

    /** Least squares intercept of y on x, in the unit of y. */
    public static function runningCovarianceIntercept(State $state): float
    {
        $args = [$state];
        return Native::call('rm_stats_running_covariance_intercept', 'st O:double D', $args);
    }

    /** Least squares intercept of y on x, in the unit of y. */
    public static function runningCovarianceInterceptF32(State $state): float
    {
        $args = [$state];
        return Native::call('rm_stats_running_covariance_intercept_f32', 'st O:float D', $args);
    }

    /** Start an exponentially weighted mean and variance with the smoothing factor `alpha`, above 0 and at most 1. */
    public static function exponentialMomentsInit(float $alpha): State
    {
        $args = [$alpha];
        return Native::call('rm_stats_exponential_moments_init', 'N:RmStatsExponential s D', $args);
    }

    /** Start an exponentially weighted mean and variance with the smoothing factor `alpha`, above 0 and at most 1. */
    public static function exponentialMomentsInitF32(float $alpha): State
    {
        $args = [$alpha];
        return Native::call('rm_stats_exponential_moments_init_f32', 'N:RmStatsExponentialF32 s D', $args);
    }

    /** Add one finite value. */
    public static function exponentialMomentsPush(State $state, float $x): void
    {
        $args = [$state, $x];
        Native::call('rm_stats_exponential_moments_push', 'st s D', $args);
    }

    /** Add one finite value. */
    public static function exponentialMomentsPushF32(State $state, float $x): void
    {
        $args = [$state, $x];
        Native::call('rm_stats_exponential_moments_push_f32', 'st s D', $args);
    }

    /** Add `data_len` finite values in order. */
    public static function exponentialMomentsPushArray(State $state, array $data): void
    {
        $args = [$state, $data];
        Native::call('rm_stats_exponential_moments_push_array', 'st in:double:data L:1 D', $args);
    }

    /** Add `data_len` finite values in order. */
    public static function exponentialMomentsPushArrayF32(State $state, array $data): void
    {
        $args = [$state, $data];
        Native::call('rm_stats_exponential_moments_push_array_f32', 'st in:float:data L:1 D', $args);
    }

    /** Number of values pushed. */
    public static function exponentialMomentsCount(State $state): int
    {
        $args = [$state];
        return Native::call('rm_stats_exponential_moments_count', 'st O:uint64_t D', $args);
    }

    /** Number of values pushed. */
    public static function exponentialMomentsCountF32(State $state): int
    {
        $args = [$state];
        return Native::call('rm_stats_exponential_moments_count_f32', 'st O:uint64_t D', $args);
    }

    /** Exponentially weighted mean, in the unit of the data. */
    public static function exponentialMomentsMean(State $state): float
    {
        $args = [$state];
        return Native::call('rm_stats_exponential_moments_mean', 'st O:double D', $args);
    }

    /** Exponentially weighted mean, in the unit of the data. */
    public static function exponentialMomentsMeanF32(State $state): float
    {
        $args = [$state];
        return Native::call('rm_stats_exponential_moments_mean_f32', 'st O:float D', $args);
    }

    /** Exponentially weighted variance, in the squared unit. */
    public static function exponentialMomentsVariance(State $state): float
    {
        $args = [$state];
        return Native::call('rm_stats_exponential_moments_variance', 'st O:double D', $args);
    }

    /** Exponentially weighted variance, in the squared unit. */
    public static function exponentialMomentsVarianceF32(State $state): float
    {
        $args = [$state];
        return Native::call('rm_stats_exponential_moments_variance_f32', 'st O:float D', $args);
    }

    /** Exponentially weighted standard deviation, in the unit of the data. */
    public static function exponentialMomentsStandardDeviation(State $state): float
    {
        $args = [$state];
        return Native::call('rm_stats_exponential_moments_standard_deviation', 'st O:double D', $args);
    }

    /** Exponentially weighted standard deviation, in the unit of the data. */
    public static function exponentialMomentsStandardDeviationF32(State $state): float
    {
        $args = [$state];
        return Native::call('rm_stats_exponential_moments_standard_deviation_f32', 'st O:float D', $args);
    }

    /** Start a running histogram with bin `edges` (strictly increasing, `edges_len` = `counts_len` + 1). The state keeps both pointers: do not free or change the buffers until the last call. `counts` receives the count of each bin. */
    public static function runningHistogramInit(array $edges, array &$counts): State
    {
        $args = [$edges, &$counts];
        return Native::call('rm_stats_running_histogram_init', 'N:RmStatsHistogram in:double:edges L:1 io:uint64_t:counts L:3 D', $args);
    }

    /** Start a running histogram with bin `edges` (strictly increasing, `edges_len` = `counts_len` + 1). The state keeps both pointers: do not free or change the buffers until the last call. `counts` receives the count of each bin. */
    public static function runningHistogramInitF32(array $edges, array &$counts): State
    {
        $args = [$edges, &$counts];
        return Native::call('rm_stats_running_histogram_init_f32', 'N:RmStatsHistogramF32 in:float:edges L:1 io:uint64_t:counts L:3 D', $args);
    }

    /** Add `data_len` finite values to the histogram. A failing value stops the call before any change. */
    public static function runningHistogramPushArray(State $state, array $data): void
    {
        $args = [$state, $data];
        Native::call('rm_stats_running_histogram_push_array', 'st in:double:data L:1 D', $args);
    }

    /** Add `data_len` finite values to the histogram. A failing value stops the call before any change. */
    public static function runningHistogramPushArrayF32(State $state, array $data): void
    {
        $args = [$state, $data];
        Native::call('rm_stats_running_histogram_push_array_f32', 'st in:float:data L:1 D', $args);
    }

    /** Add the finite values of `data_len` values to the histogram; `skipped` is the number of values that were not finite. */
    public static function runningHistogramPushArraySkipping(State $state, array $data, array &$skipped): void
    {
        $args = [$state, $data, &$skipped];
        Native::call('rm_stats_running_histogram_push_array_skipping', 'st in:double:data L:1 io:size_t:skipped D', $args);
    }

    /** Add the finite values of `data_len` values to the histogram; `skipped` is the number of values that were not finite. */
    public static function runningHistogramPushArraySkippingF32(State $state, array $data, array &$skipped): void
    {
        $args = [$state, $data, &$skipped];
        Native::call('rm_stats_running_histogram_push_array_skipping_f32', 'st in:float:data L:1 io:size_t:skipped D', $args);
    }

    /** Merge the histogram `other` into `state`; the edges must be equal. */
    public static function runningHistogramMerge(State $state, State $other): void
    {
        $args = [$state, $other];
        Native::call('rm_stats_running_histogram_merge', 'st st D', $args);
    }

    /** Merge the histogram `other` into `state`; the edges must be equal. */
    public static function runningHistogramMergeF32(State $state, State $other): void
    {
        $args = [$state, $other];
        Native::call('rm_stats_running_histogram_merge_f32', 'st st D', $args);
    }

    /** Bin that holds the quantile `q` in [0, 1]: its lower and upper edge, in the unit of the data. */
    public static function runningHistogramQuantileBins(State $state, float $q): Interval
    {
        $args = [$state, $q];
        return Native::call('rm_stats_running_histogram_quantile_bins', 'st s S:Interval D', $args);
    }

    /** Bin that holds the quantile `q` in [0, 1]: its lower and upper edge, in the unit of the data. */
    public static function runningHistogramQuantileBinsF32(State $state, float $q): IntervalF32
    {
        $args = [$state, $q];
        return Native::call('rm_stats_running_histogram_quantile_bins_f32', 'st s S:IntervalF32 D', $args);
    }

    /** Start a running quantile sketch with a relative error in (0, 1) and the smallest absolute value `min_abs` above 0; `pos` and `neg` are count buffers of the same length. The state keeps both pointers: do not free or change the buffers until the last call. */
    public static function runningSketchInit(float $relativeError, float $minAbs, array &$pos, array &$neg): State
    {
        $args = [$relativeError, $minAbs, &$pos, &$neg];
        return Native::call('rm_stats_running_sketch_init', 'N:RmStatsSketch s s io:uint64_t:pos L:3 io:uint64_t:neg L:5 D', $args);
    }

    /** Start a running quantile sketch with a relative error in (0, 1) and the smallest absolute value `min_abs` above 0; `pos` and `neg` are count buffers of the same length. The state keeps both pointers: do not free or change the buffers until the last call. */
    public static function runningSketchInitF32(float $relativeError, float $minAbs, array &$pos, array &$neg): State
    {
        $args = [$relativeError, $minAbs, &$pos, &$neg];
        return Native::call('rm_stats_running_sketch_init_f32', 'N:RmStatsSketchF32 s s io:uint64_t:pos L:3 io:uint64_t:neg L:5 D', $args);
    }

    /** Add `data_len` finite values to the sketch. A failing value stops the call before any change. */
    public static function runningSketchPushArray(State $state, array $data): void
    {
        $args = [$state, $data];
        Native::call('rm_stats_running_sketch_push_array', 'st in:double:data L:1 D', $args);
    }

    /** Add `data_len` finite values to the sketch. A failing value stops the call before any change. */
    public static function runningSketchPushArrayF32(State $state, array $data): void
    {
        $args = [$state, $data];
        Native::call('rm_stats_running_sketch_push_array_f32', 'st in:float:data L:1 D', $args);
    }

    /** Add the finite values of `data_len` values to the sketch; `skipped` is the number of values that were not finite. */
    public static function runningSketchPushArraySkipping(State $state, array $data, array &$skipped): void
    {
        $args = [$state, $data, &$skipped];
        Native::call('rm_stats_running_sketch_push_array_skipping', 'st in:double:data L:1 io:size_t:skipped D', $args);
    }

    /** Add the finite values of `data_len` values to the sketch; `skipped` is the number of values that were not finite. */
    public static function runningSketchPushArraySkippingF32(State $state, array $data, array &$skipped): void
    {
        $args = [$state, $data, &$skipped];
        Native::call('rm_stats_running_sketch_push_array_skipping_f32', 'st in:float:data L:1 io:size_t:skipped D', $args);
    }

    /** Merge the sketch `other` into `state`; the error, range and length must be equal. */
    public static function runningSketchMerge(State $state, State $other): void
    {
        $args = [$state, $other];
        Native::call('rm_stats_running_sketch_merge', 'st st D', $args);
    }

    /** Merge the sketch `other` into `state`; the error, range and length must be equal. */
    public static function runningSketchMergeF32(State $state, State $other): void
    {
        $args = [$state, $other];
        Native::call('rm_stats_running_sketch_merge_f32', 'st st D', $args);
    }

    /** Quantile `q` in [0, 1] of the values: the value, and whether the relative error bound holds for it. */
    public static function runningSketchQuantile(State $state, float $q): SketchQuantile
    {
        $args = [$state, $q];
        return Native::call('rm_stats_running_sketch_quantile', 'st s S:SketchQuantile D', $args);
    }

    /** Quantile `q` in [0, 1] of the values: the value, and whether the relative error bound holds for it. */
    public static function runningSketchQuantileF32(State $state, float $q): SketchQuantileF32
    {
        $args = [$state, $q];
        return Native::call('rm_stats_running_sketch_quantile_f32', 'st s S:SketchQuantileF32 D', $args);
    }

    /** One-sample t test of a mean against mu0; confidence is a fraction. */
    public static function tTestOneSample(array $x, float $mu0, float $confidence): TTestResult
    {
        $args = [$x, $mu0, $confidence];
        return Native::call('rm_stats_t_test_one_sample', 'in:double:x L:0 s s S:TTestResult D', $args);
    }

    /** One-sample t test of a mean against mu0; confidence is a fraction. */
    public static function tTestOneSampleF32(array $x, float $mu0, float $confidence): TTestResultF32
    {
        $args = [$x, $mu0, $confidence];
        return Native::call('rm_stats_t_test_one_sample_f32', 'in:float:x L:0 s s S:TTestResultF32 D', $args);
    }

    /** Two-sample t test; variances 0 pooled, 1 Welch; confidence is a fraction. */
    public static function tTestTwoSample(array $x, array $y, int $variances, float $confidence): TTestResult
    {
        $args = [$x, $y, $variances, $confidence];
        return Native::call('rm_stats_t_test_two_sample', 'in:double:x L:0 in:double:y L:2 s s S:TTestResult D', $args);
    }

    /** Two-sample t test; variances 0 pooled, 1 Welch; confidence is a fraction. */
    public static function tTestTwoSampleF32(array $x, array $y, int $variances, float $confidence): TTestResultF32
    {
        $args = [$x, $y, $variances, $confidence];
        return Native::call('rm_stats_t_test_two_sample_f32', 'in:float:x L:0 in:float:y L:2 s s S:TTestResultF32 D', $args);
    }

    /** Paired t test of x minus y; confidence is a fraction. */
    public static function tTestPaired(array $x, array $y, float $confidence): TTestResult
    {
        $args = [$x, $y, $confidence];
        return Native::call('rm_stats_t_test_paired', 'in:double:x L:0 in:double:y L:2 s S:TTestResult D', $args);
    }

    /** Paired t test of x minus y; confidence is a fraction. */
    public static function tTestPairedF32(array $x, array $y, float $confidence): TTestResultF32
    {
        $args = [$x, $y, $confidence];
        return Native::call('rm_stats_t_test_paired_f32', 'in:float:x L:0 in:float:y L:2 s S:TTestResultF32 D', $args);
    }

    /** One-sample t test from the mean, standard deviation and count. */
    public static function tTestOneSampleFromSummary(float $mean, float $sd, int $n, float $mu0, float $confidence): TTestResult
    {
        $args = [$mean, $sd, $n, $mu0, $confidence];
        return Native::call('rm_stats_t_test_one_sample_from_summary', 's s s s s S:TTestResult D', $args);
    }

    /** One-sample t test from the mean, standard deviation and count. */
    public static function tTestOneSampleFromSummaryF32(float $mean, float $sd, int $n, float $mu0, float $confidence): TTestResultF32
    {
        $args = [$mean, $sd, $n, $mu0, $confidence];
        return Native::call('rm_stats_t_test_one_sample_from_summary_f32', 's s s s s S:TTestResultF32 D', $args);
    }

    /** Two-sample t test from the means, standard deviations and counts. */
    public static function tTestTwoSampleFromSummary(float $mean1, float $sd1, int $n1, float $mean2, float $sd2, int $n2, int $variances, float $confidence): TTestResult
    {
        $args = [$mean1, $sd1, $n1, $mean2, $sd2, $n2, $variances, $confidence];
        return Native::call('rm_stats_t_test_two_sample_from_summary', 's s s s s s s s S:TTestResult D', $args);
    }

    /** Two-sample t test from the means, standard deviations and counts. */
    public static function tTestTwoSampleFromSummaryF32(float $mean1, float $sd1, int $n1, float $mean2, float $sd2, int $n2, int $variances, float $confidence): TTestResultF32
    {
        $args = [$mean1, $sd1, $n1, $mean2, $sd2, $n2, $variances, $confidence];
        return Native::call('rm_stats_t_test_two_sample_from_summary_f32', 's s s s s s s s S:TTestResultF32 D', $args);
    }

    /** Cohen d effect size of two samples, unitless. */
    public static function cohenD(array $x, array $y): float
    {
        $args = [$x, $y];
        return Native::call('rm_stats_cohen_d', 'in:double:x L:0 in:double:y L:2 O:double D', $args);
    }

    /** Cohen d effect size of two samples, unitless. */
    public static function cohenDF32(array $x, array $y): float
    {
        $args = [$x, $y];
        return Native::call('rm_stats_cohen_d_f32', 'in:float:x L:0 in:float:y L:2 O:float D', $args);
    }

    /** Hedges g effect size of two samples, unitless. */
    public static function hedgesG(array $x, array $y): float
    {
        $args = [$x, $y];
        return Native::call('rm_stats_hedges_g', 'in:double:x L:0 in:double:y L:2 O:double D', $args);
    }

    /** Hedges g effect size of two samples, unitless. */
    public static function hedgesGF32(array $x, array $y): float
    {
        $args = [$x, $y];
        return Native::call('rm_stats_hedges_g_f32', 'in:float:x L:0 in:float:y L:2 O:float D', $args);
    }

    /** One-way analysis of variance; values are the groups end to end, sizes their lengths. */
    public static function anovaOneWay(array $values, array $sizes): AnovaResult
    {
        $args = [$values, $sizes];
        return Native::call('rm_stats_anova_one_way', 'in:double:values L:0 in:size_t:sizes G:2 S:AnovaResult D', $args);
    }

    /** One-way analysis of variance; values are the groups end to end, sizes their lengths. */
    public static function anovaOneWayF32(array $values, array $sizes): AnovaResultF32
    {
        $args = [$values, $sizes];
        return Native::call('rm_stats_anova_one_way_f32', 'in:float:values L:0 in:size_t:sizes G:2 S:AnovaResultF32 D', $args);
    }

    /** One-way analysis of variance from counts, means and standard deviations. */
    public static function anovaOneWayFromSummary(array $n, array $mean, array $sd): AnovaResult
    {
        $args = [$n, $mean, $sd];
        return Native::call('rm_stats_anova_one_way_from_summary', 'in:size_t:n in:double:mean in:double:sd G:0+1+2 S:AnovaResult D', $args);
    }

    /** One-way analysis of variance from counts, means and standard deviations. */
    public static function anovaOneWayFromSummaryF32(array $n, array $mean, array $sd): AnovaResultF32
    {
        $args = [$n, $mean, $sd];
        return Native::call('rm_stats_anova_one_way_from_summary_f32', 'in:size_t:n in:float:mean in:float:sd G:0+1+2 S:AnovaResultF32 D', $args);
    }

    /** Kruskal-Wallis test; scratch holds 2 N values and order holds N indexes. */
    public static function kruskalWallis(array $values, array $sizes, array &$scratch, array &$order): KruskalWallisResult
    {
        $args = [$values, $sizes, &$scratch, &$order];
        return Native::call('rm_stats_kruskal_wallis', 'in:double:values L:0 in:size_t:sizes G:2 io:double:scratch L:4 io:size_t:order L:6 S:KruskalWallisResult D', $args);
    }

    /** Kruskal-Wallis test; scratch holds 2 N values and order holds N indexes. */
    public static function kruskalWallisF32(array $values, array $sizes, array &$scratch, array &$order): KruskalWallisResultF32
    {
        $args = [$values, $sizes, &$scratch, &$order];
        return Native::call('rm_stats_kruskal_wallis_f32', 'in:float:values L:0 in:size_t:sizes G:2 io:float:scratch L:4 io:size_t:order L:6 S:KruskalWallisResultF32 D', $args);
    }

    /** F test of two variances. */
    public static function fTestVariances(array $x, array $y): FTestResult
    {
        $args = [$x, $y];
        return Native::call('rm_stats_f_test_variances', 'in:double:x L:0 in:double:y L:2 S:FTestResult D', $args);
    }

    /** F test of two variances. */
    public static function fTestVariancesF32(array $x, array $y): FTestResultF32
    {
        $args = [$x, $y];
        return Native::call('rm_stats_f_test_variances_f32', 'in:float:x L:0 in:float:y L:2 S:FTestResultF32 D', $args);
    }

    /** Levene test; centre 0 mean, 1 median, 2 trimmed by trim; work holds N values. */
    public static function levene(array $values, array $sizes, int $centre, float $trim, array &$work): LeveneResult
    {
        $args = [$values, $sizes, $centre, $trim, &$work];
        return Native::call('rm_stats_levene', 'in:double:values L:0 in:size_t:sizes G:2 s s io:double:work L:6 S:LeveneResult D', $args);
    }

    /** Levene test; centre 0 mean, 1 median, 2 trimmed by trim; work holds N values. */
    public static function leveneF32(array $values, array $sizes, int $centre, float $trim, array &$work): LeveneResultF32
    {
        $args = [$values, $sizes, $centre, $trim, &$work];
        return Native::call('rm_stats_levene_f32', 'in:float:values L:0 in:size_t:sizes G:2 s s io:float:work L:6 S:LeveneResultF32 D', $args);
    }

    /** Brown-Forsythe test (Levene about the median); work holds N values. */
    public static function brownForsythe(array $values, array $sizes, array &$work): LeveneResult
    {
        $args = [$values, $sizes, &$work];
        return Native::call('rm_stats_brown_forsythe', 'in:double:values L:0 in:size_t:sizes G:2 io:double:work L:4 S:LeveneResult D', $args);
    }

    /** Brown-Forsythe test (Levene about the median); work holds N values. */
    public static function brownForsytheF32(array $values, array $sizes, array &$work): LeveneResultF32
    {
        $args = [$values, $sizes, &$work];
        return Native::call('rm_stats_brown_forsythe_f32', 'in:float:values L:0 in:size_t:sizes G:2 io:float:work L:4 S:LeveneResultF32 D', $args);
    }

    /** Bartlett test of equal variances. */
    public static function bartlett(array $values, array $sizes): BartlettResult
    {
        $args = [$values, $sizes];
        return Native::call('rm_stats_bartlett', 'in:double:values L:0 in:size_t:sizes G:2 S:BartlettResult D', $args);
    }

    /** Bartlett test of equal variances. */
    public static function bartlettF32(array $values, array $sizes): BartlettResultF32
    {
        $args = [$values, $sizes];
        return Native::call('rm_stats_bartlett_f32', 'in:float:values L:0 in:size_t:sizes G:2 S:BartlettResultF32 D', $args);
    }

    /** Bartlett test from counts and variances. */
    public static function bartlettFromSummary(array $n, array $variance): BartlettResult
    {
        $args = [$n, $variance];
        return Native::call('rm_stats_bartlett_from_summary', 'in:size_t:n in:double:variance G:0+1 S:BartlettResult D', $args);
    }

    /** Bartlett test from counts and variances. */
    public static function bartlettFromSummaryF32(array $n, array $variance): BartlettResultF32
    {
        $args = [$n, $variance];
        return Native::call('rm_stats_bartlett_from_summary_f32', 'in:size_t:n in:float:variance G:0+1 S:BartlettResultF32 D', $args);
    }

    /** Kolmogorov limit-law tail probability, unitless. */
    public static function kolmogorovSf(float $x): float
    {
        $args = [$x];
        return Native::call('rm_stats_kolmogorov_sf', 's O:double D', $args);
    }

    /** Kolmogorov limit-law tail probability, unitless. */
    public static function kolmogorovSfF32(float $x): float
    {
        $args = [$x];
        return Native::call('rm_stats_kolmogorov_sf_f32', 's O:float D', $args);
    }

    /** Kuiper limit-law tail probability, unitless. */
    public static function kuiperSf(float $x): float
    {
        $args = [$x];
        return Native::call('rm_stats_kuiper_sf', 's O:double D', $args);
    }

    /** Kuiper limit-law tail probability, unitless. */
    public static function kuiperSfF32(float $x): float
    {
        $args = [$x];
        return Native::call('rm_stats_kuiper_sf_f32', 's O:float D', $args);
    }

    /** Exact Kolmogorov tail probability of n values at distance d, unitless. */
    public static function kolmogorovExactSf(int $n, float $d, array &$scratch): float
    {
        $args = [$n, $d, &$scratch];
        return Native::call('rm_stats_kolmogorov_exact_sf', 's s io:double:scratch L:2 O:double D', $args);
    }

    /** Exact Kolmogorov tail probability of n values at distance d, unitless. */
    public static function kolmogorovExactSfF32(int $n, float $d, array &$scratch): float
    {
        $args = [$n, $d, &$scratch];
        return Native::call('rm_stats_kolmogorov_exact_sf_f32', 's s io:float:scratch L:2 O:float D', $args);
    }

    /** Anderson-Darling limit-law tail probability, unitless. */
    public static function andersonDarlingSf(float $x, int $copies): float
    {
        $args = [$x, $copies];
        return Native::call('rm_stats_anderson_darling_sf', 's s O:double D', $args);
    }

    /** Anderson-Darling limit-law tail probability, unitless. */
    public static function andersonDarlingSfF32(float $x, int $copies): float
    {
        $args = [$x, $copies];
        return Native::call('rm_stats_anderson_darling_sf_f32', 's s O:float D', $args);
    }

    /** Anderson-Darling limit-law tail probability on a chosen contour position, unitless. */
    public static function andersonDarlingSfAt(float $x, int $copies, float $c): float
    {
        $args = [$x, $copies, $c];
        return Native::call('rm_stats_anderson_darling_sf_at', 's s s O:double D', $args);
    }

    /** Anderson-Darling limit-law tail probability on a chosen contour position, unitless. */
    public static function andersonDarlingSfAtF32(float $x, int $copies, float $c): float
    {
        $args = [$x, $copies, $c];
        return Native::call('rm_stats_anderson_darling_sf_at_f32', 's s s O:float D', $args);
    }

    /** Kuiper one-sample test of CDF values (the input is reordered): statistic and p-value. */
    public static function kuiperOneSample(array &$cdfValues): TestResult
    {
        $args = [&$cdfValues];
        return Native::call('rm_stats_kuiper_one_sample', 'io:double:cdf_values L:0 S:TestResult D', $args);
    }

    /** Kuiper one-sample test of CDF values (the input is reordered): statistic and p-value. */
    public static function kuiperOneSampleF32(array &$cdfValues): TestResultF32
    {
        $args = [&$cdfValues];
        return Native::call('rm_stats_kuiper_one_sample_f32', 'io:float:cdf_values L:0 S:TestResultF32 D', $args);
    }

    /** Anderson-Darling one-sample test of CDF values (the input is reordered): statistic and p-value. */
    public static function andersonDarlingOneSample(array &$cdfValues): TestResult
    {
        $args = [&$cdfValues];
        return Native::call('rm_stats_anderson_darling_one_sample', 'io:double:cdf_values L:0 S:TestResult D', $args);
    }

    /** Anderson-Darling one-sample test of CDF values (the input is reordered): statistic and p-value. */
    public static function andersonDarlingOneSampleF32(array &$cdfValues): TestResultF32
    {
        $args = [&$cdfValues];
        return Native::call('rm_stats_anderson_darling_one_sample_f32', 'io:float:cdf_values L:0 S:TestResultF32 D', $args);
    }

    /** Kolmogorov-Smirnov one-sample test of CDF values (the input is reordered): statistic and p-value. */
    public static function ksOneSample(array &$cdfValues, int $method, array &$scratch): TestResult
    {
        $args = [&$cdfValues, $method, &$scratch];
        return Native::call('rm_stats_ks_one_sample', 'io:double:cdf_values L:0 s io:double:scratch L:3 S:TestResult D', $args);
    }

    /** Kolmogorov-Smirnov one-sample test of CDF values (the input is reordered): statistic and p-value. */
    public static function ksOneSampleF32(array &$cdfValues, int $method, array &$scratch): TestResultF32
    {
        $args = [&$cdfValues, $method, &$scratch];
        return Native::call('rm_stats_ks_one_sample_f32', 'io:float:cdf_values L:0 s io:float:scratch L:3 S:TestResultF32 D', $args);
    }

    /** Kolmogorov-Smirnov two-sample test: statistic and p-value. */
    public static function ksTwoSample(array $x, array $y, int $method, array &$scratch): TestResult
    {
        $args = [$x, $y, $method, &$scratch];
        return Native::call('rm_stats_ks_two_sample', 'in:double:x L:0 in:double:y L:2 s io:double:scratch L:5 S:TestResult D', $args);
    }

    /** Kolmogorov-Smirnov two-sample test: statistic and p-value. */
    public static function ksTwoSampleF32(array $x, array $y, int $method, array &$scratch): TestResultF32
    {
        $args = [$x, $y, $method, &$scratch];
        return Native::call('rm_stats_ks_two_sample_f32', 'in:float:x L:0 in:float:y L:2 s io:float:scratch L:5 S:TestResultF32 D', $args);
    }

    /** Kuiper two-sample test: statistic and p-value. */
    public static function kuiperTwoSample(array $x, array $y, array &$scratch): TestResult
    {
        $args = [$x, $y, &$scratch];
        return Native::call('rm_stats_kuiper_two_sample', 'in:double:x L:0 in:double:y L:2 io:double:scratch L:4 S:TestResult D', $args);
    }

    /** Kuiper two-sample test: statistic and p-value. */
    public static function kuiperTwoSampleF32(array $x, array $y, array &$scratch): TestResultF32
    {
        $args = [$x, $y, &$scratch];
        return Native::call('rm_stats_kuiper_two_sample_f32', 'in:float:x L:0 in:float:y L:2 io:float:scratch L:4 S:TestResultF32 D', $args);
    }

    /** Anderson-Darling k-sample test of pooled data cut into samples by sizes. */
    public static function andersonDarlingKSample(array $data, array $sizes, array &$scratch): AdK
    {
        $args = [$data, $sizes, &$scratch];
        return Native::call('rm_stats_anderson_darling_k_sample', 'in:double:data L:0 in:size_t:sizes L:2 io:double:scratch L:4 S:AdK D', $args);
    }

    /** Anderson-Darling k-sample test of pooled data cut into samples by sizes. */
    public static function andersonDarlingKSampleF32(array $data, array $sizes, array &$scratch): AdKF32
    {
        $args = [$data, $sizes, &$scratch];
        return Native::call('rm_stats_anderson_darling_k_sample_f32', 'in:float:data L:0 in:size_t:sizes L:2 io:float:scratch L:4 S:AdKF32 D', $args);
    }

    /** Product-limit estimate: steps written to the three output buffers and a summary. */
    public static function kaplanMeier(array $values, array $detected, int $censoring, array &$order, array &$outValues, array &$outCdf, array &$outVariance): KaplanMeier
    {
        $args = [$values, $detected, $censoring, &$order, &$outValues, &$outCdf, &$outVariance];
        return Native::call('rm_stats_kaplan_meier', 'in:double:values L:0 in:uint8_t:detected s io:size_t:order L:4 io:double:out_values io:double:out_cdf io:double:out_variance L:10 S:KaplanMeier D', $args);
    }

    /** Product-limit estimate: steps written to the three output buffers and a summary. */
    public static function kaplanMeierF32(array $values, array $detected, int $censoring, array &$order, array &$outValues, array &$outCdf, array &$outVariance): KaplanMeierF32
    {
        $args = [$values, $detected, $censoring, &$order, &$outValues, &$outCdf, &$outVariance];
        return Native::call('rm_stats_kaplan_meier_f32', 'in:float:values L:0 in:uint8_t:detected s io:size_t:order L:4 io:float:out_values io:float:out_cdf io:float:out_variance L:10 S:KaplanMeierF32 D', $args);
    }

    /** Product-limit estimate of P(X < t), unitless. */
    public static function kaplanMeierAt(float $t, array $stepsValues, array $stepsCdf, float $belowFirst): float
    {
        $args = [$t, $stepsValues, $stepsCdf, $belowFirst];
        return Native::call('rm_stats_kaplan_meier_at', 's in:double:steps_values in:double:steps_cdf L:1+2 s O:double D', $args);
    }

    /** Product-limit estimate of P(X < t), unitless. */
    public static function kaplanMeierAtF32(float $t, array $stepsValues, array $stepsCdf, float $belowFirst): float
    {
        $args = [$t, $stepsValues, $stepsCdf, $belowFirst];
        return Native::call('rm_stats_kaplan_meier_at_f32', 's in:float:steps_values in:float:steps_cdf L:1+2 s O:float D', $args);
    }

    /** Quantile of the product-limit estimate, in the unit of the data. */
    public static function kaplanMeierQuantile(float $p, array $stepsValues, array $stepsCdf, float $belowFirst): float
    {
        $args = [$p, $stepsValues, $stepsCdf, $belowFirst];
        return Native::call('rm_stats_kaplan_meier_quantile', 's in:double:steps_values in:double:steps_cdf L:1+2 s O:double D', $args);
    }

    /** Quantile of the product-limit estimate, in the unit of the data. */
    public static function kaplanMeierQuantileF32(float $p, array $stepsValues, array $stepsCdf, float $belowFirst): float
    {
        $args = [$p, $stepsValues, $stepsCdf, $belowFirst];
        return Native::call('rm_stats_kaplan_meier_quantile_f32', 's in:float:steps_values in:float:steps_cdf L:1+2 s O:float D', $args);
    }

    /** Mean of the product-limit estimate and the variance of the mean. */
    public static function kaplanMeierMean(array $values, array $detected, int $censoring, array &$order): KaplanMeierMean
    {
        $args = [$values, $detected, $censoring, &$order];
        return Native::call('rm_stats_kaplan_meier_mean', 'in:double:values L:0 in:uint8_t:detected s io:size_t:order L:4 S:KaplanMeierMean D', $args);
    }

    /** Mean of the product-limit estimate and the variance of the mean. */
    public static function kaplanMeierMeanF32(array $values, array $detected, int $censoring, array &$order): KaplanMeierMeanF32
    {
        $args = [$values, $detected, $censoring, &$order];
        return Native::call('rm_stats_kaplan_meier_mean_f32', 'in:float:values L:0 in:uint8_t:detected s io:size_t:order L:4 S:KaplanMeierMeanF32 D', $args);
    }

    /** Confidence interval of a product-limit value, unitless. */
    public static function kaplanMeierInterval(float $cdf, float $variance, int $censoring, float $level): Interval
    {
        $args = [$cdf, $variance, $censoring, $level];
        return Native::call('rm_stats_kaplan_meier_interval', 's s s s S:Interval D', $args);
    }

    /** Confidence interval of a product-limit value, unitless. */
    public static function kaplanMeierIntervalF32(float $cdf, float $variance, int $censoring, float $level): IntervalF32
    {
        $args = [$cdf, $variance, $censoring, $level];
        return Native::call('rm_stats_kaplan_meier_interval_f32', 's s s s S:IntervalF32 D', $args);
    }

    /** Two-sample test with limits (weight 0 log-rank, 1 Gehan): score, variance, statistic and p-value. */
    public static function logrankTest(array $x, array $xDetected, array $y, array $yDetected, int $censoring, int $weight, int $alternative, array &$order): Logrank
    {
        $args = [$x, $xDetected, $y, $yDetected, $censoring, $weight, $alternative, &$order];
        return Native::call('rm_stats_logrank_test', 'in:double:x L:0 in:uint8_t:x_detected in:double:y L:3 in:uint8_t:y_detected s s s io:size_t:order L:9 S:Logrank D', $args);
    }

    /** Two-sample test with limits (weight 0 log-rank, 1 Gehan): score, variance, statistic and p-value. */
    public static function logrankTestF32(array $x, array $xDetected, array $y, array $yDetected, int $censoring, int $weight, int $alternative, array &$order): LogrankF32
    {
        $args = [$x, $xDetected, $y, $yDetected, $censoring, $weight, $alternative, &$order];
        return Native::call('rm_stats_logrank_test_f32', 'in:float:x L:0 in:uint8_t:x_detected in:float:y L:3 in:uint8_t:y_detected s s s io:size_t:order L:9 S:LogrankF32 D', $args);
    }

    /** Generalized Kendall test with limits in both variables: coefficient, score, variance, statistic and p-value. */
    public static function generalizedKendall(array $x, array $xDetected, int $xCensoring, array $y, array $yDetected, int $yCensoring, int $alternative): CensoredKendall
    {
        $args = [$x, $xDetected, $xCensoring, $y, $yDetected, $yCensoring, $alternative];
        return Native::call('rm_stats_generalized_kendall', 'in:double:x L:0 in:uint8_t:x_detected s in:double:y L:4 in:uint8_t:y_detected s s S:CensoredKendall D', $args);
    }

    /** Generalized Kendall test with limits in both variables: coefficient, score, variance, statistic and p-value. */
    public static function generalizedKendallF32(array $x, array $xDetected, int $xCensoring, array $y, array $yDetected, int $yCensoring, int $alternative): CensoredKendallF32
    {
        $args = [$x, $xDetected, $xCensoring, $y, $yDetected, $yCensoring, $alternative];
        return Native::call('rm_stats_generalized_kendall_f32', 'in:float:x L:0 in:uint8_t:x_detected s in:float:y L:4 in:uint8_t:y_detected s s S:CensoredKendallF32 D', $args);
    }

    /** Ratio of two sample means with Fieller limits (variances 0 pooled, 1 Welch); a missing limit is NaN and kind says which. */
    public static function ratioOfMeans(array $x, array $y, int $variances, float $confidence): Ratio
    {
        $args = [$x, $y, $variances, $confidence];
        return Native::call('rm_stats_ratio_of_means', 'in:double:x L:0 in:double:y L:2 s s S:Ratio D', $args);
    }

    /** Ratio of two sample means with Fieller limits (variances 0 pooled, 1 Welch); a missing limit is NaN and kind says which. */
    public static function ratioOfMeansF32(array $x, array $y, int $variances, float $confidence): RatioF32
    {
        $args = [$x, $y, $variances, $confidence];
        return Native::call('rm_stats_ratio_of_means_f32', 'in:float:x L:0 in:float:y L:2 s s S:RatioF32 D', $args);
    }

    /** Ratio of two sample means from means, standard deviations and counts; a missing limit is NaN and kind says which. */
    public static function ratioOfMeansFromSummary(float $mean1, float $sd1, int $n1, float $mean2, float $sd2, int $n2, int $variances, float $confidence): Ratio
    {
        $args = [$mean1, $sd1, $n1, $mean2, $sd2, $n2, $variances, $confidence];
        return Native::call('rm_stats_ratio_of_means_from_summary', 's s s s s s s s S:Ratio D', $args);
    }

    /** Ratio of two sample means from means, standard deviations and counts; a missing limit is NaN and kind says which. */
    public static function ratioOfMeansFromSummaryF32(float $mean1, float $sd1, int $n1, float $mean2, float $sd2, int $n2, int $variances, float $confidence): RatioF32
    {
        $args = [$mean1, $sd1, $n1, $mean2, $sd2, $n2, $variances, $confidence];
        return Native::call('rm_stats_ratio_of_means_from_summary_f32', 's s s s s s s s S:RatioF32 D', $args);
    }

    /** Ratio of the means of paired samples with Fieller limits; a missing limit is NaN and kind says which. */
    public static function ratioOfMeansPaired(array $x, array $y, float $confidence): Ratio
    {
        $args = [$x, $y, $confidence];
        return Native::call('rm_stats_ratio_of_means_paired', 'in:double:x L:0 in:double:y L:2 s S:Ratio D', $args);
    }

    /** Ratio of the means of paired samples with Fieller limits; a missing limit is NaN and kind says which. */
    public static function ratioOfMeansPairedF32(array $x, array $y, float $confidence): RatioF32
    {
        $args = [$x, $y, $confidence];
        return Native::call('rm_stats_ratio_of_means_paired_f32', 'in:float:x L:0 in:float:y L:2 s S:RatioF32 D', $args);
    }

    /** Describe one sample in one record; work has the length of data or more; confidence is a fraction. */
    public static function describeSample(array $data, float $confidence, array &$work): SampleSummary
    {
        $args = [$data, $confidence, &$work];
        return Native::call('rm_stats_describe_sample', 'in:double:data L:0 s io:double:work L:3 S:SampleSummary D', $args);
    }

    /** Describe one sample in one record; work has the length of data or more; confidence is a fraction. */
    public static function describeSampleF32(array $data, float $confidence, array &$work): SampleSummaryF32
    {
        $args = [$data, $confidence, &$work];
        return Native::call('rm_stats_describe_sample_f32', 'in:float:data L:0 s io:float:work L:3 S:SampleSummaryF32 D', $args);
    }

    /** Compare two independent groups in one record (Welch); confidence is a fraction. */
    public static function compareTwoGroups(array $x, array $y, float $confidence): GroupComparison
    {
        $args = [$x, $y, $confidence];
        return Native::call('rm_stats_compare_two_groups', 'in:double:x L:0 in:double:y L:2 s S:GroupComparison D', $args);
    }

    /** Compare two independent groups in one record (Welch); confidence is a fraction. */
    public static function compareTwoGroupsF32(array $x, array $y, float $confidence): GroupComparisonF32
    {
        $args = [$x, $y, $confidence];
        return Native::call('rm_stats_compare_two_groups_f32', 'in:float:x L:0 in:float:y L:2 s S:GroupComparisonF32 D', $args);
    }

    /** Compare paired values (before, after) in one record; confidence is a fraction. */
    public static function comparePaired(array $before, array $after, float $confidence): PairedComparison
    {
        $args = [$before, $after, $confidence];
        return Native::call('rm_stats_compare_paired', 'in:double:before L:0 in:double:after L:2 s S:PairedComparison D', $args);
    }

    /** Compare paired values (before, after) in one record; confidence is a fraction. */
    public static function comparePairedF32(array $before, array $after, float $confidence): PairedComparisonF32
    {
        $args = [$before, $after, $confidence];
        return Native::call('rm_stats_compare_paired_f32', 'in:float:before L:0 in:float:after L:2 s S:PairedComparisonF32 D', $args);
    }

    /** Length in values of the work buffer of a polynomial or multiple fit of n points and p columns. */
    public static function fitWorkLen(int $n, int $p): int
    {
        $args = [$n, $p];
        return Native::call('rm_stats_fit_work_len', 's s', $args);
    }

    /** Length in values of the work buffer of a Theil-Sen fit of n points. */
    public static function theilSenWorkLen(int $n): int
    {
        $args = [$n];
        return Native::call('rm_stats_theil_sen_work_len', 's', $args);
    }

    /** Extract the error kind from an encoded code. */
    public static function errorKind(int $code): int
    {
        $args = [$code];
        return Native::call('rm_stats_error_kind', 's', $args);
    }

    /** Static null-terminated name of an error kind. */
    public static function errorKindName(int $code): string
    {
        $args = [$code];
        return Native::call('rm_stats_error_kind_name', 's', $args);
    }

    /** Static null-terminated crate version. */
    public static function version(): string
    {
        $args = [];
        return Native::call('rm_stats_version', '', $args);
    }

    /** Scratch length that `rm_stats_ks_one_sample` needs for n values with the exact method. */
    public static function ksOneSampleWorkLen(int $n): int
    {
        $args = [$n];
        return Native::call('rm_stats_ks_one_sample_work_len', 's', $args);
    }
}
