// DO NOT EDIT: written by tools/gen_swift.py from the C header.

import CRiceMathDescriptiveStats

/// A running calculation. Use one value in one thread at a time.
public final class RunningMoments {
    var state = RmStatsMoments()

    /// Start a running mean, variance, skewness and kurtosis. Call it before the first push.
    /// C function: `rm_stats_running_moments_init`
    public init() throws {
        var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = rm_stats_running_moments_init(&self.state, &detail)
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
    }

    /// Add one finite value, in the unit of the data.
    /// C function: `rm_stats_running_moments_push`
    public func push(x: Double) throws {
        var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = rm_stats_running_moments_push(&state, x, &detail)
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
    }

}
    /// Add `data_len` finite values in order. A failing value stops the call; earlier values stay in the state.
    /// C function: `rm_stats_running_moments_push_array`
    public func pushArray(data: [Double]) throws {
        var workLens = [Int](repeating: Swift.max(16, data.count), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = withIn(data) { (ptr_data: UnsafePointer<Double>, cnt_data: Int) -> Int32 in
rm_stats_running_moments_push_array(&state, ptr_data, cnt_data, &detail)
}
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
    }

}
    /// Merge the state `other` into `state`, as if its values had been pushed.
    /// C function: `rm_stats_running_moments_merge`
    public func merge(other: RunningMoments) throws {
        var otherState = other.state
        var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = rm_stats_running_moments_merge(&state, &otherState, &detail)
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
    }

}
    /// Number of values pushed.
    /// C function: `rm_stats_running_moments_count`
    public func count() throws -> UInt64 {
        var out: UInt64 = 0
        var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = rm_stats_running_moments_count(&state, &out, &detail)
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
        return out
    }

}
    /// Mean, in the unit of the data.
    /// C function: `rm_stats_running_moments_mean`
    public func mean() throws -> Double {
        var out: Double = 0
        var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = rm_stats_running_moments_mean(&state, &out, &detail)
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
        return out
    }

}
    /// Sample variance (divisor n - 1), in the squared unit.
    /// C function: `rm_stats_running_moments_variance`
    public func variance() throws -> Double {
        var out: Double = 0
        var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = rm_stats_running_moments_variance(&state, &out, &detail)
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
        return out
    }

}
    /// Population variance (divisor n), in the squared unit.
    /// C function: `rm_stats_running_moments_variance_population`
    public func variancePopulation() throws -> Double {
        var out: Double = 0
        var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = rm_stats_running_moments_variance_population(&state, &out, &detail)
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
        return out
    }

}
    /// Sample standard deviation, in the unit of the data.
    /// C function: `rm_stats_running_moments_standard_deviation`
    public func standardDeviation() throws -> Double {
        var out: Double = 0
        var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = rm_stats_running_moments_standard_deviation(&state, &out, &detail)
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
        return out
    }

}
    /// Standard error of the mean, in the unit of the data.
    /// C function: `rm_stats_running_moments_standard_error`
    public func standardError() throws -> Double {
        var out: Double = 0
        var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = rm_stats_running_moments_standard_error(&state, &out, &detail)
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
        return out
    }

}
    /// Smallest value, in the unit of the data.
    /// C function: `rm_stats_running_moments_min`
    public func min() throws -> Double {
        var out: Double = 0
        var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = rm_stats_running_moments_min(&state, &out, &detail)
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
        return out
    }

}
    /// Largest value, in the unit of the data.
    /// C function: `rm_stats_running_moments_max`
    public func max() throws -> Double {
        var out: Double = 0
        var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = rm_stats_running_moments_max(&state, &out, &detail)
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
        return out
    }

}
    /// Skewness of the stream, unitless; `bias` 0 is biased, 1 is corrected.
    /// C function: `rm_stats_running_moments_skewness`
    public func skewness(bias: Bool) throws -> Double {
        var out: Double = 0
        var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = rm_stats_running_moments_skewness(&state, (bias ? 1 : 0), &out, &detail)
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
        return out
    }

}
    /// Excess kurtosis of the stream, unitless; `bias` 0 is biased, 1 is corrected.
    /// C function: `rm_stats_running_moments_kurtosis`
    public func kurtosis(bias: Bool) throws -> Double {
        var out: Double = 0
        var workLens = [Int](repeating: Swift.max(16, 0), count: 0)
        var detail = RmStatsErrorDetail()
        var code: Int32 = 0
        repeat {
        detail = RmStatsErrorDetail()
        code = rm_stats_running_moments_kurtosis(&state, (bias ? 1 : 0), &out, &detail)
        } while code != 0 && growWork(code, detail, [], &workLens)
        try check(code, detail)
        return out
    }

}
