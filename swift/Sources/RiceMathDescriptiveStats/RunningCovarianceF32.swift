// DO NOT EDIT: written by tools/gen_swift.py from the C header.

import CRiceMathDescriptiveStats

/// A running calculation. Use one value in one thread at a time.
public final class RunningCovarianceF32 {
    var state = RmStatsCovarianceF32()

    /// Start a running covariance and correlation of pairs. Call it before the first push.
    /// C function: `rm_stats_running_covariance_init_f32`
    public init() throws {
        var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = rm_stats_running_covariance_init_f32(&self.state, &detail)
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
    }

    /// Add one pair of finite values.
    /// C function: `rm_stats_running_covariance_push_f32`
    public func push(x: Float, y: Float) throws {
        var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = rm_stats_running_covariance_push_f32(&state, x, y, &detail)
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
    }

}
    /// Add `x_len` pairs; the two lengths must be equal.
    /// C function: `rm_stats_running_covariance_push_array_f32`
    public func pushArray(x: [Float], y: [Float]) throws {
        var workLens = [Int](repeating: Swift.max(16, x.count + y.count), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = withIn(x) { (ptr_x: UnsafePointer<Float>, cnt_x: Int) -> Int32 in
withIn(y) { (ptr_y: UnsafePointer<Float>, cnt_y: Int) -> Int32 in
rm_stats_running_covariance_push_array_f32(&state, ptr_x, cnt_x, ptr_y, cnt_y, &detail)
}
}
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
    }

}
    /// Merge the state `other` into `state`.
    /// C function: `rm_stats_running_covariance_merge_f32`
    public func merge(other: RunningCovarianceF32) throws {
        var otherState = other.state
        var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = rm_stats_running_covariance_merge_f32(&state, &otherState, &detail)
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
    }

}
    /// Number of pairs pushed.
    /// C function: `rm_stats_running_covariance_count_f32`
    public func count() throws -> UInt64 {
        var out: UInt64 = 0
        var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = rm_stats_running_covariance_count_f32(&state, &out, &detail)
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
        return out
    }

}
    /// Sample covariance, in the product of the units of x and y.
    /// C function: `rm_stats_running_covariance_covariance_f32`
    public func covariance() throws -> Float {
        var out: Float = 0
        var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = rm_stats_running_covariance_covariance_f32(&state, &out, &detail)
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
        return out
    }

}
    /// Pearson correlation of the pairs, unitless.
    /// C function: `rm_stats_running_covariance_correlation_f32`
    public func correlation() throws -> Float {
        var out: Float = 0
        var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = rm_stats_running_covariance_correlation_f32(&state, &out, &detail)
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
        return out
    }

}
    /// Least squares slope of y on x, in the unit of y per unit of x.
    /// C function: `rm_stats_running_covariance_slope_f32`
    public func slope() throws -> Float {
        var out: Float = 0
        var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = rm_stats_running_covariance_slope_f32(&state, &out, &detail)
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
        return out
    }

}
    /// Least squares intercept of y on x, in the unit of y.
    /// C function: `rm_stats_running_covariance_intercept_f32`
    public func intercept() throws -> Float {
        var out: Float = 0
        var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = rm_stats_running_covariance_intercept_f32(&state, &out, &detail)
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
        return out
    }

}
