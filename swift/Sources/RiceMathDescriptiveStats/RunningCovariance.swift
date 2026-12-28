// DO NOT EDIT: written by tools/gen_swift.py from the C header.

import CRiceMathDescriptiveStats

/// A running calculation. Use one value in one thread at a time.
public final class RunningCovariance {
    var state = RmStatsCovariance()

    /// Start a running covariance and correlation of pairs. Call it before the first push.
    /// C function: `rm_stats_running_covariance_init`
    public init() throws {
        var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = rm_stats_running_covariance_init(&self.state, &detail)
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
    }

    /// Add one pair of finite values.
    /// C function: `rm_stats_running_covariance_push`
    public func push(x: Double, y: Double) throws {
        var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = rm_stats_running_covariance_push(&state, x, y, &detail)
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
    }

}
    /// Add `x_len` pairs; the two lengths must be equal.
    /// C function: `rm_stats_running_covariance_push_array`
    public func pushArray(x: [Double], y: [Double]) throws {
        var workLens = [Int](repeating: Swift.max(16, x.count + y.count), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = withIn(x) { (ptr_x: UnsafePointer<Double>, cnt_x: Int) -> Int32 in
withIn(y) { (ptr_y: UnsafePointer<Double>, cnt_y: Int) -> Int32 in
rm_stats_running_covariance_push_array(&state, ptr_x, cnt_x, ptr_y, cnt_y, &detail)
}
}
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
    }

}
    /// Merge the state `other` into `state`.
    /// C function: `rm_stats_running_covariance_merge`
    public func merge(other: RunningCovariance) throws {
        var otherState = other.state
        var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = rm_stats_running_covariance_merge(&state, &otherState, &detail)
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
    }

}
    /// Number of pairs pushed.
    /// C function: `rm_stats_running_covariance_count`
    public func count() throws -> UInt64 {
        var out: UInt64 = 0
        var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = rm_stats_running_covariance_count(&state, &out, &detail)
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
        return out
    }

}
    /// Sample covariance, in the product of the units of x and y.
    /// C function: `rm_stats_running_covariance_covariance`
    public func covariance() throws -> Double {
        var out: Double = 0
        var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = rm_stats_running_covariance_covariance(&state, &out, &detail)
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
        return out
    }

}
    /// Pearson correlation of the pairs, unitless.
    /// C function: `rm_stats_running_covariance_correlation`
    public func correlation() throws -> Double {
        var out: Double = 0
        var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = rm_stats_running_covariance_correlation(&state, &out, &detail)
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
        return out
    }

}
    /// Least squares slope of y on x, in the unit of y per unit of x.
    /// C function: `rm_stats_running_covariance_slope`
    public func slope() throws -> Double {
        var out: Double = 0
        var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = rm_stats_running_covariance_slope(&state, &out, &detail)
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
        return out
    }

}
    /// Least squares intercept of y on x, in the unit of y.
    /// C function: `rm_stats_running_covariance_intercept`
    public func intercept() throws -> Double {
        var out: Double = 0
        var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = rm_stats_running_covariance_intercept(&state, &out, &detail)
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
        return out
    }

}
