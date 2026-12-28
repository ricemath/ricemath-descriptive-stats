// DO NOT EDIT: written by tools/gen_swift.py from the C header.

import CRiceMathDescriptiveStats

/// A running calculation. Use one value in one thread at a time.
public final class RunningMomentsF32 {
    var state = RmStatsMomentsF32()

    /// Start a running mean, variance, skewness and kurtosis. Call it before the first push.
    /// C function: `rm_stats_running_moments_init_f32`
    public init() throws {
        var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = rm_stats_running_moments_init_f32(&self.state, &detail)
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
    }

    /// Add one finite value, in the unit of the data.
    /// C function: `rm_stats_running_moments_push_f32`
    public func push(x: Float) throws {
        var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = rm_stats_running_moments_push_f32(&state, x, &detail)
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
    }

}
    /// Add `data_len` finite values in order. A failing value stops the call; earlier values stay in the state.
    /// C function: `rm_stats_running_moments_push_array_f32`
    public func pushArray(data: [Float]) throws {
        var workLens = [Int](repeating: Swift.max(16, data.count), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = withIn(data) { (ptr_data: UnsafePointer<Float>, cnt_data: Int) -> Int32 in
rm_stats_running_moments_push_array_f32(&state, ptr_data, cnt_data, &detail)
}
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
    }

}
    /// Merge the state `other` into `state`, as if its values had been pushed.
    /// C function: `rm_stats_running_moments_merge_f32`
    public func merge(other: RunningMomentsF32) throws {
        var otherState = other.state
        var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = rm_stats_running_moments_merge_f32(&state, &otherState, &detail)
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
    }

}
    /// Number of values pushed.
    /// C function: `rm_stats_running_moments_count_f32`
    public func count() throws -> UInt64 {
        var out: UInt64 = 0
        var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = rm_stats_running_moments_count_f32(&state, &out, &detail)
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
        return out
    }

}
    /// Mean, in the unit of the data.
    /// C function: `rm_stats_running_moments_mean_f32`
    public func mean() throws -> Float {
        var out: Float = 0
        var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = rm_stats_running_moments_mean_f32(&state, &out, &detail)
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
        return out
    }

}
    /// Sample variance (divisor n - 1), in the squared unit.
    /// C function: `rm_stats_running_moments_variance_f32`
    public func variance() throws -> Float {
        var out: Float = 0
        var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = rm_stats_running_moments_variance_f32(&state, &out, &detail)
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
        return out
    }

}
    /// Population variance (divisor n), in the squared unit.
    /// C function: `rm_stats_running_moments_variance_population_f32`
    public func variancePopulation() throws -> Float {
        var out: Float = 0
        var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = rm_stats_running_moments_variance_population_f32(&state, &out, &detail)
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
        return out
    }

}
    /// Sample standard deviation, in the unit of the data.
    /// C function: `rm_stats_running_moments_standard_deviation_f32`
    public func standardDeviation() throws -> Float {
        var out: Float = 0
        var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = rm_stats_running_moments_standard_deviation_f32(&state, &out, &detail)
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
        return out
    }

}
    /// Standard error of the mean, in the unit of the data.
    /// C function: `rm_stats_running_moments_standard_error_f32`
    public func standardError() throws -> Float {
        var out: Float = 0
        var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = rm_stats_running_moments_standard_error_f32(&state, &out, &detail)
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
        return out
    }

}
    /// Smallest value, in the unit of the data.
    /// C function: `rm_stats_running_moments_min_f32`
    public func min() throws -> Float {
        var out: Float = 0
        var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = rm_stats_running_moments_min_f32(&state, &out, &detail)
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
        return out
    }

}
    /// Largest value, in the unit of the data.
    /// C function: `rm_stats_running_moments_max_f32`
    public func max() throws -> Float {
        var out: Float = 0
        var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = rm_stats_running_moments_max_f32(&state, &out, &detail)
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
        return out
    }

}
    /// Skewness of the stream, unitless; `bias` 0 is biased, 1 is corrected.
    /// C function: `rm_stats_running_moments_skewness_f32`
    public func skewness(bias: Bool) throws -> Float {
        var out: Float = 0
        var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = rm_stats_running_moments_skewness_f32(&state, (bias ? 1 : 0), &out, &detail)
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
        return out
    }

}
    /// Excess kurtosis of the stream, unitless; `bias` 0 is biased, 1 is corrected.
    /// C function: `rm_stats_running_moments_kurtosis_f32`
    public func kurtosis(bias: Bool) throws -> Float {
        var out: Float = 0
        var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = rm_stats_running_moments_kurtosis_f32(&state, (bias ? 1 : 0), &out, &detail)
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
        return out
    }

}
