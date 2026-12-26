package com.ricemath.descriptivestats;

import java.lang.foreign.Arena;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import static com.ricemath.descriptivestats.Native.*;

/** Running mean, variance, skewness, kurtosis, minimum and maximum of values that arrive one at a time. The state is a C struct of 64 bytes that the object owns. */
public final class RunningMomentsF32 {
    private final MemorySegment state = Arena.ofAuto().allocate(64, 8);

    /** Number of values pushed.
     * @return the result
     */
    public long count() {
        try (Call c = new Call()) {
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_moments_count_f32", I,
                new MemoryLayout[] {P, P, P},
                state, outBuffer, c.detail));
            return outBuffer.get(L, 0);
        }
    }

    /** Start a running mean, variance, skewness and kurtosis. Call it before the first push.
     */
    public RunningMomentsF32() {
        try (Call c = new Call()) {
            c.finish((int) Native.invoke("rm_stats_running_moments_init_f32", I,
                new MemoryLayout[] {P, P},
                state, c.detail));
        }
    }

    /** Excess kurtosis of the stream, unitless; `bias` 0 is biased, 1 is corrected.
     * @param bias argument, as described on the user page
     * @return the result
     */
    public float kurtosis(int bias) {
        try (Call c = new Call()) {
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_moments_kurtosis_f32", I,
                new MemoryLayout[] {P, I, P, P},
                state, bias, outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }

    /** Largest value, in the unit of the data.
     * @return the result
     */
    public float max() {
        try (Call c = new Call()) {
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_moments_max_f32", I,
                new MemoryLayout[] {P, P, P},
                state, outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }

    /** Mean, in the unit of the data.
     * @return the result
     */
    public float mean() {
        try (Call c = new Call()) {
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_moments_mean_f32", I,
                new MemoryLayout[] {P, P, P},
                state, outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }

    /** Merge the state `other` into `state`, as if its values had been pushed.
     * @param other argument, as described on the user page
     */
    public void merge(RunningMomentsF32 other) {
        try (Call c = new Call()) {
            c.finish((int) Native.invoke("rm_stats_running_moments_merge_f32", I,
                new MemoryLayout[] {P, P, P},
                state, other.state, c.detail));
        }
    }

    /** Smallest value, in the unit of the data.
     * @return the result
     */
    public float min() {
        try (Call c = new Call()) {
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_moments_min_f32", I,
                new MemoryLayout[] {P, P, P},
                state, outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }

    /** Add `data_len` finite values in order. A failing value stops the call; earlier values stay in the state.
     * @param data argument, as described on the user page
     */
    public void pushArray(float[] data) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            c.finish((int) Native.invoke("rm_stats_running_moments_push_array_f32", I,
                new MemoryLayout[] {P, P, SIZE, P},
                state, dataBuffer, Native.size(data.length), c.detail));
        }
    }

    /** Add one finite value, in the unit of the data.
     * @param x argument, as described on the user page
     */
    public void push(float x) {
        try (Call c = new Call()) {
            c.finish((int) Native.invoke("rm_stats_running_moments_push_f32", I,
                new MemoryLayout[] {P, F, P},
                state, x, c.detail));
        }
    }

    /** Skewness of the stream, unitless; `bias` 0 is biased, 1 is corrected.
     * @param bias argument, as described on the user page
     * @return the result
     */
    public float skewness(int bias) {
        try (Call c = new Call()) {
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_moments_skewness_f32", I,
                new MemoryLayout[] {P, I, P, P},
                state, bias, outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }

    /** Sample standard deviation, in the unit of the data.
     * @return the result
     */
    public float standardDeviation() {
        try (Call c = new Call()) {
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_moments_standard_deviation_f32", I,
                new MemoryLayout[] {P, P, P},
                state, outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }

    /** Standard error of the mean, in the unit of the data.
     * @return the result
     */
    public float standardError() {
        try (Call c = new Call()) {
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_moments_standard_error_f32", I,
                new MemoryLayout[] {P, P, P},
                state, outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }

    /** Sample variance (divisor n - 1), in the squared unit.
     * @return the result
     */
    public float variance() {
        try (Call c = new Call()) {
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_moments_variance_f32", I,
                new MemoryLayout[] {P, P, P},
                state, outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }

    /** Population variance (divisor n), in the squared unit.
     * @return the result
     */
    public float variancePopulation() {
        try (Call c = new Call()) {
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_moments_variance_population_f32", I,
                new MemoryLayout[] {P, P, P},
                state, outBuffer, c.detail));
            return outBuffer.get(F, 0);
        }
    }
}
