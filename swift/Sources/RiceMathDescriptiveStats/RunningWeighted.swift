// DO NOT EDIT: written by tools/gen_swift.py from the C header.

import CRiceMathDescriptiveStats

/// A running calculation. Use one value in one thread at a time.
public final class RunningWeighted {
    var state = RmStatsWeighted()

    /// Start a running weighted mean and variance. Call it before the first push.
    /// C function: `rm_stats_running_weighted_init`
    public init() throws {
        var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = rm_stats_running_weighted_init(&self.state, &detail)
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
    }

    /// Add one finite value with a finite weight above or equal to zero.
    /// C function: `rm_stats_running_weighted_push`
    public func push(x: Double, w: Double) throws {
        var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = rm_stats_running_weighted_push(&state, x, w, &detail)
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
    }

}
    /// Add `x_len` values with their weights; the two lengths must be equal.
    /// C function: `rm_stats_running_weighted_push_array`
    public func pushArray(x: [Double], w: [Double]) throws {
        var workLens = [Int](repeating: Swift.max(16, x.count + w.count), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = withIn(x) { (ptr_x: UnsafePointer<Double>, cnt_x: Int) -> Int32 in
withIn(w) { (ptr_w: UnsafePointer<Double>, cnt_w: Int) -> Int32 in
rm_stats_running_weighted_push_array(&state, ptr_x, cnt_x, ptr_w, cnt_w, &detail)
}
}
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
    }

}
    /// Merge the state `other` into `state`.
    /// C function: `rm_stats_running_weighted_merge`
    public func merge(other: RunningWeighted) throws {
        var otherState = other.state
        var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = rm_stats_running_weighted_merge(&state, &otherState, &detail)
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
    }

}
    /// Number of values pushed.
    /// C function: `rm_stats_running_weighted_count`
    public func count() throws -> UInt64 {
        var out: UInt64 = 0
        var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = rm_stats_running_weighted_count(&state, &out, &detail)
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
        return out
    }

}
    /// Sum of the weights.
    /// C function: `rm_stats_running_weighted_sum_of_weights`
    public func sumOfWeights() throws -> Double {
        var out: Double = 0
        var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = rm_stats_running_weighted_sum_of_weights(&state, &out, &detail)
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
        return out
    }

}
    /// Weighted mean, in the unit of the data.
    /// C function: `rm_stats_running_weighted_mean`
    public func mean() throws -> Double {
        var out: Double = 0
        var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = rm_stats_running_weighted_mean(&state, &out, &detail)
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
        return out
    }

}
    /// Weighted variance (weighted sum divided by the sum of weights), in the squared unit.
    /// C function: `rm_stats_running_weighted_variance`
    public func variance() throws -> Double {
        var out: Double = 0
        var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = rm_stats_running_weighted_variance(&state, &out, &detail)
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
        return out
    }

}
