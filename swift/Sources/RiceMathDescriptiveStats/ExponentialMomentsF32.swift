// DO NOT EDIT: written by tools/gen_swift.py from the C header.

import CRiceMathDescriptiveStats

/// A running calculation. Use one value in one thread at a time.
public final class ExponentialMomentsF32 {
    var state = RmStatsExponentialF32()

    /// Start an exponentially weighted mean and variance with the smoothing factor `alpha`, above 0 and at most 1.
    /// C function: `rm_stats_exponential_moments_init_f32`
    public init(alpha: Float) throws {
        var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = rm_stats_exponential_moments_init_f32(&self.state, alpha, &detail)
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
    }

    /// Add one finite value.
    /// C function: `rm_stats_exponential_moments_push_f32`
    public func push(x: Float) throws {
        var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = rm_stats_exponential_moments_push_f32(&state, x, &detail)
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
    }

}
    /// Add `data_len` finite values in order.
    /// C function: `rm_stats_exponential_moments_push_array_f32`
    public func pushArray(data: [Float]) throws {
        var workLens = [Int](repeating: Swift.max(16, data.count), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = withIn(data) { (ptr_data: UnsafePointer<Float>, cnt_data: Int) -> Int32 in
rm_stats_exponential_moments_push_array_f32(&state, ptr_data, cnt_data, &detail)
}
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
    }

}
    /// Number of values pushed.
    /// C function: `rm_stats_exponential_moments_count_f32`
    public func count() throws -> UInt64 {
        var out: UInt64 = 0
        var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = rm_stats_exponential_moments_count_f32(&state, &out, &detail)
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
        return out
    }

}
    /// Exponentially weighted mean, in the unit of the data.
    /// C function: `rm_stats_exponential_moments_mean_f32`
    public func mean() throws -> Float {
        var out: Float = 0
        var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = rm_stats_exponential_moments_mean_f32(&state, &out, &detail)
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
        return out
    }

}
    /// Exponentially weighted variance, in the squared unit.
    /// C function: `rm_stats_exponential_moments_variance_f32`
    public func variance() throws -> Float {
        var out: Float = 0
        var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = rm_stats_exponential_moments_variance_f32(&state, &out, &detail)
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
        return out
    }

}
    /// Exponentially weighted standard deviation, in the unit of the data.
    /// C function: `rm_stats_exponential_moments_standard_deviation_f32`
    public func standardDeviation() throws -> Float {
        var out: Float = 0
        var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = rm_stats_exponential_moments_standard_deviation_f32(&state, &out, &detail)
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
        return out
    }

}
