<?php
// DO NOT EDIT: written by tools/gen_php.py.

declare(strict_types=1);

namespace RiceMath\DescriptiveStats;

/** Result of the C struct RmStatsTestResult. */
final readonly class TestResult
{
    public function __construct(public float $statistic, public float $pValue)
    {
    }

    public static function fromNative(\FFI\CData $c): self
    {
        return new self($c->statistic, $c->p_value);
    }
}

/** Result of the C struct RmStatsTestResultF32. */
final readonly class TestResultF32
{
    public function __construct(public float $statistic, public float $pValue)
    {
    }

    public static function fromNative(\FFI\CData $c): self
    {
        return new self($c->statistic, $c->p_value);
    }
}

/** Result of the C struct RmStatsCategorical. */
final readonly class Categorical
{
    public function __construct(public float $statistic, public float $df, public float $pValue, public float $minExpected)
    {
    }

    public static function fromNative(\FFI\CData $c): self
    {
        return new self($c->statistic, $c->df, $c->p_value, $c->min_expected);
    }
}

/** Result of the C struct RmStatsCategoricalF32. */
final readonly class CategoricalF32
{
    public function __construct(public float $statistic, public float $df, public float $pValue, public float $minExpected)
    {
    }

    public static function fromNative(\FFI\CData $c): self
    {
        return new self($c->statistic, $c->df, $c->p_value, $c->min_expected);
    }
}

/** Result of the C struct RmStatsInterval. */
final readonly class Interval
{
    public function __construct(public float $lower, public float $upper)
    {
    }

    public static function fromNative(\FFI\CData $c): self
    {
        return new self($c->lower, $c->upper);
    }
}

/** Result of the C struct RmStatsIntervalF32. */
final readonly class IntervalF32
{
    public function __construct(public float $lower, public float $upper)
    {
    }

    public static function fromNative(\FFI\CData $c): self
    {
        return new self($c->lower, $c->upper);
    }
}

/** Result of the C struct RmStatsRatio. */
final readonly class Ratio
{
    public function __construct(public float $ratio, public float $df, public float $tQuantile, public float $lower, public float $upper, public float $upTo, public float $from, public int $kind)
    {
    }

    public static function fromNative(\FFI\CData $c): self
    {
        return new self($c->ratio, $c->df, $c->t_quantile, $c->lower, $c->upper, $c->up_to, $c->from, $c->kind);
    }
}

/** Result of the C struct RmStatsRatioF32. */
final readonly class RatioF32
{
    public function __construct(public float $ratio, public float $df, public float $tQuantile, public float $lower, public float $upper, public float $upTo, public float $from, public int $kind)
    {
    }

    public static function fromNative(\FFI\CData $c): self
    {
        return new self($c->ratio, $c->df, $c->t_quantile, $c->lower, $c->upper, $c->up_to, $c->from, $c->kind);
    }
}

/** Result of the C struct RmStatsLineFit. */
final readonly class LineFit
{
    public function __construct(public float $slope, public float $intercept, public float $slopeSe, public float $interceptSe, public float $covariance, public float $rSquared, public float $residualSd, public float $tSlope, public float $pSlope, public float $df)
    {
    }

    public static function fromNative(\FFI\CData $c): self
    {
        return new self($c->slope, $c->intercept, $c->slope_se, $c->intercept_se, $c->covariance, $c->r_squared, $c->residual_sd, $c->t_slope, $c->p_slope, $c->df);
    }
}

/** Result of the C struct RmStatsLineFitF32. */
final readonly class LineFitF32
{
    public function __construct(public float $slope, public float $intercept, public float $slopeSe, public float $interceptSe, public float $covariance, public float $rSquared, public float $residualSd, public float $tSlope, public float $pSlope, public float $df)
    {
    }

    public static function fromNative(\FFI\CData $c): self
    {
        return new self($c->slope, $c->intercept, $c->slope_se, $c->intercept_se, $c->covariance, $c->r_squared, $c->residual_sd, $c->t_slope, $c->p_slope, $c->df);
    }
}

/** Result of the C struct RmStatsOriginFit. */
final readonly class OriginFit
{
    public function __construct(public float $slope, public float $slopeSe, public float $rSquared, public float $residualSd, public float $tSlope, public float $pSlope, public float $df)
    {
    }

    public static function fromNative(\FFI\CData $c): self
    {
        return new self($c->slope, $c->slope_se, $c->r_squared, $c->residual_sd, $c->t_slope, $c->p_slope, $c->df);
    }
}

/** Result of the C struct RmStatsOriginFitF32. */
final readonly class OriginFitF32
{
    public function __construct(public float $slope, public float $slopeSe, public float $rSquared, public float $residualSd, public float $tSlope, public float $pSlope, public float $df)
    {
    }

    public static function fromNative(\FFI\CData $c): self
    {
        return new self($c->slope, $c->slope_se, $c->r_squared, $c->residual_sd, $c->t_slope, $c->p_slope, $c->df);
    }
}

/** Result of the C struct RmStatsBand. */
final readonly class Band
{
    public function __construct(public float $estimate, public float $confLower, public float $confUpper, public float $predLower, public float $predUpper)
    {
    }

    public static function fromNative(\FFI\CData $c): self
    {
        return new self($c->estimate, $c->conf_lower, $c->conf_upper, $c->pred_lower, $c->pred_upper);
    }
}

/** Result of the C struct RmStatsBandF32. */
final readonly class BandF32
{
    public function __construct(public float $estimate, public float $confLower, public float $confUpper, public float $predLower, public float $predUpper)
    {
    }

    public static function fromNative(\FFI\CData $c): self
    {
        return new self($c->estimate, $c->conf_lower, $c->conf_upper, $c->pred_lower, $c->pred_upper);
    }
}

/** Result of the C struct RmStatsFitSummary. */
final readonly class FitSummary
{
    public function __construct(public float $rSquared, public float $residualSd, public float $df)
    {
    }

    public static function fromNative(\FFI\CData $c): self
    {
        return new self($c->r_squared, $c->residual_sd, $c->df);
    }
}

/** Result of the C struct RmStatsFitSummaryF32. */
final readonly class FitSummaryF32
{
    public function __construct(public float $rSquared, public float $residualSd, public float $df)
    {
    }

    public static function fromNative(\FFI\CData $c): self
    {
        return new self($c->r_squared, $c->residual_sd, $c->df);
    }
}

/** Result of the C struct RmStatsTheilSen. */
final readonly class TheilSen
{
    public function __construct(public float $slope, public float $intercept, public float $slopeLower, public float $slopeUpper)
    {
    }

    public static function fromNative(\FFI\CData $c): self
    {
        return new self($c->slope, $c->intercept, $c->slope_lower, $c->slope_upper);
    }
}

/** Result of the C struct RmStatsTheilSenF32. */
final readonly class TheilSenF32
{
    public function __construct(public float $slope, public float $intercept, public float $slopeLower, public float $slopeUpper)
    {
    }

    public static function fromNative(\FFI\CData $c): self
    {
        return new self($c->slope, $c->intercept, $c->slope_lower, $c->slope_upper);
    }
}

/** Result of the C struct RmStatsSketchQuantile. */
final readonly class SketchQuantile
{
    public function __construct(public float $value, public int $boundHolds)
    {
    }

    public static function fromNative(\FFI\CData $c): self
    {
        return new self($c->value, $c->bound_holds);
    }
}

/** Result of the C struct RmStatsSketchQuantileF32. */
final readonly class SketchQuantileF32
{
    public function __construct(public float $value, public int $boundHolds)
    {
    }

    public static function fromNative(\FFI\CData $c): self
    {
        return new self($c->value, $c->bound_holds);
    }
}

/** Result of the C struct RmStatsTTestResult. */
final readonly class TTestResult
{
    public function __construct(public float $statistic, public float $df, public float $pTwoSided, public float $pLess, public float $pGreater, public float $estimate, public float $standardError, public float $ciLow, public float $ciHigh)
    {
    }

    public static function fromNative(\FFI\CData $c): self
    {
        return new self($c->statistic, $c->df, $c->p_two_sided, $c->p_less, $c->p_greater, $c->estimate, $c->standard_error, $c->ci_low, $c->ci_high);
    }
}

/** Result of the C struct RmStatsTTestResultF32. */
final readonly class TTestResultF32
{
    public function __construct(public float $statistic, public float $df, public float $pTwoSided, public float $pLess, public float $pGreater, public float $estimate, public float $standardError, public float $ciLow, public float $ciHigh)
    {
    }

    public static function fromNative(\FFI\CData $c): self
    {
        return new self($c->statistic, $c->df, $c->p_two_sided, $c->p_less, $c->p_greater, $c->estimate, $c->standard_error, $c->ci_low, $c->ci_high);
    }
}

/** Result of the C struct RmStatsAnovaResult. */
final readonly class AnovaResult
{
    public function __construct(public float $ssBetween, public float $ssWithin, public float $ssTotal, public float $dfBetween, public float $dfWithin, public float $msBetween, public float $msWithin, public float $f, public float $pValue, public float $etaSquared, public float $omegaSquared)
    {
    }

    public static function fromNative(\FFI\CData $c): self
    {
        return new self($c->ss_between, $c->ss_within, $c->ss_total, $c->df_between, $c->df_within, $c->ms_between, $c->ms_within, $c->f, $c->p_value, $c->eta_squared, $c->omega_squared);
    }
}

/** Result of the C struct RmStatsAnovaResultF32. */
final readonly class AnovaResultF32
{
    public function __construct(public float $ssBetween, public float $ssWithin, public float $ssTotal, public float $dfBetween, public float $dfWithin, public float $msBetween, public float $msWithin, public float $f, public float $pValue, public float $etaSquared, public float $omegaSquared)
    {
    }

    public static function fromNative(\FFI\CData $c): self
    {
        return new self($c->ss_between, $c->ss_within, $c->ss_total, $c->df_between, $c->df_within, $c->ms_between, $c->ms_within, $c->f, $c->p_value, $c->eta_squared, $c->omega_squared);
    }
}

/** Result of the C struct RmStatsKruskalWallisResult. */
final readonly class KruskalWallisResult
{
    public function __construct(public float $h, public float $df, public float $pValue, public float $tieCorrection)
    {
    }

    public static function fromNative(\FFI\CData $c): self
    {
        return new self($c->h, $c->df, $c->p_value, $c->tie_correction);
    }
}

/** Result of the C struct RmStatsKruskalWallisResultF32. */
final readonly class KruskalWallisResultF32
{
    public function __construct(public float $h, public float $df, public float $pValue, public float $tieCorrection)
    {
    }

    public static function fromNative(\FFI\CData $c): self
    {
        return new self($c->h, $c->df, $c->p_value, $c->tie_correction);
    }
}

/** Result of the C struct RmStatsFTestResult. */
final readonly class FTestResult
{
    public function __construct(public float $statistic, public float $df1, public float $df2, public float $pLess, public float $pGreater, public float $pTwoSided)
    {
    }

    public static function fromNative(\FFI\CData $c): self
    {
        return new self($c->statistic, $c->df1, $c->df2, $c->p_less, $c->p_greater, $c->p_two_sided);
    }
}

/** Result of the C struct RmStatsFTestResultF32. */
final readonly class FTestResultF32
{
    public function __construct(public float $statistic, public float $df1, public float $df2, public float $pLess, public float $pGreater, public float $pTwoSided)
    {
    }

    public static function fromNative(\FFI\CData $c): self
    {
        return new self($c->statistic, $c->df1, $c->df2, $c->p_less, $c->p_greater, $c->p_two_sided);
    }
}

/** Result of the C struct RmStatsLeveneResult. */
final readonly class LeveneResult
{
    public function __construct(public float $statistic, public float $df1, public float $df2, public float $p)
    {
    }

    public static function fromNative(\FFI\CData $c): self
    {
        return new self($c->statistic, $c->df1, $c->df2, $c->p);
    }
}

/** Result of the C struct RmStatsLeveneResultF32. */
final readonly class LeveneResultF32
{
    public function __construct(public float $statistic, public float $df1, public float $df2, public float $p)
    {
    }

    public static function fromNative(\FFI\CData $c): self
    {
        return new self($c->statistic, $c->df1, $c->df2, $c->p);
    }
}

/** Result of the C struct RmStatsBartlettResult. */
final readonly class BartlettResult
{
    public function __construct(public float $statistic, public float $df, public float $p)
    {
    }

    public static function fromNative(\FFI\CData $c): self
    {
        return new self($c->statistic, $c->df, $c->p);
    }
}

/** Result of the C struct RmStatsBartlettResultF32. */
final readonly class BartlettResultF32
{
    public function __construct(public float $statistic, public float $df, public float $p)
    {
    }

    public static function fromNative(\FFI\CData $c): self
    {
        return new self($c->statistic, $c->df, $c->p);
    }
}

/** Result of the C struct RmStatsAdK. */
final readonly class AdK
{
    public function __construct(public float $statistic, public float $mean, public float $variance, public float $pValue)
    {
    }

    public static function fromNative(\FFI\CData $c): self
    {
        return new self($c->statistic, $c->mean, $c->variance, $c->p_value);
    }
}

/** Result of the C struct RmStatsAdKF32. */
final readonly class AdKF32
{
    public function __construct(public float $statistic, public float $mean, public float $variance, public float $pValue)
    {
    }

    public static function fromNative(\FFI\CData $c): self
    {
        return new self($c->statistic, $c->mean, $c->variance, $c->p_value);
    }
}

/** Result of the C struct RmStatsKaplanMeier. */
final readonly class KaplanMeier
{
    public function __construct(public int $steps, public float $belowFirst, public float $belowFirstVariance)
    {
    }

    public static function fromNative(\FFI\CData $c): self
    {
        return new self($c->steps, $c->below_first, $c->below_first_variance);
    }
}

/** Result of the C struct RmStatsKaplanMeierF32. */
final readonly class KaplanMeierF32
{
    public function __construct(public int $steps, public float $belowFirst, public float $belowFirstVariance)
    {
    }

    public static function fromNative(\FFI\CData $c): self
    {
        return new self($c->steps, $c->below_first, $c->below_first_variance);
    }
}

/** Result of the C struct RmStatsKaplanMeierMean. */
final readonly class KaplanMeierMean
{
    public function __construct(public float $mean, public float $variance, public int $restricted)
    {
    }

    public static function fromNative(\FFI\CData $c): self
    {
        return new self($c->mean, $c->variance, $c->restricted);
    }
}

/** Result of the C struct RmStatsKaplanMeierMeanF32. */
final readonly class KaplanMeierMeanF32
{
    public function __construct(public float $mean, public float $variance, public int $restricted)
    {
    }

    public static function fromNative(\FFI\CData $c): self
    {
        return new self($c->mean, $c->variance, $c->restricted);
    }
}

/** Result of the C struct RmStatsLogrank. */
final readonly class Logrank
{
    public function __construct(public float $score, public float $variance, public float $statistic, public float $pValue)
    {
    }

    public static function fromNative(\FFI\CData $c): self
    {
        return new self($c->score, $c->variance, $c->statistic, $c->p_value);
    }
}

/** Result of the C struct RmStatsLogrankF32. */
final readonly class LogrankF32
{
    public function __construct(public float $score, public float $variance, public float $statistic, public float $pValue)
    {
    }

    public static function fromNative(\FFI\CData $c): self
    {
        return new self($c->score, $c->variance, $c->statistic, $c->p_value);
    }
}

/** Result of the C struct RmStatsCensoredKendall. */
final readonly class CensoredKendall
{
    public function __construct(public float $tau, public float $score, public float $variance, public float $statistic, public float $pValue)
    {
    }

    public static function fromNative(\FFI\CData $c): self
    {
        return new self($c->tau, $c->score, $c->variance, $c->statistic, $c->p_value);
    }
}

/** Result of the C struct RmStatsCensoredKendallF32. */
final readonly class CensoredKendallF32
{
    public function __construct(public float $tau, public float $score, public float $variance, public float $statistic, public float $pValue)
    {
    }

    public static function fromNative(\FFI\CData $c): self
    {
        return new self($c->tau, $c->score, $c->variance, $c->statistic, $c->p_value);
    }
}

/** Result of the C struct RmStatsSampleSummary. */
final readonly class SampleSummary
{
    public function __construct(public int $count, public float $mean, public float $variance, public float $stdDev, public float $stdError, public float $meanLow, public float $meanHigh, public float $smallest, public float $q1, public float $median, public float $q3, public float $largest, public float $iqr, public float $skewness, public int $hasSkewness, public float $kurtosis, public int $hasKurtosis)
    {
    }

    public static function fromNative(\FFI\CData $c): self
    {
        return new self($c->count, $c->mean, $c->variance, $c->std_dev, $c->std_error, $c->mean_low, $c->mean_high, $c->smallest, $c->q1, $c->median, $c->q3, $c->largest, $c->iqr, $c->skewness, $c->has_skewness, $c->kurtosis, $c->has_kurtosis);
    }
}

/** Result of the C struct RmStatsSampleSummaryF32. */
final readonly class SampleSummaryF32
{
    public function __construct(public int $count, public float $mean, public float $variance, public float $stdDev, public float $stdError, public float $meanLow, public float $meanHigh, public float $smallest, public float $q1, public float $median, public float $q3, public float $largest, public float $iqr, public float $skewness, public int $hasSkewness, public float $kurtosis, public int $hasKurtosis)
    {
    }

    public static function fromNative(\FFI\CData $c): self
    {
        return new self($c->count, $c->mean, $c->variance, $c->std_dev, $c->std_error, $c->mean_low, $c->mean_high, $c->smallest, $c->q1, $c->median, $c->q3, $c->largest, $c->iqr, $c->skewness, $c->has_skewness, $c->kurtosis, $c->has_kurtosis);
    }
}

/** Result of the C struct RmStatsGroupComparison. */
final readonly class GroupComparison
{
    public function __construct(public int $countX, public int $countY, public float $meanX, public float $meanY, public float $difference, public float $t, public float $df, public float $pTwoSided, public float $differenceLow, public float $differenceHigh, public float $cohenD, public float $hedgesG, public float $gLow, public float $gHigh)
    {
    }

    public static function fromNative(\FFI\CData $c): self
    {
        return new self($c->count_x, $c->count_y, $c->mean_x, $c->mean_y, $c->difference, $c->t, $c->df, $c->p_two_sided, $c->difference_low, $c->difference_high, $c->cohen_d, $c->hedges_g, $c->g_low, $c->g_high);
    }
}

/** Result of the C struct RmStatsGroupComparisonF32. */
final readonly class GroupComparisonF32
{
    public function __construct(public int $countX, public int $countY, public float $meanX, public float $meanY, public float $difference, public float $t, public float $df, public float $pTwoSided, public float $differenceLow, public float $differenceHigh, public float $cohenD, public float $hedgesG, public float $gLow, public float $gHigh)
    {
    }

    public static function fromNative(\FFI\CData $c): self
    {
        return new self($c->count_x, $c->count_y, $c->mean_x, $c->mean_y, $c->difference, $c->t, $c->df, $c->p_two_sided, $c->difference_low, $c->difference_high, $c->cohen_d, $c->hedges_g, $c->g_low, $c->g_high);
    }
}

/** Result of the C struct RmStatsPairedComparison. */
final readonly class PairedComparison
{
    public function __construct(public int $count, public float $meanDifference, public float $sdDifference, public float $t, public float $df, public float $pTwoSided, public float $differenceLow, public float $differenceHigh, public float $effectDz, public float $dzLow, public float $dzHigh)
    {
    }

    public static function fromNative(\FFI\CData $c): self
    {
        return new self($c->count, $c->mean_difference, $c->sd_difference, $c->t, $c->df, $c->p_two_sided, $c->difference_low, $c->difference_high, $c->effect_dz, $c->dz_low, $c->dz_high);
    }
}

/** Result of the C struct RmStatsPairedComparisonF32. */
final readonly class PairedComparisonF32
{
    public function __construct(public int $count, public float $meanDifference, public float $sdDifference, public float $t, public float $df, public float $pTwoSided, public float $differenceLow, public float $differenceHigh, public float $effectDz, public float $dzLow, public float $dzHigh)
    {
    }

    public static function fromNative(\FFI\CData $c): self
    {
        return new self($c->count, $c->mean_difference, $c->sd_difference, $c->t, $c->df, $c->p_two_sided, $c->difference_low, $c->difference_high, $c->effect_dz, $c->dz_low, $c->dz_high);
    }
}
