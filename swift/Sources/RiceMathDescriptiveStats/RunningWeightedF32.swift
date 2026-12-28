// DO NOT EDIT: written by tools/gen_swift.py from the C header.

import CRiceMathDescriptiveStats

/// A running calculation. Use one value in one thread at a time.
public final class RunningWeightedF32 {
    var state = RmStatsWeightedF32()

    /// Start a running weighted mean and variance. Call it before the first push.
    /// C function: `rm_stats_running_weighted_init_f32`
    public init() throws {
        var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = rm_stats_running_weighted_init_f32(&self.state, &detail)
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
    }

    /// Add one finite value with a finite weight above or equal to zero.
    /// C function: `rm_stats_running_weighted_push_f32`
    public func push(x: Float, w: Float) throws {
        var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = rm_stats_running_weighted_push_f32(&state, x, w, &detail)
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
    }

}
    /// Add `x_len` values with their weights; the two lengths must be equal.
    /// C function: `rm_stats_running_weighted_push_array_f32`
    public func pushArray(x: [Float], w: [Float]) throws {
        var workLens = [Int](repeating: Swift.max(16, x.count + w.count), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = withIn(x) { (ptr_x: UnsafePointer<Float>, cnt_x: Int) -> Int32 in
withIn(w) { (ptr_w: UnsafePointer<Float>, cnt_w: Int) -> Int32 in
rm_stats_running_weighted_push_array_f32(&state, ptr_x, cnt_x, ptr_w, cnt_w, &detail)
}
}
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
    }

}
    /// Merge the state `other` into `state`.
    /// C function: `rm_stats_running_weighted_merge_f32`
    public func merge(other: RunningWeightedF32) throws {
        var otherState = other.state
        var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = rm_stats_running_weighted_merge_f32(&state, &otherState, &detail)
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
    }

}
    /// Number of values pushed.
    /// C function: `rm_stats_running_weighted_count_f32`
    public func count() throws -> UInt64 {
        var out: UInt64 = 0
        var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = rm_stats_running_weighted_count_f32(&state, &out, &detail)
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
        return out
    }

}
    /// Sum of the weights.
    /// C function: `rm_stats_running_weighted_sum_of_weights_f32`
    public func sumOfWeights() throws -> Float {
        var out: Float = 0
        var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = rm_stats_running_weighted_sum_of_weights_f32(&state, &out, &detail)
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
        return out
    }

}
    /// Weighted mean, in the unit of the data.
    /// C function: `rm_stats_running_weighted_mean_f32`
    public func mean() throws -> Float {
        var out: Float = 0
        var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = rm_stats_running_weighted_mean_f32(&state, &out, &detail)
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
        return out
    }

}
    /// Weighted variance (weighted sum divided by the sum of weights), in the squared unit.
    /// C function: `rm_stats_running_weighted_variance_f32`
    public func variance() throws -> Float {
        var out: Float = 0
        var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = rm_stats_running_weighted_variance_f32(&state, &out, &detail)
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
        return out
    }

}
