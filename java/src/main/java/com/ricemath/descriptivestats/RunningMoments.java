package com.ricemath.descriptivestats;

import java.lang.foreign.Arena;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import static com.ricemath.descriptivestats.Native.*;

/** Running mean, variance, skewness, kurtosis, minimum and maximum of values that arrive one at a time. The state is a C struct of 64 bytes that the object owns. */
public final class RunningMoments {
    private final MemorySegment state = Arena.ofAuto().allocate(64, 8);

    /** Number of values pushed.
     * @return the result
     */
    public long count() {
        try (Call c = new Call()) {
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_moments_count", I,
                new MemoryLayout[] {P, P, P},
                state, outBuffer, c.detail));
            return outBuffer.get(L, 0);
        }
    }

    /** Start a running mean, variance, skewness and kurtosis. Call it before the first push.
     */
    public RunningMoments() {
        try (Call c = new Call()) {
            c.finish((int) Native.invoke("rm_stats_running_moments_init", I,
                new MemoryLayout[] {P, P},
                state, c.detail));
        }
    }

    /** Excess kurtosis of the stream, unitless; `bias` 0 is biased, 1 is corrected.
     * @param bias argument, as described on the user page
     * @return the result
     */
    public double kurtosis(int bias) {
        try (Call c = new Call()) {
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_moments_kurtosis", I,
                new MemoryLayout[] {P, I, P, P},
                state, bias, outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }

    /** Largest value, in the unit of the data.
     * @return the result
     */
    public double max() {
        try (Call c = new Call()) {
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_moments_max", I,
                new MemoryLayout[] {P, P, P},
                state, outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }

    /** Mean, in the unit of the data.
     * @return the result
     */
    public double mean() {
        try (Call c = new Call()) {
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_moments_mean", I,
                new MemoryLayout[] {P, P, P},
                state, outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }

    /** Merge the state `other` into `state`, as if its values had been pushed.
     * @param other argument, as described on the user page
     */
    public void merge(RunningMoments other) {
        try (Call c = new Call()) {
            c.finish((int) Native.invoke("rm_stats_running_moments_merge", I,
                new MemoryLayout[] {P, P, P},
                state, other.state, c.detail));
        }
    }

    /** Smallest value, in the unit of the data.
     * @return the result
     */
    public double min() {
        try (Call c = new Call()) {
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_moments_min", I,
                new MemoryLayout[] {P, P, P},
                state, outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }

    /** Add one finite value, in the unit of the data.
     * @param x argument, as described on the user page
     */
    public void push(double x) {
        try (Call c = new Call()) {
            c.finish((int) Native.invoke("rm_stats_running_moments_push", I,
                new MemoryLayout[] {P, D, P},
                state, x, c.detail));
        }
    }

    /** Add `data_len` finite values in order. A failing value stops the call; earlier values stay in the state.
     * @param data argument, as described on the user page
     */
    public void pushArray(double[] data) {
        try (Call c = new Call()) {
            MemorySegment dataBuffer = c.buffer(data, false);
            c.finish((int) Native.invoke("rm_stats_running_moments_push_array", I,
                new MemoryLayout[] {P, P, SIZE, P},
                state, dataBuffer, Native.size(data.length), c.detail));
        }
    }

    /** Skewness of the stream, unitless; `bias` 0 is biased, 1 is corrected.
     * @param bias argument, as described on the user page
     * @return the result
     */
    public double skewness(int bias) {
        try (Call c = new Call()) {
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_moments_skewness", I,
                new MemoryLayout[] {P, I, P, P},
                state, bias, outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }

    /** Sample standard deviation, in the unit of the data.
     * @return the result
     */
    public double standardDeviation() {
        try (Call c = new Call()) {
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_moments_standard_deviation", I,
                new MemoryLayout[] {P, P, P},
                state, outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }

    /** Standard error of the mean, in the unit of the data.
     * @return the result
     */
    public double standardError() {
        try (Call c = new Call()) {
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_moments_standard_error", I,
                new MemoryLayout[] {P, P, P},
                state, outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }

    /** Sample variance (divisor n - 1), in the squared unit.
     * @return the result
     */
    public double variance() {
        try (Call c = new Call()) {
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_moments_variance", I,
                new MemoryLayout[] {P, P, P},
                state, outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }

    /** Population variance (divisor n), in the squared unit.
     * @return the result
     */
    public double variancePopulation() {
        try (Call c = new Call()) {
            MemorySegment outBuffer = c.arena.allocate(16, 8);
            c.finish((int) Native.invoke("rm_stats_running_moments_variance_population", I,
                new MemoryLayout[] {P, P, P},
                state, outBuffer, c.detail));
            return outBuffer.get(D, 0);
        }
    }
}
