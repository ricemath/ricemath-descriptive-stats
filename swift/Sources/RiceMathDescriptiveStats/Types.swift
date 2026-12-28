// DO NOT EDIT: written by tools/gen_swift.py from the C header.

import CRiceMathDescriptiveStats

/// The result `TestResult` of the C struct `RmStatsTestResult`.
public struct TestResult: Sendable, Equatable {
    public let statistic: Double
    public let pValue: Double
    init(_ c: RmStatsTestResult) {
        statistic = c.statistic
        pValue = c.p_value
    }
}

/// The result `TestResultF32` of the C struct `RmStatsTestResultF32`.
public struct TestResultF32: Sendable, Equatable {
    public let statistic: Float
    public let pValue: Float
    init(_ c: RmStatsTestResultF32) {
        statistic = c.statistic
        pValue = c.p_value
    }
}

/// The result `Categorical` of the C struct `RmStatsCategorical`.
public struct Categorical: Sendable, Equatable {
    public let statistic: Double
    public let df: Double
    public let pValue: Double
    public let minExpected: Double
    init(_ c: RmStatsCategorical) {
        statistic = c.statistic
        df = c.df
        pValue = c.p_value
        minExpected = c.min_expected
    }
}

/// The result `CategoricalF32` of the C struct `RmStatsCategoricalF32`.
public struct CategoricalF32: Sendable, Equatable {
    public let statistic: Float
    public let df: Float
    public let pValue: Float
    public let minExpected: Float
    init(_ c: RmStatsCategoricalF32) {
        statistic = c.statistic
        df = c.df
        pValue = c.p_value
        minExpected = c.min_expected
    }
}

/// The result `Interval` of the C struct `RmStatsInterval`.
public struct Interval: Sendable, Equatable {
    public let lower: Double
    public let upper: Double
    init(_ c: RmStatsInterval) {
        lower = c.lower
        upper = c.upper
    }
}

/// The result `IntervalF32` of the C struct `RmStatsIntervalF32`.
public struct IntervalF32: Sendable, Equatable {
    public let lower: Float
    public let upper: Float
    init(_ c: RmStatsIntervalF32) {
        lower = c.lower
        upper = c.upper
    }
}

/// The result `Ratio` of the C struct `RmStatsRatio`.
public struct Ratio: Sendable, Equatable {
    public let ratio: Double
    public let df: Double
    public let tQuantile: Double
    public let lower: Double
    public let upper: Double
    public let upTo: Double
    public let from: Double
    public let kind: Int32
    init(_ c: RmStatsRatio) {
        ratio = c.ratio
        df = c.df
        tQuantile = c.t_quantile
        lower = c.lower
        upper = c.upper
        upTo = c.up_to
        from = c.from
        kind = c.kind
    }
}

/// The result `RatioF32` of the C struct `RmStatsRatioF32`.
public struct RatioF32: Sendable, Equatable {
    public let ratio: Float
    public let df: Float
    public let tQuantile: Float
    public let lower: Float
    public let upper: Float
    public let upTo: Float
    public let from: Float
    public let kind: Int32
    init(_ c: RmStatsRatioF32) {
        ratio = c.ratio
        df = c.df
        tQuantile = c.t_quantile
        lower = c.lower
        upper = c.upper
        upTo = c.up_to
        from = c.from
        kind = c.kind
    }
}

/// The result `LineFit` of the C struct `RmStatsLineFit`.
public struct LineFit: Sendable, Equatable {
    public let slope: Double
    public let intercept: Double
    public let slopeSe: Double
    public let interceptSe: Double
    public let covariance: Double
    public let rSquared: Double
    public let residualSd: Double
    public let tSlope: Double
    public let pSlope: Double
    public let df: Double
    init(_ c: RmStatsLineFit) {
        slope = c.slope
        intercept = c.intercept
        slopeSe = c.slope_se
        interceptSe = c.intercept_se
        covariance = c.covariance
        rSquared = c.r_squared
        residualSd = c.residual_sd
        tSlope = c.t_slope
        pSlope = c.p_slope
        df = c.df
    }
}

/// The result `LineFitF32` of the C struct `RmStatsLineFitF32`.
public struct LineFitF32: Sendable, Equatable {
    public let slope: Float
    public let intercept: Float
    public let slopeSe: Float
    public let interceptSe: Float
    public let covariance: Float
    public let rSquared: Float
    public let residualSd: Float
    public let tSlope: Float
    public let pSlope: Float
    public let df: Float
    init(_ c: RmStatsLineFitF32) {
        slope = c.slope
        intercept = c.intercept
        slopeSe = c.slope_se
        interceptSe = c.intercept_se
        covariance = c.covariance
        rSquared = c.r_squared
        residualSd = c.residual_sd
        tSlope = c.t_slope
        pSlope = c.p_slope
        df = c.df
    }
}

/// The result `OriginFit` of the C struct `RmStatsOriginFit`.
public struct OriginFit: Sendable, Equatable {
    public let slope: Double
    public let slopeSe: Double
    public let rSquared: Double
    public let residualSd: Double
    public let tSlope: Double
    public let pSlope: Double
    public let df: Double
    init(_ c: RmStatsOriginFit) {
        slope = c.slope
        slopeSe = c.slope_se
        rSquared = c.r_squared
        residualSd = c.residual_sd
        tSlope = c.t_slope
        pSlope = c.p_slope
        df = c.df
    }
}

/// The result `OriginFitF32` of the C struct `RmStatsOriginFitF32`.
public struct OriginFitF32: Sendable, Equatable {
    public let slope: Float
    public let slopeSe: Float
    public let rSquared: Float
    public let residualSd: Float
    public let tSlope: Float
    public let pSlope: Float
    public let df: Float
    init(_ c: RmStatsOriginFitF32) {
        slope = c.slope
        slopeSe = c.slope_se
        rSquared = c.r_squared
        residualSd = c.residual_sd
        tSlope = c.t_slope
        pSlope = c.p_slope
        df = c.df
    }
}

/// The result `Band` of the C struct `RmStatsBand`.
public struct Band: Sendable, Equatable {
    public let estimate: Double
    public let confLower: Double
    public let confUpper: Double
    public let predLower: Double
    public let predUpper: Double
    init(_ c: RmStatsBand) {
        estimate = c.estimate
        confLower = c.conf_lower
        confUpper = c.conf_upper
        predLower = c.pred_lower
        predUpper = c.pred_upper
    }
}

/// The result `BandF32` of the C struct `RmStatsBandF32`.
public struct BandF32: Sendable, Equatable {
    public let estimate: Float
    public let confLower: Float
    public let confUpper: Float
    public let predLower: Float
    public let predUpper: Float
    init(_ c: RmStatsBandF32) {
        estimate = c.estimate
        confLower = c.conf_lower
        confUpper = c.conf_upper
        predLower = c.pred_lower
        predUpper = c.pred_upper
    }
}

/// The result `FitSummary` of the C struct `RmStatsFitSummary`.
public struct FitSummary: Sendable, Equatable {
    public let rSquared: Double
    public let residualSd: Double
    public let df: Double
    init(_ c: RmStatsFitSummary) {
        rSquared = c.r_squared
        residualSd = c.residual_sd
        df = c.df
    }
}

/// The result `FitSummaryF32` of the C struct `RmStatsFitSummaryF32`.
public struct FitSummaryF32: Sendable, Equatable {
    public let rSquared: Float
    public let residualSd: Float
    public let df: Float
    init(_ c: RmStatsFitSummaryF32) {
        rSquared = c.r_squared
        residualSd = c.residual_sd
        df = c.df
    }
}

/// The result `TheilSen` of the C struct `RmStatsTheilSen`.
public struct TheilSen: Sendable, Equatable {
    public let slope: Double
    public let intercept: Double
    public let slopeLower: Double
    public let slopeUpper: Double
    init(_ c: RmStatsTheilSen) {
        slope = c.slope
        intercept = c.intercept
        slopeLower = c.slope_lower
        slopeUpper = c.slope_upper
    }
}

/// The result `TheilSenF32` of the C struct `RmStatsTheilSenF32`.
public struct TheilSenF32: Sendable, Equatable {
    public let slope: Float
    public let intercept: Float
    public let slopeLower: Float
    public let slopeUpper: Float
    init(_ c: RmStatsTheilSenF32) {
        slope = c.slope
        intercept = c.intercept
        slopeLower = c.slope_lower
        slopeUpper = c.slope_upper
    }
}

/// The result `SketchQuantile` of the C struct `RmStatsSketchQuantile`.
public struct SketchQuantile: Sendable, Equatable {
    public let value: Double
    public let boundHolds: Int32
    init(_ c: RmStatsSketchQuantile) {
        value = c.value
        boundHolds = c.bound_holds
    }
}

/// The result `SketchQuantileF32` of the C struct `RmStatsSketchQuantileF32`.
public struct SketchQuantileF32: Sendable, Equatable {
    public let value: Float
    public let boundHolds: Int32
    init(_ c: RmStatsSketchQuantileF32) {
        value = c.value
        boundHolds = c.bound_holds
    }
}

/// The result `TTestResult` of the C struct `RmStatsTTestResult`.
public struct TTestResult: Sendable, Equatable {
    public let statistic: Double
    public let df: Double
    public let pTwoSided: Double
    public let pLess: Double
    public let pGreater: Double
    public let estimate: Double
    public let standardError: Double
    public let ciLow: Double
    public let ciHigh: Double
    init(_ c: RmStatsTTestResult) {
        statistic = c.statistic
        df = c.df
        pTwoSided = c.p_two_sided
        pLess = c.p_less
        pGreater = c.p_greater
        estimate = c.estimate
        standardError = c.standard_error
        ciLow = c.ci_low
        ciHigh = c.ci_high
    }
}

/// The result `TTestResultF32` of the C struct `RmStatsTTestResultF32`.
public struct TTestResultF32: Sendable, Equatable {
    public let statistic: Float
    public let df: Float
    public let pTwoSided: Float
    public let pLess: Float
    public let pGreater: Float
    public let estimate: Float
    public let standardError: Float
    public let ciLow: Float
    public let ciHigh: Float
    init(_ c: RmStatsTTestResultF32) {
        statistic = c.statistic
        df = c.df
        pTwoSided = c.p_two_sided
        pLess = c.p_less
        pGreater = c.p_greater
        estimate = c.estimate
        standardError = c.standard_error
        ciLow = c.ci_low
        ciHigh = c.ci_high
    }
}

/// The result `AnovaResult` of the C struct `RmStatsAnovaResult`.
public struct AnovaResult: Sendable, Equatable {
    public let ssBetween: Double
    public let ssWithin: Double
    public let ssTotal: Double
    public let dfBetween: Double
    public let dfWithin: Double
    public let msBetween: Double
    public let msWithin: Double
    public let f: Double
    public let pValue: Double
    public let etaSquared: Double
    public let omegaSquared: Double
    init(_ c: RmStatsAnovaResult) {
        ssBetween = c.ss_between
        ssWithin = c.ss_within
        ssTotal = c.ss_total
        dfBetween = c.df_between
        dfWithin = c.df_within
        msBetween = c.ms_between
        msWithin = c.ms_within
        f = c.f
        pValue = c.p_value
        etaSquared = c.eta_squared
        omegaSquared = c.omega_squared
    }
}

/// The result `AnovaResultF32` of the C struct `RmStatsAnovaResultF32`.
public struct AnovaResultF32: Sendable, Equatable {
    public let ssBetween: Float
    public let ssWithin: Float
    public let ssTotal: Float
    public let dfBetween: Float
    public let dfWithin: Float
    public let msBetween: Float
    public let msWithin: Float
    public let f: Float
    public let pValue: Float
    public let etaSquared: Float
    public let omegaSquared: Float
    init(_ c: RmStatsAnovaResultF32) {
        ssBetween = c.ss_between
        ssWithin = c.ss_within
        ssTotal = c.ss_total
        dfBetween = c.df_between
        dfWithin = c.df_within
        msBetween = c.ms_between
        msWithin = c.ms_within
        f = c.f
        pValue = c.p_value
        etaSquared = c.eta_squared
        omegaSquared = c.omega_squared
    }
}

/// The result `KruskalWallisResult` of the C struct `RmStatsKruskalWallisResult`.
public struct KruskalWallisResult: Sendable, Equatable {
    public let h: Double
    public let df: Double
    public let pValue: Double
    public let tieCorrection: Double
    init(_ c: RmStatsKruskalWallisResult) {
        h = c.h
        df = c.df
        pValue = c.p_value
        tieCorrection = c.tie_correction
    }
}

/// The result `KruskalWallisResultF32` of the C struct `RmStatsKruskalWallisResultF32`.
public struct KruskalWallisResultF32: Sendable, Equatable {
    public let h: Float
    public let df: Float
    public let pValue: Float
    public let tieCorrection: Float
    init(_ c: RmStatsKruskalWallisResultF32) {
        h = c.h
        df = c.df
        pValue = c.p_value
        tieCorrection = c.tie_correction
    }
}

/// The result `FTestResult` of the C struct `RmStatsFTestResult`.
public struct FTestResult: Sendable, Equatable {
    public let statistic: Double
    public let df1: Double
    public let df2: Double
    public let pLess: Double
    public let pGreater: Double
    public let pTwoSided: Double
    init(_ c: RmStatsFTestResult) {
        statistic = c.statistic
        df1 = c.df1
        df2 = c.df2
        pLess = c.p_less
        pGreater = c.p_greater
        pTwoSided = c.p_two_sided
    }
}

/// The result `FTestResultF32` of the C struct `RmStatsFTestResultF32`.
public struct FTestResultF32: Sendable, Equatable {
    public let statistic: Float
    public let df1: Float
    public let df2: Float
    public let pLess: Float
    public let pGreater: Float
    public let pTwoSided: Float
    init(_ c: RmStatsFTestResultF32) {
        statistic = c.statistic
        df1 = c.df1
        df2 = c.df2
        pLess = c.p_less
        pGreater = c.p_greater
        pTwoSided = c.p_two_sided
    }
}

/// The result `LeveneResult` of the C struct `RmStatsLeveneResult`.
public struct LeveneResult: Sendable, Equatable {
    public let statistic: Double
    public let df1: Double
    public let df2: Double
    public let p: Double
    init(_ c: RmStatsLeveneResult) {
        statistic = c.statistic
        df1 = c.df1
        df2 = c.df2
        p = c.p
    }
}

/// The result `LeveneResultF32` of the C struct `RmStatsLeveneResultF32`.
public struct LeveneResultF32: Sendable, Equatable {
    public let statistic: Float
    public let df1: Float
    public let df2: Float
    public let p: Float
    init(_ c: RmStatsLeveneResultF32) {
        statistic = c.statistic
        df1 = c.df1
        df2 = c.df2
        p = c.p
    }
}

/// The result `BartlettResult` of the C struct `RmStatsBartlettResult`.
public struct BartlettResult: Sendable, Equatable {
    public let statistic: Double
    public let df: Double
    public let p: Double
    init(_ c: RmStatsBartlettResult) {
        statistic = c.statistic
        df = c.df
        p = c.p
    }
}

/// The result `BartlettResultF32` of the C struct `RmStatsBartlettResultF32`.
public struct BartlettResultF32: Sendable, Equatable {
    public let statistic: Float
    public let df: Float
    public let p: Float
    init(_ c: RmStatsBartlettResultF32) {
        statistic = c.statistic
        df = c.df
        p = c.p
    }
}

/// The result `AdK` of the C struct `RmStatsAdK`.
public struct AdK: Sendable, Equatable {
    public let statistic: Double
    public let mean: Double
    public let variance: Double
    public let pValue: Double
    init(_ c: RmStatsAdK) {
        statistic = c.statistic
        mean = c.mean
        variance = c.variance
        pValue = c.p_value
    }
}

/// The result `AdKF32` of the C struct `RmStatsAdKF32`.
public struct AdKF32: Sendable, Equatable {
    public let statistic: Float
    public let mean: Float
    public let variance: Float
    public let pValue: Float
    init(_ c: RmStatsAdKF32) {
        statistic = c.statistic
        mean = c.mean
        variance = c.variance
        pValue = c.p_value
    }
}

/// The result `KaplanMeier` of the C struct `RmStatsKaplanMeier`.
public struct KaplanMeier: Sendable, Equatable {
    public let steps: Int
    public let belowFirst: Double
    public let belowFirstVariance: Double
    init(_ c: RmStatsKaplanMeier) {
        steps = c.steps
        belowFirst = c.below_first
        belowFirstVariance = c.below_first_variance
    }
}

/// The result `KaplanMeierF32` of the C struct `RmStatsKaplanMeierF32`.
public struct KaplanMeierF32: Sendable, Equatable {
    public let steps: Int
    public let belowFirst: Float
    public let belowFirstVariance: Float
    init(_ c: RmStatsKaplanMeierF32) {
        steps = c.steps
        belowFirst = c.below_first
        belowFirstVariance = c.below_first_variance
    }
}

/// The result `KaplanMeierMean` of the C struct `RmStatsKaplanMeierMean`.
public struct KaplanMeierMean: Sendable, Equatable {
    public let mean: Double
    public let variance: Double
    public let restricted: Int32
    init(_ c: RmStatsKaplanMeierMean) {
        mean = c.mean
        variance = c.variance
        restricted = c.restricted
    }
}

/// The result `KaplanMeierMeanF32` of the C struct `RmStatsKaplanMeierMeanF32`.
public struct KaplanMeierMeanF32: Sendable, Equatable {
    public let mean: Float
    public let variance: Float
    public let restricted: Int32
    init(_ c: RmStatsKaplanMeierMeanF32) {
        mean = c.mean
        variance = c.variance
        restricted = c.restricted
    }
}

/// The result `Logrank` of the C struct `RmStatsLogrank`.
public struct Logrank: Sendable, Equatable {
    public let score: Double
    public let variance: Double
    public let statistic: Double
    public let pValue: Double
    init(_ c: RmStatsLogrank) {
        score = c.score
        variance = c.variance
        statistic = c.statistic
        pValue = c.p_value
    }
}

/// The result `LogrankF32` of the C struct `RmStatsLogrankF32`.
public struct LogrankF32: Sendable, Equatable {
    public let score: Float
    public let variance: Float
    public let statistic: Float
    public let pValue: Float
    init(_ c: RmStatsLogrankF32) {
        score = c.score
        variance = c.variance
        statistic = c.statistic
        pValue = c.p_value
    }
}

/// The result `CensoredKendall` of the C struct `RmStatsCensoredKendall`.
public struct CensoredKendall: Sendable, Equatable {
    public let tau: Double
    public let score: Double
    public let variance: Double
    public let statistic: Double
    public let pValue: Double
    init(_ c: RmStatsCensoredKendall) {
        tau = c.tau
        score = c.score
        variance = c.variance
        statistic = c.statistic
        pValue = c.p_value
    }
}

/// The result `CensoredKendallF32` of the C struct `RmStatsCensoredKendallF32`.
public struct CensoredKendallF32: Sendable, Equatable {
    public let tau: Float
    public let score: Float
    public let variance: Float
    public let statistic: Float
    public let pValue: Float
    init(_ c: RmStatsCensoredKendallF32) {
        tau = c.tau
        score = c.score
        variance = c.variance
        statistic = c.statistic
        pValue = c.p_value
    }
}

/// The result `SampleSummary` of the C struct `RmStatsSampleSummary`.
public struct SampleSummary: Sendable, Equatable {
    public let count: UInt64
    public let mean: Double
    public let variance: Double
    public let stdDev: Double
    public let stdError: Double
    public let meanLow: Double
    public let meanHigh: Double
    public let smallest: Double
    public let q1: Double
    public let median: Double
    public let q3: Double
    public let largest: Double
    public let iqr: Double
    public let skewness: Double
    public let hasSkewness: Int32
    public let kurtosis: Double
    public let hasKurtosis: Int32
    init(_ c: RmStatsSampleSummary) {
        count = c.count
        mean = c.mean
        variance = c.variance
        stdDev = c.std_dev
        stdError = c.std_error
        meanLow = c.mean_low
        meanHigh = c.mean_high
        smallest = c.smallest
        q1 = c.q1
        median = c.median
        q3 = c.q3
        largest = c.largest
        iqr = c.iqr
        skewness = c.skewness
        hasSkewness = c.has_skewness
        kurtosis = c.kurtosis
        hasKurtosis = c.has_kurtosis
    }
}

/// The result `SampleSummaryF32` of the C struct `RmStatsSampleSummaryF32`.
public struct SampleSummaryF32: Sendable, Equatable {
    public let count: UInt64
    public let mean: Float
    public let variance: Float
    public let stdDev: Float
    public let stdError: Float
    public let meanLow: Float
    public let meanHigh: Float
    public let smallest: Float
    public let q1: Float
    public let median: Float
    public let q3: Float
    public let largest: Float
    public let iqr: Float
    public let skewness: Float
    public let hasSkewness: Int32
    public let kurtosis: Float
    public let hasKurtosis: Int32
    init(_ c: RmStatsSampleSummaryF32) {
        count = c.count
        mean = c.mean
        variance = c.variance
        stdDev = c.std_dev
        stdError = c.std_error
        meanLow = c.mean_low
        meanHigh = c.mean_high
        smallest = c.smallest
        q1 = c.q1
        median = c.median
        q3 = c.q3
        largest = c.largest
        iqr = c.iqr
        skewness = c.skewness
        hasSkewness = c.has_skewness
        kurtosis = c.kurtosis
        hasKurtosis = c.has_kurtosis
    }
}

/// The result `GroupComparison` of the C struct `RmStatsGroupComparison`.
public struct GroupComparison: Sendable, Equatable {
    public let countX: UInt64
    public let countY: UInt64
    public let meanX: Double
    public let meanY: Double
    public let difference: Double
    public let t: Double
    public let df: Double
    public let pTwoSided: Double
    public let differenceLow: Double
    public let differenceHigh: Double
    public let cohenD: Double
    public let hedgesG: Double
    public let gLow: Double
    public let gHigh: Double
    init(_ c: RmStatsGroupComparison) {
        countX = c.count_x
        countY = c.count_y
        meanX = c.mean_x
        meanY = c.mean_y
        difference = c.difference
        t = c.t
        df = c.df
        pTwoSided = c.p_two_sided
        differenceLow = c.difference_low
        differenceHigh = c.difference_high
        cohenD = c.cohen_d
        hedgesG = c.hedges_g
        gLow = c.g_low
        gHigh = c.g_high
    }
}

/// The result `GroupComparisonF32` of the C struct `RmStatsGroupComparisonF32`.
public struct GroupComparisonF32: Sendable, Equatable {
    public let countX: UInt64
    public let countY: UInt64
    public let meanX: Float
    public let meanY: Float
    public let difference: Float
    public let t: Float
    public let df: Float
    public let pTwoSided: Float
    public let differenceLow: Float
    public let differenceHigh: Float
    public let cohenD: Float
    public let hedgesG: Float
    public let gLow: Float
    public let gHigh: Float
    init(_ c: RmStatsGroupComparisonF32) {
        countX = c.count_x
        countY = c.count_y
        meanX = c.mean_x
        meanY = c.mean_y
        difference = c.difference
        t = c.t
        df = c.df
        pTwoSided = c.p_two_sided
        differenceLow = c.difference_low
        differenceHigh = c.difference_high
        cohenD = c.cohen_d
        hedgesG = c.hedges_g
        gLow = c.g_low
        gHigh = c.g_high
    }
}

/// The result `PairedComparison` of the C struct `RmStatsPairedComparison`.
public struct PairedComparison: Sendable, Equatable {
    public let count: UInt64
    public let meanDifference: Double
    public let sdDifference: Double
    public let t: Double
    public let df: Double
    public let pTwoSided: Double
    public let differenceLow: Double
    public let differenceHigh: Double
    public let effectDz: Double
    public let dzLow: Double
    public let dzHigh: Double
    init(_ c: RmStatsPairedComparison) {
        count = c.count
        meanDifference = c.mean_difference
        sdDifference = c.sd_difference
        t = c.t
        df = c.df
        pTwoSided = c.p_two_sided
        differenceLow = c.difference_low
        differenceHigh = c.difference_high
        effectDz = c.effect_dz
        dzLow = c.dz_low
        dzHigh = c.dz_high
    }
}

/// The result `PairedComparisonF32` of the C struct `RmStatsPairedComparisonF32`.
public struct PairedComparisonF32: Sendable, Equatable {
    public let count: UInt64
    public let meanDifference: Float
    public let sdDifference: Float
    public let t: Float
    public let df: Float
    public let pTwoSided: Float
    public let differenceLow: Float
    public let differenceHigh: Float
    public let effectDz: Float
    public let dzLow: Float
    public let dzHigh: Float
    init(_ c: RmStatsPairedComparisonF32) {
        count = c.count
        meanDifference = c.mean_difference
        sdDifference = c.sd_difference
        t = c.t
        df = c.df
        pTwoSided = c.p_two_sided
        differenceLow = c.difference_low
        differenceHigh = c.difference_high
        effectDz = c.effect_dz
        dzLow = c.dz_low
        dzHigh = c.dz_high
    }
}
