// DO NOT EDIT: written by tools/gen_swift.py from the C header.

@testable import RiceMathDescriptiveStats

extension TestResult {
    func replayValue(_ name: String) -> Double? {
        switch name {
        case "statistic": return Double(statistic)
        case "p_value": return Double(pValue)
        default: return nil
        }
    }
}

extension TestResultF32 {
    func replayValue(_ name: String) -> Double? {
        switch name {
        case "statistic": return Double(statistic)
        case "p_value": return Double(pValue)
        default: return nil
        }
    }
}

extension Categorical {
    func replayValue(_ name: String) -> Double? {
        switch name {
        case "statistic": return Double(statistic)
        case "df": return Double(df)
        case "p_value": return Double(pValue)
        case "min_expected": return Double(minExpected)
        default: return nil
        }
    }
}

extension CategoricalF32 {
    func replayValue(_ name: String) -> Double? {
        switch name {
        case "statistic": return Double(statistic)
        case "df": return Double(df)
        case "p_value": return Double(pValue)
        case "min_expected": return Double(minExpected)
        default: return nil
        }
    }
}

extension Interval {
    func replayValue(_ name: String) -> Double? {
        switch name {
        case "lower": return Double(lower)
        case "upper": return Double(upper)
        default: return nil
        }
    }
}

extension IntervalF32 {
    func replayValue(_ name: String) -> Double? {
        switch name {
        case "lower": return Double(lower)
        case "upper": return Double(upper)
        default: return nil
        }
    }
}

extension Ratio {
    func replayValue(_ name: String) -> Double? {
        switch name {
        case "ratio": return Double(ratio)
        case "df": return Double(df)
        case "t_quantile": return Double(tQuantile)
        case "lower": return Double(lower)
        case "upper": return Double(upper)
        case "up_to": return Double(upTo)
        case "from": return Double(from)
        case "kind": return Double(kind)
        default: return nil
        }
    }
}

extension RatioF32 {
    func replayValue(_ name: String) -> Double? {
        switch name {
        case "ratio": return Double(ratio)
        case "df": return Double(df)
        case "t_quantile": return Double(tQuantile)
        case "lower": return Double(lower)
        case "upper": return Double(upper)
        case "up_to": return Double(upTo)
        case "from": return Double(from)
        case "kind": return Double(kind)
        default: return nil
        }
    }
}

extension LineFit {
    func replayValue(_ name: String) -> Double? {
        switch name {
        case "slope": return Double(slope)
        case "intercept": return Double(intercept)
        case "slope_se": return Double(slopeSe)
        case "intercept_se": return Double(interceptSe)
        case "covariance": return Double(covariance)
        case "r_squared": return Double(rSquared)
        case "residual_sd": return Double(residualSd)
        case "t_slope": return Double(tSlope)
        case "p_slope": return Double(pSlope)
        case "df": return Double(df)
        default: return nil
        }
    }
}

extension LineFitF32 {
    func replayValue(_ name: String) -> Double? {
        switch name {
        case "slope": return Double(slope)
        case "intercept": return Double(intercept)
        case "slope_se": return Double(slopeSe)
        case "intercept_se": return Double(interceptSe)
        case "covariance": return Double(covariance)
        case "r_squared": return Double(rSquared)
        case "residual_sd": return Double(residualSd)
        case "t_slope": return Double(tSlope)
        case "p_slope": return Double(pSlope)
        case "df": return Double(df)
        default: return nil
        }
    }
}

extension OriginFit {
    func replayValue(_ name: String) -> Double? {
        switch name {
        case "slope": return Double(slope)
        case "slope_se": return Double(slopeSe)
        case "r_squared": return Double(rSquared)
        case "residual_sd": return Double(residualSd)
        case "t_slope": return Double(tSlope)
        case "p_slope": return Double(pSlope)
        case "df": return Double(df)
        default: return nil
        }
    }
}

extension OriginFitF32 {
    func replayValue(_ name: String) -> Double? {
        switch name {
        case "slope": return Double(slope)
        case "slope_se": return Double(slopeSe)
        case "r_squared": return Double(rSquared)
        case "residual_sd": return Double(residualSd)
        case "t_slope": return Double(tSlope)
        case "p_slope": return Double(pSlope)
        case "df": return Double(df)
        default: return nil
        }
    }
}

extension Band {
    func replayValue(_ name: String) -> Double? {
        switch name {
        case "estimate": return Double(estimate)
        case "conf_lower": return Double(confLower)
        case "conf_upper": return Double(confUpper)
        case "pred_lower": return Double(predLower)
        case "pred_upper": return Double(predUpper)
        default: return nil
        }
    }
}

extension BandF32 {
    func replayValue(_ name: String) -> Double? {
        switch name {
        case "estimate": return Double(estimate)
        case "conf_lower": return Double(confLower)
        case "conf_upper": return Double(confUpper)
        case "pred_lower": return Double(predLower)
        case "pred_upper": return Double(predUpper)
        default: return nil
        }
    }
}

extension FitSummary {
    func replayValue(_ name: String) -> Double? {
        switch name {
        case "r_squared": return Double(rSquared)
        case "residual_sd": return Double(residualSd)
        case "df": return Double(df)
        default: return nil
        }
    }
}

extension FitSummaryF32 {
    func replayValue(_ name: String) -> Double? {
        switch name {
        case "r_squared": return Double(rSquared)
        case "residual_sd": return Double(residualSd)
        case "df": return Double(df)
        default: return nil
        }
    }
}

extension TheilSen {
    func replayValue(_ name: String) -> Double? {
        switch name {
        case "slope": return Double(slope)
        case "intercept": return Double(intercept)
        case "slope_lower": return Double(slopeLower)
        case "slope_upper": return Double(slopeUpper)
        default: return nil
        }
    }
}

extension TheilSenF32 {
    func replayValue(_ name: String) -> Double? {
        switch name {
        case "slope": return Double(slope)
        case "intercept": return Double(intercept)
        case "slope_lower": return Double(slopeLower)
        case "slope_upper": return Double(slopeUpper)
        default: return nil
        }
    }
}

extension SketchQuantile {
    func replayValue(_ name: String) -> Double? {
        switch name {
        case "value": return Double(value)
        case "bound_holds": return Double(boundHolds)
        default: return nil
        }
    }
}

extension SketchQuantileF32 {
    func replayValue(_ name: String) -> Double? {
        switch name {
        case "value": return Double(value)
        case "bound_holds": return Double(boundHolds)
        default: return nil
        }
    }
}

extension TTestResult {
    func replayValue(_ name: String) -> Double? {
        switch name {
        case "statistic": return Double(statistic)
        case "df": return Double(df)
        case "p_two_sided": return Double(pTwoSided)
        case "p_less": return Double(pLess)
        case "p_greater": return Double(pGreater)
        case "estimate": return Double(estimate)
        case "standard_error": return Double(standardError)
        case "ci_low": return Double(ciLow)
        case "ci_high": return Double(ciHigh)
        default: return nil
        }
    }
}

extension TTestResultF32 {
    func replayValue(_ name: String) -> Double? {
        switch name {
        case "statistic": return Double(statistic)
        case "df": return Double(df)
        case "p_two_sided": return Double(pTwoSided)
        case "p_less": return Double(pLess)
        case "p_greater": return Double(pGreater)
        case "estimate": return Double(estimate)
        case "standard_error": return Double(standardError)
        case "ci_low": return Double(ciLow)
        case "ci_high": return Double(ciHigh)
        default: return nil
        }
    }
}

extension AnovaResult {
    func replayValue(_ name: String) -> Double? {
        switch name {
        case "ss_between": return Double(ssBetween)
        case "ss_within": return Double(ssWithin)
        case "ss_total": return Double(ssTotal)
        case "df_between": return Double(dfBetween)
        case "df_within": return Double(dfWithin)
        case "ms_between": return Double(msBetween)
        case "ms_within": return Double(msWithin)
        case "f": return Double(f)
        case "p_value": return Double(pValue)
        case "eta_squared": return Double(etaSquared)
        case "omega_squared": return Double(omegaSquared)
        default: return nil
        }
    }
}

extension AnovaResultF32 {
    func replayValue(_ name: String) -> Double? {
        switch name {
        case "ss_between": return Double(ssBetween)
        case "ss_within": return Double(ssWithin)
        case "ss_total": return Double(ssTotal)
        case "df_between": return Double(dfBetween)
        case "df_within": return Double(dfWithin)
        case "ms_between": return Double(msBetween)
        case "ms_within": return Double(msWithin)
        case "f": return Double(f)
        case "p_value": return Double(pValue)
        case "eta_squared": return Double(etaSquared)
        case "omega_squared": return Double(omegaSquared)
        default: return nil
        }
    }
}

extension KruskalWallisResult {
    func replayValue(_ name: String) -> Double? {
        switch name {
        case "h": return Double(h)
        case "df": return Double(df)
        case "p_value": return Double(pValue)
        case "tie_correction": return Double(tieCorrection)
        default: return nil
        }
    }
}

extension KruskalWallisResultF32 {
    func replayValue(_ name: String) -> Double? {
        switch name {
        case "h": return Double(h)
        case "df": return Double(df)
        case "p_value": return Double(pValue)
        case "tie_correction": return Double(tieCorrection)
        default: return nil
        }
    }
}

extension FTestResult {
    func replayValue(_ name: String) -> Double? {
        switch name {
        case "statistic": return Double(statistic)
        case "df1": return Double(df1)
        case "df2": return Double(df2)
        case "p_less": return Double(pLess)
        case "p_greater": return Double(pGreater)
        case "p_two_sided": return Double(pTwoSided)
        default: return nil
        }
    }
}

extension FTestResultF32 {
    func replayValue(_ name: String) -> Double? {
        switch name {
        case "statistic": return Double(statistic)
        case "df1": return Double(df1)
        case "df2": return Double(df2)
        case "p_less": return Double(pLess)
        case "p_greater": return Double(pGreater)
        case "p_two_sided": return Double(pTwoSided)
        default: return nil
        }
    }
}

extension LeveneResult {
    func replayValue(_ name: String) -> Double? {
        switch name {
        case "statistic": return Double(statistic)
        case "df1": return Double(df1)
        case "df2": return Double(df2)
        case "p": return Double(p)
        default: return nil
        }
    }
}

extension LeveneResultF32 {
    func replayValue(_ name: String) -> Double? {
        switch name {
        case "statistic": return Double(statistic)
        case "df1": return Double(df1)
        case "df2": return Double(df2)
        case "p": return Double(p)
        default: return nil
        }
    }
}

extension BartlettResult {
    func replayValue(_ name: String) -> Double? {
        switch name {
        case "statistic": return Double(statistic)
        case "df": return Double(df)
        case "p": return Double(p)
        default: return nil
        }
    }
}

extension BartlettResultF32 {
    func replayValue(_ name: String) -> Double? {
        switch name {
        case "statistic": return Double(statistic)
        case "df": return Double(df)
        case "p": return Double(p)
        default: return nil
        }
    }
}

extension AdK {
    func replayValue(_ name: String) -> Double? {
        switch name {
        case "statistic": return Double(statistic)
        case "mean": return Double(mean)
        case "variance": return Double(variance)
        case "p_value": return Double(pValue)
        default: return nil
        }
    }
}

extension AdKF32 {
    func replayValue(_ name: String) -> Double? {
        switch name {
        case "statistic": return Double(statistic)
        case "mean": return Double(mean)
        case "variance": return Double(variance)
        case "p_value": return Double(pValue)
        default: return nil
        }
    }
}

extension KaplanMeier {
    func replayValue(_ name: String) -> Double? {
        switch name {
        case "steps": return Double(steps)
        case "below_first": return Double(belowFirst)
        case "below_first_variance": return Double(belowFirstVariance)
        default: return nil
        }
    }
}

extension KaplanMeierF32 {
    func replayValue(_ name: String) -> Double? {
        switch name {
        case "steps": return Double(steps)
        case "below_first": return Double(belowFirst)
        case "below_first_variance": return Double(belowFirstVariance)
        default: return nil
        }
    }
}

extension KaplanMeierMean {
    func replayValue(_ name: String) -> Double? {
        switch name {
        case "mean": return Double(mean)
        case "variance": return Double(variance)
        case "restricted": return Double(restricted)
        default: return nil
        }
    }
}

extension KaplanMeierMeanF32 {
    func replayValue(_ name: String) -> Double? {
        switch name {
        case "mean": return Double(mean)
        case "variance": return Double(variance)
        case "restricted": return Double(restricted)
        default: return nil
        }
    }
}

extension Logrank {
    func replayValue(_ name: String) -> Double? {
        switch name {
        case "score": return Double(score)
        case "variance": return Double(variance)
        case "statistic": return Double(statistic)
        case "p_value": return Double(pValue)
        default: return nil
        }
    }
}

extension LogrankF32 {
    func replayValue(_ name: String) -> Double? {
        switch name {
        case "score": return Double(score)
        case "variance": return Double(variance)
        case "statistic": return Double(statistic)
        case "p_value": return Double(pValue)
        default: return nil
        }
    }
}

extension CensoredKendall {
    func replayValue(_ name: String) -> Double? {
        switch name {
        case "tau": return Double(tau)
        case "score": return Double(score)
        case "variance": return Double(variance)
        case "statistic": return Double(statistic)
        case "p_value": return Double(pValue)
        default: return nil
        }
    }
}

extension CensoredKendallF32 {
    func replayValue(_ name: String) -> Double? {
        switch name {
        case "tau": return Double(tau)
        case "score": return Double(score)
        case "variance": return Double(variance)
        case "statistic": return Double(statistic)
        case "p_value": return Double(pValue)
        default: return nil
        }
    }
}

extension SampleSummary {
    func replayValue(_ name: String) -> Double? {
        switch name {
        case "count": return Double(count)
        case "mean": return Double(mean)
        case "variance": return Double(variance)
        case "std_dev": return Double(stdDev)
        case "std_error": return Double(stdError)
        case "mean_low": return Double(meanLow)
        case "mean_high": return Double(meanHigh)
        case "smallest": return Double(smallest)
        case "q1": return Double(q1)
        case "median": return Double(median)
        case "q3": return Double(q3)
        case "largest": return Double(largest)
        case "iqr": return Double(iqr)
        case "skewness": return Double(skewness)
        case "has_skewness": return Double(hasSkewness)
        case "kurtosis": return Double(kurtosis)
        case "has_kurtosis": return Double(hasKurtosis)
        default: return nil
        }
    }
}

extension SampleSummaryF32 {
    func replayValue(_ name: String) -> Double? {
        switch name {
        case "count": return Double(count)
        case "mean": return Double(mean)
        case "variance": return Double(variance)
        case "std_dev": return Double(stdDev)
        case "std_error": return Double(stdError)
        case "mean_low": return Double(meanLow)
        case "mean_high": return Double(meanHigh)
        case "smallest": return Double(smallest)
        case "q1": return Double(q1)
        case "median": return Double(median)
        case "q3": return Double(q3)
        case "largest": return Double(largest)
        case "iqr": return Double(iqr)
        case "skewness": return Double(skewness)
        case "has_skewness": return Double(hasSkewness)
        case "kurtosis": return Double(kurtosis)
        case "has_kurtosis": return Double(hasKurtosis)
        default: return nil
        }
    }
}

extension GroupComparison {
    func replayValue(_ name: String) -> Double? {
        switch name {
        case "count_x": return Double(countX)
        case "count_y": return Double(countY)
        case "mean_x": return Double(meanX)
        case "mean_y": return Double(meanY)
        case "difference": return Double(difference)
        case "t": return Double(t)
        case "df": return Double(df)
        case "p_two_sided": return Double(pTwoSided)
        case "difference_low": return Double(differenceLow)
        case "difference_high": return Double(differenceHigh)
        case "cohen_d": return Double(cohenD)
        case "hedges_g": return Double(hedgesG)
        case "g_low": return Double(gLow)
        case "g_high": return Double(gHigh)
        default: return nil
        }
    }
}

extension GroupComparisonF32 {
    func replayValue(_ name: String) -> Double? {
        switch name {
        case "count_x": return Double(countX)
        case "count_y": return Double(countY)
        case "mean_x": return Double(meanX)
        case "mean_y": return Double(meanY)
        case "difference": return Double(difference)
        case "t": return Double(t)
        case "df": return Double(df)
        case "p_two_sided": return Double(pTwoSided)
        case "difference_low": return Double(differenceLow)
        case "difference_high": return Double(differenceHigh)
        case "cohen_d": return Double(cohenD)
        case "hedges_g": return Double(hedgesG)
        case "g_low": return Double(gLow)
        case "g_high": return Double(gHigh)
        default: return nil
        }
    }
}

extension PairedComparison {
    func replayValue(_ name: String) -> Double? {
        switch name {
        case "count": return Double(count)
        case "mean_difference": return Double(meanDifference)
        case "sd_difference": return Double(sdDifference)
        case "t": return Double(t)
        case "df": return Double(df)
        case "p_two_sided": return Double(pTwoSided)
        case "difference_low": return Double(differenceLow)
        case "difference_high": return Double(differenceHigh)
        case "effect_dz": return Double(effectDz)
        case "dz_low": return Double(dzLow)
        case "dz_high": return Double(dzHigh)
        default: return nil
        }
    }
}

extension PairedComparisonF32 {
    func replayValue(_ name: String) -> Double? {
        switch name {
        case "count": return Double(count)
        case "mean_difference": return Double(meanDifference)
        case "sd_difference": return Double(sdDifference)
        case "t": return Double(t)
        case "df": return Double(df)
        case "p_two_sided": return Double(pTwoSided)
        case "difference_low": return Double(differenceLow)
        case "difference_high": return Double(differenceHigh)
        case "effect_dz": return Double(effectDz)
        case "dz_low": return Double(dzLow)
        case "dz_high": return Double(dzHigh)
        default: return nil
        }
    }
}

let replayTable64: [String: @Sendable (ReplayRow) throws -> ReplayValue] = [
    "anderson_darling_one_sample": { r in let v = try andersonDarlingOneSample(cdfValues: r.slice64()); return .fields { v.replayValue($0) } },
]

    "anderson_darling_sf": { r in .scalar(Double(try andersonDarlingSf(x: r.real64(), copies: r.int()))) },
]

    "anderson_darling_sf_at": { r in .scalar(Double(try andersonDarlingSfAt(x: r.real64(), copies: r.int(), c: r.real64()))) },
]

    "autocorrelation_biased": { r in .vector(try autocorrelationBiased(data: r.slice64(), maxLag: r.int()).map { Double($0) }) },
]

    "autocorrelation_unbiased": { r in .vector(try autocorrelationUnbiased(data: r.slice64(), maxLag: r.int()).map { Double($0) }) },
]

    "autocovariance_biased": { r in .vector(try autocovarianceBiased(data: r.slice64(), maxLag: r.int()).map { Double($0) }) },
]

    "autocovariance_unbiased": { r in .vector(try autocovarianceUnbiased(data: r.slice64(), maxLag: r.int()).map { Double($0) }) },
]

    "bandwidth_scott": { r in .scalar(Double(try bandwidthScott(data: r.slice64()))) },
]

    "bandwidth_silverman": { r in .scalar(Double(try bandwidthSilverman(data: r.slice64()))) },
]

    "bin_width_freedman_diaconis": { r in .scalar(Double(try binWidthFreedmanDiaconis(data: r.slice64()))) },
]

    "bin_width_scott": { r in .scalar(Double(try binWidthScott(data: r.slice64()))) },
]

    "bin_width_sturges": { r in .scalar(Double(try binWidthSturges(data: r.slice64()))) },
]

    "chi_square_independence": { r in let v = try chiSquareIndependence(table: r.table(), rows: r.int(), cols: r.int(), yates: r.bool()); return .fields { v.replayValue($0) } },
]

    "cohen_d": { r in .scalar(Double(try cohenD(x: r.slice64(), y: r.slice64()))) },
]

    "compare_paired": { r in let v = try comparePaired(before: r.slice64(), after: r.slice64(), confidence: r.real64()); return .fields { v.replayValue($0) } },
]

    "compare_two_groups": { r in let v = try compareTwoGroups(x: r.slice64(), y: r.slice64(), confidence: r.real64()); return .fields { v.replayValue($0) } },
]

    "cramers_v": { r in .scalar(Double(try cramersV(table: r.table(), rows: r.int(), cols: r.int()))) },
]

    "describe_sample": { r in let v = try describeSample(data: r.slice64(), confidence: r.real64()); return .fields { v.replayValue($0) } },
]

    "expected_counts": { r in .vector(try expectedCounts(table: r.table(), rows: r.int(), cols: r.int()).map { Double($0) }) },
]

    "f_test_variances": { r in let v = try fTestVariances(x: r.slice64(), y: r.slice64()); return .fields { v.replayValue($0) } },
]

    "fisher_conditional_odds_ratio": { r in .scalar(Double(try fisherConditionalOddsRatio(table: r.table()))) },
]

    "fisher_exact": { r in let v = try fisherExact(table: r.table(), alternative: r.int32(false)); return .fields { v.replayValue($0) } },
]

    "fisher_odds_ratio_interval": { r in let v = try fisherOddsRatioInterval(table: r.table(), confidence: r.real64(), alternative: r.int32(false)); return .fields { v.replayValue($0) } },
]

    "g_test_independence": { r in let v = try gTestIndependence(table: r.table(), rows: r.int(), cols: r.int()); return .fields { v.replayValue($0) } },
]

    "hedges_g": { r in .scalar(Double(try hedgesG(x: r.slice64(), y: r.slice64()))) },
]

    "histogram_weighted_density": { r in .vector(try histogramWeightedDensity(data: r.slice64(), weights: r.slice64(), edges: r.slice64()).map { Double($0) }) },
]

    "hodges_lehmann": { r in .scalar(Double(try hodgesLehmann(data: r.slice64()))) },
]

    "hodges_lehmann_shift": { r in .scalar(Double(try hodgesLehmannShift(x: r.slice64(), y: r.slice64()))) },
]

    "iqr": { r in .scalar(Double(try iqr(data: r.slice64(), kind: r.int32(true)))) },
]

    "kaplan_meier_at": { r in .scalar(Double(try kaplanMeierAt(t: r.real64(), stepsValues: r.slice64(), stepsCdf: r.slice64(), belowFirst: r.real64()))) },
]

    "kaplan_meier_interval": { r in let v = try kaplanMeierInterval(cdf: r.real64(), variance: r.real64(), censoring: r.int32(false), level: r.real64()); return .fields { v.replayValue($0) } },
]

    "kaplan_meier_quantile": { r in .scalar(Double(try kaplanMeierQuantile(p: r.real64(), stepsValues: r.slice64(), stepsCdf: r.slice64(), belowFirst: r.real64()))) },
]

    "kde_gaussian": { r in .scalar(Double(try kdeGaussian(data: r.slice64(), bandwidth: r.real64(), at: r.real64()))) },
]

    "kde_gaussian_cdf": { r in .scalar(Double(try kdeGaussianCdf(data: r.slice64(), bandwidth: r.real64(), at: r.real64()))) },
]

    "kendall_tau_b": { r in .scalar(Double(try kendallTauB(x: r.slice64(), y: r.slice64()))) },
]

    "kendall_tau_b_merge": { r in .scalar(Double(try kendallTauBMerge(x: r.slice64(), y: r.slice64()))) },
]

    "kolmogorov_exact_sf": { r in .scalar(Double(try kolmogorovExactSf(n: r.int(), d: r.real64()))) },
]

    "kolmogorov_sf": { r in .scalar(Double(try kolmogorovSf(x: r.real64()))) },
]

    "ks_one_sample": { r in let v = try ksOneSample(cdfValues: r.slice64(), method: r.int32(false)); return .fields { v.replayValue($0) } },
]

    "ks_two_sample": { r in let v = try ksTwoSample(x: r.slice64(), y: r.slice64(), method: r.int32(false)); return .fields { v.replayValue($0) } },
]

    "kuiper_one_sample": { r in let v = try kuiperOneSample(cdfValues: r.slice64()); return .fields { v.replayValue($0) } },
]

    "kuiper_sf": { r in .scalar(Double(try kuiperSf(x: r.real64()))) },
]

    "kuiper_two_sample": { r in let v = try kuiperTwoSample(x: r.slice64(), y: r.slice64()); return .fields { v.replayValue($0) } },
]

    "kurtosis": { r in .scalar(Double(try kurtosis(data: r.slice64(), bias: r.bool()))) },
]

    "linear_band": { r in let v = try linearBand(x: r.slice64(), y: r.slice64(), at: r.real64(), level: r.real64()); return .fields { v.replayValue($0) } },
]

    "linear_fit": { r in let v = try linearFit(x: r.slice64(), y: r.slice64()); return .fields { v.replayValue($0) } },
]

    "linear_fit_origin": { r in let v = try linearFitOrigin(x: r.slice64(), y: r.slice64()); return .fields { v.replayValue($0) } },
]

    "linear_fit_weighted": { r in let v = try linearFitWeighted(x: r.slice64(), y: r.slice64(), weights: r.slice64()); return .fields { v.replayValue($0) } },
]

    "ljung_box": { r in .scalar(Double(try ljungBox(data: r.slice64(), maxLag: r.int()))) },
]

    "mad": { r in .scalar(Double(try mad(data: r.slice64()))) },
]

    "mad_normal": { r in .scalar(Double(try madNormal(data: r.slice64()))) },
]

    "mann_whitney": { r in let v = try mannWhitney(x: r.slice64(), y: r.slice64(), alternative: r.int32(false), method: r.int32(false), continuity: r.bool()); return .fields { v.replayValue($0) } },
]

    "mcnemar": { r in let v = try mcnemar(b: r.uint64(), c: r.uint64(), exact: r.bool()); return .fields { v.replayValue($0) } },
]

    "mean": { r in .scalar(Double(try mean(data: r.slice64()))) },
]

    "median": { r in .scalar(Double(try median(data: r.slice64()))) },
]

    "p_adjust": { r in .vector(try pAdjust(p: r.slice64(), method: r.int32(false)).map { Double($0) }) },
]

    "pearson": { r in .scalar(Double(try pearson(x: r.slice64(), y: r.slice64()))) },
]

    "pearson_test": { r in let v = try pearsonTest(x: r.slice64(), y: r.slice64(), alternative: r.int32(false)); return .fields { v.replayValue($0) } },
]

    "phi_coefficient": { r in .scalar(Double(try phiCoefficient(a: r.uint64(), b: r.uint64(), c: r.uint64(), d: r.uint64()))) },
]

    "qn": { r in .scalar(Double(try qn(data: r.slice64()))) },
]

    "quantile": { r in .scalar(Double(try quantile(data: r.slice64(), p: r.real64(), kind: r.int32(true)))) },
]

    "quantile_sorted": { r in .scalar(Double(try quantileSorted(sorted: r.slice64(), p: r.real64(), kind: r.int32(true)))) },
]

    "rank": { r in .vector(try rank(data: r.slice64(), method: r.int32(false)).map { Double($0) }) },
]

    "ratio_of_means": { r in let v = try ratioOfMeans(x: r.slice64(), y: r.slice64(), variances: r.int32(false), confidence: r.real64()); return .fields { v.replayValue($0) } },
]

    "ratio_of_means_from_summary": { r in let v = try ratioOfMeansFromSummary(mean1: r.real64(), sd1: r.real64(), n1: r.int(), mean2: r.real64(), sd2: r.real64(), n2: r.int(), variances: r.int32(false), confidence: r.real64()); return .fields { v.replayValue($0) } },
]

    "ratio_of_means_paired": { r in let v = try ratioOfMeansPaired(x: r.slice64(), y: r.slice64(), confidence: r.real64()); return .fields { v.replayValue($0) } },
]

    "skewness": { r in .scalar(Double(try skewness(data: r.slice64(), bias: r.bool()))) },
]

    "sn": { r in .scalar(Double(try sn(data: r.slice64()))) },
]

    "sort_values": { r in .vector(try sortValues(data: r.slice64()).map { Double($0) }) },
]

    "spearman": { r in .scalar(Double(try spearman(x: r.slice64(), y: r.slice64()))) },
]

    "spearman_test": { r in let v = try spearmanTest(x: r.slice64(), y: r.slice64(), alternative: r.int32(false)); return .fields { v.replayValue($0) } },
]

    "t_test_one_sample": { r in let v = try tTestOneSample(x: r.slice64(), mu0: r.real64(), confidence: r.real64()); return .fields { v.replayValue($0) } },
]

    "t_test_one_sample_from_summary": { r in let v = try tTestOneSampleFromSummary(mean: r.real64(), sd: r.real64(), n: r.int(), mu0: r.real64(), confidence: r.real64()); return .fields { v.replayValue($0) } },
]

    "t_test_paired": { r in let v = try tTestPaired(x: r.slice64(), y: r.slice64(), confidence: r.real64()); return .fields { v.replayValue($0) } },
]

    "t_test_two_sample": { r in let v = try tTestTwoSample(x: r.slice64(), y: r.slice64(), variances: r.int32(false), confidence: r.real64()); return .fields { v.replayValue($0) } },
]

    "t_test_two_sample_from_summary": { r in let v = try tTestTwoSampleFromSummary(mean1: r.real64(), sd1: r.real64(), n1: r.int(), mean2: r.real64(), sd2: r.real64(), n2: r.int(), variances: r.int32(false), confidence: r.real64()); return .fields { v.replayValue($0) } },
]

    "theil_sen": { r in let v = try theilSen(x: r.slice64(), y: r.slice64(), level: r.real64()); return .fields { v.replayValue($0) } },
]

    "trimmed_mean": { r in .scalar(Double(try trimmedMean(data: r.slice64(), proportion: r.real64()))) },
]

    "variance": { r in .scalar(Double(try variance(data: r.slice64(), bias: r.bool()))) },
]

    "weighted_mean": { r in .scalar(Double(try weightedMean(data: r.slice64(), weights: r.slice64()))) },
]

    "weighted_median": { r in .scalar(Double(try weightedMedian(data: r.slice64(), weights: r.slice64()))) },
]

    "weighted_quantile": { r in .scalar(Double(try weightedQuantile(data: r.slice64(), weights: r.slice64(), p: r.real64()))) },
]

    "weighted_quantile_sorted": { r in .scalar(Double(try weightedQuantileSorted(sorted: r.slice64(), weights: r.slice64(), p: r.real64()))) },
]

    "weighted_variance": { r in .scalar(Double(try weightedVariance(data: r.slice64(), weights: r.slice64()))) },
]

    "weighted_variance_frequency": { r in .scalar(Double(try weightedVarianceFrequency(data: r.slice64(), weights: r.slice64()))) },
]

    "weighted_variance_reliability": { r in .scalar(Double(try weightedVarianceReliability(data: r.slice64(), weights: r.slice64()))) },
]

    "wilcoxon": { r in let v = try wilcoxon(data: r.slice64(), zero: r.int32(false), alternative: r.int32(false), method: r.int32(false), continuity: r.bool()); return .fields { v.replayValue($0) } },
]

    "winsorized_mean": { r in .scalar(Double(try winsorizedMean(data: r.slice64(), proportion: r.real64()))) },
]

let replayTable32: [String: @Sendable (ReplayRow) throws -> ReplayValue] = [
    "anderson_darling_one_sample": { r in let v = try andersonDarlingOneSample(cdfValues: r.slice32()); return .fields { v.replayValue($0) } },
]

    "anderson_darling_sf": { r in .scalar(Double(try andersonDarlingSf(x: r.real32(), copies: r.int()))) },
]

    "anderson_darling_sf_at": { r in .scalar(Double(try andersonDarlingSfAt(x: r.real32(), copies: r.int(), c: r.real32()))) },
]

    "autocorrelation_biased": { r in .vector(try autocorrelationBiased(data: r.slice32(), maxLag: r.int()).map { Double($0) }) },
]

    "autocorrelation_unbiased": { r in .vector(try autocorrelationUnbiased(data: r.slice32(), maxLag: r.int()).map { Double($0) }) },
]

    "autocovariance_biased": { r in .vector(try autocovarianceBiased(data: r.slice32(), maxLag: r.int()).map { Double($0) }) },
]

    "autocovariance_unbiased": { r in .vector(try autocovarianceUnbiased(data: r.slice32(), maxLag: r.int()).map { Double($0) }) },
]

    "bandwidth_scott": { r in .scalar(Double(try bandwidthScott(data: r.slice32()))) },
]

    "bandwidth_silverman": { r in .scalar(Double(try bandwidthSilverman(data: r.slice32()))) },
]

    "bin_width_freedman_diaconis": { r in .scalar(Double(try binWidthFreedmanDiaconis(data: r.slice32()))) },
]

    "bin_width_scott": { r in .scalar(Double(try binWidthScott(data: r.slice32()))) },
]

    "bin_width_sturges": { r in .scalar(Double(try binWidthSturges(data: r.slice32()))) },
]

    "chi_square_independence": { r in let v = try chiSquareIndependenceF32(table: r.table(), rows: r.int(), cols: r.int(), yates: r.bool()); return .fields { v.replayValue($0) } },
]

    "cohen_d": { r in .scalar(Double(try cohenD(x: r.slice32(), y: r.slice32()))) },
]

    "compare_paired": { r in let v = try comparePaired(before: r.slice32(), after: r.slice32(), confidence: r.real32()); return .fields { v.replayValue($0) } },
]

    "compare_two_groups": { r in let v = try compareTwoGroups(x: r.slice32(), y: r.slice32(), confidence: r.real32()); return .fields { v.replayValue($0) } },
]

    "cramers_v": { r in .scalar(Double(try cramersVF32(table: r.table(), rows: r.int(), cols: r.int()))) },
]

    "describe_sample": { r in let v = try describeSample(data: r.slice32(), confidence: r.real32()); return .fields { v.replayValue($0) } },
]

    "expected_counts": { r in .vector(try expectedCountsF32(table: r.table(), rows: r.int(), cols: r.int()).map { Double($0) }) },
]

    "f_test_variances": { r in let v = try fTestVariances(x: r.slice32(), y: r.slice32()); return .fields { v.replayValue($0) } },
]

    "fisher_conditional_odds_ratio": { r in .scalar(Double(try fisherConditionalOddsRatioF32(table: r.table()))) },
]

    "fisher_exact": { r in let v = try fisherExactF32(table: r.table(), alternative: r.int32(false)); return .fields { v.replayValue($0) } },
]

    "fisher_odds_ratio_interval": { r in let v = try fisherOddsRatioInterval(table: r.table(), confidence: r.real32(), alternative: r.int32(false)); return .fields { v.replayValue($0) } },
]

    "g_test_independence": { r in let v = try gTestIndependenceF32(table: r.table(), rows: r.int(), cols: r.int()); return .fields { v.replayValue($0) } },
]

    "hedges_g": { r in .scalar(Double(try hedgesG(x: r.slice32(), y: r.slice32()))) },
]

    "histogram_weighted_density": { r in .vector(try histogramWeightedDensity(data: r.slice32(), weights: r.slice32(), edges: r.slice32()).map { Double($0) }) },
]

    "hodges_lehmann": { r in .scalar(Double(try hodgesLehmann(data: r.slice32()))) },
]

    "hodges_lehmann_shift": { r in .scalar(Double(try hodgesLehmannShift(x: r.slice32(), y: r.slice32()))) },
]

    "iqr": { r in .scalar(Double(try iqr(data: r.slice32(), kind: r.int32(true)))) },
]

    "kaplan_meier_at": { r in .scalar(Double(try kaplanMeierAt(t: r.real32(), stepsValues: r.slice32(), stepsCdf: r.slice32(), belowFirst: r.real32()))) },
]

    "kaplan_meier_interval": { r in let v = try kaplanMeierInterval(cdf: r.real32(), variance: r.real32(), censoring: r.int32(false), level: r.real32()); return .fields { v.replayValue($0) } },
]

    "kaplan_meier_quantile": { r in .scalar(Double(try kaplanMeierQuantile(p: r.real32(), stepsValues: r.slice32(), stepsCdf: r.slice32(), belowFirst: r.real32()))) },
]

    "kde_gaussian": { r in .scalar(Double(try kdeGaussian(data: r.slice32(), bandwidth: r.real32(), at: r.real32()))) },
]

    "kde_gaussian_cdf": { r in .scalar(Double(try kdeGaussianCdf(data: r.slice32(), bandwidth: r.real32(), at: r.real32()))) },
]

    "kendall_tau_b": { r in .scalar(Double(try kendallTauB(x: r.slice32(), y: r.slice32()))) },
]

    "kendall_tau_b_merge": { r in .scalar(Double(try kendallTauBMerge(x: r.slice32(), y: r.slice32()))) },
]

    "kolmogorov_exact_sf": { r in .scalar(Double(try kolmogorovExactSf(n: r.int(), d: r.real32()))) },
]

    "kolmogorov_sf": { r in .scalar(Double(try kolmogorovSf(x: r.real32()))) },
]

    "ks_one_sample": { r in let v = try ksOneSample(cdfValues: r.slice32(), method: r.int32(false)); return .fields { v.replayValue($0) } },
]

    "ks_two_sample": { r in let v = try ksTwoSample(x: r.slice32(), y: r.slice32(), method: r.int32(false)); return .fields { v.replayValue($0) } },
]

    "kuiper_one_sample": { r in let v = try kuiperOneSample(cdfValues: r.slice32()); return .fields { v.replayValue($0) } },
]

    "kuiper_sf": { r in .scalar(Double(try kuiperSf(x: r.real32()))) },
]

    "kuiper_two_sample": { r in let v = try kuiperTwoSample(x: r.slice32(), y: r.slice32()); return .fields { v.replayValue($0) } },
]

    "kurtosis": { r in .scalar(Double(try kurtosis(data: r.slice32(), bias: r.bool()))) },
]

    "linear_band": { r in let v = try linearBand(x: r.slice32(), y: r.slice32(), at: r.real32(), level: r.real32()); return .fields { v.replayValue($0) } },
]

    "linear_fit": { r in let v = try linearFit(x: r.slice32(), y: r.slice32()); return .fields { v.replayValue($0) } },
]

    "linear_fit_origin": { r in let v = try linearFitOrigin(x: r.slice32(), y: r.slice32()); return .fields { v.replayValue($0) } },
]

    "linear_fit_weighted": { r in let v = try linearFitWeighted(x: r.slice32(), y: r.slice32(), weights: r.slice32()); return .fields { v.replayValue($0) } },
]

    "ljung_box": { r in .scalar(Double(try ljungBox(data: r.slice32(), maxLag: r.int()))) },
]

    "mad": { r in .scalar(Double(try mad(data: r.slice32()))) },
]

    "mad_normal": { r in .scalar(Double(try madNormal(data: r.slice32()))) },
]

    "mann_whitney": { r in let v = try mannWhitney(x: r.slice32(), y: r.slice32(), alternative: r.int32(false), method: r.int32(false), continuity: r.bool()); return .fields { v.replayValue($0) } },
]

    "mcnemar": { r in let v = try mcnemarF32(b: r.uint64(), c: r.uint64(), exact: r.bool()); return .fields { v.replayValue($0) } },
]

    "mean": { r in .scalar(Double(try mean(data: r.slice32()))) },
]

    "median": { r in .scalar(Double(try median(data: r.slice32()))) },
]

    "p_adjust": { r in .vector(try pAdjust(p: r.slice32(), method: r.int32(false)).map { Double($0) }) },
]

    "pearson": { r in .scalar(Double(try pearson(x: r.slice32(), y: r.slice32()))) },
]

    "pearson_test": { r in let v = try pearsonTest(x: r.slice32(), y: r.slice32(), alternative: r.int32(false)); return .fields { v.replayValue($0) } },
]

    "phi_coefficient": { r in .scalar(Double(try phiCoefficientF32(a: r.uint64(), b: r.uint64(), c: r.uint64(), d: r.uint64()))) },
]

    "qn": { r in .scalar(Double(try qn(data: r.slice32()))) },
]

    "quantile": { r in .scalar(Double(try quantile(data: r.slice32(), p: r.real32(), kind: r.int32(true)))) },
]

    "quantile_sorted": { r in .scalar(Double(try quantileSorted(sorted: r.slice32(), p: r.real32(), kind: r.int32(true)))) },
]

    "rank": { r in .vector(try rank(data: r.slice32(), method: r.int32(false)).map { Double($0) }) },
]

    "ratio_of_means": { r in let v = try ratioOfMeans(x: r.slice32(), y: r.slice32(), variances: r.int32(false), confidence: r.real32()); return .fields { v.replayValue($0) } },
]

    "ratio_of_means_from_summary": { r in let v = try ratioOfMeansFromSummary(mean1: r.real32(), sd1: r.real32(), n1: r.int(), mean2: r.real32(), sd2: r.real32(), n2: r.int(), variances: r.int32(false), confidence: r.real32()); return .fields { v.replayValue($0) } },
]

    "ratio_of_means_paired": { r in let v = try ratioOfMeansPaired(x: r.slice32(), y: r.slice32(), confidence: r.real32()); return .fields { v.replayValue($0) } },
]

    "skewness": { r in .scalar(Double(try skewness(data: r.slice32(), bias: r.bool()))) },
]

    "sn": { r in .scalar(Double(try sn(data: r.slice32()))) },
]

    "sort_values": { r in .vector(try sortValues(data: r.slice32()).map { Double($0) }) },
]

    "spearman": { r in .scalar(Double(try spearman(x: r.slice32(), y: r.slice32()))) },
]

    "spearman_test": { r in let v = try spearmanTest(x: r.slice32(), y: r.slice32(), alternative: r.int32(false)); return .fields { v.replayValue($0) } },
]

    "t_test_one_sample": { r in let v = try tTestOneSample(x: r.slice32(), mu0: r.real32(), confidence: r.real32()); return .fields { v.replayValue($0) } },
]

    "t_test_one_sample_from_summary": { r in let v = try tTestOneSampleFromSummary(mean: r.real32(), sd: r.real32(), n: r.int(), mu0: r.real32(), confidence: r.real32()); return .fields { v.replayValue($0) } },
]

    "t_test_paired": { r in let v = try tTestPaired(x: r.slice32(), y: r.slice32(), confidence: r.real32()); return .fields { v.replayValue($0) } },
]

    "t_test_two_sample": { r in let v = try tTestTwoSample(x: r.slice32(), y: r.slice32(), variances: r.int32(false), confidence: r.real32()); return .fields { v.replayValue($0) } },
]

    "t_test_two_sample_from_summary": { r in let v = try tTestTwoSampleFromSummary(mean1: r.real32(), sd1: r.real32(), n1: r.int(), mean2: r.real32(), sd2: r.real32(), n2: r.int(), variances: r.int32(false), confidence: r.real32()); return .fields { v.replayValue($0) } },
]

    "theil_sen": { r in let v = try theilSen(x: r.slice32(), y: r.slice32(), level: r.real32()); return .fields { v.replayValue($0) } },
]

    "trimmed_mean": { r in .scalar(Double(try trimmedMean(data: r.slice32(), proportion: r.real32()))) },
]

    "variance": { r in .scalar(Double(try variance(data: r.slice32(), bias: r.bool()))) },
]

    "weighted_mean": { r in .scalar(Double(try weightedMean(data: r.slice32(), weights: r.slice32()))) },
]

    "weighted_median": { r in .scalar(Double(try weightedMedian(data: r.slice32(), weights: r.slice32()))) },
]

    "weighted_quantile": { r in .scalar(Double(try weightedQuantile(data: r.slice32(), weights: r.slice32(), p: r.real32()))) },
]

    "weighted_quantile_sorted": { r in .scalar(Double(try weightedQuantileSorted(sorted: r.slice32(), weights: r.slice32(), p: r.real32()))) },
]

    "weighted_variance": { r in .scalar(Double(try weightedVariance(data: r.slice32(), weights: r.slice32()))) },
]

    "weighted_variance_frequency": { r in .scalar(Double(try weightedVarianceFrequency(data: r.slice32(), weights: r.slice32()))) },
]

    "weighted_variance_reliability": { r in .scalar(Double(try weightedVarianceReliability(data: r.slice32(), weights: r.slice32()))) },
]

    "wilcoxon": { r in let v = try wilcoxon(data: r.slice32(), zero: r.int32(false), alternative: r.int32(false), method: r.int32(false), continuity: r.bool()); return .fields { v.replayValue($0) } },
]

    "winsorized_mean": { r in .scalar(Double(try winsorizedMean(data: r.slice32(), proportion: r.real32()))) },
]
