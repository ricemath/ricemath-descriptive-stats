// DO NOT EDIT: written by tools/gen_swift.py from the C header.

import CRiceMathDescriptiveStats

/// Anderson-Darling k-sample test of pooled data cut into samples by sizes.
/// C function: `rm_stats_anderson_darling_k_sample`
public func andersonDarlingKSample(data: [Double], sizes: [Int]) throws -> AdK {
    var out = RmStatsAdK()
    var workLens = [Int](repeating: Swift.max(16, data.count + sizes.count), count: 1)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    var scratch = [Double](repeating: 0, count: workLens[0])
    code = withIn(data) { (ptr_data: UnsafePointer<Double>, cnt_data: Int) -> Int32 in
withIn(sizes) { (ptr_sizes: UnsafePointer<Int>, cnt_sizes: Int) -> Int32 in
withMut(&scratch) { (ptr_scratch: UnsafeMutablePointer<Double>, cnt_scratch: Int) -> Int32 in
rm_stats_anderson_darling_k_sample(ptr_data, cnt_data, ptr_sizes, cnt_sizes, ptr_scratch, cnt_scratch, &out, &detail)
}
}
}
    } while code != 0 && growWork(code, detail, ["scratch"], &workLens)
    try check(code, detail)
    return AdK(out)
}

/// Anderson-Darling k-sample test of pooled data cut into samples by sizes.
/// C function: `rm_stats_anderson_darling_k_sample_f32`
public func andersonDarlingKSample(data: [Float], sizes: [Int]) throws -> AdKF32 {
    var out = RmStatsAdKF32()
    var workLens = [Int](repeating: Swift.max(16, data.count + sizes.count), count: 1)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    var scratch = [Float](repeating: 0, count: workLens[0])
    code = withIn(data) { (ptr_data: UnsafePointer<Float>, cnt_data: Int) -> Int32 in
withIn(sizes) { (ptr_sizes: UnsafePointer<Int>, cnt_sizes: Int) -> Int32 in
withMut(&scratch) { (ptr_scratch: UnsafeMutablePointer<Float>, cnt_scratch: Int) -> Int32 in
rm_stats_anderson_darling_k_sample_f32(ptr_data, cnt_data, ptr_sizes, cnt_sizes, ptr_scratch, cnt_scratch, &out, &detail)
}
}
}
    } while code != 0 && growWork(code, detail, ["scratch"], &workLens)
    try check(code, detail)
    return AdKF32(out)
}

/// Anderson-Darling one-sample test of CDF values (the input is reordered): statistic and p-value.
/// C function: `rm_stats_anderson_darling_one_sample`
public func andersonDarlingOneSample(cdfValues: [Double]) throws -> TestResult {
    var cdfValues = cdfValues
    var out = RmStatsTestResult()
    var workLens = [Int](repeating: Swift.max(16, cdfValues.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withMut(&cdfValues) { (ptr_cdf_values: UnsafeMutablePointer<Double>, cnt_cdf_values: Int) -> Int32 in
rm_stats_anderson_darling_one_sample(ptr_cdf_values, cnt_cdf_values, &out, &detail)
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return TestResult(out)
}

/// Anderson-Darling one-sample test of CDF values (the input is reordered): statistic and p-value.
/// C function: `rm_stats_anderson_darling_one_sample_f32`
public func andersonDarlingOneSample(cdfValues: [Float]) throws -> TestResultF32 {
    var cdfValues = cdfValues
    var out = RmStatsTestResultF32()
    var workLens = [Int](repeating: Swift.max(16, cdfValues.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withMut(&cdfValues) { (ptr_cdf_values: UnsafeMutablePointer<Float>, cnt_cdf_values: Int) -> Int32 in
rm_stats_anderson_darling_one_sample_f32(ptr_cdf_values, cnt_cdf_values, &out, &detail)
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return TestResultF32(out)
}

/// Anderson-Darling limit-law tail probability, unitless.
/// C function: `rm_stats_anderson_darling_sf`
public func andersonDarlingSf(x: Double, copies: Int) throws -> Double {
    var out: Double = 0
    var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = rm_stats_anderson_darling_sf(x, copies, &out, &detail)
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Anderson-Darling limit-law tail probability, unitless.
/// C function: `rm_stats_anderson_darling_sf_f32`
public func andersonDarlingSf(x: Float, copies: Int) throws -> Float {
    var out: Float = 0
    var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = rm_stats_anderson_darling_sf_f32(x, copies, &out, &detail)
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Anderson-Darling limit-law tail probability on a chosen contour position, unitless.
/// C function: `rm_stats_anderson_darling_sf_at`
public func andersonDarlingSfAt(x: Double, copies: Int, c: Double) throws -> Double {
    var out: Double = 0
    var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = rm_stats_anderson_darling_sf_at(x, copies, c, &out, &detail)
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Anderson-Darling limit-law tail probability on a chosen contour position, unitless.
/// C function: `rm_stats_anderson_darling_sf_at_f32`
public func andersonDarlingSfAt(x: Float, copies: Int, c: Float) throws -> Float {
    var out: Float = 0
    var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = rm_stats_anderson_darling_sf_at_f32(x, copies, c, &out, &detail)
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// One-way analysis of variance; values are the groups end to end, sizes their lengths.
/// C function: `rm_stats_anova_one_way`
public func anovaOneWay(values: [Double], sizes: [Int]) throws -> AnovaResult {
    var out = RmStatsAnovaResult()
    var workLens = [Int](repeating: Swift.max(16, values.count + sizes.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(values) { (ptr_values: UnsafePointer<Double>, cnt_values: Int) -> Int32 in
withIn(sizes) { (ptr_sizes: UnsafePointer<Int>, cnt_sizes: Int) -> Int32 in
rm_stats_anova_one_way(ptr_values, cnt_values, ptr_sizes, cnt_sizes, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return AnovaResult(out)
}

/// One-way analysis of variance; values are the groups end to end, sizes their lengths.
/// C function: `rm_stats_anova_one_way_f32`
public func anovaOneWay(values: [Float], sizes: [Int]) throws -> AnovaResultF32 {
    var out = RmStatsAnovaResultF32()
    var workLens = [Int](repeating: Swift.max(16, values.count + sizes.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(values) { (ptr_values: UnsafePointer<Float>, cnt_values: Int) -> Int32 in
withIn(sizes) { (ptr_sizes: UnsafePointer<Int>, cnt_sizes: Int) -> Int32 in
rm_stats_anova_one_way_f32(ptr_values, cnt_values, ptr_sizes, cnt_sizes, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return AnovaResultF32(out)
}

/// One-way analysis of variance from counts, means and standard deviations.
/// C function: `rm_stats_anova_one_way_from_summary`
public func anovaOneWayFromSummary(n: [Int], mean: [Double], sd: [Double]) throws -> AnovaResult {
    var out = RmStatsAnovaResult()
    try requireLength(mean.count, n.count, "mean")
    try requireLength(sd.count, n.count, "sd")
    var workLens = [Int](repeating: Swift.max(16, n.count + mean.count + sd.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(n) { (ptr_n: UnsafePointer<Int>, cnt_n: Int) -> Int32 in
withIn(mean) { (ptr_mean: UnsafePointer<Double>, cnt_mean: Int) -> Int32 in
withIn(sd) { (ptr_sd: UnsafePointer<Double>, cnt_sd: Int) -> Int32 in
rm_stats_anova_one_way_from_summary(ptr_n, ptr_mean, ptr_sd, cnt_n, &out, &detail)
}
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return AnovaResult(out)
}

/// One-way analysis of variance from counts, means and standard deviations.
/// C function: `rm_stats_anova_one_way_from_summary_f32`
public func anovaOneWayFromSummary(n: [Int], mean: [Float], sd: [Float]) throws -> AnovaResultF32 {
    var out = RmStatsAnovaResultF32()
    try requireLength(mean.count, n.count, "mean")
    try requireLength(sd.count, n.count, "sd")
    var workLens = [Int](repeating: Swift.max(16, n.count + mean.count + sd.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(n) { (ptr_n: UnsafePointer<Int>, cnt_n: Int) -> Int32 in
withIn(mean) { (ptr_mean: UnsafePointer<Float>, cnt_mean: Int) -> Int32 in
withIn(sd) { (ptr_sd: UnsafePointer<Float>, cnt_sd: Int) -> Int32 in
rm_stats_anova_one_way_from_summary_f32(ptr_n, ptr_mean, ptr_sd, cnt_n, &out, &detail)
}
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return AnovaResultF32(out)
}

/// Biased autocorrelation for lags 0 to `max_lag`, unitless.
/// C function: `rm_stats_autocorrelation_biased`
public func autocorrelationBiased(data: [Double], maxLag: Int) throws -> [Double] {
    var out = [Double](repeating: 0, count: Swift.max(maxLag + 1, 0))
    var workLens = [Int](repeating: Swift.max(16, data.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(data) { (ptr_data: UnsafePointer<Double>, cnt_data: Int) -> Int32 in
withMut(&out) { (ptr_out: UnsafeMutablePointer<Double>, cnt_out: Int) -> Int32 in
rm_stats_autocorrelation_biased(ptr_data, cnt_data, maxLag, ptr_out, cnt_out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Biased autocorrelation for lags 0 to `max_lag`, unitless.
/// C function: `rm_stats_autocorrelation_biased_f32`
public func autocorrelationBiased(data: [Float], maxLag: Int) throws -> [Float] {
    var out = [Float](repeating: 0, count: Swift.max(maxLag + 1, 0))
    var workLens = [Int](repeating: Swift.max(16, data.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(data) { (ptr_data: UnsafePointer<Float>, cnt_data: Int) -> Int32 in
withMut(&out) { (ptr_out: UnsafeMutablePointer<Float>, cnt_out: Int) -> Int32 in
rm_stats_autocorrelation_biased_f32(ptr_data, cnt_data, maxLag, ptr_out, cnt_out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Unbiased autocorrelation for lags 0 to `max_lag`, unitless.
/// C function: `rm_stats_autocorrelation_unbiased`
public func autocorrelationUnbiased(data: [Double], maxLag: Int) throws -> [Double] {
    var out = [Double](repeating: 0, count: Swift.max(maxLag + 1, 0))
    var workLens = [Int](repeating: Swift.max(16, data.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(data) { (ptr_data: UnsafePointer<Double>, cnt_data: Int) -> Int32 in
withMut(&out) { (ptr_out: UnsafeMutablePointer<Double>, cnt_out: Int) -> Int32 in
rm_stats_autocorrelation_unbiased(ptr_data, cnt_data, maxLag, ptr_out, cnt_out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Unbiased autocorrelation for lags 0 to `max_lag`, unitless.
/// C function: `rm_stats_autocorrelation_unbiased_f32`
public func autocorrelationUnbiased(data: [Float], maxLag: Int) throws -> [Float] {
    var out = [Float](repeating: 0, count: Swift.max(maxLag + 1, 0))
    var workLens = [Int](repeating: Swift.max(16, data.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(data) { (ptr_data: UnsafePointer<Float>, cnt_data: Int) -> Int32 in
withMut(&out) { (ptr_out: UnsafeMutablePointer<Float>, cnt_out: Int) -> Int32 in
rm_stats_autocorrelation_unbiased_f32(ptr_data, cnt_data, maxLag, ptr_out, cnt_out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Biased autocovariance for lags 0 to `max_lag`, in the squared unit of the data.
/// C function: `rm_stats_autocovariance_biased`
public func autocovarianceBiased(data: [Double], maxLag: Int) throws -> [Double] {
    var out = [Double](repeating: 0, count: Swift.max(maxLag + 1, 0))
    var workLens = [Int](repeating: Swift.max(16, data.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(data) { (ptr_data: UnsafePointer<Double>, cnt_data: Int) -> Int32 in
withMut(&out) { (ptr_out: UnsafeMutablePointer<Double>, cnt_out: Int) -> Int32 in
rm_stats_autocovariance_biased(ptr_data, cnt_data, maxLag, ptr_out, cnt_out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Biased autocovariance for lags 0 to `max_lag`, in the squared unit of the data.
/// C function: `rm_stats_autocovariance_biased_f32`
public func autocovarianceBiased(data: [Float], maxLag: Int) throws -> [Float] {
    var out = [Float](repeating: 0, count: Swift.max(maxLag + 1, 0))
    var workLens = [Int](repeating: Swift.max(16, data.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(data) { (ptr_data: UnsafePointer<Float>, cnt_data: Int) -> Int32 in
withMut(&out) { (ptr_out: UnsafeMutablePointer<Float>, cnt_out: Int) -> Int32 in
rm_stats_autocovariance_biased_f32(ptr_data, cnt_data, maxLag, ptr_out, cnt_out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Unbiased autocovariance for lags 0 to `max_lag`, in the squared unit of the data.
/// C function: `rm_stats_autocovariance_unbiased`
public func autocovarianceUnbiased(data: [Double], maxLag: Int) throws -> [Double] {
    var out = [Double](repeating: 0, count: Swift.max(maxLag + 1, 0))
    var workLens = [Int](repeating: Swift.max(16, data.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(data) { (ptr_data: UnsafePointer<Double>, cnt_data: Int) -> Int32 in
withMut(&out) { (ptr_out: UnsafeMutablePointer<Double>, cnt_out: Int) -> Int32 in
rm_stats_autocovariance_unbiased(ptr_data, cnt_data, maxLag, ptr_out, cnt_out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Unbiased autocovariance for lags 0 to `max_lag`, in the squared unit of the data.
/// C function: `rm_stats_autocovariance_unbiased_f32`
public func autocovarianceUnbiased(data: [Float], maxLag: Int) throws -> [Float] {
    var out = [Float](repeating: 0, count: Swift.max(maxLag + 1, 0))
    var workLens = [Int](repeating: Swift.max(16, data.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(data) { (ptr_data: UnsafePointer<Float>, cnt_data: Int) -> Int32 in
withMut(&out) { (ptr_out: UnsafeMutablePointer<Float>, cnt_out: Int) -> Int32 in
rm_stats_autocovariance_unbiased_f32(ptr_data, cnt_data, maxLag, ptr_out, cnt_out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Scott kernel bandwidth, in the unit of the data.
/// C function: `rm_stats_bandwidth_scott`
public func bandwidthScott(data: [Double]) throws -> Double {
    var out: Double = 0
    var workLens = [Int](repeating: Swift.max(16, data.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(data) { (ptr_data: UnsafePointer<Double>, cnt_data: Int) -> Int32 in
rm_stats_bandwidth_scott(ptr_data, cnt_data, &out, &detail)
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Scott kernel bandwidth, in the unit of the data.
/// C function: `rm_stats_bandwidth_scott_f32`
public func bandwidthScott(data: [Float]) throws -> Float {
    var out: Float = 0
    var workLens = [Int](repeating: Swift.max(16, data.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(data) { (ptr_data: UnsafePointer<Float>, cnt_data: Int) -> Int32 in
rm_stats_bandwidth_scott_f32(ptr_data, cnt_data, &out, &detail)
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Silverman kernel bandwidth, in the unit of the data.
/// C function: `rm_stats_bandwidth_silverman`
public func bandwidthSilverman(data: [Double]) throws -> Double {
    var out: Double = 0
    var workLens = [Int](repeating: Swift.max(16, data.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(data) { (ptr_data: UnsafePointer<Double>, cnt_data: Int) -> Int32 in
rm_stats_bandwidth_silverman(ptr_data, cnt_data, &out, &detail)
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Silverman kernel bandwidth, in the unit of the data.
/// C function: `rm_stats_bandwidth_silverman_f32`
public func bandwidthSilverman(data: [Float]) throws -> Float {
    var out: Float = 0
    var workLens = [Int](repeating: Swift.max(16, data.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(data) { (ptr_data: UnsafePointer<Float>, cnt_data: Int) -> Int32 in
rm_stats_bandwidth_silverman_f32(ptr_data, cnt_data, &out, &detail)
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Bartlett test of equal variances.
/// C function: `rm_stats_bartlett`
public func bartlett(values: [Double], sizes: [Int]) throws -> BartlettResult {
    var out = RmStatsBartlettResult()
    var workLens = [Int](repeating: Swift.max(16, values.count + sizes.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(values) { (ptr_values: UnsafePointer<Double>, cnt_values: Int) -> Int32 in
withIn(sizes) { (ptr_sizes: UnsafePointer<Int>, cnt_sizes: Int) -> Int32 in
rm_stats_bartlett(ptr_values, cnt_values, ptr_sizes, cnt_sizes, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return BartlettResult(out)
}

/// Bartlett test of equal variances.
/// C function: `rm_stats_bartlett_f32`
public func bartlett(values: [Float], sizes: [Int]) throws -> BartlettResultF32 {
    var out = RmStatsBartlettResultF32()
    var workLens = [Int](repeating: Swift.max(16, values.count + sizes.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(values) { (ptr_values: UnsafePointer<Float>, cnt_values: Int) -> Int32 in
withIn(sizes) { (ptr_sizes: UnsafePointer<Int>, cnt_sizes: Int) -> Int32 in
rm_stats_bartlett_f32(ptr_values, cnt_values, ptr_sizes, cnt_sizes, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return BartlettResultF32(out)
}

/// Bartlett test from counts and variances.
/// C function: `rm_stats_bartlett_from_summary`
public func bartlettFromSummary(n: [Int], variance: [Double]) throws -> BartlettResult {
    var out = RmStatsBartlettResult()
    try requireLength(variance.count, n.count, "variance")
    var workLens = [Int](repeating: Swift.max(16, n.count + variance.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(n) { (ptr_n: UnsafePointer<Int>, cnt_n: Int) -> Int32 in
withIn(variance) { (ptr_variance: UnsafePointer<Double>, cnt_variance: Int) -> Int32 in
rm_stats_bartlett_from_summary(ptr_n, ptr_variance, cnt_n, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return BartlettResult(out)
}

/// Bartlett test from counts and variances.
/// C function: `rm_stats_bartlett_from_summary_f32`
public func bartlettFromSummary(n: [Int], variance: [Float]) throws -> BartlettResultF32 {
    var out = RmStatsBartlettResultF32()
    try requireLength(variance.count, n.count, "variance")
    var workLens = [Int](repeating: Swift.max(16, n.count + variance.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(n) { (ptr_n: UnsafePointer<Int>, cnt_n: Int) -> Int32 in
withIn(variance) { (ptr_variance: UnsafePointer<Float>, cnt_variance: Int) -> Int32 in
rm_stats_bartlett_from_summary_f32(ptr_n, ptr_variance, cnt_n, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return BartlettResultF32(out)
}

/// Freedman-Diaconis bin width, in the unit of the data; sorts the data in place.
/// C function: `rm_stats_bin_width_freedman_diaconis`
public func binWidthFreedmanDiaconis(data: [Double]) throws -> Double {
    var data = data
    var out: Double = 0
    var workLens = [Int](repeating: Swift.max(16, data.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withMut(&data) { (ptr_data: UnsafeMutablePointer<Double>, cnt_data: Int) -> Int32 in
rm_stats_bin_width_freedman_diaconis(ptr_data, cnt_data, &out, &detail)
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Freedman-Diaconis bin width, in the unit of the data; sorts the data in place.
/// C function: `rm_stats_bin_width_freedman_diaconis_f32`
public func binWidthFreedmanDiaconis(data: [Float]) throws -> Float {
    var data = data
    var out: Float = 0
    var workLens = [Int](repeating: Swift.max(16, data.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withMut(&data) { (ptr_data: UnsafeMutablePointer<Float>, cnt_data: Int) -> Int32 in
rm_stats_bin_width_freedman_diaconis_f32(ptr_data, cnt_data, &out, &detail)
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Scott bin width, in the unit of the data.
/// C function: `rm_stats_bin_width_scott`
public func binWidthScott(data: [Double]) throws -> Double {
    var out: Double = 0
    var workLens = [Int](repeating: Swift.max(16, data.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(data) { (ptr_data: UnsafePointer<Double>, cnt_data: Int) -> Int32 in
rm_stats_bin_width_scott(ptr_data, cnt_data, &out, &detail)
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Scott bin width, in the unit of the data.
/// C function: `rm_stats_bin_width_scott_f32`
public func binWidthScott(data: [Float]) throws -> Float {
    var out: Float = 0
    var workLens = [Int](repeating: Swift.max(16, data.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(data) { (ptr_data: UnsafePointer<Float>, cnt_data: Int) -> Int32 in
rm_stats_bin_width_scott_f32(ptr_data, cnt_data, &out, &detail)
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Sturges bin width, in the unit of the data.
/// C function: `rm_stats_bin_width_sturges`
public func binWidthSturges(data: [Double]) throws -> Double {
    var out: Double = 0
    var workLens = [Int](repeating: Swift.max(16, data.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(data) { (ptr_data: UnsafePointer<Double>, cnt_data: Int) -> Int32 in
rm_stats_bin_width_sturges(ptr_data, cnt_data, &out, &detail)
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Sturges bin width, in the unit of the data.
/// C function: `rm_stats_bin_width_sturges_f32`
public func binWidthSturges(data: [Float]) throws -> Float {
    var out: Float = 0
    var workLens = [Int](repeating: Swift.max(16, data.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(data) { (ptr_data: UnsafePointer<Float>, cnt_data: Int) -> Int32 in
rm_stats_bin_width_sturges_f32(ptr_data, cnt_data, &out, &detail)
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Brown-Forsythe test (Levene about the median); work holds N values.
/// C function: `rm_stats_brown_forsythe`
public func brownForsythe(values: [Double], sizes: [Int]) throws -> LeveneResult {
    var out = RmStatsLeveneResult()
    var workLens = [Int](repeating: Swift.max(16, values.count + sizes.count), count: 1)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    var work = [Double](repeating: 0, count: workLens[0])
    code = withIn(values) { (ptr_values: UnsafePointer<Double>, cnt_values: Int) -> Int32 in
withIn(sizes) { (ptr_sizes: UnsafePointer<Int>, cnt_sizes: Int) -> Int32 in
withMut(&work) { (ptr_work: UnsafeMutablePointer<Double>, cnt_work: Int) -> Int32 in
rm_stats_brown_forsythe(ptr_values, cnt_values, ptr_sizes, cnt_sizes, ptr_work, cnt_work, &out, &detail)
}
}
}
    } while code != 0 && growWork(code, detail, ["work"], &workLens)
    try check(code, detail)
    return LeveneResult(out)
}

/// Brown-Forsythe test (Levene about the median); work holds N values.
/// C function: `rm_stats_brown_forsythe_f32`
public func brownForsythe(values: [Float], sizes: [Int]) throws -> LeveneResultF32 {
    var out = RmStatsLeveneResultF32()
    var workLens = [Int](repeating: Swift.max(16, values.count + sizes.count), count: 1)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    var work = [Float](repeating: 0, count: workLens[0])
    code = withIn(values) { (ptr_values: UnsafePointer<Float>, cnt_values: Int) -> Int32 in
withIn(sizes) { (ptr_sizes: UnsafePointer<Int>, cnt_sizes: Int) -> Int32 in
withMut(&work) { (ptr_work: UnsafeMutablePointer<Float>, cnt_work: Int) -> Int32 in
rm_stats_brown_forsythe_f32(ptr_values, cnt_values, ptr_sizes, cnt_sizes, ptr_work, cnt_work, &out, &detail)
}
}
}
    } while code != 0 && growWork(code, detail, ["work"], &workLens)
    try check(code, detail)
    return LeveneResultF32(out)
}

/// Chi-square goodness of fit of counts to expected counts.
/// C function: `rm_stats_chi_square_gof`
public func chiSquareGof(observed: [UInt64], expected: [Double], estimatedParameters: Int) throws -> Categorical {
    var out = RmStatsCategorical()
    var workLens = [Int](repeating: Swift.max(16, observed.count + expected.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(observed) { (ptr_observed: UnsafePointer<UInt64>, cnt_observed: Int) -> Int32 in
withIn(expected) { (ptr_expected: UnsafePointer<Double>, cnt_expected: Int) -> Int32 in
rm_stats_chi_square_gof(ptr_observed, cnt_observed, ptr_expected, cnt_expected, estimatedParameters, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return Categorical(out)
}

/// Chi-square goodness of fit of counts to expected counts.
/// C function: `rm_stats_chi_square_gof_f32`
public func chiSquareGof(observed: [UInt64], expected: [Float], estimatedParameters: Int) throws -> CategoricalF32 {
    var out = RmStatsCategoricalF32()
    var workLens = [Int](repeating: Swift.max(16, observed.count + expected.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(observed) { (ptr_observed: UnsafePointer<UInt64>, cnt_observed: Int) -> Int32 in
withIn(expected) { (ptr_expected: UnsafePointer<Float>, cnt_expected: Int) -> Int32 in
rm_stats_chi_square_gof_f32(ptr_observed, cnt_observed, ptr_expected, cnt_expected, estimatedParameters, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return CategoricalF32(out)
}

/// Chi-square goodness of fit of counts to equal expected counts.
/// C function: `rm_stats_chi_square_gof_uniform`
public func chiSquareGofUniform(observed: [UInt64]) throws -> Categorical {
    var out = RmStatsCategorical()
    var workLens = [Int](repeating: Swift.max(16, observed.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(observed) { (ptr_observed: UnsafePointer<UInt64>, cnt_observed: Int) -> Int32 in
rm_stats_chi_square_gof_uniform(ptr_observed, cnt_observed, &out, &detail)
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return Categorical(out)
}

/// Chi-square goodness of fit of counts to equal expected counts.
/// C function: `rm_stats_chi_square_gof_uniform_f32`
public func chiSquareGofUniformF32(observed: [UInt64]) throws -> CategoricalF32 {
    var out = RmStatsCategoricalF32()
    var workLens = [Int](repeating: Swift.max(16, observed.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(observed) { (ptr_observed: UnsafePointer<UInt64>, cnt_observed: Int) -> Int32 in
rm_stats_chi_square_gof_uniform_f32(ptr_observed, cnt_observed, &out, &detail)
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return CategoricalF32(out)
}

/// Chi-square test of independence of a row-major table, with an optional Yates correction (0 or 1).
/// C function: `rm_stats_chi_square_independence`
public func chiSquareIndependence(table: [UInt64], rows: Int, cols: Int, yates: Bool) throws -> Categorical {
    var out = RmStatsCategorical()
    try requireLength(table.count, rows * cols, "table")
    var workLens = [Int](repeating: Swift.max(16, table.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(table) { (ptr_table: UnsafePointer<UInt64>, cnt_table: Int) -> Int32 in
rm_stats_chi_square_independence(ptr_table, rows, cols, (yates ? 1 : 0), &out, &detail)
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return Categorical(out)
}

/// Chi-square test of independence of a row-major table, with an optional Yates correction (0 or 1).
/// C function: `rm_stats_chi_square_independence_f32`
public func chiSquareIndependenceF32(table: [UInt64], rows: Int, cols: Int, yates: Bool) throws -> CategoricalF32 {
    var out = RmStatsCategoricalF32()
    try requireLength(table.count, rows * cols, "table")
    var workLens = [Int](repeating: Swift.max(16, table.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(table) { (ptr_table: UnsafePointer<UInt64>, cnt_table: Int) -> Int32 in
rm_stats_chi_square_independence_f32(ptr_table, rows, cols, (yates ? 1 : 0), &out, &detail)
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return CategoricalF32(out)
}

/// Cohen d effect size of two samples, unitless.
/// C function: `rm_stats_cohen_d`
public func cohenD(x: [Double], y: [Double]) throws -> Double {
    var out: Double = 0
    var workLens = [Int](repeating: Swift.max(16, x.count + y.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(x) { (ptr_x: UnsafePointer<Double>, cnt_x: Int) -> Int32 in
withIn(y) { (ptr_y: UnsafePointer<Double>, cnt_y: Int) -> Int32 in
rm_stats_cohen_d(ptr_x, cnt_x, ptr_y, cnt_y, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Cohen d effect size of two samples, unitless.
/// C function: `rm_stats_cohen_d_f32`
public func cohenD(x: [Float], y: [Float]) throws -> Float {
    var out: Float = 0
    var workLens = [Int](repeating: Swift.max(16, x.count + y.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(x) { (ptr_x: UnsafePointer<Float>, cnt_x: Int) -> Int32 in
withIn(y) { (ptr_y: UnsafePointer<Float>, cnt_y: Int) -> Int32 in
rm_stats_cohen_d_f32(ptr_x, cnt_x, ptr_y, cnt_y, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Compare paired values (before, after) in one record; confidence is a fraction.
/// C function: `rm_stats_compare_paired`
public func comparePaired(before: [Double], after: [Double], confidence: Double) throws -> PairedComparison {
    var out = RmStatsPairedComparison()
    var workLens = [Int](repeating: Swift.max(16, before.count + after.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(before) { (ptr_before: UnsafePointer<Double>, cnt_before: Int) -> Int32 in
withIn(after) { (ptr_after: UnsafePointer<Double>, cnt_after: Int) -> Int32 in
rm_stats_compare_paired(ptr_before, cnt_before, ptr_after, cnt_after, confidence, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return PairedComparison(out)
}

/// Compare paired values (before, after) in one record; confidence is a fraction.
/// C function: `rm_stats_compare_paired_f32`
public func comparePaired(before: [Float], after: [Float], confidence: Float) throws -> PairedComparisonF32 {
    var out = RmStatsPairedComparisonF32()
    var workLens = [Int](repeating: Swift.max(16, before.count + after.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(before) { (ptr_before: UnsafePointer<Float>, cnt_before: Int) -> Int32 in
withIn(after) { (ptr_after: UnsafePointer<Float>, cnt_after: Int) -> Int32 in
rm_stats_compare_paired_f32(ptr_before, cnt_before, ptr_after, cnt_after, confidence, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return PairedComparisonF32(out)
}

/// Compare two independent groups in one record (Welch); confidence is a fraction.
/// C function: `rm_stats_compare_two_groups`
public func compareTwoGroups(x: [Double], y: [Double], confidence: Double) throws -> GroupComparison {
    var out = RmStatsGroupComparison()
    var workLens = [Int](repeating: Swift.max(16, x.count + y.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(x) { (ptr_x: UnsafePointer<Double>, cnt_x: Int) -> Int32 in
withIn(y) { (ptr_y: UnsafePointer<Double>, cnt_y: Int) -> Int32 in
rm_stats_compare_two_groups(ptr_x, cnt_x, ptr_y, cnt_y, confidence, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return GroupComparison(out)
}

/// Compare two independent groups in one record (Welch); confidence is a fraction.
/// C function: `rm_stats_compare_two_groups_f32`
public func compareTwoGroups(x: [Float], y: [Float], confidence: Float) throws -> GroupComparisonF32 {
    var out = RmStatsGroupComparisonF32()
    var workLens = [Int](repeating: Swift.max(16, x.count + y.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(x) { (ptr_x: UnsafePointer<Float>, cnt_x: Int) -> Int32 in
withIn(y) { (ptr_y: UnsafePointer<Float>, cnt_y: Int) -> Int32 in
rm_stats_compare_two_groups_f32(ptr_x, cnt_x, ptr_y, cnt_y, confidence, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return GroupComparisonF32(out)
}

/// Cramer's V of a row-major table, unitless.
/// C function: `rm_stats_cramers_v`
public func cramersV(table: [UInt64], rows: Int, cols: Int) throws -> Double {
    var out: Double = 0
    try requireLength(table.count, rows * cols, "table")
    var workLens = [Int](repeating: Swift.max(16, table.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(table) { (ptr_table: UnsafePointer<UInt64>, cnt_table: Int) -> Int32 in
rm_stats_cramers_v(ptr_table, rows, cols, &out, &detail)
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Cramer's V of a row-major table, unitless.
/// C function: `rm_stats_cramers_v_f32`
public func cramersVF32(table: [UInt64], rows: Int, cols: Int) throws -> Float {
    var out: Float = 0
    try requireLength(table.count, rows * cols, "table")
    var workLens = [Int](repeating: Swift.max(16, table.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(table) { (ptr_table: UnsafePointer<UInt64>, cnt_table: Int) -> Int32 in
rm_stats_cramers_v_f32(ptr_table, rows, cols, &out, &detail)
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Describe one sample in one record; work has the length of data or more; confidence is a fraction.
/// C function: `rm_stats_describe_sample`
public func describeSample(data: [Double], confidence: Double) throws -> SampleSummary {
    var out = RmStatsSampleSummary()
    var workLens = [Int](repeating: Swift.max(16, data.count), count: 1)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    var work = [Double](repeating: 0, count: workLens[0])
    code = withIn(data) { (ptr_data: UnsafePointer<Double>, cnt_data: Int) -> Int32 in
withMut(&work) { (ptr_work: UnsafeMutablePointer<Double>, cnt_work: Int) -> Int32 in
rm_stats_describe_sample(ptr_data, cnt_data, confidence, ptr_work, cnt_work, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, ["work"], &workLens)
    try check(code, detail)
    return SampleSummary(out)
}

/// Describe one sample in one record; work has the length of data or more; confidence is a fraction.
/// C function: `rm_stats_describe_sample_f32`
public func describeSample(data: [Float], confidence: Float) throws -> SampleSummaryF32 {
    var out = RmStatsSampleSummaryF32()
    var workLens = [Int](repeating: Swift.max(16, data.count), count: 1)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    var work = [Float](repeating: 0, count: workLens[0])
    code = withIn(data) { (ptr_data: UnsafePointer<Float>, cnt_data: Int) -> Int32 in
withMut(&work) { (ptr_work: UnsafeMutablePointer<Float>, cnt_work: Int) -> Int32 in
rm_stats_describe_sample_f32(ptr_data, cnt_data, confidence, ptr_work, cnt_work, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, ["work"], &workLens)
    try check(code, detail)
    return SampleSummaryF32(out)
}

/// Expected counts of a row-major table; out holds rows times cols values.
/// C function: `rm_stats_expected_counts`
public func expectedCounts(table: [UInt64], rows: Int, cols: Int) throws -> [Double] {
    var out = [Double](repeating: 0, count: Swift.max(rows * cols, 0))
    try requireLength(table.count, rows * cols, "table")
    var workLens = [Int](repeating: Swift.max(16, table.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(table) { (ptr_table: UnsafePointer<UInt64>, cnt_table: Int) -> Int32 in
withMut(&out) { (ptr_out: UnsafeMutablePointer<Double>, cnt_out: Int) -> Int32 in
rm_stats_expected_counts(ptr_table, rows, cols, ptr_out, cnt_out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Expected counts of a row-major table; out holds rows times cols values.
/// C function: `rm_stats_expected_counts_f32`
public func expectedCountsF32(table: [UInt64], rows: Int, cols: Int) throws -> [Float] {
    var out = [Float](repeating: 0, count: Swift.max(rows * cols, 0))
    try requireLength(table.count, rows * cols, "table")
    var workLens = [Int](repeating: Swift.max(16, table.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(table) { (ptr_table: UnsafePointer<UInt64>, cnt_table: Int) -> Int32 in
withMut(&out) { (ptr_out: UnsafeMutablePointer<Float>, cnt_out: Int) -> Int32 in
rm_stats_expected_counts_f32(ptr_table, rows, cols, ptr_out, cnt_out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// F test of two variances.
/// C function: `rm_stats_f_test_variances`
public func fTestVariances(x: [Double], y: [Double]) throws -> FTestResult {
    var out = RmStatsFTestResult()
    var workLens = [Int](repeating: Swift.max(16, x.count + y.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(x) { (ptr_x: UnsafePointer<Double>, cnt_x: Int) -> Int32 in
withIn(y) { (ptr_y: UnsafePointer<Double>, cnt_y: Int) -> Int32 in
rm_stats_f_test_variances(ptr_x, cnt_x, ptr_y, cnt_y, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return FTestResult(out)
}

/// F test of two variances.
/// C function: `rm_stats_f_test_variances_f32`
public func fTestVariances(x: [Float], y: [Float]) throws -> FTestResultF32 {
    var out = RmStatsFTestResultF32()
    var workLens = [Int](repeating: Swift.max(16, x.count + y.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(x) { (ptr_x: UnsafePointer<Float>, cnt_x: Int) -> Int32 in
withIn(y) { (ptr_y: UnsafePointer<Float>, cnt_y: Int) -> Int32 in
rm_stats_f_test_variances_f32(ptr_x, cnt_x, ptr_y, cnt_y, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return FTestResultF32(out)
}

/// Conditional odds ratio of a 2 by 2 table, unitless.
/// C function: `rm_stats_fisher_conditional_odds_ratio`
public func fisherConditionalOddsRatio(table: [UInt64]) throws -> Double {
    var out: Double = 0
    try requireLength(table.count, 4, "table")
    var workLens = [Int](repeating: Swift.max(16, table.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(table) { (ptr_table: UnsafePointer<UInt64>, cnt_table: Int) -> Int32 in
rm_stats_fisher_conditional_odds_ratio(ptr_table, &out, &detail)
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Conditional odds ratio of a 2 by 2 table, unitless.
/// C function: `rm_stats_fisher_conditional_odds_ratio_f32`
public func fisherConditionalOddsRatioF32(table: [UInt64]) throws -> Float {
    var out: Float = 0
    try requireLength(table.count, 4, "table")
    var workLens = [Int](repeating: Swift.max(16, table.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(table) { (ptr_table: UnsafePointer<UInt64>, cnt_table: Int) -> Int32 in
rm_stats_fisher_conditional_odds_ratio_f32(ptr_table, &out, &detail)
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Fisher exact test of a 2 by 2 table: odds ratio and p-value.
/// C function: `rm_stats_fisher_exact`
public func fisherExact(table: [UInt64], alternative: Int32) throws -> TestResult {
    var out = RmStatsTestResult()
    try requireLength(table.count, 4, "table")
    var workLens = [Int](repeating: Swift.max(16, table.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(table) { (ptr_table: UnsafePointer<UInt64>, cnt_table: Int) -> Int32 in
rm_stats_fisher_exact(ptr_table, alternative, &out, &detail)
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return TestResult(out)
}

/// Fisher exact test of a 2 by 2 table: odds ratio and p-value.
/// C function: `rm_stats_fisher_exact_f32`
public func fisherExactF32(table: [UInt64], alternative: Int32) throws -> TestResultF32 {
    var out = RmStatsTestResultF32()
    try requireLength(table.count, 4, "table")
    var workLens = [Int](repeating: Swift.max(16, table.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(table) { (ptr_table: UnsafePointer<UInt64>, cnt_table: Int) -> Int32 in
rm_stats_fisher_exact_f32(ptr_table, alternative, &out, &detail)
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return TestResultF32(out)
}

/// Odds ratio interval of a 2 by 2 table, unitless.
/// C function: `rm_stats_fisher_odds_ratio_interval`
public func fisherOddsRatioInterval(table: [UInt64], confidence: Double, alternative: Int32) throws -> Interval {
    var out = RmStatsInterval()
    try requireLength(table.count, 4, "table")
    var workLens = [Int](repeating: Swift.max(16, table.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(table) { (ptr_table: UnsafePointer<UInt64>, cnt_table: Int) -> Int32 in
rm_stats_fisher_odds_ratio_interval(ptr_table, confidence, alternative, &out, &detail)
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return Interval(out)
}

/// Odds ratio interval of a 2 by 2 table, unitless.
/// C function: `rm_stats_fisher_odds_ratio_interval_f32`
public func fisherOddsRatioInterval(table: [UInt64], confidence: Float, alternative: Int32) throws -> IntervalF32 {
    var out = RmStatsIntervalF32()
    try requireLength(table.count, 4, "table")
    var workLens = [Int](repeating: Swift.max(16, table.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(table) { (ptr_table: UnsafePointer<UInt64>, cnt_table: Int) -> Int32 in
rm_stats_fisher_odds_ratio_interval_f32(ptr_table, confidence, alternative, &out, &detail)
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return IntervalF32(out)
}

/// G test of goodness of fit of counts to expected counts.
/// C function: `rm_stats_g_test_gof`
public func gTestGof(observed: [UInt64], expected: [Double], estimatedParameters: Int) throws -> Categorical {
    var out = RmStatsCategorical()
    var workLens = [Int](repeating: Swift.max(16, observed.count + expected.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(observed) { (ptr_observed: UnsafePointer<UInt64>, cnt_observed: Int) -> Int32 in
withIn(expected) { (ptr_expected: UnsafePointer<Double>, cnt_expected: Int) -> Int32 in
rm_stats_g_test_gof(ptr_observed, cnt_observed, ptr_expected, cnt_expected, estimatedParameters, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return Categorical(out)
}

/// G test of goodness of fit of counts to expected counts.
/// C function: `rm_stats_g_test_gof_f32`
public func gTestGof(observed: [UInt64], expected: [Float], estimatedParameters: Int) throws -> CategoricalF32 {
    var out = RmStatsCategoricalF32()
    var workLens = [Int](repeating: Swift.max(16, observed.count + expected.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(observed) { (ptr_observed: UnsafePointer<UInt64>, cnt_observed: Int) -> Int32 in
withIn(expected) { (ptr_expected: UnsafePointer<Float>, cnt_expected: Int) -> Int32 in
rm_stats_g_test_gof_f32(ptr_observed, cnt_observed, ptr_expected, cnt_expected, estimatedParameters, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return CategoricalF32(out)
}

/// G test of independence of a row-major table.
/// C function: `rm_stats_g_test_independence`
public func gTestIndependence(table: [UInt64], rows: Int, cols: Int) throws -> Categorical {
    var out = RmStatsCategorical()
    try requireLength(table.count, rows * cols, "table")
    var workLens = [Int](repeating: Swift.max(16, table.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(table) { (ptr_table: UnsafePointer<UInt64>, cnt_table: Int) -> Int32 in
rm_stats_g_test_independence(ptr_table, rows, cols, &out, &detail)
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return Categorical(out)
}

/// G test of independence of a row-major table.
/// C function: `rm_stats_g_test_independence_f32`
public func gTestIndependenceF32(table: [UInt64], rows: Int, cols: Int) throws -> CategoricalF32 {
    var out = RmStatsCategoricalF32()
    try requireLength(table.count, rows * cols, "table")
    var workLens = [Int](repeating: Swift.max(16, table.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(table) { (ptr_table: UnsafePointer<UInt64>, cnt_table: Int) -> Int32 in
rm_stats_g_test_independence_f32(ptr_table, rows, cols, &out, &detail)
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return CategoricalF32(out)
}

/// Generalized Kendall test with limits in both variables: coefficient, score, variance, statistic and p-value.
/// C function: `rm_stats_generalized_kendall`
public func generalizedKendall(x: [Double], xDetected: [Bool], xCensoring: Int32, y: [Double], yDetected: [Bool], yCensoring: Int32, alternative: Int32) throws -> CensoredKendall {
    let xDetectedRaw: [UInt8] = xDetected.map { $0 ? 1 : 0 }
    let yDetectedRaw: [UInt8] = yDetected.map { $0 ? 1 : 0 }
    var out = RmStatsCensoredKendall()
    try requireLength(xDetected.count, x.count, "x_detected")
    try requireLength(yDetected.count, y.count, "y_detected")
    var workLens = [Int](repeating: Swift.max(16, x.count + y.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(x) { (ptr_x: UnsafePointer<Double>, cnt_x: Int) -> Int32 in
withIn(xDetectedRaw) { (ptr_x_detected: UnsafePointer<UInt8>, cnt_x_detected: Int) -> Int32 in
withIn(y) { (ptr_y: UnsafePointer<Double>, cnt_y: Int) -> Int32 in
withIn(yDetectedRaw) { (ptr_y_detected: UnsafePointer<UInt8>, cnt_y_detected: Int) -> Int32 in
rm_stats_generalized_kendall(ptr_x, cnt_x, ptr_x_detected, xCensoring, ptr_y, cnt_y, ptr_y_detected, yCensoring, alternative, &out, &detail)
}
}
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return CensoredKendall(out)
}

/// Generalized Kendall test with limits in both variables: coefficient, score, variance, statistic and p-value.
/// C function: `rm_stats_generalized_kendall_f32`
public func generalizedKendall(x: [Float], xDetected: [Bool], xCensoring: Int32, y: [Float], yDetected: [Bool], yCensoring: Int32, alternative: Int32) throws -> CensoredKendallF32 {
    let xDetectedRaw: [UInt8] = xDetected.map { $0 ? 1 : 0 }
    let yDetectedRaw: [UInt8] = yDetected.map { $0 ? 1 : 0 }
    var out = RmStatsCensoredKendallF32()
    try requireLength(xDetected.count, x.count, "x_detected")
    try requireLength(yDetected.count, y.count, "y_detected")
    var workLens = [Int](repeating: Swift.max(16, x.count + y.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(x) { (ptr_x: UnsafePointer<Float>, cnt_x: Int) -> Int32 in
withIn(xDetectedRaw) { (ptr_x_detected: UnsafePointer<UInt8>, cnt_x_detected: Int) -> Int32 in
withIn(y) { (ptr_y: UnsafePointer<Float>, cnt_y: Int) -> Int32 in
withIn(yDetectedRaw) { (ptr_y_detected: UnsafePointer<UInt8>, cnt_y_detected: Int) -> Int32 in
rm_stats_generalized_kendall_f32(ptr_x, cnt_x, ptr_x_detected, xCensoring, ptr_y, cnt_y, ptr_y_detected, yCensoring, alternative, &out, &detail)
}
}
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return CensoredKendallF32(out)
}

/// Hedges g effect size of two samples, unitless.
/// C function: `rm_stats_hedges_g`
public func hedgesG(x: [Double], y: [Double]) throws -> Double {
    var out: Double = 0
    var workLens = [Int](repeating: Swift.max(16, x.count + y.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(x) { (ptr_x: UnsafePointer<Double>, cnt_x: Int) -> Int32 in
withIn(y) { (ptr_y: UnsafePointer<Double>, cnt_y: Int) -> Int32 in
rm_stats_hedges_g(ptr_x, cnt_x, ptr_y, cnt_y, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Hedges g effect size of two samples, unitless.
/// C function: `rm_stats_hedges_g_f32`
public func hedgesG(x: [Float], y: [Float]) throws -> Float {
    var out: Float = 0
    var workLens = [Int](repeating: Swift.max(16, x.count + y.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(x) { (ptr_x: UnsafePointer<Float>, cnt_x: Int) -> Int32 in
withIn(y) { (ptr_y: UnsafePointer<Float>, cnt_y: Int) -> Int32 in
rm_stats_hedges_g_f32(ptr_x, cnt_x, ptr_y, cnt_y, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Histogram counts for the bin edges; inside is the number of values inside the edges.
/// C function: `rm_stats_histogram_counts`
public func histogramCounts(data: [Double], edges: [Double]) throws -> (counts: [Int], inside: Int) {
    var counts = [Int](repeating: 0, count: Swift.max(edges.count - 1, 0))
    var inside: Int = 0
    var workLens = [Int](repeating: Swift.max(16, data.count + edges.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(data) { (ptr_data: UnsafePointer<Double>, cnt_data: Int) -> Int32 in
withIn(edges) { (ptr_edges: UnsafePointer<Double>, cnt_edges: Int) -> Int32 in
withMut(&counts) { (ptr_counts: UnsafeMutablePointer<Int>, cnt_counts: Int) -> Int32 in
rm_stats_histogram_counts(ptr_data, cnt_data, ptr_edges, cnt_edges, ptr_counts, cnt_counts, &inside, &detail)
}
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return (counts: counts, inside: inside)
}

/// Histogram counts for the bin edges; inside is the number of values inside the edges.
/// C function: `rm_stats_histogram_counts_f32`
public func histogramCounts(data: [Float], edges: [Float]) throws -> (counts: [Int], inside: Int) {
    var counts = [Int](repeating: 0, count: Swift.max(edges.count - 1, 0))
    var inside: Int = 0
    var workLens = [Int](repeating: Swift.max(16, data.count + edges.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(data) { (ptr_data: UnsafePointer<Float>, cnt_data: Int) -> Int32 in
withIn(edges) { (ptr_edges: UnsafePointer<Float>, cnt_edges: Int) -> Int32 in
withMut(&counts) { (ptr_counts: UnsafeMutablePointer<Int>, cnt_counts: Int) -> Int32 in
rm_stats_histogram_counts_f32(ptr_data, cnt_data, ptr_edges, cnt_edges, ptr_counts, cnt_counts, &inside, &detail)
}
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return (counts: counts, inside: inside)
}

/// Histogram density for the bin edges, in 1 per unit of the data.
/// C function: `rm_stats_histogram_density`
public func histogramDensity(data: [Double], edges: [Double]) throws -> (counts: [Int], density: [Double]) {
    var counts = [Int](repeating: 0, count: Swift.max(edges.count - 1, 0))
    var density = [Double](repeating: 0, count: Swift.max(edges.count - 1, 0))
    var workLens = [Int](repeating: Swift.max(16, data.count + edges.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(data) { (ptr_data: UnsafePointer<Double>, cnt_data: Int) -> Int32 in
withIn(edges) { (ptr_edges: UnsafePointer<Double>, cnt_edges: Int) -> Int32 in
withMut(&counts) { (ptr_counts: UnsafeMutablePointer<Int>, cnt_counts: Int) -> Int32 in
withMut(&density) { (ptr_density: UnsafeMutablePointer<Double>, cnt_density: Int) -> Int32 in
rm_stats_histogram_density(ptr_data, cnt_data, ptr_edges, cnt_edges, ptr_counts, cnt_counts, ptr_density, cnt_density, &detail)
}
}
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return (counts: counts, density: density)
}

/// Histogram density for the bin edges, in 1 per unit of the data.
/// C function: `rm_stats_histogram_density_f32`
public func histogramDensity(data: [Float], edges: [Float]) throws -> (counts: [Int], density: [Float]) {
    var counts = [Int](repeating: 0, count: Swift.max(edges.count - 1, 0))
    var density = [Float](repeating: 0, count: Swift.max(edges.count - 1, 0))
    var workLens = [Int](repeating: Swift.max(16, data.count + edges.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(data) { (ptr_data: UnsafePointer<Float>, cnt_data: Int) -> Int32 in
withIn(edges) { (ptr_edges: UnsafePointer<Float>, cnt_edges: Int) -> Int32 in
withMut(&counts) { (ptr_counts: UnsafeMutablePointer<Int>, cnt_counts: Int) -> Int32 in
withMut(&density) { (ptr_density: UnsafeMutablePointer<Float>, cnt_density: Int) -> Int32 in
rm_stats_histogram_density_f32(ptr_data, cnt_data, ptr_edges, cnt_edges, ptr_counts, cnt_counts, ptr_density, cnt_density, &detail)
}
}
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return (counts: counts, density: density)
}

/// Histogram counts for equal bins from lo to hi; inside is the number of values inside.
/// C function: `rm_stats_histogram_equal_counts`
public func histogramEqualCounts(data: [Double], lo: Double, hi: Double, bins: Int) throws -> (counts: [Int], inside: Int) {
    var counts = [Int](repeating: 0, count: Swift.max(bins, 0))
    var inside: Int = 0
    var workLens = [Int](repeating: Swift.max(16, data.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(data) { (ptr_data: UnsafePointer<Double>, cnt_data: Int) -> Int32 in
withMut(&counts) { (ptr_counts: UnsafeMutablePointer<Int>, cnt_counts: Int) -> Int32 in
rm_stats_histogram_equal_counts(ptr_data, cnt_data, lo, hi, bins, ptr_counts, cnt_counts, &inside, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return (counts: counts, inside: inside)
}

/// Histogram counts for equal bins from lo to hi; inside is the number of values inside.
/// C function: `rm_stats_histogram_equal_counts_f32`
public func histogramEqualCounts(data: [Float], lo: Float, hi: Float, bins: Int) throws -> (counts: [Int], inside: Int) {
    var counts = [Int](repeating: 0, count: Swift.max(bins, 0))
    var inside: Int = 0
    var workLens = [Int](repeating: Swift.max(16, data.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(data) { (ptr_data: UnsafePointer<Float>, cnt_data: Int) -> Int32 in
withMut(&counts) { (ptr_counts: UnsafeMutablePointer<Int>, cnt_counts: Int) -> Int32 in
rm_stats_histogram_equal_counts_f32(ptr_data, cnt_data, lo, hi, bins, ptr_counts, cnt_counts, &inside, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return (counts: counts, inside: inside)
}

/// Histogram density for equal bins from lo to hi, in 1 per unit of the data.
/// C function: `rm_stats_histogram_equal_density`
public func histogramEqualDensity(data: [Double], lo: Double, hi: Double, bins: Int) throws -> (counts: [Int], density: [Double]) {
    var counts = [Int](repeating: 0, count: Swift.max(bins, 0))
    var density = [Double](repeating: 0, count: Swift.max(bins, 0))
    var workLens = [Int](repeating: Swift.max(16, data.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(data) { (ptr_data: UnsafePointer<Double>, cnt_data: Int) -> Int32 in
withMut(&counts) { (ptr_counts: UnsafeMutablePointer<Int>, cnt_counts: Int) -> Int32 in
withMut(&density) { (ptr_density: UnsafeMutablePointer<Double>, cnt_density: Int) -> Int32 in
rm_stats_histogram_equal_density(ptr_data, cnt_data, lo, hi, bins, ptr_counts, cnt_counts, ptr_density, cnt_density, &detail)
}
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return (counts: counts, density: density)
}

/// Histogram density for equal bins from lo to hi, in 1 per unit of the data.
/// C function: `rm_stats_histogram_equal_density_f32`
public func histogramEqualDensity(data: [Float], lo: Float, hi: Float, bins: Int) throws -> (counts: [Int], density: [Float]) {
    var counts = [Int](repeating: 0, count: Swift.max(bins, 0))
    var density = [Float](repeating: 0, count: Swift.max(bins, 0))
    var workLens = [Int](repeating: Swift.max(16, data.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(data) { (ptr_data: UnsafePointer<Float>, cnt_data: Int) -> Int32 in
withMut(&counts) { (ptr_counts: UnsafeMutablePointer<Int>, cnt_counts: Int) -> Int32 in
withMut(&density) { (ptr_density: UnsafeMutablePointer<Float>, cnt_density: Int) -> Int32 in
rm_stats_histogram_equal_density_f32(ptr_data, cnt_data, lo, hi, bins, ptr_counts, cnt_counts, ptr_density, cnt_density, &detail)
}
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return (counts: counts, density: density)
}

/// Weighted histogram sums; the result is the total weight inside the edges.
/// C function: `rm_stats_histogram_weighted`
public func histogramWeighted(data: [Double], weights: [Double], edges: [Double]) throws -> (sums: [Double], result: Double) {
    var sums = [Double](repeating: 0, count: Swift.max(edges.count - 1, 0))
    var out: Double = 0
    var workLens = [Int](repeating: Swift.max(16, data.count + weights.count + edges.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(data) { (ptr_data: UnsafePointer<Double>, cnt_data: Int) -> Int32 in
withIn(weights) { (ptr_weights: UnsafePointer<Double>, cnt_weights: Int) -> Int32 in
withIn(edges) { (ptr_edges: UnsafePointer<Double>, cnt_edges: Int) -> Int32 in
withMut(&sums) { (ptr_sums: UnsafeMutablePointer<Double>, cnt_sums: Int) -> Int32 in
rm_stats_histogram_weighted(ptr_data, cnt_data, ptr_weights, cnt_weights, ptr_edges, cnt_edges, ptr_sums, cnt_sums, &out, &detail)
}
}
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return (sums: sums, result: out)
}

/// Weighted histogram sums; the result is the total weight inside the edges.
/// C function: `rm_stats_histogram_weighted_f32`
public func histogramWeighted(data: [Float], weights: [Float], edges: [Float]) throws -> (sums: [Float], result: Float) {
    var sums = [Float](repeating: 0, count: Swift.max(edges.count - 1, 0))
    var out: Float = 0
    var workLens = [Int](repeating: Swift.max(16, data.count + weights.count + edges.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(data) { (ptr_data: UnsafePointer<Float>, cnt_data: Int) -> Int32 in
withIn(weights) { (ptr_weights: UnsafePointer<Float>, cnt_weights: Int) -> Int32 in
withIn(edges) { (ptr_edges: UnsafePointer<Float>, cnt_edges: Int) -> Int32 in
withMut(&sums) { (ptr_sums: UnsafeMutablePointer<Float>, cnt_sums: Int) -> Int32 in
rm_stats_histogram_weighted_f32(ptr_data, cnt_data, ptr_weights, cnt_weights, ptr_edges, cnt_edges, ptr_sums, cnt_sums, &out, &detail)
}
}
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return (sums: sums, result: out)
}

/// Weighted histogram density for the bin edges, in 1 per unit of the data.
/// C function: `rm_stats_histogram_weighted_density`
public func histogramWeightedDensity(data: [Double], weights: [Double], edges: [Double]) throws -> [Double] {
    var density = [Double](repeating: 0, count: Swift.max(edges.count - 1, 0))
    var workLens = [Int](repeating: Swift.max(16, data.count + weights.count + edges.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(data) { (ptr_data: UnsafePointer<Double>, cnt_data: Int) -> Int32 in
withIn(weights) { (ptr_weights: UnsafePointer<Double>, cnt_weights: Int) -> Int32 in
withIn(edges) { (ptr_edges: UnsafePointer<Double>, cnt_edges: Int) -> Int32 in
withMut(&density) { (ptr_density: UnsafeMutablePointer<Double>, cnt_density: Int) -> Int32 in
rm_stats_histogram_weighted_density(ptr_data, cnt_data, ptr_weights, cnt_weights, ptr_edges, cnt_edges, ptr_density, cnt_density, &detail)
}
}
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return density
}

/// Weighted histogram density for the bin edges, in 1 per unit of the data.
/// C function: `rm_stats_histogram_weighted_density_f32`
public func histogramWeightedDensity(data: [Float], weights: [Float], edges: [Float]) throws -> [Float] {
    var density = [Float](repeating: 0, count: Swift.max(edges.count - 1, 0))
    var workLens = [Int](repeating: Swift.max(16, data.count + weights.count + edges.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(data) { (ptr_data: UnsafePointer<Float>, cnt_data: Int) -> Int32 in
withIn(weights) { (ptr_weights: UnsafePointer<Float>, cnt_weights: Int) -> Int32 in
withIn(edges) { (ptr_edges: UnsafePointer<Float>, cnt_edges: Int) -> Int32 in
withMut(&density) { (ptr_density: UnsafeMutablePointer<Float>, cnt_density: Int) -> Int32 in
rm_stats_histogram_weighted_density_f32(ptr_data, cnt_data, ptr_weights, cnt_weights, ptr_edges, cnt_edges, ptr_density, cnt_density, &detail)
}
}
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return density
}

/// Hodges-Lehmann location, in the unit of the data.
/// C function: `rm_stats_hodges_lehmann`
public func hodgesLehmann(data: [Double]) throws -> Double {
    var out: Double = 0
    var workLens = [Int](repeating: Swift.max(16, data.count), count: 1)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    var scratch = [Double](repeating: 0, count: workLens[0])
    code = withIn(data) { (ptr_data: UnsafePointer<Double>, cnt_data: Int) -> Int32 in
withMut(&scratch) { (ptr_scratch: UnsafeMutablePointer<Double>, cnt_scratch: Int) -> Int32 in
rm_stats_hodges_lehmann(ptr_data, cnt_data, ptr_scratch, cnt_scratch, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, ["scratch"], &workLens)
    try check(code, detail)
    return out
}

/// Hodges-Lehmann location, in the unit of the data.
/// C function: `rm_stats_hodges_lehmann_f32`
public func hodgesLehmann(data: [Float]) throws -> Float {
    var out: Float = 0
    var workLens = [Int](repeating: Swift.max(16, data.count), count: 1)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    var scratch = [Float](repeating: 0, count: workLens[0])
    code = withIn(data) { (ptr_data: UnsafePointer<Float>, cnt_data: Int) -> Int32 in
withMut(&scratch) { (ptr_scratch: UnsafeMutablePointer<Float>, cnt_scratch: Int) -> Int32 in
rm_stats_hodges_lehmann_f32(ptr_data, cnt_data, ptr_scratch, cnt_scratch, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, ["scratch"], &workLens)
    try check(code, detail)
    return out
}

/// Hodges-Lehmann shift of two samples, in the unit of the data.
/// C function: `rm_stats_hodges_lehmann_shift`
public func hodgesLehmannShift(x: [Double], y: [Double]) throws -> Double {
    var out: Double = 0
    var workLens = [Int](repeating: Swift.max(16, x.count + y.count), count: 1)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    var scratch = [Double](repeating: 0, count: workLens[0])
    code = withIn(x) { (ptr_x: UnsafePointer<Double>, cnt_x: Int) -> Int32 in
withIn(y) { (ptr_y: UnsafePointer<Double>, cnt_y: Int) -> Int32 in
withMut(&scratch) { (ptr_scratch: UnsafeMutablePointer<Double>, cnt_scratch: Int) -> Int32 in
rm_stats_hodges_lehmann_shift(ptr_x, cnt_x, ptr_y, cnt_y, ptr_scratch, cnt_scratch, &out, &detail)
}
}
}
    } while code != 0 && growWork(code, detail, ["scratch"], &workLens)
    try check(code, detail)
    return out
}

/// Hodges-Lehmann shift of two samples, in the unit of the data.
/// C function: `rm_stats_hodges_lehmann_shift_f32`
public func hodgesLehmannShift(x: [Float], y: [Float]) throws -> Float {
    var out: Float = 0
    var workLens = [Int](repeating: Swift.max(16, x.count + y.count), count: 1)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    var scratch = [Float](repeating: 0, count: workLens[0])
    code = withIn(x) { (ptr_x: UnsafePointer<Float>, cnt_x: Int) -> Int32 in
withIn(y) { (ptr_y: UnsafePointer<Float>, cnt_y: Int) -> Int32 in
withMut(&scratch) { (ptr_scratch: UnsafeMutablePointer<Float>, cnt_scratch: Int) -> Int32 in
rm_stats_hodges_lehmann_shift_f32(ptr_x, cnt_x, ptr_y, cnt_y, ptr_scratch, cnt_scratch, &out, &detail)
}
}
}
    } while code != 0 && growWork(code, detail, ["scratch"], &workLens)
    try check(code, detail)
    return out
}

/// Interquartile range, in the unit of the data; sorts the data in place.
/// C function: `rm_stats_iqr`
public func iqr(data: [Double], kind: Int32) throws -> Double {
    var data = data
    var out: Double = 0
    var workLens = [Int](repeating: Swift.max(16, data.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withMut(&data) { (ptr_data: UnsafeMutablePointer<Double>, cnt_data: Int) -> Int32 in
rm_stats_iqr(ptr_data, cnt_data, kind, &out, &detail)
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Interquartile range, in the unit of the data; sorts the data in place.
/// C function: `rm_stats_iqr_f32`
public func iqr(data: [Float], kind: Int32) throws -> Float {
    var data = data
    var out: Float = 0
    var workLens = [Int](repeating: Swift.max(16, data.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withMut(&data) { (ptr_data: UnsafeMutablePointer<Float>, cnt_data: Int) -> Int32 in
rm_stats_iqr_f32(ptr_data, cnt_data, kind, &out, &detail)
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Product-limit estimate: steps written to the three output buffers and a summary.
/// C function: `rm_stats_kaplan_meier`
public func kaplanMeier(values: [Double], detected: [Bool], censoring: Int32) throws -> (outValues: [Double], outCdf: [Double], outVariance: [Double], result: KaplanMeier) {
    let detectedRaw: [UInt8] = detected.map { $0 ? 1 : 0 }
    var outValues = [Double](repeating: 0, count: Swift.max(values.count, 0))
    var outCdf = [Double](repeating: 0, count: Swift.max(values.count, 0))
    var outVariance = [Double](repeating: 0, count: Swift.max(values.count, 0))
    var out = RmStatsKaplanMeier()
    try requireLength(detected.count, values.count, "detected")
    var workLens = [Int](repeating: Swift.max(16, values.count), count: 1)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    var order = [Int](repeating: 0, count: workLens[0])
    code = withIn(values) { (ptr_values: UnsafePointer<Double>, cnt_values: Int) -> Int32 in
withIn(detectedRaw) { (ptr_detected: UnsafePointer<UInt8>, cnt_detected: Int) -> Int32 in
withMut(&order) { (ptr_order: UnsafeMutablePointer<Int>, cnt_order: Int) -> Int32 in
withMut(&outValues) { (ptr_out_values: UnsafeMutablePointer<Double>, cnt_out_values: Int) -> Int32 in
withMut(&outCdf) { (ptr_out_cdf: UnsafeMutablePointer<Double>, cnt_out_cdf: Int) -> Int32 in
withMut(&outVariance) { (ptr_out_variance: UnsafeMutablePointer<Double>, cnt_out_variance: Int) -> Int32 in
rm_stats_kaplan_meier(ptr_values, cnt_values, ptr_detected, censoring, ptr_order, cnt_order, ptr_out_values, ptr_out_cdf, ptr_out_variance, cnt_out_values, &out, &detail)
}
}
}
}
}
}
    } while code != 0 && growWork(code, detail, ["order"], &workLens)
    try check(code, detail)
    return (outValues: Array(outValues.prefix(out.steps)), outCdf: Array(outCdf.prefix(out.steps)), outVariance: Array(outVariance.prefix(out.steps)), result: KaplanMeier(out))
}

/// Product-limit estimate: steps written to the three output buffers and a summary.
/// C function: `rm_stats_kaplan_meier_f32`
public func kaplanMeier(values: [Float], detected: [Bool], censoring: Int32) throws -> (outValues: [Float], outCdf: [Float], outVariance: [Float], result: KaplanMeierF32) {
    let detectedRaw: [UInt8] = detected.map { $0 ? 1 : 0 }
    var outValues = [Float](repeating: 0, count: Swift.max(values.count, 0))
    var outCdf = [Float](repeating: 0, count: Swift.max(values.count, 0))
    var outVariance = [Float](repeating: 0, count: Swift.max(values.count, 0))
    var out = RmStatsKaplanMeierF32()
    try requireLength(detected.count, values.count, "detected")
    var workLens = [Int](repeating: Swift.max(16, values.count), count: 1)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    var order = [Int](repeating: 0, count: workLens[0])
    code = withIn(values) { (ptr_values: UnsafePointer<Float>, cnt_values: Int) -> Int32 in
withIn(detectedRaw) { (ptr_detected: UnsafePointer<UInt8>, cnt_detected: Int) -> Int32 in
withMut(&order) { (ptr_order: UnsafeMutablePointer<Int>, cnt_order: Int) -> Int32 in
withMut(&outValues) { (ptr_out_values: UnsafeMutablePointer<Float>, cnt_out_values: Int) -> Int32 in
withMut(&outCdf) { (ptr_out_cdf: UnsafeMutablePointer<Float>, cnt_out_cdf: Int) -> Int32 in
withMut(&outVariance) { (ptr_out_variance: UnsafeMutablePointer<Float>, cnt_out_variance: Int) -> Int32 in
rm_stats_kaplan_meier_f32(ptr_values, cnt_values, ptr_detected, censoring, ptr_order, cnt_order, ptr_out_values, ptr_out_cdf, ptr_out_variance, cnt_out_values, &out, &detail)
}
}
}
}
}
}
    } while code != 0 && growWork(code, detail, ["order"], &workLens)
    try check(code, detail)
    return (outValues: Array(outValues.prefix(out.steps)), outCdf: Array(outCdf.prefix(out.steps)), outVariance: Array(outVariance.prefix(out.steps)), result: KaplanMeierF32(out))
}

/// Product-limit estimate of P(X < t), unitless.
/// C function: `rm_stats_kaplan_meier_at`
public func kaplanMeierAt(t: Double, stepsValues: [Double], stepsCdf: [Double], belowFirst: Double) throws -> Double {
    var out: Double = 0
    try requireLength(stepsCdf.count, stepsValues.count, "steps_cdf")
    var workLens = [Int](repeating: Swift.max(16, stepsValues.count + stepsCdf.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(stepsValues) { (ptr_steps_values: UnsafePointer<Double>, cnt_steps_values: Int) -> Int32 in
withIn(stepsCdf) { (ptr_steps_cdf: UnsafePointer<Double>, cnt_steps_cdf: Int) -> Int32 in
rm_stats_kaplan_meier_at(t, ptr_steps_values, ptr_steps_cdf, cnt_steps_values, belowFirst, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Product-limit estimate of P(X < t), unitless.
/// C function: `rm_stats_kaplan_meier_at_f32`
public func kaplanMeierAt(t: Float, stepsValues: [Float], stepsCdf: [Float], belowFirst: Float) throws -> Float {
    var out: Float = 0
    try requireLength(stepsCdf.count, stepsValues.count, "steps_cdf")
    var workLens = [Int](repeating: Swift.max(16, stepsValues.count + stepsCdf.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(stepsValues) { (ptr_steps_values: UnsafePointer<Float>, cnt_steps_values: Int) -> Int32 in
withIn(stepsCdf) { (ptr_steps_cdf: UnsafePointer<Float>, cnt_steps_cdf: Int) -> Int32 in
rm_stats_kaplan_meier_at_f32(t, ptr_steps_values, ptr_steps_cdf, cnt_steps_values, belowFirst, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Confidence interval of a product-limit value, unitless.
/// C function: `rm_stats_kaplan_meier_interval`
public func kaplanMeierInterval(cdf: Double, variance: Double, censoring: Int32, level: Double) throws -> Interval {
    var out = RmStatsInterval()
    var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = rm_stats_kaplan_meier_interval(cdf, variance, censoring, level, &out, &detail)
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return Interval(out)
}

/// Confidence interval of a product-limit value, unitless.
/// C function: `rm_stats_kaplan_meier_interval_f32`
public func kaplanMeierInterval(cdf: Float, variance: Float, censoring: Int32, level: Float) throws -> IntervalF32 {
    var out = RmStatsIntervalF32()
    var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = rm_stats_kaplan_meier_interval_f32(cdf, variance, censoring, level, &out, &detail)
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return IntervalF32(out)
}

/// Mean of the product-limit estimate and the variance of the mean.
/// C function: `rm_stats_kaplan_meier_mean`
public func kaplanMeierMean(values: [Double], detected: [Bool], censoring: Int32) throws -> KaplanMeierMean {
    let detectedRaw: [UInt8] = detected.map { $0 ? 1 : 0 }
    var out = RmStatsKaplanMeierMean()
    try requireLength(detected.count, values.count, "detected")
    var workLens = [Int](repeating: Swift.max(16, values.count), count: 1)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    var order = [Int](repeating: 0, count: workLens[0])
    code = withIn(values) { (ptr_values: UnsafePointer<Double>, cnt_values: Int) -> Int32 in
withIn(detectedRaw) { (ptr_detected: UnsafePointer<UInt8>, cnt_detected: Int) -> Int32 in
withMut(&order) { (ptr_order: UnsafeMutablePointer<Int>, cnt_order: Int) -> Int32 in
rm_stats_kaplan_meier_mean(ptr_values, cnt_values, ptr_detected, censoring, ptr_order, cnt_order, &out, &detail)
}
}
}
    } while code != 0 && growWork(code, detail, ["order"], &workLens)
    try check(code, detail)
    return KaplanMeierMean(out)
}

/// Mean of the product-limit estimate and the variance of the mean.
/// C function: `rm_stats_kaplan_meier_mean_f32`
public func kaplanMeierMean(values: [Float], detected: [Bool], censoring: Int32) throws -> KaplanMeierMeanF32 {
    let detectedRaw: [UInt8] = detected.map { $0 ? 1 : 0 }
    var out = RmStatsKaplanMeierMeanF32()
    try requireLength(detected.count, values.count, "detected")
    var workLens = [Int](repeating: Swift.max(16, values.count), count: 1)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    var order = [Int](repeating: 0, count: workLens[0])
    code = withIn(values) { (ptr_values: UnsafePointer<Float>, cnt_values: Int) -> Int32 in
withIn(detectedRaw) { (ptr_detected: UnsafePointer<UInt8>, cnt_detected: Int) -> Int32 in
withMut(&order) { (ptr_order: UnsafeMutablePointer<Int>, cnt_order: Int) -> Int32 in
rm_stats_kaplan_meier_mean_f32(ptr_values, cnt_values, ptr_detected, censoring, ptr_order, cnt_order, &out, &detail)
}
}
}
    } while code != 0 && growWork(code, detail, ["order"], &workLens)
    try check(code, detail)
    return KaplanMeierMeanF32(out)
}

/// Quantile of the product-limit estimate, in the unit of the data.
/// C function: `rm_stats_kaplan_meier_quantile`
public func kaplanMeierQuantile(p: Double, stepsValues: [Double], stepsCdf: [Double], belowFirst: Double) throws -> Double {
    var out: Double = 0
    try requireLength(stepsCdf.count, stepsValues.count, "steps_cdf")
    var workLens = [Int](repeating: Swift.max(16, stepsValues.count + stepsCdf.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(stepsValues) { (ptr_steps_values: UnsafePointer<Double>, cnt_steps_values: Int) -> Int32 in
withIn(stepsCdf) { (ptr_steps_cdf: UnsafePointer<Double>, cnt_steps_cdf: Int) -> Int32 in
rm_stats_kaplan_meier_quantile(p, ptr_steps_values, ptr_steps_cdf, cnt_steps_values, belowFirst, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Quantile of the product-limit estimate, in the unit of the data.
/// C function: `rm_stats_kaplan_meier_quantile_f32`
public func kaplanMeierQuantile(p: Float, stepsValues: [Float], stepsCdf: [Float], belowFirst: Float) throws -> Float {
    var out: Float = 0
    try requireLength(stepsCdf.count, stepsValues.count, "steps_cdf")
    var workLens = [Int](repeating: Swift.max(16, stepsValues.count + stepsCdf.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(stepsValues) { (ptr_steps_values: UnsafePointer<Float>, cnt_steps_values: Int) -> Int32 in
withIn(stepsCdf) { (ptr_steps_cdf: UnsafePointer<Float>, cnt_steps_cdf: Int) -> Int32 in
rm_stats_kaplan_meier_quantile_f32(p, ptr_steps_values, ptr_steps_cdf, cnt_steps_values, belowFirst, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Gaussian kernel density at one point, in 1 per unit of the data.
/// C function: `rm_stats_kde_gaussian`
public func kdeGaussian(data: [Double], bandwidth: Double, at: Double) throws -> Double {
    var out: Double = 0
    var workLens = [Int](repeating: Swift.max(16, data.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(data) { (ptr_data: UnsafePointer<Double>, cnt_data: Int) -> Int32 in
rm_stats_kde_gaussian(ptr_data, cnt_data, bandwidth, at, &out, &detail)
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Gaussian kernel density at one point, in 1 per unit of the data.
/// C function: `rm_stats_kde_gaussian_f32`
public func kdeGaussian(data: [Float], bandwidth: Float, at: Float) throws -> Float {
    var out: Float = 0
    var workLens = [Int](repeating: Swift.max(16, data.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(data) { (ptr_data: UnsafePointer<Float>, cnt_data: Int) -> Int32 in
rm_stats_kde_gaussian_f32(ptr_data, cnt_data, bandwidth, at, &out, &detail)
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Gaussian kernel cumulative distribution at one point, unitless.
/// C function: `rm_stats_kde_gaussian_cdf`
public func kdeGaussianCdf(data: [Double], bandwidth: Double, at: Double) throws -> Double {
    var out: Double = 0
    var workLens = [Int](repeating: Swift.max(16, data.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(data) { (ptr_data: UnsafePointer<Double>, cnt_data: Int) -> Int32 in
rm_stats_kde_gaussian_cdf(ptr_data, cnt_data, bandwidth, at, &out, &detail)
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Gaussian kernel cumulative distribution at one point, unitless.
/// C function: `rm_stats_kde_gaussian_cdf_f32`
public func kdeGaussianCdf(data: [Float], bandwidth: Float, at: Float) throws -> Float {
    var out: Float = 0
    var workLens = [Int](repeating: Swift.max(16, data.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(data) { (ptr_data: UnsafePointer<Float>, cnt_data: Int) -> Int32 in
rm_stats_kde_gaussian_cdf_f32(ptr_data, cnt_data, bandwidth, at, &out, &detail)
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Kendall tau-b, unitless.
/// C function: `rm_stats_kendall_tau_b`
public func kendallTauB(x: [Double], y: [Double]) throws -> Double {
    var out: Double = 0
    var workLens = [Int](repeating: Swift.max(16, x.count + y.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(x) { (ptr_x: UnsafePointer<Double>, cnt_x: Int) -> Int32 in
withIn(y) { (ptr_y: UnsafePointer<Double>, cnt_y: Int) -> Int32 in
rm_stats_kendall_tau_b(ptr_x, cnt_x, ptr_y, cnt_y, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Kendall tau-b, unitless.
/// C function: `rm_stats_kendall_tau_b_f32`
public func kendallTauB(x: [Float], y: [Float]) throws -> Float {
    var out: Float = 0
    var workLens = [Int](repeating: Swift.max(16, x.count + y.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(x) { (ptr_x: UnsafePointer<Float>, cnt_x: Int) -> Int32 in
withIn(y) { (ptr_y: UnsafePointer<Float>, cnt_y: Int) -> Int32 in
rm_stats_kendall_tau_b_f32(ptr_x, cnt_x, ptr_y, cnt_y, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Kendall tau-b by merge counting, unitless.
/// C function: `rm_stats_kendall_tau_b_merge`
public func kendallTauBMerge(x: [Double], y: [Double]) throws -> Double {
    var out: Double = 0
    var workLens = [Int](repeating: Swift.max(16, x.count + y.count), count: 1)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    var scratch = [Double](repeating: 0, count: workLens[0])
    code = withIn(x) { (ptr_x: UnsafePointer<Double>, cnt_x: Int) -> Int32 in
withIn(y) { (ptr_y: UnsafePointer<Double>, cnt_y: Int) -> Int32 in
withMut(&scratch) { (ptr_scratch: UnsafeMutablePointer<Double>, cnt_scratch: Int) -> Int32 in
rm_stats_kendall_tau_b_merge(ptr_x, cnt_x, ptr_y, cnt_y, ptr_scratch, cnt_scratch, &out, &detail)
}
}
}
    } while code != 0 && growWork(code, detail, ["scratch"], &workLens)
    try check(code, detail)
    return out
}

/// Kendall tau-b by merge counting, unitless.
/// C function: `rm_stats_kendall_tau_b_merge_f32`
public func kendallTauBMerge(x: [Float], y: [Float]) throws -> Float {
    var out: Float = 0
    var workLens = [Int](repeating: Swift.max(16, x.count + y.count), count: 1)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    var scratch = [Float](repeating: 0, count: workLens[0])
    code = withIn(x) { (ptr_x: UnsafePointer<Float>, cnt_x: Int) -> Int32 in
withIn(y) { (ptr_y: UnsafePointer<Float>, cnt_y: Int) -> Int32 in
withMut(&scratch) { (ptr_scratch: UnsafeMutablePointer<Float>, cnt_scratch: Int) -> Int32 in
rm_stats_kendall_tau_b_merge_f32(ptr_x, cnt_x, ptr_y, cnt_y, ptr_scratch, cnt_scratch, &out, &detail)
}
}
}
    } while code != 0 && growWork(code, detail, ["scratch"], &workLens)
    try check(code, detail)
    return out
}

/// Exact Kolmogorov tail probability of n values at distance d, unitless.
/// C function: `rm_stats_kolmogorov_exact_sf`
public func kolmogorovExactSf(n: Int, d: Double) throws -> Double {
    var out: Double = 0
    var workLens = [Int](repeating: Swift.max(16, 0), count: 1)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    var scratch = [Double](repeating: 0, count: workLens[0])
    code = withMut(&scratch) { (ptr_scratch: UnsafeMutablePointer<Double>, cnt_scratch: Int) -> Int32 in
rm_stats_kolmogorov_exact_sf(n, d, ptr_scratch, cnt_scratch, &out, &detail)
}
    } while code != 0 && growWork(code, detail, ["scratch"], &workLens)
    try check(code, detail)
    return out
}

/// Exact Kolmogorov tail probability of n values at distance d, unitless.
/// C function: `rm_stats_kolmogorov_exact_sf_f32`
public func kolmogorovExactSf(n: Int, d: Float) throws -> Float {
    var out: Float = 0
    var workLens = [Int](repeating: Swift.max(16, 0), count: 1)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    var scratch = [Float](repeating: 0, count: workLens[0])
    code = withMut(&scratch) { (ptr_scratch: UnsafeMutablePointer<Float>, cnt_scratch: Int) -> Int32 in
rm_stats_kolmogorov_exact_sf_f32(n, d, ptr_scratch, cnt_scratch, &out, &detail)
}
    } while code != 0 && growWork(code, detail, ["scratch"], &workLens)
    try check(code, detail)
    return out
}

/// Kolmogorov limit-law tail probability, unitless.
/// C function: `rm_stats_kolmogorov_sf`
public func kolmogorovSf(x: Double) throws -> Double {
    var out: Double = 0
    var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = rm_stats_kolmogorov_sf(x, &out, &detail)
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Kolmogorov limit-law tail probability, unitless.
/// C function: `rm_stats_kolmogorov_sf_f32`
public func kolmogorovSf(x: Float) throws -> Float {
    var out: Float = 0
    var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = rm_stats_kolmogorov_sf_f32(x, &out, &detail)
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Kruskal-Wallis test; scratch holds 2 N values and order holds N indexes.
/// C function: `rm_stats_kruskal_wallis`
public func kruskalWallis(values: [Double], sizes: [Int]) throws -> KruskalWallisResult {
    var out = RmStatsKruskalWallisResult()
    var workLens = [Int](repeating: Swift.max(16, values.count + sizes.count), count: 2)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    var scratch = [Double](repeating: 0, count: workLens[0])
    var order = [Int](repeating: 0, count: workLens[1])
    code = withIn(values) { (ptr_values: UnsafePointer<Double>, cnt_values: Int) -> Int32 in
withIn(sizes) { (ptr_sizes: UnsafePointer<Int>, cnt_sizes: Int) -> Int32 in
withMut(&scratch) { (ptr_scratch: UnsafeMutablePointer<Double>, cnt_scratch: Int) -> Int32 in
withMut(&order) { (ptr_order: UnsafeMutablePointer<Int>, cnt_order: Int) -> Int32 in
rm_stats_kruskal_wallis(ptr_values, cnt_values, ptr_sizes, cnt_sizes, ptr_scratch, cnt_scratch, ptr_order, cnt_order, &out, &detail)
}
}
}
}
    } while code != 0 && growWork(code, detail, ["scratch", "order"], &workLens)
    try check(code, detail)
    return KruskalWallisResult(out)
}

/// Kruskal-Wallis test; scratch holds 2 N values and order holds N indexes.
/// C function: `rm_stats_kruskal_wallis_f32`
public func kruskalWallis(values: [Float], sizes: [Int]) throws -> KruskalWallisResultF32 {
    var out = RmStatsKruskalWallisResultF32()
    var workLens = [Int](repeating: Swift.max(16, values.count + sizes.count), count: 2)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    var scratch = [Float](repeating: 0, count: workLens[0])
    var order = [Int](repeating: 0, count: workLens[1])
    code = withIn(values) { (ptr_values: UnsafePointer<Float>, cnt_values: Int) -> Int32 in
withIn(sizes) { (ptr_sizes: UnsafePointer<Int>, cnt_sizes: Int) -> Int32 in
withMut(&scratch) { (ptr_scratch: UnsafeMutablePointer<Float>, cnt_scratch: Int) -> Int32 in
withMut(&order) { (ptr_order: UnsafeMutablePointer<Int>, cnt_order: Int) -> Int32 in
rm_stats_kruskal_wallis_f32(ptr_values, cnt_values, ptr_sizes, cnt_sizes, ptr_scratch, cnt_scratch, ptr_order, cnt_order, &out, &detail)
}
}
}
}
    } while code != 0 && growWork(code, detail, ["scratch", "order"], &workLens)
    try check(code, detail)
    return KruskalWallisResultF32(out)
}

/// Kolmogorov-Smirnov one-sample test of CDF values (the input is reordered): statistic and p-value.
/// C function: `rm_stats_ks_one_sample`
public func ksOneSample(cdfValues: [Double], method: Int32) throws -> TestResult {
    var cdfValues = cdfValues
    var out = RmStatsTestResult()
    var workLens = [Int](repeating: Swift.max(16, cdfValues.count), count: 1)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    var scratch = [Double](repeating: 0, count: workLens[0])
    code = withMut(&cdfValues) { (ptr_cdf_values: UnsafeMutablePointer<Double>, cnt_cdf_values: Int) -> Int32 in
withMut(&scratch) { (ptr_scratch: UnsafeMutablePointer<Double>, cnt_scratch: Int) -> Int32 in
rm_stats_ks_one_sample(ptr_cdf_values, cnt_cdf_values, method, ptr_scratch, cnt_scratch, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, ["scratch"], &workLens)
    try check(code, detail)
    return TestResult(out)
}

/// Kolmogorov-Smirnov one-sample test of CDF values (the input is reordered): statistic and p-value.
/// C function: `rm_stats_ks_one_sample_f32`
public func ksOneSample(cdfValues: [Float], method: Int32) throws -> TestResultF32 {
    var cdfValues = cdfValues
    var out = RmStatsTestResultF32()
    var workLens = [Int](repeating: Swift.max(16, cdfValues.count), count: 1)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    var scratch = [Float](repeating: 0, count: workLens[0])
    code = withMut(&cdfValues) { (ptr_cdf_values: UnsafeMutablePointer<Float>, cnt_cdf_values: Int) -> Int32 in
withMut(&scratch) { (ptr_scratch: UnsafeMutablePointer<Float>, cnt_scratch: Int) -> Int32 in
rm_stats_ks_one_sample_f32(ptr_cdf_values, cnt_cdf_values, method, ptr_scratch, cnt_scratch, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, ["scratch"], &workLens)
    try check(code, detail)
    return TestResultF32(out)
}

/// Kolmogorov-Smirnov two-sample test: statistic and p-value.
/// C function: `rm_stats_ks_two_sample`
public func ksTwoSample(x: [Double], y: [Double], method: Int32) throws -> TestResult {
    var out = RmStatsTestResult()
    var workLens = [Int](repeating: Swift.max(16, x.count + y.count), count: 1)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    var scratch = [Double](repeating: 0, count: workLens[0])
    code = withIn(x) { (ptr_x: UnsafePointer<Double>, cnt_x: Int) -> Int32 in
withIn(y) { (ptr_y: UnsafePointer<Double>, cnt_y: Int) -> Int32 in
withMut(&scratch) { (ptr_scratch: UnsafeMutablePointer<Double>, cnt_scratch: Int) -> Int32 in
rm_stats_ks_two_sample(ptr_x, cnt_x, ptr_y, cnt_y, method, ptr_scratch, cnt_scratch, &out, &detail)
}
}
}
    } while code != 0 && growWork(code, detail, ["scratch"], &workLens)
    try check(code, detail)
    return TestResult(out)
}

/// Kolmogorov-Smirnov two-sample test: statistic and p-value.
/// C function: `rm_stats_ks_two_sample_f32`
public func ksTwoSample(x: [Float], y: [Float], method: Int32) throws -> TestResultF32 {
    var out = RmStatsTestResultF32()
    var workLens = [Int](repeating: Swift.max(16, x.count + y.count), count: 1)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    var scratch = [Float](repeating: 0, count: workLens[0])
    code = withIn(x) { (ptr_x: UnsafePointer<Float>, cnt_x: Int) -> Int32 in
withIn(y) { (ptr_y: UnsafePointer<Float>, cnt_y: Int) -> Int32 in
withMut(&scratch) { (ptr_scratch: UnsafeMutablePointer<Float>, cnt_scratch: Int) -> Int32 in
rm_stats_ks_two_sample_f32(ptr_x, cnt_x, ptr_y, cnt_y, method, ptr_scratch, cnt_scratch, &out, &detail)
}
}
}
    } while code != 0 && growWork(code, detail, ["scratch"], &workLens)
    try check(code, detail)
    return TestResultF32(out)
}

/// Kuiper one-sample test of CDF values (the input is reordered): statistic and p-value.
/// C function: `rm_stats_kuiper_one_sample`
public func kuiperOneSample(cdfValues: [Double]) throws -> TestResult {
    var cdfValues = cdfValues
    var out = RmStatsTestResult()
    var workLens = [Int](repeating: Swift.max(16, cdfValues.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withMut(&cdfValues) { (ptr_cdf_values: UnsafeMutablePointer<Double>, cnt_cdf_values: Int) -> Int32 in
rm_stats_kuiper_one_sample(ptr_cdf_values, cnt_cdf_values, &out, &detail)
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return TestResult(out)
}

/// Kuiper one-sample test of CDF values (the input is reordered): statistic and p-value.
/// C function: `rm_stats_kuiper_one_sample_f32`
public func kuiperOneSample(cdfValues: [Float]) throws -> TestResultF32 {
    var cdfValues = cdfValues
    var out = RmStatsTestResultF32()
    var workLens = [Int](repeating: Swift.max(16, cdfValues.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withMut(&cdfValues) { (ptr_cdf_values: UnsafeMutablePointer<Float>, cnt_cdf_values: Int) -> Int32 in
rm_stats_kuiper_one_sample_f32(ptr_cdf_values, cnt_cdf_values, &out, &detail)
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return TestResultF32(out)
}

/// Kuiper limit-law tail probability, unitless.
/// C function: `rm_stats_kuiper_sf`
public func kuiperSf(x: Double) throws -> Double {
    var out: Double = 0
    var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = rm_stats_kuiper_sf(x, &out, &detail)
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Kuiper limit-law tail probability, unitless.
/// C function: `rm_stats_kuiper_sf_f32`
public func kuiperSf(x: Float) throws -> Float {
    var out: Float = 0
    var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = rm_stats_kuiper_sf_f32(x, &out, &detail)
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Kuiper two-sample test: statistic and p-value.
/// C function: `rm_stats_kuiper_two_sample`
public func kuiperTwoSample(x: [Double], y: [Double]) throws -> TestResult {
    var out = RmStatsTestResult()
    var workLens = [Int](repeating: Swift.max(16, x.count + y.count), count: 1)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    var scratch = [Double](repeating: 0, count: workLens[0])
    code = withIn(x) { (ptr_x: UnsafePointer<Double>, cnt_x: Int) -> Int32 in
withIn(y) { (ptr_y: UnsafePointer<Double>, cnt_y: Int) -> Int32 in
withMut(&scratch) { (ptr_scratch: UnsafeMutablePointer<Double>, cnt_scratch: Int) -> Int32 in
rm_stats_kuiper_two_sample(ptr_x, cnt_x, ptr_y, cnt_y, ptr_scratch, cnt_scratch, &out, &detail)
}
}
}
    } while code != 0 && growWork(code, detail, ["scratch"], &workLens)
    try check(code, detail)
    return TestResult(out)
}

/// Kuiper two-sample test: statistic and p-value.
/// C function: `rm_stats_kuiper_two_sample_f32`
public func kuiperTwoSample(x: [Float], y: [Float]) throws -> TestResultF32 {
    var out = RmStatsTestResultF32()
    var workLens = [Int](repeating: Swift.max(16, x.count + y.count), count: 1)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    var scratch = [Float](repeating: 0, count: workLens[0])
    code = withIn(x) { (ptr_x: UnsafePointer<Float>, cnt_x: Int) -> Int32 in
withIn(y) { (ptr_y: UnsafePointer<Float>, cnt_y: Int) -> Int32 in
withMut(&scratch) { (ptr_scratch: UnsafeMutablePointer<Float>, cnt_scratch: Int) -> Int32 in
rm_stats_kuiper_two_sample_f32(ptr_x, cnt_x, ptr_y, cnt_y, ptr_scratch, cnt_scratch, &out, &detail)
}
}
}
    } while code != 0 && growWork(code, detail, ["scratch"], &workLens)
    try check(code, detail)
    return TestResultF32(out)
}

/// Excess kurtosis, unitless.
/// C function: `rm_stats_kurtosis`
public func kurtosis(data: [Double], bias: Bool) throws -> Double {
    var out: Double = 0
    var workLens = [Int](repeating: Swift.max(16, data.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(data) { (ptr_data: UnsafePointer<Double>, cnt_data: Int) -> Int32 in
rm_stats_kurtosis(ptr_data, cnt_data, (bias ? 1 : 0), &out, &detail)
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Excess kurtosis, unitless.
/// C function: `rm_stats_kurtosis_f32`
public func kurtosis(data: [Float], bias: Bool) throws -> Float {
    var out: Float = 0
    var workLens = [Int](repeating: Swift.max(16, data.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(data) { (ptr_data: UnsafePointer<Float>, cnt_data: Int) -> Int32 in
rm_stats_kurtosis_f32(ptr_data, cnt_data, (bias ? 1 : 0), &out, &detail)
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Levene test; centre 0 mean, 1 median, 2 trimmed by trim; work holds N values.
/// C function: `rm_stats_levene`
public func levene(values: [Double], sizes: [Int], centre: Int32, trim: Double) throws -> LeveneResult {
    var out = RmStatsLeveneResult()
    var workLens = [Int](repeating: Swift.max(16, values.count + sizes.count), count: 1)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    var work = [Double](repeating: 0, count: workLens[0])
    code = withIn(values) { (ptr_values: UnsafePointer<Double>, cnt_values: Int) -> Int32 in
withIn(sizes) { (ptr_sizes: UnsafePointer<Int>, cnt_sizes: Int) -> Int32 in
withMut(&work) { (ptr_work: UnsafeMutablePointer<Double>, cnt_work: Int) -> Int32 in
rm_stats_levene(ptr_values, cnt_values, ptr_sizes, cnt_sizes, centre, trim, ptr_work, cnt_work, &out, &detail)
}
}
}
    } while code != 0 && growWork(code, detail, ["work"], &workLens)
    try check(code, detail)
    return LeveneResult(out)
}

/// Levene test; centre 0 mean, 1 median, 2 trimmed by trim; work holds N values.
/// C function: `rm_stats_levene_f32`
public func levene(values: [Float], sizes: [Int], centre: Int32, trim: Float) throws -> LeveneResultF32 {
    var out = RmStatsLeveneResultF32()
    var workLens = [Int](repeating: Swift.max(16, values.count + sizes.count), count: 1)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    var work = [Float](repeating: 0, count: workLens[0])
    code = withIn(values) { (ptr_values: UnsafePointer<Float>, cnt_values: Int) -> Int32 in
withIn(sizes) { (ptr_sizes: UnsafePointer<Int>, cnt_sizes: Int) -> Int32 in
withMut(&work) { (ptr_work: UnsafeMutablePointer<Float>, cnt_work: Int) -> Int32 in
rm_stats_levene_f32(ptr_values, cnt_values, ptr_sizes, cnt_sizes, centre, trim, ptr_work, cnt_work, &out, &detail)
}
}
}
    } while code != 0 && growWork(code, detail, ["work"], &workLens)
    try check(code, detail)
    return LeveneResultF32(out)
}

/// Fitted value at one x with confidence and prediction limits, in the unit of y.
/// C function: `rm_stats_linear_band`
public func linearBand(x: [Double], y: [Double], at: Double, level: Double) throws -> Band {
    var out = RmStatsBand()
    var workLens = [Int](repeating: Swift.max(16, x.count + y.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(x) { (ptr_x: UnsafePointer<Double>, cnt_x: Int) -> Int32 in
withIn(y) { (ptr_y: UnsafePointer<Double>, cnt_y: Int) -> Int32 in
rm_stats_linear_band(ptr_x, cnt_x, ptr_y, cnt_y, at, level, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return Band(out)
}

/// Fitted value at one x with confidence and prediction limits, in the unit of y.
/// C function: `rm_stats_linear_band_f32`
public func linearBand(x: [Float], y: [Float], at: Float, level: Float) throws -> BandF32 {
    var out = RmStatsBandF32()
    var workLens = [Int](repeating: Swift.max(16, x.count + y.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(x) { (ptr_x: UnsafePointer<Float>, cnt_x: Int) -> Int32 in
withIn(y) { (ptr_y: UnsafePointer<Float>, cnt_y: Int) -> Int32 in
rm_stats_linear_band_f32(ptr_x, cnt_x, ptr_y, cnt_y, at, level, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return BandF32(out)
}

/// Straight-line fit of y on x: slope, intercept, errors, r squared and slope test.
/// C function: `rm_stats_linear_fit`
public func linearFit(x: [Double], y: [Double]) throws -> LineFit {
    var out = RmStatsLineFit()
    var workLens = [Int](repeating: Swift.max(16, x.count + y.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(x) { (ptr_x: UnsafePointer<Double>, cnt_x: Int) -> Int32 in
withIn(y) { (ptr_y: UnsafePointer<Double>, cnt_y: Int) -> Int32 in
rm_stats_linear_fit(ptr_x, cnt_x, ptr_y, cnt_y, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return LineFit(out)
}

/// Straight-line fit of y on x: slope, intercept, errors, r squared and slope test.
/// C function: `rm_stats_linear_fit_f32`
public func linearFit(x: [Float], y: [Float]) throws -> LineFitF32 {
    var out = RmStatsLineFitF32()
    var workLens = [Int](repeating: Swift.max(16, x.count + y.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(x) { (ptr_x: UnsafePointer<Float>, cnt_x: Int) -> Int32 in
withIn(y) { (ptr_y: UnsafePointer<Float>, cnt_y: Int) -> Int32 in
rm_stats_linear_fit_f32(ptr_x, cnt_x, ptr_y, cnt_y, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return LineFitF32(out)
}

/// Fit of a line through the origin: slope, error, r squared and slope test.
/// C function: `rm_stats_linear_fit_origin`
public func linearFitOrigin(x: [Double], y: [Double]) throws -> OriginFit {
    var out = RmStatsOriginFit()
    var workLens = [Int](repeating: Swift.max(16, x.count + y.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(x) { (ptr_x: UnsafePointer<Double>, cnt_x: Int) -> Int32 in
withIn(y) { (ptr_y: UnsafePointer<Double>, cnt_y: Int) -> Int32 in
rm_stats_linear_fit_origin(ptr_x, cnt_x, ptr_y, cnt_y, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return OriginFit(out)
}

/// Fit of a line through the origin: slope, error, r squared and slope test.
/// C function: `rm_stats_linear_fit_origin_f32`
public func linearFitOrigin(x: [Float], y: [Float]) throws -> OriginFitF32 {
    var out = RmStatsOriginFitF32()
    var workLens = [Int](repeating: Swift.max(16, x.count + y.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(x) { (ptr_x: UnsafePointer<Float>, cnt_x: Int) -> Int32 in
withIn(y) { (ptr_y: UnsafePointer<Float>, cnt_y: Int) -> Int32 in
rm_stats_linear_fit_origin_f32(ptr_x, cnt_x, ptr_y, cnt_y, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return OriginFitF32(out)
}

/// Weighted straight-line fit of y on x; the weights are not negative.
/// C function: `rm_stats_linear_fit_weighted`
public func linearFitWeighted(x: [Double], y: [Double], weights: [Double]) throws -> LineFit {
    var out = RmStatsLineFit()
    var workLens = [Int](repeating: Swift.max(16, x.count + y.count + weights.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(x) { (ptr_x: UnsafePointer<Double>, cnt_x: Int) -> Int32 in
withIn(y) { (ptr_y: UnsafePointer<Double>, cnt_y: Int) -> Int32 in
withIn(weights) { (ptr_weights: UnsafePointer<Double>, cnt_weights: Int) -> Int32 in
rm_stats_linear_fit_weighted(ptr_x, cnt_x, ptr_y, cnt_y, ptr_weights, cnt_weights, &out, &detail)
}
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return LineFit(out)
}

/// Weighted straight-line fit of y on x; the weights are not negative.
/// C function: `rm_stats_linear_fit_weighted_f32`
public func linearFitWeighted(x: [Float], y: [Float], weights: [Float]) throws -> LineFitF32 {
    var out = RmStatsLineFitF32()
    var workLens = [Int](repeating: Swift.max(16, x.count + y.count + weights.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(x) { (ptr_x: UnsafePointer<Float>, cnt_x: Int) -> Int32 in
withIn(y) { (ptr_y: UnsafePointer<Float>, cnt_y: Int) -> Int32 in
withIn(weights) { (ptr_weights: UnsafePointer<Float>, cnt_weights: Int) -> Int32 in
rm_stats_linear_fit_weighted_f32(ptr_x, cnt_x, ptr_y, cnt_y, ptr_weights, cnt_weights, &out, &detail)
}
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return LineFitF32(out)
}

/// Ljung-Box statistic for lags 1 to `max_lag`, unitless.
/// C function: `rm_stats_ljung_box`
public func ljungBox(data: [Double], maxLag: Int) throws -> Double {
    var out: Double = 0
    var workLens = [Int](repeating: Swift.max(16, data.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(data) { (ptr_data: UnsafePointer<Double>, cnt_data: Int) -> Int32 in
rm_stats_ljung_box(ptr_data, cnt_data, maxLag, &out, &detail)
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Ljung-Box statistic for lags 1 to `max_lag`, unitless.
/// C function: `rm_stats_ljung_box_f32`
public func ljungBox(data: [Float], maxLag: Int) throws -> Float {
    var out: Float = 0
    var workLens = [Int](repeating: Swift.max(16, data.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(data) { (ptr_data: UnsafePointer<Float>, cnt_data: Int) -> Int32 in
rm_stats_ljung_box_f32(ptr_data, cnt_data, maxLag, &out, &detail)
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Two-sample test with limits (weight 0 log-rank, 1 Gehan): score, variance, statistic and p-value.
/// C function: `rm_stats_logrank_test`
public func logrankTest(x: [Double], xDetected: [Bool], y: [Double], yDetected: [Bool], censoring: Int32, weight: Int32, alternative: Int32) throws -> Logrank {
    let xDetectedRaw: [UInt8] = xDetected.map { $0 ? 1 : 0 }
    let yDetectedRaw: [UInt8] = yDetected.map { $0 ? 1 : 0 }
    var out = RmStatsLogrank()
    try requireLength(xDetected.count, x.count, "x_detected")
    try requireLength(yDetected.count, y.count, "y_detected")
    var workLens = [Int](repeating: Swift.max(16, x.count + y.count), count: 1)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    var order = [Int](repeating: 0, count: workLens[0])
    code = withIn(x) { (ptr_x: UnsafePointer<Double>, cnt_x: Int) -> Int32 in
withIn(xDetectedRaw) { (ptr_x_detected: UnsafePointer<UInt8>, cnt_x_detected: Int) -> Int32 in
withIn(y) { (ptr_y: UnsafePointer<Double>, cnt_y: Int) -> Int32 in
withIn(yDetectedRaw) { (ptr_y_detected: UnsafePointer<UInt8>, cnt_y_detected: Int) -> Int32 in
withMut(&order) { (ptr_order: UnsafeMutablePointer<Int>, cnt_order: Int) -> Int32 in
rm_stats_logrank_test(ptr_x, cnt_x, ptr_x_detected, ptr_y, cnt_y, ptr_y_detected, censoring, weight, alternative, ptr_order, cnt_order, &out, &detail)
}
}
}
}
}
    } while code != 0 && growWork(code, detail, ["order"], &workLens)
    try check(code, detail)
    return Logrank(out)
}

/// Two-sample test with limits (weight 0 log-rank, 1 Gehan): score, variance, statistic and p-value.
/// C function: `rm_stats_logrank_test_f32`
public func logrankTest(x: [Float], xDetected: [Bool], y: [Float], yDetected: [Bool], censoring: Int32, weight: Int32, alternative: Int32) throws -> LogrankF32 {
    let xDetectedRaw: [UInt8] = xDetected.map { $0 ? 1 : 0 }
    let yDetectedRaw: [UInt8] = yDetected.map { $0 ? 1 : 0 }
    var out = RmStatsLogrankF32()
    try requireLength(xDetected.count, x.count, "x_detected")
    try requireLength(yDetected.count, y.count, "y_detected")
    var workLens = [Int](repeating: Swift.max(16, x.count + y.count), count: 1)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    var order = [Int](repeating: 0, count: workLens[0])
    code = withIn(x) { (ptr_x: UnsafePointer<Float>, cnt_x: Int) -> Int32 in
withIn(xDetectedRaw) { (ptr_x_detected: UnsafePointer<UInt8>, cnt_x_detected: Int) -> Int32 in
withIn(y) { (ptr_y: UnsafePointer<Float>, cnt_y: Int) -> Int32 in
withIn(yDetectedRaw) { (ptr_y_detected: UnsafePointer<UInt8>, cnt_y_detected: Int) -> Int32 in
withMut(&order) { (ptr_order: UnsafeMutablePointer<Int>, cnt_order: Int) -> Int32 in
rm_stats_logrank_test_f32(ptr_x, cnt_x, ptr_x_detected, ptr_y, cnt_y, ptr_y_detected, censoring, weight, alternative, ptr_order, cnt_order, &out, &detail)
}
}
}
}
}
    } while code != 0 && growWork(code, detail, ["order"], &workLens)
    try check(code, detail)
    return LogrankF32(out)
}

/// Median absolute deviation, in the unit of the data; sorts the data in place.
/// C function: `rm_stats_mad`
public func mad(data: [Double]) throws -> Double {
    var data = data
    var out: Double = 0
    var workLens = [Int](repeating: Swift.max(16, data.count), count: 1)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    var scratch = [Double](repeating: 0, count: workLens[0])
    code = withMut(&data) { (ptr_data: UnsafeMutablePointer<Double>, cnt_data: Int) -> Int32 in
withMut(&scratch) { (ptr_scratch: UnsafeMutablePointer<Double>, cnt_scratch: Int) -> Int32 in
rm_stats_mad(ptr_data, cnt_data, ptr_scratch, cnt_scratch, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, ["scratch"], &workLens)
    try check(code, detail)
    return out
}

/// Median absolute deviation, in the unit of the data; sorts the data in place.
/// C function: `rm_stats_mad_f32`
public func mad(data: [Float]) throws -> Float {
    var data = data
    var out: Float = 0
    var workLens = [Int](repeating: Swift.max(16, data.count), count: 1)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    var scratch = [Float](repeating: 0, count: workLens[0])
    code = withMut(&data) { (ptr_data: UnsafeMutablePointer<Float>, cnt_data: Int) -> Int32 in
withMut(&scratch) { (ptr_scratch: UnsafeMutablePointer<Float>, cnt_scratch: Int) -> Int32 in
rm_stats_mad_f32(ptr_data, cnt_data, ptr_scratch, cnt_scratch, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, ["scratch"], &workLens)
    try check(code, detail)
    return out
}

/// Normal-consistent median absolute deviation, in the unit of the data; sorts the data in place.
/// C function: `rm_stats_mad_normal`
public func madNormal(data: [Double]) throws -> Double {
    var data = data
    var out: Double = 0
    var workLens = [Int](repeating: Swift.max(16, data.count), count: 1)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    var scratch = [Double](repeating: 0, count: workLens[0])
    code = withMut(&data) { (ptr_data: UnsafeMutablePointer<Double>, cnt_data: Int) -> Int32 in
withMut(&scratch) { (ptr_scratch: UnsafeMutablePointer<Double>, cnt_scratch: Int) -> Int32 in
rm_stats_mad_normal(ptr_data, cnt_data, ptr_scratch, cnt_scratch, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, ["scratch"], &workLens)
    try check(code, detail)
    return out
}

/// Normal-consistent median absolute deviation, in the unit of the data; sorts the data in place.
/// C function: `rm_stats_mad_normal_f32`
public func madNormal(data: [Float]) throws -> Float {
    var data = data
    var out: Float = 0
    var workLens = [Int](repeating: Swift.max(16, data.count), count: 1)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    var scratch = [Float](repeating: 0, count: workLens[0])
    code = withMut(&data) { (ptr_data: UnsafeMutablePointer<Float>, cnt_data: Int) -> Int32 in
withMut(&scratch) { (ptr_scratch: UnsafeMutablePointer<Float>, cnt_scratch: Int) -> Int32 in
rm_stats_mad_normal_f32(ptr_data, cnt_data, ptr_scratch, cnt_scratch, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, ["scratch"], &workLens)
    try check(code, detail)
    return out
}

/// Mann-Whitney U statistic and p-value.
/// C function: `rm_stats_mann_whitney`
public func mannWhitney(x: [Double], y: [Double], alternative: Int32, method: Int32, continuity: Bool) throws -> TestResult {
    var out = RmStatsTestResult()
    var workLens = [Int](repeating: Swift.max(16, x.count + y.count), count: 1)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    var scratch = [Double](repeating: 0, count: workLens[0])
    code = withIn(x) { (ptr_x: UnsafePointer<Double>, cnt_x: Int) -> Int32 in
withIn(y) { (ptr_y: UnsafePointer<Double>, cnt_y: Int) -> Int32 in
withMut(&scratch) { (ptr_scratch: UnsafeMutablePointer<Double>, cnt_scratch: Int) -> Int32 in
rm_stats_mann_whitney(ptr_x, cnt_x, ptr_y, cnt_y, alternative, method, (continuity ? 1 : 0), ptr_scratch, cnt_scratch, &out, &detail)
}
}
}
    } while code != 0 && growWork(code, detail, ["scratch"], &workLens)
    try check(code, detail)
    return TestResult(out)
}

/// Mann-Whitney U statistic and p-value.
/// C function: `rm_stats_mann_whitney_f32`
public func mannWhitney(x: [Float], y: [Float], alternative: Int32, method: Int32, continuity: Bool) throws -> TestResultF32 {
    var out = RmStatsTestResultF32()
    var workLens = [Int](repeating: Swift.max(16, x.count + y.count), count: 1)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    var scratch = [Float](repeating: 0, count: workLens[0])
    code = withIn(x) { (ptr_x: UnsafePointer<Float>, cnt_x: Int) -> Int32 in
withIn(y) { (ptr_y: UnsafePointer<Float>, cnt_y: Int) -> Int32 in
withMut(&scratch) { (ptr_scratch: UnsafeMutablePointer<Float>, cnt_scratch: Int) -> Int32 in
rm_stats_mann_whitney_f32(ptr_x, cnt_x, ptr_y, cnt_y, alternative, method, (continuity ? 1 : 0), ptr_scratch, cnt_scratch, &out, &detail)
}
}
}
    } while code != 0 && growWork(code, detail, ["scratch"], &workLens)
    try check(code, detail)
    return TestResultF32(out)
}

/// Paired-count test of the discordant counts b and c; exact is 0 or 1.
/// C function: `rm_stats_mcnemar`
public func mcnemar(b: UInt64, c: UInt64, exact: Bool) throws -> TestResult {
    var out = RmStatsTestResult()
    var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = rm_stats_mcnemar(b, c, (exact ? 1 : 0), &out, &detail)
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return TestResult(out)
}

/// Paired-count test of the discordant counts b and c; exact is 0 or 1.
/// C function: `rm_stats_mcnemar_f32`
public func mcnemarF32(b: UInt64, c: UInt64, exact: Bool) throws -> TestResultF32 {
    var out = RmStatsTestResultF32()
    var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = rm_stats_mcnemar_f32(b, c, (exact ? 1 : 0), &out, &detail)
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return TestResultF32(out)
}

/// Arithmetic mean, in the unit of the data.
/// C function: `rm_stats_mean`
public func mean(data: [Double]) throws -> Double {
    var out: Double = 0
    var workLens = [Int](repeating: Swift.max(16, data.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(data) { (ptr_data: UnsafePointer<Double>, cnt_data: Int) -> Int32 in
rm_stats_mean(ptr_data, cnt_data, &out, &detail)
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Arithmetic mean, in the unit of the data.
/// C function: `rm_stats_mean_f32`
public func mean(data: [Float]) throws -> Float {
    var out: Float = 0
    var workLens = [Int](repeating: Swift.max(16, data.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(data) { (ptr_data: UnsafePointer<Float>, cnt_data: Int) -> Int32 in
rm_stats_mean_f32(ptr_data, cnt_data, &out, &detail)
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Median, in the unit of the data; sorts the data in place.
/// C function: `rm_stats_median`
public func median(data: [Double]) throws -> Double {
    var data = data
    var out: Double = 0
    var workLens = [Int](repeating: Swift.max(16, data.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withMut(&data) { (ptr_data: UnsafeMutablePointer<Double>, cnt_data: Int) -> Int32 in
rm_stats_median(ptr_data, cnt_data, &out, &detail)
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Median, in the unit of the data; sorts the data in place.
/// C function: `rm_stats_median_f32`
public func median(data: [Float]) throws -> Float {
    var data = data
    var out: Float = 0
    var workLens = [Int](repeating: Swift.max(16, data.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withMut(&data) { (ptr_data: UnsafeMutablePointer<Float>, cnt_data: Int) -> Int32 in
rm_stats_median_f32(ptr_data, cnt_data, &out, &detail)
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Multiple linear fit of a row-major design matrix; the caller gives the work, coefficient and error buffers.
/// C function: `rm_stats_multi_fit`
public func multiFit(design: [Double], columns: Int, y: [Double]) throws -> (coef: [Double], se: [Double], result: FitSummary) {
    var coef = [Double](repeating: 0, count: Swift.max(columns, 0))
    var se = [Double](repeating: 0, count: Swift.max(columns, 0))
    var out = RmStatsFitSummary()
    var workLens = [Int](repeating: Swift.max(16, design.count + y.count), count: 1)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    var work = [Double](repeating: 0, count: workLens[0])
    code = withIn(design) { (ptr_design: UnsafePointer<Double>, cnt_design: Int) -> Int32 in
withIn(y) { (ptr_y: UnsafePointer<Double>, cnt_y: Int) -> Int32 in
withMut(&work) { (ptr_work: UnsafeMutablePointer<Double>, cnt_work: Int) -> Int32 in
withMut(&coef) { (ptr_coef: UnsafeMutablePointer<Double>, cnt_coef: Int) -> Int32 in
withMut(&se) { (ptr_se: UnsafeMutablePointer<Double>, cnt_se: Int) -> Int32 in
rm_stats_multi_fit(ptr_design, cnt_design, columns, ptr_y, cnt_y, ptr_work, cnt_work, ptr_coef, cnt_coef, ptr_se, cnt_se, &out, &detail)
}
}
}
}
}
    } while code != 0 && growWork(code, detail, ["work"], &workLens)
    try check(code, detail)
    return (coef: coef, se: se, result: FitSummary(out))
}

/// Multiple linear fit of a row-major design matrix; the caller gives the work, coefficient and error buffers.
/// C function: `rm_stats_multi_fit_f32`
public func multiFit(design: [Float], columns: Int, y: [Float]) throws -> (coef: [Float], se: [Float], result: FitSummaryF32) {
    var coef = [Float](repeating: 0, count: Swift.max(columns, 0))
    var se = [Float](repeating: 0, count: Swift.max(columns, 0))
    var out = RmStatsFitSummaryF32()
    var workLens = [Int](repeating: Swift.max(16, design.count + y.count), count: 1)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    var work = [Float](repeating: 0, count: workLens[0])
    code = withIn(design) { (ptr_design: UnsafePointer<Float>, cnt_design: Int) -> Int32 in
withIn(y) { (ptr_y: UnsafePointer<Float>, cnt_y: Int) -> Int32 in
withMut(&work) { (ptr_work: UnsafeMutablePointer<Float>, cnt_work: Int) -> Int32 in
withMut(&coef) { (ptr_coef: UnsafeMutablePointer<Float>, cnt_coef: Int) -> Int32 in
withMut(&se) { (ptr_se: UnsafeMutablePointer<Float>, cnt_se: Int) -> Int32 in
rm_stats_multi_fit_f32(ptr_design, cnt_design, columns, ptr_y, cnt_y, ptr_work, cnt_work, ptr_coef, cnt_coef, ptr_se, cnt_se, &out, &detail)
}
}
}
}
}
    } while code != 0 && growWork(code, detail, ["work"], &workLens)
    try check(code, detail)
    return (coef: coef, se: se, result: FitSummaryF32(out))
}

/// Adjusted p-values; method is a code 0 to 6: bonferroni, sidak, holm, holm-sidak, hochberg, bh, by.
/// C function: `rm_stats_p_adjust`
public func pAdjust(p: [Double], method: Int32) throws -> [Double] {
    var out = [Double](repeating: 0, count: Swift.max(p.count, 0))
    var workLens = [Int](repeating: Swift.max(16, p.count), count: 1)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    var work = [Int](repeating: 0, count: workLens[0])
    code = withIn(p) { (ptr_p: UnsafePointer<Double>, cnt_p: Int) -> Int32 in
withMut(&out) { (ptr_out: UnsafeMutablePointer<Double>, cnt_out: Int) -> Int32 in
withMut(&work) { (ptr_work: UnsafeMutablePointer<Int>, cnt_work: Int) -> Int32 in
rm_stats_p_adjust(ptr_p, cnt_p, method, ptr_out, cnt_out, ptr_work, cnt_work, &detail)
}
}
}
    } while code != 0 && growWork(code, detail, ["work"], &workLens)
    try check(code, detail)
    return out
}

/// Adjusted p-values; method is a code 0 to 6: bonferroni, sidak, holm, holm-sidak, hochberg, bh, by.
/// C function: `rm_stats_p_adjust_f32`
public func pAdjust(p: [Float], method: Int32) throws -> [Float] {
    var out = [Float](repeating: 0, count: Swift.max(p.count, 0))
    var workLens = [Int](repeating: Swift.max(16, p.count), count: 1)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    var work = [Int](repeating: 0, count: workLens[0])
    code = withIn(p) { (ptr_p: UnsafePointer<Float>, cnt_p: Int) -> Int32 in
withMut(&out) { (ptr_out: UnsafeMutablePointer<Float>, cnt_out: Int) -> Int32 in
withMut(&work) { (ptr_work: UnsafeMutablePointer<Int>, cnt_work: Int) -> Int32 in
rm_stats_p_adjust_f32(ptr_p, cnt_p, method, ptr_out, cnt_out, ptr_work, cnt_work, &detail)
}
}
}
    } while code != 0 && growWork(code, detail, ["work"], &workLens)
    try check(code, detail)
    return out
}

/// Pearson correlation, unitless.
/// C function: `rm_stats_pearson`
public func pearson(x: [Double], y: [Double]) throws -> Double {
    var out: Double = 0
    var workLens = [Int](repeating: Swift.max(16, x.count + y.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(x) { (ptr_x: UnsafePointer<Double>, cnt_x: Int) -> Int32 in
withIn(y) { (ptr_y: UnsafePointer<Double>, cnt_y: Int) -> Int32 in
rm_stats_pearson(ptr_x, cnt_x, ptr_y, cnt_y, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Pearson correlation, unitless.
/// C function: `rm_stats_pearson_f32`
public func pearson(x: [Float], y: [Float]) throws -> Float {
    var out: Float = 0
    var workLens = [Int](repeating: Swift.max(16, x.count + y.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(x) { (ptr_x: UnsafePointer<Float>, cnt_x: Int) -> Int32 in
withIn(y) { (ptr_y: UnsafePointer<Float>, cnt_y: Int) -> Int32 in
rm_stats_pearson_f32(ptr_x, cnt_x, ptr_y, cnt_y, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Pearson correlation and p-value, both unitless.
/// C function: `rm_stats_pearson_test`
public func pearsonTest(x: [Double], y: [Double], alternative: Int32) throws -> TestResult {
    var out = RmStatsTestResult()
    var workLens = [Int](repeating: Swift.max(16, x.count + y.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(x) { (ptr_x: UnsafePointer<Double>, cnt_x: Int) -> Int32 in
withIn(y) { (ptr_y: UnsafePointer<Double>, cnt_y: Int) -> Int32 in
rm_stats_pearson_test(ptr_x, cnt_x, ptr_y, cnt_y, alternative, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return TestResult(out)
}

/// Pearson correlation and p-value, both unitless.
/// C function: `rm_stats_pearson_test_f32`
public func pearsonTest(x: [Float], y: [Float], alternative: Int32) throws -> TestResultF32 {
    var out = RmStatsTestResultF32()
    var workLens = [Int](repeating: Swift.max(16, x.count + y.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(x) { (ptr_x: UnsafePointer<Float>, cnt_x: Int) -> Int32 in
withIn(y) { (ptr_y: UnsafePointer<Float>, cnt_y: Int) -> Int32 in
rm_stats_pearson_test_f32(ptr_x, cnt_x, ptr_y, cnt_y, alternative, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return TestResultF32(out)
}

/// Phi coefficient of a 2 by 2 table given as a, b, c, d counts, unitless.
/// C function: `rm_stats_phi_coefficient`
public func phiCoefficient(a: UInt64, b: UInt64, c: UInt64, d: UInt64) throws -> Double {
    var out: Double = 0
    var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = rm_stats_phi_coefficient(a, b, c, d, &out, &detail)
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Phi coefficient of a 2 by 2 table given as a, b, c, d counts, unitless.
/// C function: `rm_stats_phi_coefficient_f32`
public func phiCoefficientF32(a: UInt64, b: UInt64, c: UInt64, d: UInt64) throws -> Float {
    var out: Float = 0
    var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = rm_stats_phi_coefficient_f32(a, b, c, d, &out, &detail)
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Polynomial fit in powers of x minus the center; the caller gives the work, coefficient and error buffers.
/// C function: `rm_stats_poly_fit`
public func polyFit(x: [Double], y: [Double], degree: Int, center: Double) throws -> (coef: [Double], se: [Double], result: FitSummary) {
    var coef = [Double](repeating: 0, count: Swift.max(degree + 1, 0))
    var se = [Double](repeating: 0, count: Swift.max(degree + 1, 0))
    var out = RmStatsFitSummary()
    var workLens = [Int](repeating: Swift.max(16, x.count + y.count), count: 1)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    var work = [Double](repeating: 0, count: workLens[0])
    code = withIn(x) { (ptr_x: UnsafePointer<Double>, cnt_x: Int) -> Int32 in
withIn(y) { (ptr_y: UnsafePointer<Double>, cnt_y: Int) -> Int32 in
withMut(&work) { (ptr_work: UnsafeMutablePointer<Double>, cnt_work: Int) -> Int32 in
withMut(&coef) { (ptr_coef: UnsafeMutablePointer<Double>, cnt_coef: Int) -> Int32 in
withMut(&se) { (ptr_se: UnsafeMutablePointer<Double>, cnt_se: Int) -> Int32 in
rm_stats_poly_fit(ptr_x, cnt_x, ptr_y, cnt_y, degree, center, ptr_work, cnt_work, ptr_coef, cnt_coef, ptr_se, cnt_se, &out, &detail)
}
}
}
}
}
    } while code != 0 && growWork(code, detail, ["work"], &workLens)
    try check(code, detail)
    return (coef: coef, se: se, result: FitSummary(out))
}

/// Polynomial fit in powers of x minus the center; the caller gives the work, coefficient and error buffers.
/// C function: `rm_stats_poly_fit_f32`
public func polyFit(x: [Float], y: [Float], degree: Int, center: Float) throws -> (coef: [Float], se: [Float], result: FitSummaryF32) {
    var coef = [Float](repeating: 0, count: Swift.max(degree + 1, 0))
    var se = [Float](repeating: 0, count: Swift.max(degree + 1, 0))
    var out = RmStatsFitSummaryF32()
    var workLens = [Int](repeating: Swift.max(16, x.count + y.count), count: 1)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    var work = [Float](repeating: 0, count: workLens[0])
    code = withIn(x) { (ptr_x: UnsafePointer<Float>, cnt_x: Int) -> Int32 in
withIn(y) { (ptr_y: UnsafePointer<Float>, cnt_y: Int) -> Int32 in
withMut(&work) { (ptr_work: UnsafeMutablePointer<Float>, cnt_work: Int) -> Int32 in
withMut(&coef) { (ptr_coef: UnsafeMutablePointer<Float>, cnt_coef: Int) -> Int32 in
withMut(&se) { (ptr_se: UnsafeMutablePointer<Float>, cnt_se: Int) -> Int32 in
rm_stats_poly_fit_f32(ptr_x, cnt_x, ptr_y, cnt_y, degree, center, ptr_work, cnt_work, ptr_coef, cnt_coef, ptr_se, cnt_se, &out, &detail)
}
}
}
}
}
    } while code != 0 && growWork(code, detail, ["work"], &workLens)
    try check(code, detail)
    return (coef: coef, se: se, result: FitSummaryF32(out))
}

/// Qn scale, in the unit of the data.
/// C function: `rm_stats_qn`
public func qn(data: [Double]) throws -> Double {
    var out: Double = 0
    var workLens = [Int](repeating: Swift.max(16, data.count), count: 1)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    var scratch = [Double](repeating: 0, count: workLens[0])
    code = withIn(data) { (ptr_data: UnsafePointer<Double>, cnt_data: Int) -> Int32 in
withMut(&scratch) { (ptr_scratch: UnsafeMutablePointer<Double>, cnt_scratch: Int) -> Int32 in
rm_stats_qn(ptr_data, cnt_data, ptr_scratch, cnt_scratch, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, ["scratch"], &workLens)
    try check(code, detail)
    return out
}

/// Qn scale, in the unit of the data.
/// C function: `rm_stats_qn_f32`
public func qn(data: [Float]) throws -> Float {
    var out: Float = 0
    var workLens = [Int](repeating: Swift.max(16, data.count), count: 1)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    var scratch = [Float](repeating: 0, count: workLens[0])
    code = withIn(data) { (ptr_data: UnsafePointer<Float>, cnt_data: Int) -> Int32 in
withMut(&scratch) { (ptr_scratch: UnsafeMutablePointer<Float>, cnt_scratch: Int) -> Int32 in
rm_stats_qn_f32(ptr_data, cnt_data, ptr_scratch, cnt_scratch, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, ["scratch"], &workLens)
    try check(code, detail)
    return out
}

/// Quantile, in the unit of the data; sorts the data in place.
/// C function: `rm_stats_quantile`
public func quantile(data: [Double], p: Double, kind: Int32) throws -> Double {
    var data = data
    var out: Double = 0
    var workLens = [Int](repeating: Swift.max(16, data.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withMut(&data) { (ptr_data: UnsafeMutablePointer<Double>, cnt_data: Int) -> Int32 in
rm_stats_quantile(ptr_data, cnt_data, p, kind, &out, &detail)
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Quantile, in the unit of the data; sorts the data in place.
/// C function: `rm_stats_quantile_f32`
public func quantile(data: [Float], p: Float, kind: Int32) throws -> Float {
    var data = data
    var out: Float = 0
    var workLens = [Int](repeating: Swift.max(16, data.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withMut(&data) { (ptr_data: UnsafeMutablePointer<Float>, cnt_data: Int) -> Int32 in
rm_stats_quantile_f32(ptr_data, cnt_data, p, kind, &out, &detail)
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Quantile of sorted data, in the unit of the data.
/// C function: `rm_stats_quantile_sorted`
public func quantileSorted(sorted: [Double], p: Double, kind: Int32) throws -> Double {
    var out: Double = 0
    var workLens = [Int](repeating: Swift.max(16, sorted.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(sorted) { (ptr_sorted: UnsafePointer<Double>, cnt_sorted: Int) -> Int32 in
rm_stats_quantile_sorted(ptr_sorted, cnt_sorted, p, kind, &out, &detail)
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Quantile of sorted data, in the unit of the data.
/// C function: `rm_stats_quantile_sorted_f32`
public func quantileSorted(sorted: [Float], p: Float, kind: Int32) throws -> Float {
    var out: Float = 0
    var workLens = [Int](repeating: Swift.max(16, sorted.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(sorted) { (ptr_sorted: UnsafePointer<Float>, cnt_sorted: Int) -> Int32 in
rm_stats_quantile_sorted_f32(ptr_sorted, cnt_sorted, p, kind, &out, &detail)
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Ranks of the data; the order buffer and the output both hold one value per datum.
/// C function: `rm_stats_rank`
public func rank(data: [Double], method: Int32) throws -> [Double] {
    var out = [Double](repeating: 0, count: Swift.max(data.count, 0))
    var workLens = [Int](repeating: Swift.max(16, data.count), count: 1)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    var order = [Int](repeating: 0, count: workLens[0])
    code = withIn(data) { (ptr_data: UnsafePointer<Double>, cnt_data: Int) -> Int32 in
withMut(&order) { (ptr_order: UnsafeMutablePointer<Int>, cnt_order: Int) -> Int32 in
withMut(&out) { (ptr_out: UnsafeMutablePointer<Double>, cnt_out: Int) -> Int32 in
rm_stats_rank(ptr_data, cnt_data, method, ptr_order, cnt_order, cnt_out, ptr_out, &detail)
}
}
}
    } while code != 0 && growWork(code, detail, ["order"], &workLens)
    try check(code, detail)
    return out
}

/// Ranks of the data; the order buffer and the output both hold one value per datum.
/// C function: `rm_stats_rank_f32`
public func rank(data: [Float], method: Int32) throws -> [Float] {
    var out = [Float](repeating: 0, count: Swift.max(data.count, 0))
    var workLens = [Int](repeating: Swift.max(16, data.count), count: 1)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    var order = [Int](repeating: 0, count: workLens[0])
    code = withIn(data) { (ptr_data: UnsafePointer<Float>, cnt_data: Int) -> Int32 in
withMut(&order) { (ptr_order: UnsafeMutablePointer<Int>, cnt_order: Int) -> Int32 in
withMut(&out) { (ptr_out: UnsafeMutablePointer<Float>, cnt_out: Int) -> Int32 in
rm_stats_rank_f32(ptr_data, cnt_data, method, ptr_order, cnt_order, cnt_out, ptr_out, &detail)
}
}
}
    } while code != 0 && growWork(code, detail, ["order"], &workLens)
    try check(code, detail)
    return out
}

/// Ratio of two sample means with Fieller limits (variances 0 pooled, 1 Welch); a missing limit is NaN and kind says which.
/// C function: `rm_stats_ratio_of_means`
public func ratioOfMeans(x: [Double], y: [Double], variances: Int32, confidence: Double) throws -> Ratio {
    var out = RmStatsRatio()
    var workLens = [Int](repeating: Swift.max(16, x.count + y.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(x) { (ptr_x: UnsafePointer<Double>, cnt_x: Int) -> Int32 in
withIn(y) { (ptr_y: UnsafePointer<Double>, cnt_y: Int) -> Int32 in
rm_stats_ratio_of_means(ptr_x, cnt_x, ptr_y, cnt_y, variances, confidence, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return Ratio(out)
}

/// Ratio of two sample means with Fieller limits (variances 0 pooled, 1 Welch); a missing limit is NaN and kind says which.
/// C function: `rm_stats_ratio_of_means_f32`
public func ratioOfMeans(x: [Float], y: [Float], variances: Int32, confidence: Float) throws -> RatioF32 {
    var out = RmStatsRatioF32()
    var workLens = [Int](repeating: Swift.max(16, x.count + y.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(x) { (ptr_x: UnsafePointer<Float>, cnt_x: Int) -> Int32 in
withIn(y) { (ptr_y: UnsafePointer<Float>, cnt_y: Int) -> Int32 in
rm_stats_ratio_of_means_f32(ptr_x, cnt_x, ptr_y, cnt_y, variances, confidence, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return RatioF32(out)
}

/// Ratio of two sample means from means, standard deviations and counts; a missing limit is NaN and kind says which.
/// C function: `rm_stats_ratio_of_means_from_summary`
public func ratioOfMeansFromSummary(mean1: Double, sd1: Double, n1: Int, mean2: Double, sd2: Double, n2: Int, variances: Int32, confidence: Double) throws -> Ratio {
    var out = RmStatsRatio()
    var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = rm_stats_ratio_of_means_from_summary(mean1, sd1, n1, mean2, sd2, n2, variances, confidence, &out, &detail)
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return Ratio(out)
}

/// Ratio of two sample means from means, standard deviations and counts; a missing limit is NaN and kind says which.
/// C function: `rm_stats_ratio_of_means_from_summary_f32`
public func ratioOfMeansFromSummary(mean1: Float, sd1: Float, n1: Int, mean2: Float, sd2: Float, n2: Int, variances: Int32, confidence: Float) throws -> RatioF32 {
    var out = RmStatsRatioF32()
    var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = rm_stats_ratio_of_means_from_summary_f32(mean1, sd1, n1, mean2, sd2, n2, variances, confidence, &out, &detail)
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return RatioF32(out)
}

/// Ratio of the means of paired samples with Fieller limits; a missing limit is NaN and kind says which.
/// C function: `rm_stats_ratio_of_means_paired`
public func ratioOfMeansPaired(x: [Double], y: [Double], confidence: Double) throws -> Ratio {
    var out = RmStatsRatio()
    var workLens = [Int](repeating: Swift.max(16, x.count + y.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(x) { (ptr_x: UnsafePointer<Double>, cnt_x: Int) -> Int32 in
withIn(y) { (ptr_y: UnsafePointer<Double>, cnt_y: Int) -> Int32 in
rm_stats_ratio_of_means_paired(ptr_x, cnt_x, ptr_y, cnt_y, confidence, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return Ratio(out)
}

/// Ratio of the means of paired samples with Fieller limits; a missing limit is NaN and kind says which.
/// C function: `rm_stats_ratio_of_means_paired_f32`
public func ratioOfMeansPaired(x: [Float], y: [Float], confidence: Float) throws -> RatioF32 {
    var out = RmStatsRatioF32()
    var workLens = [Int](repeating: Swift.max(16, x.count + y.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(x) { (ptr_x: UnsafePointer<Float>, cnt_x: Int) -> Int32 in
withIn(y) { (ptr_y: UnsafePointer<Float>, cnt_y: Int) -> Int32 in
rm_stats_ratio_of_means_paired_f32(ptr_x, cnt_x, ptr_y, cnt_y, confidence, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return RatioF32(out)
}

/// Rejection flags (0 or 1 bytes) at level alpha; count is the number rejected.
/// C function: `rm_stats_reject`
public func reject(p: [Double], alpha: Double, method: Int32) throws -> (flags: [Bool], count: Int) {
    var flags = [UInt8](repeating: 0, count: Swift.max(p.count, 0))
    var count: Int = 0
    var workLens = [Int](repeating: Swift.max(16, p.count), count: 1)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    var work = [Int](repeating: 0, count: workLens[0])
    code = withIn(p) { (ptr_p: UnsafePointer<Double>, cnt_p: Int) -> Int32 in
withMut(&flags) { (ptr_flags: UnsafeMutablePointer<UInt8>, cnt_flags: Int) -> Int32 in
withMut(&work) { (ptr_work: UnsafeMutablePointer<Int>, cnt_work: Int) -> Int32 in
rm_stats_reject(ptr_p, cnt_p, alpha, method, ptr_flags, cnt_flags, ptr_work, cnt_work, &count, &detail)
}
}
}
    } while code != 0 && growWork(code, detail, ["work"], &workLens)
    try check(code, detail)
    return (flags: flags.map { $0 != 0 }, count: count)
}

/// Rejection flags (0 or 1 bytes) at level alpha; count is the number rejected.
/// C function: `rm_stats_reject_f32`
public func reject(p: [Float], alpha: Float, method: Int32) throws -> (flags: [Bool], count: Int) {
    var flags = [UInt8](repeating: 0, count: Swift.max(p.count, 0))
    var count: Int = 0
    var workLens = [Int](repeating: Swift.max(16, p.count), count: 1)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    var work = [Int](repeating: 0, count: workLens[0])
    code = withIn(p) { (ptr_p: UnsafePointer<Float>, cnt_p: Int) -> Int32 in
withMut(&flags) { (ptr_flags: UnsafeMutablePointer<UInt8>, cnt_flags: Int) -> Int32 in
withMut(&work) { (ptr_work: UnsafeMutablePointer<Int>, cnt_work: Int) -> Int32 in
rm_stats_reject_f32(ptr_p, cnt_p, alpha, method, ptr_flags, cnt_flags, ptr_work, cnt_work, &count, &detail)
}
}
}
    } while code != 0 && growWork(code, detail, ["work"], &workLens)
    try check(code, detail)
    return (flags: flags.map { $0 != 0 }, count: count)
}

/// Skewness, unitless.
/// C function: `rm_stats_skewness`
public func skewness(data: [Double], bias: Bool) throws -> Double {
    var out: Double = 0
    var workLens = [Int](repeating: Swift.max(16, data.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(data) { (ptr_data: UnsafePointer<Double>, cnt_data: Int) -> Int32 in
rm_stats_skewness(ptr_data, cnt_data, (bias ? 1 : 0), &out, &detail)
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Skewness, unitless.
/// C function: `rm_stats_skewness_f32`
public func skewness(data: [Float], bias: Bool) throws -> Float {
    var out: Float = 0
    var workLens = [Int](repeating: Swift.max(16, data.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(data) { (ptr_data: UnsafePointer<Float>, cnt_data: Int) -> Int32 in
rm_stats_skewness_f32(ptr_data, cnt_data, (bias ? 1 : 0), &out, &detail)
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Sn scale, in the unit of the data.
/// C function: `rm_stats_sn`
public func sn(data: [Double]) throws -> Double {
    var out: Double = 0
    var workLens = [Int](repeating: Swift.max(16, data.count), count: 1)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    var scratch = [Double](repeating: 0, count: workLens[0])
    code = withIn(data) { (ptr_data: UnsafePointer<Double>, cnt_data: Int) -> Int32 in
withMut(&scratch) { (ptr_scratch: UnsafeMutablePointer<Double>, cnt_scratch: Int) -> Int32 in
rm_stats_sn(ptr_data, cnt_data, ptr_scratch, cnt_scratch, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, ["scratch"], &workLens)
    try check(code, detail)
    return out
}

/// Sn scale, in the unit of the data.
/// C function: `rm_stats_sn_f32`
public func sn(data: [Float]) throws -> Float {
    var out: Float = 0
    var workLens = [Int](repeating: Swift.max(16, data.count), count: 1)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    var scratch = [Float](repeating: 0, count: workLens[0])
    code = withIn(data) { (ptr_data: UnsafePointer<Float>, cnt_data: Int) -> Int32 in
withMut(&scratch) { (ptr_scratch: UnsafeMutablePointer<Float>, cnt_scratch: Int) -> Int32 in
rm_stats_sn_f32(ptr_data, cnt_data, ptr_scratch, cnt_scratch, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, ["scratch"], &workLens)
    try check(code, detail)
    return out
}

/// Sort the values in place, ascending.
/// C function: `rm_stats_sort_values`
public func sortValues(data: [Double]) throws -> [Double] {
    var data = data
    var workLens = [Int](repeating: Swift.max(16, data.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withMut(&data) { (ptr_data: UnsafeMutablePointer<Double>, cnt_data: Int) -> Int32 in
rm_stats_sort_values(ptr_data, cnt_data, &detail)
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return data
}

/// Sort the values in place, ascending.
/// C function: `rm_stats_sort_values_f32`
public func sortValues(data: [Float]) throws -> [Float] {
    var data = data
    var workLens = [Int](repeating: Swift.max(16, data.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withMut(&data) { (ptr_data: UnsafeMutablePointer<Float>, cnt_data: Int) -> Int32 in
rm_stats_sort_values_f32(ptr_data, cnt_data, &detail)
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return data
}

/// Spearman rank correlation, unitless.
/// C function: `rm_stats_spearman`
public func spearman(x: [Double], y: [Double]) throws -> Double {
    var out: Double = 0
    var workLens = [Int](repeating: Swift.max(16, x.count + y.count), count: 1)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    var scratch = [Double](repeating: 0, count: workLens[0])
    code = withIn(x) { (ptr_x: UnsafePointer<Double>, cnt_x: Int) -> Int32 in
withIn(y) { (ptr_y: UnsafePointer<Double>, cnt_y: Int) -> Int32 in
withMut(&scratch) { (ptr_scratch: UnsafeMutablePointer<Double>, cnt_scratch: Int) -> Int32 in
rm_stats_spearman(ptr_x, cnt_x, ptr_y, cnt_y, ptr_scratch, cnt_scratch, &out, &detail)
}
}
}
    } while code != 0 && growWork(code, detail, ["scratch"], &workLens)
    try check(code, detail)
    return out
}

/// Spearman rank correlation, unitless.
/// C function: `rm_stats_spearman_f32`
public func spearman(x: [Float], y: [Float]) throws -> Float {
    var out: Float = 0
    var workLens = [Int](repeating: Swift.max(16, x.count + y.count), count: 1)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    var scratch = [Float](repeating: 0, count: workLens[0])
    code = withIn(x) { (ptr_x: UnsafePointer<Float>, cnt_x: Int) -> Int32 in
withIn(y) { (ptr_y: UnsafePointer<Float>, cnt_y: Int) -> Int32 in
withMut(&scratch) { (ptr_scratch: UnsafeMutablePointer<Float>, cnt_scratch: Int) -> Int32 in
rm_stats_spearman_f32(ptr_x, cnt_x, ptr_y, cnt_y, ptr_scratch, cnt_scratch, &out, &detail)
}
}
}
    } while code != 0 && growWork(code, detail, ["scratch"], &workLens)
    try check(code, detail)
    return out
}

/// Spearman correlation and p-value, both unitless.
/// C function: `rm_stats_spearman_test`
public func spearmanTest(x: [Double], y: [Double], alternative: Int32) throws -> TestResult {
    var out = RmStatsTestResult()
    var workLens = [Int](repeating: Swift.max(16, x.count + y.count), count: 1)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    var scratch = [Double](repeating: 0, count: workLens[0])
    code = withIn(x) { (ptr_x: UnsafePointer<Double>, cnt_x: Int) -> Int32 in
withIn(y) { (ptr_y: UnsafePointer<Double>, cnt_y: Int) -> Int32 in
withMut(&scratch) { (ptr_scratch: UnsafeMutablePointer<Double>, cnt_scratch: Int) -> Int32 in
rm_stats_spearman_test(ptr_x, cnt_x, ptr_y, cnt_y, alternative, ptr_scratch, cnt_scratch, &out, &detail)
}
}
}
    } while code != 0 && growWork(code, detail, ["scratch"], &workLens)
    try check(code, detail)
    return TestResult(out)
}

/// Spearman correlation and p-value, both unitless.
/// C function: `rm_stats_spearman_test_f32`
public func spearmanTest(x: [Float], y: [Float], alternative: Int32) throws -> TestResultF32 {
    var out = RmStatsTestResultF32()
    var workLens = [Int](repeating: Swift.max(16, x.count + y.count), count: 1)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    var scratch = [Float](repeating: 0, count: workLens[0])
    code = withIn(x) { (ptr_x: UnsafePointer<Float>, cnt_x: Int) -> Int32 in
withIn(y) { (ptr_y: UnsafePointer<Float>, cnt_y: Int) -> Int32 in
withMut(&scratch) { (ptr_scratch: UnsafeMutablePointer<Float>, cnt_scratch: Int) -> Int32 in
rm_stats_spearman_test_f32(ptr_x, cnt_x, ptr_y, cnt_y, alternative, ptr_scratch, cnt_scratch, &out, &detail)
}
}
}
    } while code != 0 && growWork(code, detail, ["scratch"], &workLens)
    try check(code, detail)
    return TestResultF32(out)
}

/// One-sample t test of a mean against mu0; confidence is a fraction.
/// C function: `rm_stats_t_test_one_sample`
public func tTestOneSample(x: [Double], mu0: Double, confidence: Double) throws -> TTestResult {
    var out = RmStatsTTestResult()
    var workLens = [Int](repeating: Swift.max(16, x.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(x) { (ptr_x: UnsafePointer<Double>, cnt_x: Int) -> Int32 in
rm_stats_t_test_one_sample(ptr_x, cnt_x, mu0, confidence, &out, &detail)
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return TTestResult(out)
}

/// One-sample t test of a mean against mu0; confidence is a fraction.
/// C function: `rm_stats_t_test_one_sample_f32`
public func tTestOneSample(x: [Float], mu0: Float, confidence: Float) throws -> TTestResultF32 {
    var out = RmStatsTTestResultF32()
    var workLens = [Int](repeating: Swift.max(16, x.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(x) { (ptr_x: UnsafePointer<Float>, cnt_x: Int) -> Int32 in
rm_stats_t_test_one_sample_f32(ptr_x, cnt_x, mu0, confidence, &out, &detail)
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return TTestResultF32(out)
}

/// One-sample t test from the mean, standard deviation and count.
/// C function: `rm_stats_t_test_one_sample_from_summary`
public func tTestOneSampleFromSummary(mean: Double, sd: Double, n: Int, mu0: Double, confidence: Double) throws -> TTestResult {
    var out = RmStatsTTestResult()
    var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = rm_stats_t_test_one_sample_from_summary(mean, sd, n, mu0, confidence, &out, &detail)
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return TTestResult(out)
}

/// One-sample t test from the mean, standard deviation and count.
/// C function: `rm_stats_t_test_one_sample_from_summary_f32`
public func tTestOneSampleFromSummary(mean: Float, sd: Float, n: Int, mu0: Float, confidence: Float) throws -> TTestResultF32 {
    var out = RmStatsTTestResultF32()
    var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = rm_stats_t_test_one_sample_from_summary_f32(mean, sd, n, mu0, confidence, &out, &detail)
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return TTestResultF32(out)
}

/// Paired t test of x minus y; confidence is a fraction.
/// C function: `rm_stats_t_test_paired`
public func tTestPaired(x: [Double], y: [Double], confidence: Double) throws -> TTestResult {
    var out = RmStatsTTestResult()
    var workLens = [Int](repeating: Swift.max(16, x.count + y.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(x) { (ptr_x: UnsafePointer<Double>, cnt_x: Int) -> Int32 in
withIn(y) { (ptr_y: UnsafePointer<Double>, cnt_y: Int) -> Int32 in
rm_stats_t_test_paired(ptr_x, cnt_x, ptr_y, cnt_y, confidence, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return TTestResult(out)
}

/// Paired t test of x minus y; confidence is a fraction.
/// C function: `rm_stats_t_test_paired_f32`
public func tTestPaired(x: [Float], y: [Float], confidence: Float) throws -> TTestResultF32 {
    var out = RmStatsTTestResultF32()
    var workLens = [Int](repeating: Swift.max(16, x.count + y.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(x) { (ptr_x: UnsafePointer<Float>, cnt_x: Int) -> Int32 in
withIn(y) { (ptr_y: UnsafePointer<Float>, cnt_y: Int) -> Int32 in
rm_stats_t_test_paired_f32(ptr_x, cnt_x, ptr_y, cnt_y, confidence, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return TTestResultF32(out)
}

/// Two-sample t test; variances 0 pooled, 1 Welch; confidence is a fraction.
/// C function: `rm_stats_t_test_two_sample`
public func tTestTwoSample(x: [Double], y: [Double], variances: Int32, confidence: Double) throws -> TTestResult {
    var out = RmStatsTTestResult()
    var workLens = [Int](repeating: Swift.max(16, x.count + y.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(x) { (ptr_x: UnsafePointer<Double>, cnt_x: Int) -> Int32 in
withIn(y) { (ptr_y: UnsafePointer<Double>, cnt_y: Int) -> Int32 in
rm_stats_t_test_two_sample(ptr_x, cnt_x, ptr_y, cnt_y, variances, confidence, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return TTestResult(out)
}

/// Two-sample t test; variances 0 pooled, 1 Welch; confidence is a fraction.
/// C function: `rm_stats_t_test_two_sample_f32`
public func tTestTwoSample(x: [Float], y: [Float], variances: Int32, confidence: Float) throws -> TTestResultF32 {
    var out = RmStatsTTestResultF32()
    var workLens = [Int](repeating: Swift.max(16, x.count + y.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(x) { (ptr_x: UnsafePointer<Float>, cnt_x: Int) -> Int32 in
withIn(y) { (ptr_y: UnsafePointer<Float>, cnt_y: Int) -> Int32 in
rm_stats_t_test_two_sample_f32(ptr_x, cnt_x, ptr_y, cnt_y, variances, confidence, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return TTestResultF32(out)
}

/// Two-sample t test from the means, standard deviations and counts.
/// C function: `rm_stats_t_test_two_sample_from_summary`
public func tTestTwoSampleFromSummary(mean1: Double, sd1: Double, n1: Int, mean2: Double, sd2: Double, n2: Int, variances: Int32, confidence: Double) throws -> TTestResult {
    var out = RmStatsTTestResult()
    var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = rm_stats_t_test_two_sample_from_summary(mean1, sd1, n1, mean2, sd2, n2, variances, confidence, &out, &detail)
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return TTestResult(out)
}

/// Two-sample t test from the means, standard deviations and counts.
/// C function: `rm_stats_t_test_two_sample_from_summary_f32`
public func tTestTwoSampleFromSummary(mean1: Float, sd1: Float, n1: Int, mean2: Float, sd2: Float, n2: Int, variances: Int32, confidence: Float) throws -> TTestResultF32 {
    var out = RmStatsTTestResultF32()
    var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = rm_stats_t_test_two_sample_from_summary_f32(mean1, sd1, n1, mean2, sd2, n2, variances, confidence, &out, &detail)
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return TTestResultF32(out)
}

/// Theil-Sen line with a slope range at a confidence level; the work buffer is overwritten.
/// C function: `rm_stats_theil_sen`
public func theilSen(x: [Double], y: [Double], level: Double) throws -> TheilSen {
    var out = RmStatsTheilSen()
    var workLens = [Int](repeating: Swift.max(16, x.count + y.count), count: 1)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    var work = [Double](repeating: 0, count: workLens[0])
    code = withIn(x) { (ptr_x: UnsafePointer<Double>, cnt_x: Int) -> Int32 in
withIn(y) { (ptr_y: UnsafePointer<Double>, cnt_y: Int) -> Int32 in
withMut(&work) { (ptr_work: UnsafeMutablePointer<Double>, cnt_work: Int) -> Int32 in
rm_stats_theil_sen(ptr_x, cnt_x, ptr_y, cnt_y, level, ptr_work, cnt_work, &out, &detail)
}
}
}
    } while code != 0 && growWork(code, detail, ["work"], &workLens)
    try check(code, detail)
    return TheilSen(out)
}

/// Theil-Sen line with a slope range at a confidence level; the work buffer is overwritten.
/// C function: `rm_stats_theil_sen_f32`
public func theilSen(x: [Float], y: [Float], level: Float) throws -> TheilSenF32 {
    var out = RmStatsTheilSenF32()
    var workLens = [Int](repeating: Swift.max(16, x.count + y.count), count: 1)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    var work = [Float](repeating: 0, count: workLens[0])
    code = withIn(x) { (ptr_x: UnsafePointer<Float>, cnt_x: Int) -> Int32 in
withIn(y) { (ptr_y: UnsafePointer<Float>, cnt_y: Int) -> Int32 in
withMut(&work) { (ptr_work: UnsafeMutablePointer<Float>, cnt_work: Int) -> Int32 in
rm_stats_theil_sen_f32(ptr_x, cnt_x, ptr_y, cnt_y, level, ptr_work, cnt_work, &out, &detail)
}
}
}
    } while code != 0 && growWork(code, detail, ["work"], &workLens)
    try check(code, detail)
    return TheilSenF32(out)
}

/// Trimmed mean, in the unit of the data; sorts the data in place.
/// C function: `rm_stats_trimmed_mean`
public func trimmedMean(data: [Double], proportion: Double) throws -> Double {
    var data = data
    var out: Double = 0
    var workLens = [Int](repeating: Swift.max(16, data.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withMut(&data) { (ptr_data: UnsafeMutablePointer<Double>, cnt_data: Int) -> Int32 in
rm_stats_trimmed_mean(ptr_data, cnt_data, proportion, &out, &detail)
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Trimmed mean, in the unit of the data; sorts the data in place.
/// C function: `rm_stats_trimmed_mean_f32`
public func trimmedMean(data: [Float], proportion: Float) throws -> Float {
    var data = data
    var out: Float = 0
    var workLens = [Int](repeating: Swift.max(16, data.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withMut(&data) { (ptr_data: UnsafeMutablePointer<Float>, cnt_data: Int) -> Int32 in
rm_stats_trimmed_mean_f32(ptr_data, cnt_data, proportion, &out, &detail)
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Variance, in the squared unit of the data.
/// C function: `rm_stats_variance`
public func variance(data: [Double], bias: Bool) throws -> Double {
    var out: Double = 0
    var workLens = [Int](repeating: Swift.max(16, data.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(data) { (ptr_data: UnsafePointer<Double>, cnt_data: Int) -> Int32 in
rm_stats_variance(ptr_data, cnt_data, (bias ? 1 : 0), &out, &detail)
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Variance, in the squared unit of the data.
/// C function: `rm_stats_variance_f32`
public func variance(data: [Float], bias: Bool) throws -> Float {
    var out: Float = 0
    var workLens = [Int](repeating: Swift.max(16, data.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(data) { (ptr_data: UnsafePointer<Float>, cnt_data: Int) -> Int32 in
rm_stats_variance_f32(ptr_data, cnt_data, (bias ? 1 : 0), &out, &detail)
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Weighted mean, in the unit of the data.
/// C function: `rm_stats_weighted_mean`
public func weightedMean(data: [Double], weights: [Double]) throws -> Double {
    var out: Double = 0
    var workLens = [Int](repeating: Swift.max(16, data.count + weights.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(data) { (ptr_data: UnsafePointer<Double>, cnt_data: Int) -> Int32 in
withIn(weights) { (ptr_weights: UnsafePointer<Double>, cnt_weights: Int) -> Int32 in
rm_stats_weighted_mean(ptr_data, cnt_data, ptr_weights, cnt_weights, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Weighted mean, in the unit of the data.
/// C function: `rm_stats_weighted_mean_f32`
public func weightedMean(data: [Float], weights: [Float]) throws -> Float {
    var out: Float = 0
    var workLens = [Int](repeating: Swift.max(16, data.count + weights.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(data) { (ptr_data: UnsafePointer<Float>, cnt_data: Int) -> Int32 in
withIn(weights) { (ptr_weights: UnsafePointer<Float>, cnt_weights: Int) -> Int32 in
rm_stats_weighted_mean_f32(ptr_data, cnt_data, ptr_weights, cnt_weights, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Weighted median, in the unit of the data; reorders both inputs.
/// C function: `rm_stats_weighted_median`
public func weightedMedian(data: [Double], weights: [Double]) throws -> Double {
    var data = data
    var weights = weights
    var out: Double = 0
    var workLens = [Int](repeating: Swift.max(16, data.count + weights.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withMut(&data) { (ptr_data: UnsafeMutablePointer<Double>, cnt_data: Int) -> Int32 in
withMut(&weights) { (ptr_weights: UnsafeMutablePointer<Double>, cnt_weights: Int) -> Int32 in
rm_stats_weighted_median(ptr_data, cnt_data, ptr_weights, cnt_weights, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Weighted median, in the unit of the data; reorders both inputs.
/// C function: `rm_stats_weighted_median_f32`
public func weightedMedian(data: [Float], weights: [Float]) throws -> Float {
    var data = data
    var weights = weights
    var out: Float = 0
    var workLens = [Int](repeating: Swift.max(16, data.count + weights.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withMut(&data) { (ptr_data: UnsafeMutablePointer<Float>, cnt_data: Int) -> Int32 in
withMut(&weights) { (ptr_weights: UnsafeMutablePointer<Float>, cnt_weights: Int) -> Int32 in
rm_stats_weighted_median_f32(ptr_data, cnt_data, ptr_weights, cnt_weights, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Weighted quantile, in the unit of the data; reorders both inputs.
/// C function: `rm_stats_weighted_quantile`
public func weightedQuantile(data: [Double], weights: [Double], p: Double) throws -> Double {
    var data = data
    var weights = weights
    var out: Double = 0
    var workLens = [Int](repeating: Swift.max(16, data.count + weights.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withMut(&data) { (ptr_data: UnsafeMutablePointer<Double>, cnt_data: Int) -> Int32 in
withMut(&weights) { (ptr_weights: UnsafeMutablePointer<Double>, cnt_weights: Int) -> Int32 in
rm_stats_weighted_quantile(ptr_data, cnt_data, ptr_weights, cnt_weights, p, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Weighted quantile, in the unit of the data; reorders both inputs.
/// C function: `rm_stats_weighted_quantile_f32`
public func weightedQuantile(data: [Float], weights: [Float], p: Float) throws -> Float {
    var data = data
    var weights = weights
    var out: Float = 0
    var workLens = [Int](repeating: Swift.max(16, data.count + weights.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withMut(&data) { (ptr_data: UnsafeMutablePointer<Float>, cnt_data: Int) -> Int32 in
withMut(&weights) { (ptr_weights: UnsafeMutablePointer<Float>, cnt_weights: Int) -> Int32 in
rm_stats_weighted_quantile_f32(ptr_data, cnt_data, ptr_weights, cnt_weights, p, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Weighted quantile of sorted data, in the unit of the data.
/// C function: `rm_stats_weighted_quantile_sorted`
public func weightedQuantileSorted(sorted: [Double], weights: [Double], p: Double) throws -> Double {
    var out: Double = 0
    var workLens = [Int](repeating: Swift.max(16, sorted.count + weights.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(sorted) { (ptr_sorted: UnsafePointer<Double>, cnt_sorted: Int) -> Int32 in
withIn(weights) { (ptr_weights: UnsafePointer<Double>, cnt_weights: Int) -> Int32 in
rm_stats_weighted_quantile_sorted(ptr_sorted, cnt_sorted, ptr_weights, cnt_weights, p, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Weighted quantile of sorted data, in the unit of the data.
/// C function: `rm_stats_weighted_quantile_sorted_f32`
public func weightedQuantileSorted(sorted: [Float], weights: [Float], p: Float) throws -> Float {
    var out: Float = 0
    var workLens = [Int](repeating: Swift.max(16, sorted.count + weights.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(sorted) { (ptr_sorted: UnsafePointer<Float>, cnt_sorted: Int) -> Int32 in
withIn(weights) { (ptr_weights: UnsafePointer<Float>, cnt_weights: Int) -> Int32 in
rm_stats_weighted_quantile_sorted_f32(ptr_sorted, cnt_sorted, ptr_weights, cnt_weights, p, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Weighted variance, in the squared unit of the data.
/// C function: `rm_stats_weighted_variance`
public func weightedVariance(data: [Double], weights: [Double]) throws -> Double {
    var out: Double = 0
    var workLens = [Int](repeating: Swift.max(16, data.count + weights.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(data) { (ptr_data: UnsafePointer<Double>, cnt_data: Int) -> Int32 in
withIn(weights) { (ptr_weights: UnsafePointer<Double>, cnt_weights: Int) -> Int32 in
rm_stats_weighted_variance(ptr_data, cnt_data, ptr_weights, cnt_weights, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Weighted variance, in the squared unit of the data.
/// C function: `rm_stats_weighted_variance_f32`
public func weightedVariance(data: [Float], weights: [Float]) throws -> Float {
    var out: Float = 0
    var workLens = [Int](repeating: Swift.max(16, data.count + weights.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(data) { (ptr_data: UnsafePointer<Float>, cnt_data: Int) -> Int32 in
withIn(weights) { (ptr_weights: UnsafePointer<Float>, cnt_weights: Int) -> Int32 in
rm_stats_weighted_variance_f32(ptr_data, cnt_data, ptr_weights, cnt_weights, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Frequency-weighted variance, in the squared unit of the data.
/// C function: `rm_stats_weighted_variance_frequency`
public func weightedVarianceFrequency(data: [Double], weights: [Double]) throws -> Double {
    var out: Double = 0
    var workLens = [Int](repeating: Swift.max(16, data.count + weights.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(data) { (ptr_data: UnsafePointer<Double>, cnt_data: Int) -> Int32 in
withIn(weights) { (ptr_weights: UnsafePointer<Double>, cnt_weights: Int) -> Int32 in
rm_stats_weighted_variance_frequency(ptr_data, cnt_data, ptr_weights, cnt_weights, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Frequency-weighted variance, in the squared unit of the data.
/// C function: `rm_stats_weighted_variance_frequency_f32`
public func weightedVarianceFrequency(data: [Float], weights: [Float]) throws -> Float {
    var out: Float = 0
    var workLens = [Int](repeating: Swift.max(16, data.count + weights.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(data) { (ptr_data: UnsafePointer<Float>, cnt_data: Int) -> Int32 in
withIn(weights) { (ptr_weights: UnsafePointer<Float>, cnt_weights: Int) -> Int32 in
rm_stats_weighted_variance_frequency_f32(ptr_data, cnt_data, ptr_weights, cnt_weights, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Reliability-weighted variance, in the squared unit of the data.
/// C function: `rm_stats_weighted_variance_reliability`
public func weightedVarianceReliability(data: [Double], weights: [Double]) throws -> Double {
    var out: Double = 0
    var workLens = [Int](repeating: Swift.max(16, data.count + weights.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(data) { (ptr_data: UnsafePointer<Double>, cnt_data: Int) -> Int32 in
withIn(weights) { (ptr_weights: UnsafePointer<Double>, cnt_weights: Int) -> Int32 in
rm_stats_weighted_variance_reliability(ptr_data, cnt_data, ptr_weights, cnt_weights, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Reliability-weighted variance, in the squared unit of the data.
/// C function: `rm_stats_weighted_variance_reliability_f32`
public func weightedVarianceReliability(data: [Float], weights: [Float]) throws -> Float {
    var out: Float = 0
    var workLens = [Int](repeating: Swift.max(16, data.count + weights.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withIn(data) { (ptr_data: UnsafePointer<Float>, cnt_data: Int) -> Int32 in
withIn(weights) { (ptr_weights: UnsafePointer<Float>, cnt_weights: Int) -> Int32 in
rm_stats_weighted_variance_reliability_f32(ptr_data, cnt_data, ptr_weights, cnt_weights, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Wilcoxon signed-rank statistic and p-value.
/// C function: `rm_stats_wilcoxon`
public func wilcoxon(data: [Double], zero: Int32, alternative: Int32, method: Int32, continuity: Bool) throws -> TestResult {
    var out = RmStatsTestResult()
    var workLens = [Int](repeating: Swift.max(16, data.count), count: 1)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    var scratch = [Double](repeating: 0, count: workLens[0])
    code = withIn(data) { (ptr_data: UnsafePointer<Double>, cnt_data: Int) -> Int32 in
withMut(&scratch) { (ptr_scratch: UnsafeMutablePointer<Double>, cnt_scratch: Int) -> Int32 in
rm_stats_wilcoxon(ptr_data, cnt_data, zero, alternative, method, (continuity ? 1 : 0), ptr_scratch, cnt_scratch, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, ["scratch"], &workLens)
    try check(code, detail)
    return TestResult(out)
}

/// Wilcoxon signed-rank statistic and p-value.
/// C function: `rm_stats_wilcoxon_f32`
public func wilcoxon(data: [Float], zero: Int32, alternative: Int32, method: Int32, continuity: Bool) throws -> TestResultF32 {
    var out = RmStatsTestResultF32()
    var workLens = [Int](repeating: Swift.max(16, data.count), count: 1)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    var scratch = [Float](repeating: 0, count: workLens[0])
    code = withIn(data) { (ptr_data: UnsafePointer<Float>, cnt_data: Int) -> Int32 in
withMut(&scratch) { (ptr_scratch: UnsafeMutablePointer<Float>, cnt_scratch: Int) -> Int32 in
rm_stats_wilcoxon_f32(ptr_data, cnt_data, zero, alternative, method, (continuity ? 1 : 0), ptr_scratch, cnt_scratch, &out, &detail)
}
}
    } while code != 0 && growWork(code, detail, ["scratch"], &workLens)
    try check(code, detail)
    return TestResultF32(out)
}

/// Winsorized mean, in the unit of the data; sorts the data in place.
/// C function: `rm_stats_winsorized_mean`
public func winsorizedMean(data: [Double], proportion: Double) throws -> Double {
    var data = data
    var out: Double = 0
    var workLens = [Int](repeating: Swift.max(16, data.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withMut(&data) { (ptr_data: UnsafeMutablePointer<Double>, cnt_data: Int) -> Int32 in
rm_stats_winsorized_mean(ptr_data, cnt_data, proportion, &out, &detail)
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}

/// Winsorized mean, in the unit of the data; sorts the data in place.
/// C function: `rm_stats_winsorized_mean_f32`
public func winsorizedMean(data: [Float], proportion: Float) throws -> Float {
    var data = data
    var out: Float = 0
    var workLens = [Int](repeating: Swift.max(16, data.count), count: 0)
    var detail = RmStatsErrorDetail()
    var code: Int32 = 0
    repeat {
    detail = RmStatsErrorDetail()
    code = withMut(&data) { (ptr_data: UnsafeMutablePointer<Float>, cnt_data: Int) -> Int32 in
rm_stats_winsorized_mean_f32(ptr_data, cnt_data, proportion, &out, &detail)
}
    } while code != 0 && growWork(code, detail, [], &workLens)
    try check(code, detail)
    return out
}
